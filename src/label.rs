//! Labels turned with their card. Slint's software renderer cannot rotate
//! text, but an SVG `<text>` is laid out with Slint's own font collection, so
//! the label is drawn as a small SVG image (white; Slint colours it).

use std::cell::RefCell;
use std::collections::HashMap;

use slint::{ComponentHandle, Image};

type Key = (String, [u32; 4], bool);

thread_local! {
    static CACHE: RefCell<HashMap<Key, Image>> = RefCell::new(HashMap::new());
    static WINDOW: RefCell<Option<slint::Weak<crate::AppWindow>>> = const { RefCell::new(None) };
}

/// The window whose labels `clear` refreshes.
pub fn attach(ui: &crate::AppWindow) {
    WINDOW.with(|w| *w.borrow_mut() = Some(ui.as_weak()));
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// SVG of `text` in a `width` x `height` box, left-aligned, centred
/// vertically (or centred across the box when `centered`), turned by `angle` degrees around the middle of the box.
/// Shrunk when the real font could be wider than the box (capitals).
pub fn svg(text: &str, size: f32, angle: f32, width: f32, height: f32, centered: bool) -> String {
    // ponytail: width guessed from the character count, no text measuring.
    let guess = text.chars().count() as f32 * (size * 0.68 + 1.0);
    let size = if guess > width {
        size * width / guess
    } else {
        size
    };
    let (cx, cy) = (width / 2.0, height / 2.0);
    let base = cy + size * 0.35;
    let (x, anchor) = if centered {
        (cx, "middle")
    } else {
        (0.0, "start")
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {width} {height}\"><text x=\"{x}\" text-anchor=\"{anchor}\" y=\"{base}\" fill=\"white\" \
         font-family=\"Reaver, sans-serif\" font-weight=\"900\" font-size=\"{size}\" \
         letter-spacing=\"1\" transform=\"rotate({angle} {cx} {cy})\">{}</text></svg>",
        escape(text)
    )
}

/// The label as an image; the same arguments give the same image.
pub fn image(text: &str, size: f32, angle: f32, width: f32, height: f32, centered: bool) -> Image {
    // Whole pixels: the fold animation passes fractional widths, and each
    // would otherwise be cached for good.
    let (width, height) = (width.round(), height.round());
    if width < 1.0 || height < 1.0 {
        return Image::default();
    }
    let key = (
        text.to_string(),
        [size, angle, width, height].map(f32::to_bits),
        centered,
    );
    if let Some(found) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return found;
    }
    let made =
        Image::load_from_svg_data(svg(text, size, angle, width, height, centered).as_bytes())
            .unwrap_or_else(|e| {
                crate::log::line(&format!("label image failed: {e}"));
                Image::default()
            });
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// New fonts were registered: forget the images and have Slint ask again
/// (the global's revision is an argument of every label binding).
pub fn clear() {
    CACHE.with(|c| c.borrow_mut().clear());
    if let Some(ui) = WINDOW.with(|w| w.borrow().as_ref().and_then(|w| w.upgrade())) {
        let labels = ui.global::<crate::Labels>();
        labels.set_revision(labels.get_revision() + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_angle_and_font() {
        let s = svg("Home", 13.0, -3.0, 142.0, 44.0, false);
        assert!(s.contains("width=\"142\"") && s.contains("height=\"44\""));
        assert!(s.contains("rotate(-3 "));
        assert!(s.contains("font-family=\"Reaver"));
    }

    #[test]
    fn tiny_box_gives_empty_image_and_no_cache_entry() {
        assert_eq!(image("Home", 13.0, 0.0, 0.4, 44.0, false).size().width, 0);
        assert_eq!(image("Home", 13.0, 0.0, 142.0, 0.0, false).size().height, 0);
        assert!(CACHE.with(|c| c.borrow().is_empty()));
    }

    #[test]
    fn near_widths_share_one_cache_entry() {
        image("Home", 13.0, 0.0, 142.2, 44.0, false);
        image("Home", 13.0, 0.0, 141.8, 44.0, false);
        assert_eq!(CACHE.with(|c| c.borrow().len()), 1);
        // and the SVG is built from the rounded box
        assert!(svg("Home", 13.0, 0.0, 142.0, 44.0, false).contains("width=\"142\""));
    }

    #[test]
    fn text_is_escaped() {
        assert!(svg("A & <B>", 13.0, 0.0, 142.0, 44.0, false).contains(">A &amp; &lt;B&gt;<"));
    }

    #[test]
    fn dot_decimals() {
        let s = svg("A", 13.0, 1.6, 142.5, 44.0, false);
        assert!(s.contains("rotate(1.6 ") && s.contains("142.5"));
    }

    #[test]
    fn long_label_shrinks() {
        assert!(svg("VÉRIFICATION…", 24.0, 0.0, 60.0, 44.0, false).contains("font-size=\"6."));
    }

    #[test]
    fn centred_label_anchors_at_the_middle() {
        let s = svg("Home", 13.0, 0.0, 142.0, 44.0, true);
        assert!(s.contains("x=\"71\" text-anchor=\"middle\""));
        assert!(
            svg("Home", 13.0, 0.0, 142.0, 44.0, false).contains("x=\"0\" text-anchor=\"start\"")
        );
    }
}
