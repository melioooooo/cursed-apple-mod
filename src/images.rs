//! Images from GameBanana. Store thumbnails and previews live in memory
//! only; just the pictures of installed mods are kept on disk.

use std::fs;
use std::path::Path;

use md5::{Digest, Md5};
use slint::{Rgba8Pixel, SharedPixelBuffer};

const MAX_WIDTH: u32 = 320;
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// Largest picture decoded, in pixels: the size is read before decoding.
const MAX_PIXELS: u64 = 16_000_000;

/// Decode `bytes`, unless the header declares more than `MAX_PIXELS`.
fn open(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    let (w, h) = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?
        .into_dimensions()
        .map_err(|e| e.to_string())?;
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(format!("picture too large ({w}x{h})"));
    }
    image::load_from_memory(bytes).map_err(|e| e.to_string())
}

/// Fetch `url` and decode it no wider than 320 px, keeping the aspect ratio.
/// Nothing is written to disk.
pub fn thumb(url: &str) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    decode_bounded(&fetch(url)?, MAX_WIDTH)
}

/// A preview cropped and smoothly resized to exactly `width`×`height`.
pub fn cover(
    url: &str,
    cache: &Path,
    width: u32,
    height: u32,
) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    let file = cache.join(cache_name(url));
    let kept = fs::read(&file).ok().and_then(|bytes| open(&bytes).ok());
    let kept = match kept {
        Some(image) if (image.width(), image.height()) == (width, height) => {
            return Ok(buffer(&image.to_rgba8()));
        }
        // Only smaller than asked (the screen's scale grew) needs the original.
        Some(image) if image.width() >= width && image.height() >= height => image,
        kept => match fetch(url).and_then(|bytes| open(&bytes)) {
            Ok(image) => image,
            // Offline: the small one, stretched for now.
            Err(e) => return kept.map(|small| fit(&small, width, height)).ok_or(e),
        },
    };
    let fitted = fit(&kept, width, height);
    // Kept at the size shown: decoding the originals took seconds at launch.
    let _ = keep_png(&file, &fitted);
    Ok(fitted)
}

/// Written aside then renamed: never a half picture under its name.
fn keep_png(file: &Path, pixels: &SharedPixelBuffer<Rgba8Pixel>) -> image::ImageResult<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let part = file.with_extension("part");
    image::save_buffer_with_format(
        &part,
        pixels.as_bytes(),
        pixels.width(),
        pixels.height(),
        image::ColorType::Rgba8,
        image::ImageFormat::Png,
    )?;
    Ok(fs::rename(&part, file)?)
}

fn buffer(image: &image::RgbaImage) -> SharedPixelBuffer<Rgba8Pixel> {
    SharedPixelBuffer::clone_from_slice(image.as_raw(), image.width(), image.height())
}

fn fit(image: &image::DynamicImage, width: u32, height: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let filter = image::imageops::FilterType::CatmullRom;
    buffer(&image.resize_to_fill(width, height, filter).to_rgba8())
}

/// The same, fetched and not kept on disk.
pub fn cover_fresh(
    url: &str,
    width: u32,
    height: u32,
) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    fill(&fetch(url)?, width, height)
}

fn fill(bytes: &[u8], width: u32, height: u32) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    Ok(fit(&open(bytes)?, width, height))
}

/// The enlarged view of one preview image, not kept on disk.
pub fn full(url: &str) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    decode_bounded(&fetch(url)?, 1280)
}

