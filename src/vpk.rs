//! VPK (Valve Pak) directory reader, v1 and v2.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

const SIGNATURE: u32 = 0x55AA_1234;
const TERMINATOR: u16 = 0xFFFF;
/// Archive index meaning "data lives in the `_dir.vpk` file itself".
const IN_DIR: u16 = 0x7FFF;
const V1_HEADER: u64 = 12;
const V2_HEADER: u64 = 28;

#[derive(Debug, Clone)]
pub struct VpkEntry {
    pub path: String,
    pub crc: u32,
    preload: Vec<u8>,
    archive: u16,
    offset: u32,
    len: u32,
}

/// Parse the directory tree. `data_start` is the absolute file offset where
/// in-directory data begins.
pub fn read_dir(path: &Path) -> io::Result<(Vec<VpkEntry>, u64)> {
    read_dir_where(path, |_| true)
}

/// Like `read_dir`, keeping only the entries of folders accepted by `keep`:
/// the game's own pak holds 158k files.
pub fn read_dir_where(
    path: &Path,
    keep: impl Fn(&str) -> bool,
) -> io::Result<(Vec<VpkEntry>, u64)> {
    let mut file = File::open(path)?;
    let file_len = file.metadata()?.len();

    let mut header = [0u8; V2_HEADER as usize];
    file.read_exact(&mut header[..V1_HEADER as usize])?;
    let signature = u32::from_le_bytes(header[0..4].try_into().unwrap());
    if signature != SIGNATURE {
        return Err(invalid("not a VPK file (bad signature)"));
    }
    let version = u32::from_le_bytes(header[4..8].try_into().unwrap());
    let tree_size = u32::from_le_bytes(header[8..12].try_into().unwrap()) as u64;

    let header_size = match version {
        1 => V1_HEADER,
        2 => {
            file.read_exact(&mut header[V1_HEADER as usize..])?;
            V2_HEADER
        }
        other => return Err(invalid(format!("unsupported VPK version {other}"))),
    };
    let data_start = header_size + tree_size;
    if data_start > file_len {
        return Err(invalid("VPK tree is larger than the file"));
    }

    let mut tree = vec![0u8; tree_size as usize];
    file.read_exact(&mut tree)?;
    Ok((parse_tree(&tree, keep)?, data_start))
}

/// Read one entry, joining its inline preload with the archive data,
/// whether the data is in the `_dir` file or in `pakNN_NNN.vpk`.
pub fn read_file(dir: &Path, data_start: u64, entry: &VpkEntry) -> io::Result<Vec<u8>> {
    let mut out = Vec::with_capacity(entry.preload.len() + entry.len as usize);
    out.extend_from_slice(&entry.preload);
    if entry.len > 0 {
        let (mut file, base) = if entry.archive == IN_DIR {
            (File::open(dir)?, data_start)
        } else {
            (File::open(archive_path(dir, entry.archive)?)?, 0)
        };
        file.seek(SeekFrom::Start(base + entry.offset as u64))?;
        let mut data = vec![0u8; entry.len as usize];
        file.read_exact(&mut data)?;
        out.extend_from_slice(&data);
    }
    Ok(out)
}

/// True when every entry's data is present and matches its checksum. Reads in
/// small chunks: mods hold files of hundreds of MB.
pub fn verify(path: &Path) -> io::Result<bool> {
    let (entries, data_start) = read_dir(path)?;
    let mut inline = File::open(path)?;
    let mut buffer = vec![0u8; 64 * 1024];
    for entry in &entries {
        let mut hasher = crc32fast::Hasher::new();
        hasher.update(&entry.preload);
        if entry.len > 0 {
            let mut external;
            let (file, base) = if entry.archive == IN_DIR {
                (&mut inline, data_start)
            } else {
                external = File::open(archive_path(path, entry.archive)?)?;
                (&mut external, 0)
            };
            file.seek(SeekFrom::Start(base + u64::from(entry.offset)))?;
            let mut left = entry.len as usize;
            while left > 0 {
                let chunk = &mut buffer[..left.min(64 * 1024)];
                file.read_exact(chunk)?;
                hasher.update(chunk);
                left -= chunk.len();
            }
        }
        // Some mod tools leave the checksum at 0: nothing to compare then.
        if entry.crc != 0 && hasher.finalize() != entry.crc {
            return Ok(false);
        }
    }
    Ok(true)
}

/// All file paths in the VPK, in tree order.
pub fn list_paths(path: &Path) -> io::Result<Vec<String>> {
    read_dir(path).map(|(entries, _)| entries.into_iter().map(|e| e.path).collect())
}

