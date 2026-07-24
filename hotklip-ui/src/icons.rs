//! Embedded SVG icons for HotKlip UI.
//! The SVGs are recolored at render time to match the active light/dark theme.

use gtk::gdk;
use gtk::prelude::*;
use gtk4 as gtk;
use log::warn;

/// Load an SVG icon from embedded data as a gtk::Image.
/// Falls back to a simple text label if the SVG cannot be rendered.
pub fn load_icon(svg_name: &str, size: i32) -> gtk::Widget {
    let svg_data = match svg_name {
        "text" => TEXT_SVG,
        "html" => HTML_SVG,
        "image" => IMAGE_SVG,
        "file" => FILE_SVG,
        "audio" => AUDIO_SVG,
        "video" => VIDEO_SVG,
        "other" => OTHER_SVG,
        "clear" => CLEAR_SVG,
        "pause" => PAUSE_SVG,
        "play" => PLAY_SVG,
        "pinned" => PINNED_SVG,
        "unpinned" => UNPINNED_SVG,
        "trash" => TRASH_SVG,
        _ => OTHER_SVG,
    };

    let svg_data = recolor_svg(svg_data, themed_icon_color());

    let loader = gdk_pixbuf::PixbufLoader::new();
    if let Err(e) = loader.write(&svg_data) {
        warn!("Failed to write icon '{}' data: {}", svg_name, e);
    }
    let _ = loader.close();

    if let Some(pixbuf) = loader.pixbuf() {
        let texture = gdk::Texture::for_pixbuf(&pixbuf);
        let image = gtk::Image::from_paintable(Some(&texture));
        image.set_pixel_size(size);
        image.set_size_request(size, size);
        image.set_halign(gtk::Align::Center);
        image.set_valign(gtk::Align::Center);
        image.upcast::<gtk::Widget>()
    } else {
        warn!("Failed to decode embedded icon '{}'", svg_name);
        let label = gtk::Label::new(Some(
            &svg_name
                .chars()
                .next()
                .unwrap_or('?')
                .to_uppercase()
                .to_string(),
        ));
        label.add_css_class("dim-label");
        label.set_width_chars(1);
        label.upcast::<gtk::Widget>()
    }
}

fn themed_icon_color() -> &'static str {
    let dark_mode = gtk::Settings::default()
        .map(|settings| settings.is_gtk_application_prefer_dark_theme())
        .unwrap_or(false);

    if dark_mode {
        "#FFFFFF"
    } else {
        "#000000"
    }
}

fn recolor_svg(svg_data: &[u8], color: &str) -> Vec<u8> {
    let svg_text = String::from_utf8_lossy(svg_data);
    let colorized = svg_text.replace("currentColor", color);
    colorized.into_bytes()
}

// ── Icon data ──────────────────────────────────────────────────────────────

const TEXT_SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <rect x="3" y="4" width="18" height="3" rx="1" fill="currentColor" opacity="0.7"/>
  <rect x="5" y="10" width="14" height="2" rx="1" fill="currentColor"/>
  <rect x="5" y="14" width="14" height="2" rx="1" fill="currentColor"/>
  <rect x="5" y="18" width="10" height="2" rx="1" fill="currentColor" opacity="0.5"/>
</svg>"#;

const HTML_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M9 6l-6 6 6 6M15 6l6 6-6 6" stroke="currentColor" stroke-width="2" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

const IMAGE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <rect x="3" y="3" width="18" height="18" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/>
  <circle cx="9" cy="9" r="2" fill="currentColor" opacity="0.7"/>
  <path d="M3 17l5-5 3 3 4-4 6 6" stroke="currentColor" stroke-width="1.5" fill="none"/>
</svg>"#;

const FILE_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M3 5a2 2 0 012-2h5l2 2h7a2 2 0 012 2v12a2 2 0 01-2 2H5a2 2 0 01-2-2V5z" fill="none" stroke="currentColor" stroke-width="1.5"/>
  <rect x="7" y="11" width="10" height="2" rx="1" fill="currentColor" opacity="0.5"/>
  <rect x="7" y="15" width="6" height="2" rx="1" fill="currentColor" opacity="0.3"/>
</svg>"#;

const AUDIO_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M9 18V5l12-2v13" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round"/>
  <circle cx="7" cy="18" r="3" fill="currentColor" opacity="0.7"/>
  <circle cx="19" cy="16" r="3" fill="currentColor" opacity="0.7"/>
</svg>"#;

const VIDEO_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <rect x="2" y="5" width="15" height="14" rx="2" fill="none" stroke="currentColor" stroke-width="1.5"/>
  <path d="M17 10l4-2.5v9L17 14" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;

const OTHER_SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.5"/>
  <text x="12" y="16" text-anchor="middle" font-size="12" fill="currentColor">?</text>
</svg>"#;

const CLEAR_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M3 6h18M8 6V4a1 1 0 011-1h6a1 1 0 011 1v2M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
  <line x1="10" y1="11" x2="10" y2="17" stroke="currentColor" stroke-width="1.5"/>
  <line x1="14" y1="11" x2="14" y2="17" stroke="currentColor" stroke-width="1.5"/>
</svg>"#;

const PAUSE_SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <rect x="6" y="4" width="4" height="16" rx="1" fill="currentColor"/>
  <rect x="14" y="4" width="4" height="16" rx="1" fill="currentColor"/>
</svg>"#;

const PLAY_SVG: &[u8] =
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M7 4l12 8-12 8V4z" fill="currentColor"/>
</svg>"#;

const PINNED_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z" fill="currentColor"/>
</svg>"#;

const UNPINNED_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z" fill="none" stroke="currentColor" stroke-width="1.5"/>
</svg>"#;

const TRASH_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="24" height="24">
  <path d="M3 6h18M8 6V4a1 1 0 011-1h6a1 1 0 011 1v2M19 6l-1 14a2 2 0 01-2 2H8a2 2 0 01-2-2L5 6" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#;