/// Delete the cached files of `cache` whose URL is not in `keep`.
pub fn prune(cache: &Path, keep: &[&str]) {
    let keep: std::collections::HashSet<String> = keep.iter().map(|u| cache_name(u)).collect();
    let Ok(entries) = fs::read_dir(cache) else {
        return;
    };
    for entry in entries.flatten() {
        if !keep.contains(entry.file_name().to_string_lossy().as_ref()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// Download `url` into the cache (once) and return it as a file that keeps
/// the URL's extension: players guess the format from it.
pub fn cached_file(url: &str, cache: &Path) -> Result<std::path::PathBuf, String> {
    let file = cache.join(cache_name(url)).with_extension(extension(url));
    if !file.is_file() {
        let bytes = cached_bytes(url, cache)?;
        fs::write(&file, bytes).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(cache.join(cache_name(url)));
    }
    Ok(file)
}

fn extension(url: &str) -> &str {
    url.rsplit('.')
        .next()
        .filter(|e| matches!(*e, "mp3" | "ogg" | "wav" | "flac" | "m4a"))
        .unwrap_or("mp3")
}

fn cache_name(url: &str) -> String {
    let key = crate::gamebanana::hex(Md5::digest(url.as_bytes()).as_slice());
    format!("{key}.img")
}

fn cached_bytes(url: &str, cache: &Path) -> Result<Vec<u8>, String> {
    let file = cache.join(cache_name(url));
    match fs::read(&file) {
        Ok(bytes) => Ok(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::create_dir_all(cache).map_err(|e| e.to_string())?;
            let bytes = fetch(url)?;
            // Written aside then renamed: never a half picture under its name.
            let part = file.with_extension("part");
            fs::write(&part, &bytes).map_err(|e| e.to_string())?;
            fs::rename(&part, &file).map_err(|e| e.to_string())?;
            Ok(bytes)
        }
        Err(e) => Err(e.to_string()),
    }
}

fn fetch(url: &str) -> Result<Vec<u8>, String> {
    let mut response = crate::gamebanana::agent()
        .get(url)
        .call()
        .map_err(|e| e.to_string())?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_BYTES)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// Decode image bytes and downscale to at most `max_width` px wide.
pub fn decode_bounded(
    bytes: &[u8],
    max_width: u32,
) -> Result<SharedPixelBuffer<Rgba8Pixel>, String> {
    let image = open(bytes)?;
    let image = if image.width() > max_width {
        let height = (u64::from(image.height()) * u64::from(max_width) / u64::from(image.width()))
            .max(1) as u32;
        image.resize_exact(max_width, height, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(width, height);
    buffer.make_mut_bytes().copy_from_slice(rgba.as_raw());
    Ok(buffer)
}

/// The backdrop behind the mod sheet: a quarter-size, blurred and darkened
/// copy of `shot`.
pub fn blur(shot: &image::RgbaImage) -> image::RgbaImage {
    let small =
        image::imageops::thumbnail(shot, (shot.width() / 4).max(1), (shot.height() / 4).max(1));
    let mut out = image::imageops::fast_blur(&small, 4.0);
    for pixel in out.pixels_mut() {
        for channel in &mut pixel.0[..3] {
            *channel = (*channel as u16 * 3 / 5) as u8;
        }
        pixel.0[3] = 255;
    }
    out
}

/// A sensitive picture made unreadable: shrunk to a few pixels (only its
/// colours survive), smoothly scaled back to its size and darkened, so the
/// label on top reads. The real pixels never reach the screen.
pub fn veil(pixels: &SharedPixelBuffer<Rgba8Pixel>) -> SharedPixelBuffer<Rgba8Pixel> {
    let (width, height) = (pixels.width().max(1), pixels.height().max(1));
    let Some(shot) = image::RgbaImage::from_raw(width, height, pixels.as_bytes().to_vec()) else {
        return SharedPixelBuffer::new(width, height);
    };
    let tiny = image::imageops::thumbnail(&shot, 6, (6 * height / width).clamp(1, 6));
    let mut out =
        image::imageops::resize(&tiny, width, height, image::imageops::FilterType::Triangle);
    for pixel in out.pixels_mut() {
        for channel in &mut pixel.0[..3] {
            *channel = (*channel as u16 * 2 / 5) as u8;
        }
        pixel.0[3] = 255;
    }
    SharedPixelBuffer::clone_from_slice(out.as_raw(), width, height)
}

/// The window as it looks now, blurred to sit behind the mod sheet. Scaled
/// back up smoothly here: the software renderer would show the pixels.
pub fn blurred_snapshot(window: &slint::Window) -> Option<slint::Image> {
    let shot = window.take_snapshot().ok()?;
    let (width, height) = (shot.width(), shot.height());
    let shot = image::RgbaImage::from_raw(width, height, shot.as_bytes().to_vec())?;
    let back = image::imageops::resize(
        &blur(&shot),
        width,
        height,
        image::imageops::FilterType::Triangle,
    );
    Some(slint::Image::from_rgba8(
        SharedPixelBuffer::clone_from_slice(back.as_raw(), width, height),
    ))
}

#[cfg(test)]
mod tests {
    /// A PNG header that declares `w`×`h` pixels, with no pixel data.
    fn png_header(w: u32, h: u32) -> Vec<u8> {
        let mut ihdr = b"IHDR".to_vec();
        ihdr.extend(w.to_be_bytes());
        ihdr.extend(h.to_be_bytes());
        ihdr.extend([8, 6, 0, 0, 0]);
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        out.extend(13u32.to_be_bytes());
        out.extend(&ihdr);
        out.extend(crc32fast::hash(&ihdr).to_be_bytes());
        // An empty data chunk: the decoder reads dimensions up to there.
        out.extend(0u32.to_be_bytes());
        out.extend(b"IDAT");
        out.extend(crc32fast::hash(b"IDAT").to_be_bytes());
        out
    }

    #[test]
    fn huge_pictures_are_refused_before_decoding() {
        for result in [
            fill(&png_header(9000, 9000), 232, 130),
            decode_bounded(&png_header(9000, 9000), 320),
        ] {
            let e = result.unwrap_err();
            assert!(e.contains("too large"), "{e}");
        }
    }

    use super::*;

    #[test]
    fn prune_keeps_only_listed_urls() {
        let tmp = tempfile::tempdir().unwrap();
        for url in ["https://a/1.jpg", "https://a/2.jpg"] {
            fs::write(tmp.path().join(cache_name(url)), b"x").unwrap();
        }
        prune(tmp.path(), &["https://a/2.jpg"]);
        assert!(!tmp.path().join(cache_name("https://a/1.jpg")).exists());
        assert!(tmp.path().join(cache_name("https://a/2.jpg")).exists());
        prune(&tmp.path().join("missing"), &[]);
    }

    #[test]
    fn veil_keeps_the_size_and_wipes_the_detail() {
        // A sharp checkerboard: after the veil, no two neighbours differ much.
        let (w, h) = (64u32, 36u32);
        let mut buffer = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
        for (i, p) in buffer.make_mut_slice().iter_mut().enumerate() {
            let on = (i as u32 % w + i as u32 / w).is_multiple_of(2);
            *p = Rgba8Pixel::new(if on { 255 } else { 0 }, 0, 0, 255);
        }
        let veiled = veil(&buffer);
        assert_eq!((veiled.width(), veiled.height()), (w, h));
        let reds: Vec<u8> = veiled.as_slice().iter().map(|p| p.r).collect();
        assert!(reds.windows(2).all(|p| p[0].abs_diff(p[1]) < 8));
        assert!(reds.iter().all(|&r| r <= 102));
    }

    #[test]
    fn blur_shrinks_and_darkens() {
        let shot = image::RgbaImage::from_fn(64, 40, |x, _| {
            if x % 2 == 0 {
                image::Rgba([240, 230, 210, 255])
            } else {
                image::Rgba([40, 40, 40, 255])
            }
        });
        let out = blur(&shot);
        assert_eq!((out.width(), out.height()), (16, 10));
        let mean = |img: &image::RgbaImage| {
            img.pixels().map(|p| p.0[0] as u64).sum::<u64>() / (img.width() * img.height()) as u64
        };
        assert!(mean(&out) < mean(&shot));
    }
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn png_bytes(width: u32, height: u32) -> Vec<u8> {
        let image = image::RgbaImage::from_pixel(width, height, image::Rgba([10, 20, 30, 255]));
        let mut cursor = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut cursor, image::ImageFormat::Png)
            .unwrap();
        cursor.into_inner()
    }

    fn serve_once(body: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = stream.read(&mut request);
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        });
        format!("http://{addr}/thumb.png")
    }

    #[test]
    fn previews_keep_an_audio_extension() {
        assert_eq!(extension("https://x/a.ogg"), "ogg");
        assert_eq!(extension("https://x/a.mp3?v=2"), "mp3");
    }

    #[test]
    fn thumb_is_bounded_and_not_written() {
        let url = serve_once(png_bytes(2000, 100));
        let buffer = thumb(&url).unwrap();
        assert_eq!(buffer.width(), 320);
        assert_eq!(buffer.height(), 16);
    }

    #[test]
    fn cover_keeps_its_copy() {
        let url = serve_once(png_bytes(200, 100));
        let tmp = tempfile::tempdir().unwrap();
        let cache = tmp.path().join("pictures");
        assert_eq!(cover(&url, &cache, 40, 30).unwrap().width(), 40);
        // Second call from the disk alone (the server is gone).
        assert_eq!(cover(&url, &cache, 40, 30).unwrap().height(), 30);
        // What stays is the small picture; other sizes are made from it.
        let kept = fs::read(cache.join(cache_name(&url))).unwrap();
        assert_eq!(open(&kept).unwrap().width(), 40);
        assert_eq!(cover(&url, &cache, 80, 60).unwrap().width(), 80);
        assert_eq!(open(&kept).unwrap().width(), 40);
        assert_eq!(cover(&url, &cache, 20, 15).unwrap().width(), 20);
    }

    #[test]
    fn small_images_keep_their_size() {
        let buffer = decode_bounded(&png_bytes(64, 48), MAX_WIDTH).unwrap();
        assert_eq!(buffer.width(), 64);
        assert_eq!(buffer.height(), 48);
    }

    #[test]
    fn garbage_bytes_are_rejected() {
        assert!(decode_bounded(b"not an image", MAX_WIDTH).is_err());
    }
}