/// `pak01_dir.vpk` + index 3 → `pak01_003.vpk` next to the dir file.
fn archive_path(dir: &Path, index: u16) -> io::Result<PathBuf> {
    let stem = dir
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| invalid("VPK file name is not valid UTF-8"))?;
    let base = stem.strip_suffix("_dir").unwrap_or(stem);
    Ok(dir.with_file_name(format!("{base}_{index:03}.vpk")))
}

fn parse_tree(tree: &[u8], keep: impl Fn(&str) -> bool) -> io::Result<Vec<VpkEntry>> {
    let mut reader = Reader { data: tree, pos: 0 };
    let mut entries = Vec::new();
    loop {
        let ext = reader.cstr()?;
        if ext.is_empty() {
            break;
        }
        loop {
            let dir = reader.cstr()?;
            if dir.is_empty() {
                break;
            }
            loop {
                let name = reader.cstr()?;
                if name.is_empty() {
                    break;
                }
                let crc = reader.u32()?;
                let preload_len = reader.u16()?;
                let archive = reader.u16()?;
                let offset = reader.u32()?;
                let len = reader.u32()?;
                if reader.u16()? != TERMINATOR {
                    return Err(invalid("bad VPK entry terminator"));
                }
                let preload = reader.bytes(preload_len as usize)?;
                if !keep(&dir) {
                    continue;
                }
                let preload = preload.to_vec();
                let mut path = match dir.as_str() {
                    " " => name,
                    dir => format!("{dir}/{name}"),
                };
                if ext != " " {
                    path = format!("{path}.{ext}");
                }
                entries.push(VpkEntry {
                    path,
                    crc,
                    preload,
                    archive,
                    offset,
                    len,
                });
            }
        }
    }
    Ok(entries)
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> io::Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|&end| end <= self.data.len())
            .ok_or_else(|| invalid("truncated VPK tree"))?;
        let slice = &self.data[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_le_bytes(self.bytes(2)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.bytes(4)?.try_into().unwrap()))
    }

    fn cstr(&mut self) -> io::Result<String> {
        let rest = &self.data[self.pos..];
        let end = rest
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| invalid("unterminated string in VPK tree"))?;
        let s = String::from_utf8_lossy(&rest[..end]).into_owned();
        self.pos += end + 1;
        Ok(s)
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// A new VPK at `dest` with these files, each `(path, VPK it comes from)`.
/// shortcut: held in memory while it is written, stream it if players pick
/// gigabytes of files.
pub fn gather(dest: &Path, files: &[(&str, &Path)]) -> io::Result<()> {
    let mut by_source: BTreeMap<&Path, HashSet<&str>> = BTreeMap::new();
    for (path, source) in files {
        by_source.entry(source).or_default().insert(path);
    }
    let mut found: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (source, wanted) in by_source {
        let (entries, data_start) = read_dir(source)?;
        for entry in entries.iter().filter(|e| wanted.contains(e.path.as_str())) {
            found.insert(entry.path.clone(), read_file(source, data_start, entry)?);
        }
    }
    if found.len() != files.len() {
        return Err(invalid("a chosen file is no longer in its mod"));
    }
    if found.values().map(|f| f.len() as u64).sum::<u64>() > u64::from(u32::MAX) {
        return Err(invalid("the chosen files are over 4 GB"));
    }
    let files: Vec<(&str, &[u8])> = found
        .iter()
        .map(|(path, bytes)| (path.as_str(), bytes.as_slice()))
        .collect();
    crate::config::write_replace(dest, &build(&files))
}

