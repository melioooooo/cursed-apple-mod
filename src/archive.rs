//! Extract `.vpk` files from zip / 7z / rar / raw VPK downloads.

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

#[derive(Debug)]
pub enum ArchiveError {
    NoVpk,
    Unsupported,
    Unsafe(String),
    /// Unpacks to more than the budget: a zip bomb or not a mod.
    TooBig,
    Io(io::Error),
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoVpk => write!(f, "no VPK file found in the archive"),
            Self::Unsupported => write!(f, "unsupported or corrupt archive"),
            Self::Unsafe(name) => write!(f, "unsafe path in archive: {name}"),
            Self::TooBig => write!(f, "the archive unpacks to more than 8 GiB"),
            Self::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ArchiveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<io::Error> for ArchiveError {
    fn from(e: io::Error) -> Self {
        if e.kind() == io::ErrorKind::FileTooLarge {
            Self::TooBig
        } else {
            Self::Io(e)
        }
    }
}

/// Most bytes one archive may unpack to. The biggest real mods (maps) are a
/// few GiB; this stops a zip bomb from filling the disk.
const UNPACK_LIMIT: u64 = 8 * 1024 * 1024 * 1024;

/// Extract every `.vpk` found at any depth, flattened into `out_dir`.
/// Nothing is ever written outside `out_dir`.
pub fn extract_vpks(archive: &Path, out_dir: &Path) -> Result<Vec<PathBuf>, ArchiveError> {
    extract_within(archive, out_dir, UNPACK_LIMIT)
}

fn extract_within(
    archive: &Path,
    out_dir: &Path,
    mut budget: u64,
) -> Result<Vec<PathBuf>, ArchiveError> {
    let budget = &mut budget;
    let mut magic = [0u8; 8];
    let read = fs::File::open(archive)?.read(&mut magic)?;
    let magic = &magic[..read];
    fs::create_dir_all(out_dir)?;

    if magic.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
        extract_zip(archive, out_dir, budget)
    } else if magic.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        extract_7z(archive, out_dir, budget)
    } else if magic.starts_with(&[0x52, 0x61, 0x72, 0x21, 0x1A, 0x07]) {
        extract_rar(archive, out_dir, budget)
    } else if magic.starts_with(&[0x34, 0x12, 0xAA, 0x55]) {
        extract_raw(archive, out_dir, budget)
    } else {
        Err(ArchiveError::Unsupported)
    }
}

fn extract_zip(
    archive: &Path,
    out_dir: &Path,
    budget: &mut u64,
) -> Result<Vec<PathBuf>, ArchiveError> {
    let mut zip =
        zip::ZipArchive::new(fs::File::open(archive)?).map_err(|_| ArchiveError::Unsupported)?;
    let mut paths = Vec::new();
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).map_err(|_| ArchiveError::Unsupported)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|_| ArchiveError::Unsupported)?
            .into_owned();
        let Some(flat) = flat_name(&name)? else {
            continue;
        };
        paths.push(write_stream(&mut entry, out_dir, &flat, budget)?);
    }
    require_vpk(paths)
}

/// Read one named text file out of a 7z archive (a community gameinfo.gi).
pub fn read_7z_text(archive: &Path, name: &str) -> Result<String, ArchiveError> {
    const LIMIT: u64 = 2 * 1024 * 1024;
    let mut reader = sevenz_rust2::ArchiveReader::open(archive, sevenz_rust2::Password::empty())
        .map_err(|_| ArchiveError::Unsupported)?;
    let mut found = None;
    reader
        .for_each_entries(|entry, data| {
            let wanted = entry.name().rsplit(['/', '\\']).next() == Some(name);
            let mut bytes = Vec::new();
            // Solid archives need every entry read through.
            if wanted {
                data.take(LIMIT).read_to_end(&mut bytes)?;
                found = Some(String::from_utf8_lossy(&bytes).into_owned());
            } else {
                std::io::copy(data, &mut std::io::sink())?;
            }
            Ok(!wanted)
        })
        .map_err(|_| ArchiveError::Unsupported)?;
    found.ok_or(ArchiveError::Unsupported)
}

