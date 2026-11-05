use alacritty_terminal::vte::ansi::{Color, NamedColor};
use eframe::egui::{self, Color32};
pub const BACKGROUND: Color32 = Color32::from_rgb(23, 29, 39);
// Header colors are separate from terminal and utility panels.
pub const HEADER: Color32 = Color32::from_rgb(32, 39, 50);
pub const TAB_SELECTED: Color32 = Color32::from_rgb(44, 55, 70);
pub const TAB_HOVER: Color32 = Color32::from_rgb(41, 51, 65);
pub const TAB_SELECTED_HOVER: Color32 = Color32::from_rgb(54, 66, 83);
pub const PANEL: Color32 = Color32::from_rgb(28, 35, 46);
pub const RAISED: Color32 = Color32::from_rgb(38, 48, 62);
pub const LINE: Color32 = Color32::from_rgb(49, 61, 77);
pub const TEXT: Color32 = Color32::from_rgb(220, 228, 238);
pub const MUTED: Color32 = Color32::from_rgb(144, 160, 181);
pub const ACCENT: Color32 = Color32::from_rgb(148, 188, 232);
pub const GREEN: Color32 = Color32::from_rgb(155, 197, 169);
pub const RED: Color32 = Color32::from_rgb(231, 151, 154);
pub const SELECTION: Color32 = Color32::from_rgb(57, 77, 104);
pub const ANSI: [[u8; 3]; 16] = [
    [32, 40, 52],
    [224, 134, 142],
    [151, 192, 159],
    [221, 195, 144],
    [142, 179, 221],
    [185, 158, 212],
    [136, 196, 201],
    [210, 220, 233],
    [104, 120, 143],
    [241, 163, 166],
    [180, 218, 184],
    [242, 217, 165],
    [172, 205, 244],
    [212, 186, 237],
    [168, 222, 224],
    [242, 246, 251],
];
pub fn indexed(index: usize) -> Color32 {
    if index < 16 {
        let [r, g, b] = ANSI[index];
        return Color32::from_rgb(r, g, b);
    }
    if index < 232 {
        let n = index - 16;
        let level = |v: usize| if v == 0 { 0 } else { (55 + v * 40) as u8 };
        return Color32::from_rgb(level(n / 36), level((n / 6) % 6), level(n % 6));
    }
    let v = (8 + (index.min(255) - 232) * 10) as u8;
    Color32::from_gray(v)
}
pub fn color(color: Color, bold: bool) -> Color32 {
    match color {
        Color::Spec(c) => Color32::from_rgb(c.r, c.g, c.b),
        Color::Indexed(i) => indexed(i as usize),
        Color::Named(NamedColor::Background) => BACKGROUND,
        Color::Named(NamedColor::Foreground) => TEXT,
        Color::Named(NamedColor::Cursor) => ACCENT,
        Color::Named(n) => {
            let index = n as usize;
            if index < 8 && bold {
                indexed(index + 8)
            } else if index < 16 {
                indexed(index)
            } else {
                MUTED
            }
        }
    }
}
pub fn install(ctx: &egui::Context) {
    // Lyn owns font and split shortcuts; egui's generic Cmd+/- handler also
    // matches extra modifiers and would zoom the entire UI during pane resizing.
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    ctx.set_theme(egui::Theme::Dark);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = SELECTION;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, LINE);
    visuals.widgets.inactive.weak_bg_fill = RAISED;
    visuals.widgets.hovered.weak_bg_fill = SELECTION;
    visuals.widgets.active.weak_bg_fill = SELECTION;
    ctx.set_visuals(visuals);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(10.0, 6.0);
        s.animation_time = 0.0;
    });
    let mut fonts = egui::FontDefinitions::default();
    for font in &SYSTEM_FONTS {
        if let Some(data) = font.data() {
            fonts.font_data.insert(font.name.into(), data.into());
            match font.name {
                "Menlo" => fonts
                    .families
                    .get_mut(&egui::FontFamily::Monospace)
                    .unwrap()
                    .insert(0, font.name.into()),
                "San Francisco" => fonts
                    .families
                    .get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, font.name.into()),
                _ => {
                    for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                        fonts
                            .families
                            .get_mut(&family)
                            .unwrap()
                            .push(font.name.into());
                    }
                }
            }
        }
    }
    ctx.set_fonts(fonts);
}

struct SystemFont {
    name: &'static str,
    path: &'static str,
    mapping: std::sync::OnceLock<Option<memmap2::Mmap>>,
}
impl SystemFont {
    const fn new(name: &'static str, path: &'static str) -> Self {
        Self {
            name,
            path,
            mapping: std::sync::OnceLock::new(),
        }
    }
    fn data(&'static self) -> Option<egui::FontData> {
        let map = self
            .mapping
            .get_or_init(|| {
                let file = std::fs::File::open(self.path).ok()?;
                // The fonts live on macOS's sealed, read-only system volume. They cannot
                // be mutated/truncated while mapped. OnceLock retains each mapping for
                // the process lifetime, satisfying FontData's static borrowed lifetime.
                unsafe { memmap2::Mmap::map(&file).ok() }
            })
            .as_ref()?;
        Some(egui::FontData::from_static(map))
    }
}
static SYSTEM_FONTS: [SystemFont; 4] = [
    SystemFont::new("Menlo", "/System/Library/Fonts/Menlo.ttc"),
    SystemFont::new("San Francisco", "/System/Library/Fonts/SFNS.ttf"),
    SystemFont::new("Symbols", "/System/Library/Fonts/Apple Symbols.ttf"),
    SystemFont::new(
        "Unicode",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_fonts_are_shared_borrows_not_heap_copies() {
        for font in &SYSTEM_FONTS {
            if let Some(data) = font.data() {
                assert!(matches!(data.font, std::borrow::Cow::Borrowed(_)));
            }
        }
    }
}