/// A VPK v2 with all its data in the dir file.
pub fn build(files: &[(&str, &[u8])]) -> Vec<u8> {
    type Tree<'a> = BTreeMap<&'a str, BTreeMap<&'a str, Vec<(&'a str, &'a [u8])>>>;

    let mut exts: Tree = BTreeMap::new();
    for (path, bytes) in files {
        // A lone space stands for "none" in the format.
        let (dir, file) = path.rsplit_once('/').unwrap_or((" ", path));
        let (name, ext) = file.rsplit_once('.').unwrap_or((file, " "));
        exts.entry(ext)
            .or_default()
            .entry(dir)
            .or_default()
            .push((name, *bytes));
    }

    let mut tree = Vec::new();
    let mut data = Vec::new();
    for (ext, dirs) in &exts {
        tree.extend_from_slice(ext.as_bytes());
        tree.push(0);
        for (dir, names) in dirs {
            tree.extend_from_slice(dir.as_bytes());
            tree.push(0);
            for (name, bytes) in names {
                tree.extend_from_slice(name.as_bytes());
                tree.push(0);
                tree.extend_from_slice(&crc32fast::hash(bytes).to_le_bytes());
                tree.extend_from_slice(&0u16.to_le_bytes()); // preload
                tree.extend_from_slice(&0x7FFFu16.to_le_bytes()); // in-dir
                tree.extend_from_slice(&(data.len() as u32).to_le_bytes());
                tree.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
                tree.extend_from_slice(&0xFFFFu16.to_le_bytes());
                data.extend_from_slice(bytes);
            }
            tree.push(0); // end of names
        }
        tree.push(0); // end of dirs
    }
    tree.push(0); // end of extensions

    let mut out = Vec::new();
    out.extend_from_slice(&0x55AA_1234u32.to_le_bytes());
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(tree.len() as u32).to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // archive md5 section
    out.extend_from_slice(&0u32.to_le_bytes()); // other md5 section
    out.extend_from_slice(&0u32.to_le_bytes()); // signature section
    out.extend_from_slice(&tree);
    out.extend_from_slice(&data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write_vpk(files: &[(&str, &[u8])]) -> (tempfile::TempDir, std::path::PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("pak01_dir.vpk");
        fs::write(&path, build(files)).unwrap();
        (tmp, path)
    }

    #[test]
    fn lists_paths() {
        let (_tmp, path) = write_vpk(&[
            ("models/heroes/haze/haze.vmdl_c", b"x"),
            ("sounds/a.vsnd_c", b"y"),
        ]);
        let mut got = list_paths(&path).unwrap();
        got.sort();
        assert_eq!(
            got,
            vec!["models/heroes/haze/haze.vmdl_c", "sounds/a.vsnd_c"]
        );
    }

    #[test]
    fn reads_file_bytes() {
        let (_tmp, path) = write_vpk(&[("sounds/a.vsnd_c", b"y"), ("sounds/b.vsnd_c", b"zz")]);
        let (entries, data_start) = read_dir(&path).unwrap();
        let entry = entries
            .iter()
            .find(|e| e.path == "sounds/b.vsnd_c")
            .unwrap();
        assert_eq!(read_file(&path, data_start, entry).unwrap(), b"zz");
    }

    #[test]
    fn root_files_have_plain_paths() {
        let (_tmp, path) = write_vpk(&[("readme.txt", b"hi")]);
        assert_eq!(list_paths(&path).unwrap(), vec!["readme.txt"]);
    }

    #[test]
    fn many_files_share_a_directory() {
        let (_tmp, path) = write_vpk(&[
            ("cfg/a.cfg", b"1"),
            ("cfg/b.cfg", b"2"),
            ("cfg/c.cfg", b"3"),
        ]);
        let mut got = list_paths(&path).unwrap();
        got.sort();
        assert_eq!(got, vec!["cfg/a.cfg", "cfg/b.cfg", "cfg/c.cfg"]);
    }

    #[test]
    fn rejects_non_vpk() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("nope.vpk");
        fs::write(&path, b"PK\x03\x04").unwrap();
        assert!(read_dir(&path).is_err());
    }

    #[test]
    fn rejects_unknown_version() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("v9.vpk");
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&0x55AA_1234u32.to_le_bytes());
        bytes.extend_from_slice(&9u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        fs::write(&path, bytes).unwrap();
        assert!(read_dir(&path).is_err());
    }

    #[test]
    fn preload_only_needs_no_archive_open() {
        let entry = VpkEntry {
            path: "x.bin".into(),
            crc: 0,
            preload: b"abc".to_vec(),
            archive: 0x7FFF,
            offset: 0,
            len: 0,
        };
        let missing = std::path::Path::new("/does/not/exist/pak01_dir.vpk");
        assert_eq!(read_file(missing, 28, &entry).unwrap(), b"abc");
    }

    #[test]
    fn external_archive_name() {
        let dir = std::path::Path::new("/tmp/steam/pak01_dir.vpk");
        assert_eq!(
            archive_path(dir, 3).unwrap(),
            std::path::PathBuf::from("/tmp/steam/pak01_003.vpk")
        );
    }

    #[test]
    #[ignore = "needs a Deadlock install"]
    fn real() {
        let game = crate::game::discover().expect("Deadlock install not found");
        let paths = list_paths(&game.pak01()).unwrap();
        println!("{} paths in pak01", paths.len());
        let fonts: Vec<&String> = paths
            .iter()
            .filter(|p| p.starts_with("panorama/fonts/"))
            .collect();
        println!("{} fonts: {:?}", fonts.len(), fonts);
        assert!(!paths.is_empty());
    }
}