fn extract_7z(
    archive: &Path,
    out_dir: &Path,
    budget: &mut u64,
) -> Result<Vec<PathBuf>, ArchiveError> {
    let mut reader = sevenz_rust2::ArchiveReader::open(archive, sevenz_rust2::Password::empty())
        .map_err(|_| ArchiveError::Unsupported)?;
    let mut paths = Vec::new();
    let mut failure: Option<ArchiveError> = None;

    let result = reader.for_each_entries(|entry, data| {
        if failure.is_some() || entry.is_directory() {
            return Ok(true);
        }
        match flat_name(entry.name()) {
            Ok(Some(name)) => match write_stream(data, out_dir, &name, budget) {
                Ok(path) => {
                    paths.push(path);
                    Ok(true)
                }
                Err(e) => {
                    failure = Some(e.into());
                    Ok(false)
                }
            },
            Ok(None) => Ok(true),
            Err(e) => {
                failure = Some(e);
                Ok(false)
            }
        }
    });

    if let Some(e) = failure {
        return Err(e);
    }
    result.map_err(|_| ArchiveError::Unsupported)?;
    require_vpk(paths)
}

fn extract_rar(
    archive: &Path,
    out_dir: &Path,
    budget: &mut u64,
) -> Result<Vec<PathBuf>, ArchiveError> {
    let mut handle = unrar::Archive::new(archive)
        .open_for_processing()
        .map_err(|_| ArchiveError::Unsupported)?;
    let mut paths = Vec::new();

    while let Some(header) = handle
        .read_header()
        .map_err(|_| ArchiveError::Unsupported)?
    {
        let entry = header.entry();
        if !entry.is_file() {
            handle = header.skip().map_err(|_| ArchiveError::Unsupported)?;
            continue;
        }
        let name = entry.filename.to_string_lossy().into_owned();
        match flat_name(&name)? {
            Some(flat) => {
                let dest = flat_dest(out_dir, &flat);
                let mut temp = out_dir.join(format!(".cursed-rar-{}.part", paths.len()));
                let mut n = 2;
                while temp.exists() {
                    temp = out_dir.join(format!(".cursed-rar-{}-{n}.part", paths.len()));
                    n += 1;
                }
                rar_declared_fits(entry.unpacked_size, *budget)?;
                handle = header.extract_to(&temp).map_err(|_| {
                    let _ = fs::remove_file(&temp);
                    ArchiveError::Unsupported
                })?;
                // Count the bytes actually written, not the size the archive
                // header declares.
                settle_rar_entry(&temp, &dest, budget)?;
                paths.push(dest);
            }
            None => {
                handle = header.skip().map_err(|_| ArchiveError::Unsupported)?;
            }
        }
    }
    require_vpk(paths)
}

/// A header declaring more than the whole budget is refused before anything
/// is written; `settle_rar_entry` still checks the real size after.
fn rar_declared_fits(declared: u64, budget: u64) -> Result<(), ArchiveError> {
    if declared > budget {
        return Err(ArchiveError::TooBig);
    }
    Ok(())
}

/// Accept one file unrar just extracted to `temp`: only its real size counts
/// against the budget, then it takes its final name. Anything refused or
/// failed leaves nothing behind.
fn settle_rar_entry(temp: &Path, dest: &Path, budget: &mut u64) -> Result<(), ArchiveError> {
    let actual = match fs::metadata(temp) {
        Ok(meta) => meta.len(),
        Err(e) => {
            let _ = fs::remove_file(temp);
            return Err(e.into());
        }
    };
    if actual > *budget {
        let _ = fs::remove_file(temp);
        return Err(ArchiveError::TooBig);
    }
    if let Err(e) = fs::rename(temp, dest) {
        let _ = fs::remove_file(temp);
        return Err(e.into());
    }
    *budget -= actual;
    Ok(())
}

fn extract_raw(
    archive: &Path,
    out_dir: &Path,
    budget: &mut u64,
) -> Result<Vec<PathBuf>, ArchiveError> {
    let mut name = archive
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("mod.vpk")
        .to_string();
    if !name.to_ascii_lowercase().ends_with(".vpk") {
        name.push_str(".vpk");
    }
    let mut source = fs::File::open(archive)?;
    Ok(vec![write_stream(&mut source, out_dir, &name, budget)?])
}

