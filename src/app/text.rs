//! Small text and geometry helpers.

use super::*;

pub(super) struct RectExt;
impl RectExt {
    pub(super) fn top_strip(rect: &mut egui::Rect, height: f32) -> egui::Rect {
        let mut strip = *rect;
        strip.max.y = strip.min.y + height;
        rect.min.y += height;
        strip
    }
}
pub(super) fn duration(d: Duration) -> String {
    if d.as_secs_f32() < 1.0 {
        format!("{} ms", d.as_millis())
    } else if d.as_secs() < 60 {
        format!("{:.1} s", d.as_secs_f32())
    } else {
        format!("{}m {}s", d.as_secs() / 60, d.as_secs() % 60)
    }
}
pub(super) fn folder(path: &str) -> String {
    PathBuf::from(path)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.into())
}
pub(super) fn short_path(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if path == home {
            return "~".into();
        }
        if let Some(rest) = path.strip_prefix(&(home + "/")) {
            return format!("~/{rest}");
        }
    }
    path.into()
}
pub(super) fn truncate(text: &str, max: usize) -> String {
    let mut chars = text.chars();
    let s: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{s}…")
    } else {
        s
    }
}