/// Copy one entry out, taking its size from `budget`; past the budget the
/// partial file is removed and the error is `FileTooLarge`.
fn write_stream(
    reader: impl Read,
    out_dir: &Path,
    name: &str,
    budget: &mut u64,
) -> io::Result<PathBuf> {
    let dest = flat_dest(out_dir, name);
    let mut file = fs::File::create(&dest)?;
    let copied = io::copy(&mut reader.take(*budget + 1), &mut file)?;
    if copied > *budget {
        drop(file);
        let _ = fs::remove_file(&dest);
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    *budget -= copied;
    Ok(dest)
}

/// Basename of a `.vpk` entry, or None for other files. Rejects `..`,
/// absolute paths and Windows drive prefixes with `Unsafe`.
fn flat_name(name: &str) -> Result<Option<String>, ArchiveError> {
    let normalized = name.replace('\\', "/");
    let path = Path::new(&normalized);
    let drive = normalized.as_bytes().get(1) == Some(&b':');
    if normalized.starts_with('/')
        || drive
        || path.is_absolute()
        || path.components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(ArchiveError::Unsafe(name.to_string()));
    }
    let Some(file) = path.file_name().and_then(|f| f.to_str()) else {
        return Ok(None);
    };
    if !file.to_ascii_lowercase().ends_with(".vpk") {
        return Ok(None);
    }
    Ok(Some(file.to_string()))
}

fn flat_dest(out_dir: &Path, name: &str) -> PathBuf {
    let candidate = out_dir.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(name);
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("vpk");
    for n in 2.. {
        let candidate = out_dir.join(format!("{stem} ({n}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    unreachable!()
}

fn require_vpk(paths: Vec<PathBuf>) -> Result<Vec<PathBuf>, ArchiveError> {
    if paths.is_empty() {
        Err(ArchiveError::NoVpk)
    } else {
        Ok(paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn rar_header_over_budget_is_refused_before_writing() {
        assert!(matches!(
            rar_declared_fits(1001, 1000),
            Err(ArchiveError::TooBig)
        ));
        assert!(rar_declared_fits(1000, 1000).is_ok());
    }

    #[test]
    fn rar_budget_counts_the_unpacked_file_not_the_declared_size() {
        let tmp = tempfile::tempdir().unwrap();
        let first = tmp.path().join("first.part");
        fs::write(&first, vec![0u8; 600]).unwrap();
        let dest = tmp.path().join("first.vpk");
        let mut budget = 1000;
        settle_rar_entry(&first, &dest, &mut budget).unwrap();
        assert_eq!(budget, 400);
        assert!(!first.exists());
        assert_eq!(fs::metadata(&dest).unwrap().len(), 600);

        // The second file unpacks to more than what is left: refused, and its
        // bytes are never left behind.
        let second = tmp.path().join("second.part");
        fs::write(&second, vec![0u8; 401]).unwrap();
        let dest = tmp.path().join("second.vpk");
        assert!(matches!(
            settle_rar_entry(&second, &dest, &mut budget),
            Err(ArchiveError::TooBig)
        ));
        assert_eq!(budget, 400);
        assert!(!second.exists());
        assert!(!dest.exists());
    }

    #[test]
    fn an_archive_past_the_budget_is_refused_and_leaves_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let zip = tmp.path().join("bomb.zip");
        zip_with(&zip, &[("a.vpk", &[0u8; 600]), ("b.vpk", &[0u8; 600])]);
        let out = tmp.path().join("out");
        assert!(matches!(
            extract_within(&zip, &out, 1000),
            Err(ArchiveError::TooBig)
        ));
        assert!(!out.join("b.vpk").exists());
        // Exactly at the budget is fine.
        let out = tmp.path().join("out2");
        assert_eq!(extract_within(&zip, &out, 1200).unwrap().len(), 2);
    }

    fn zip_with(path: &Path, entries: &[(&str, &[u8])]) {
        let mut writer = zip::ZipWriter::new(fs::File::create(path).unwrap());
        for (name, data) in entries {
            writer
                .start_file(*name, zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap();
    }

    fn sevenz_with(path: &Path, entries: &[(&str, &[u8])]) {
        let mut writer = sevenz_rust2::ArchiveWriter::create(path).unwrap();
        for (name, data) in entries {
            writer
                .push_archive_entry(sevenz_rust2::ArchiveEntry::new_file(name), Some(*data))
                .unwrap();
        }
        writer.finish().unwrap();
    }

    fn ctx() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("download");
        let out = tmp.path().join("out");
        (tmp, archive, out)
    }

    #[test]
    fn zip_flat() {
        let (_tmp, archive, out) = ctx();
        zip_with(&archive, &[("a.vpk", b"AAA")]);
        let paths = extract_vpks(&archive, &out).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].file_name().unwrap(), "a.vpk");
        assert_eq!(fs::read(&paths[0]).unwrap(), b"AAA");
    }

    #[test]
    fn nested_vpk_found() {
        let (_tmp, archive, out) = ctx();
        zip_with(
            &archive,
            &[
                ("readme.txt", b"hi"),
                ("Mod/Variant B/pak01_dir.vpk", b"VPK"),
            ],
        );
        let paths = extract_vpks(&archive, &out).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0], out.join("pak01_dir.vpk"));
    }

    #[test]
    fn no_vpk_is_error() {
        let (_tmp, archive, out) = ctx();
        zip_with(&archive, &[("readme.txt", b"hi")]);
        assert!(matches!(
            extract_vpks(&archive, &out),
            Err(ArchiveError::NoVpk)
        ));
    }

    #[test]
    fn zip_slip_rejected() {
        let (tmp, archive, out) = ctx();
        zip_with(&archive, &[("../evil.vpk", b"EVIL")]);
        assert!(matches!(
            extract_vpks(&archive, &out),
            Err(ArchiveError::Unsafe(_))
        ));
        assert!(!tmp.path().join("evil.vpk").exists());
        assert!(!out.join("evil.vpk").exists());
    }

    #[test]
    fn duplicate_basenames_deduped() {
        let (_tmp, archive, out) = ctx();
        zip_with(&archive, &[("a.vpk", b"1"), ("nested/a.vpk", b"2")]);
        let mut paths = extract_vpks(&archive, &out).unwrap();
        paths.sort();
        assert_eq!(paths.len(), 2);
        assert!(paths.iter().any(|p| p.ends_with("a.vpk")));
        assert!(paths.iter().any(|p| p.ends_with("a (2).vpk")));
    }

    #[test]
    fn raw_vpk_passthrough() {
        let (_tmp, archive, out) = ctx();
        let bytes = crate::vpk::synthetic(&[("materials/x.vmat_c", b"x")]);
        fs::write(&archive, &bytes).unwrap();
        let paths = extract_vpks(&archive, &out).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(fs::read(&paths[0]).unwrap(), bytes);
    }

    #[test]
    fn seven_z_flat() {
        let (_tmp, archive, out) = ctx();
        sevenz_with(&archive, &[("pak01_dir.vpk", b"7Z"), ("notes.txt", b"n")]);
        let paths = extract_vpks(&archive, &out).unwrap();
        assert_eq!(paths.len(), 1);
        assert_eq!(fs::read(&paths[0]).unwrap(), b"7Z");
    }

    #[test]
    fn unsupported_file() {
        let (_tmp, archive, out) = ctx();
        fs::write(&archive, b"not an archive").unwrap();
        assert!(matches!(
            extract_vpks(&archive, &out),
            Err(ArchiveError::Unsupported)
        ));
    }

    #[test]
    #[ignore = "needs a local .rar fixture: set CURSED_RAR_FIXTURE"]
    fn rar_flat() {
        let fixture = std::env::var("CURSED_RAR_FIXTURE").expect("CURSED_RAR_FIXTURE");
        let (_tmp, archive, out) = ctx();
        fs::copy(fixture, &archive).unwrap();
        let paths = extract_vpks(&archive, &out).unwrap();
        assert_eq!(paths.len(), 1);
    }
}
