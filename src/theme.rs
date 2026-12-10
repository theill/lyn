use alacritty_terminal::vte::ansi::{Color, NamedColor};
use eframe::egui::{self, Color32};
use std::sync::atomic::{AtomicBool, Ordering};
/// Lyn's interface and terminal colors. Two palettes, picked at runtime from the
/// system appearance or the Appearance setting.
pub struct Palette {
    pub background: Color32,
    /// Header colors are separate from terminal and utility panels.
    pub header: Color32,
    pub tab_selected: Color32,
    pub tab_hover: Color32,
    pub tab_selected_hover: Color32,
    pub panel: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub green: Color32,
    pub red: Color32,
    pub selection: Color32,
    pub ansi: [[u8; 3]; 16],
}
pub const DARK: Palette = Palette {
    background: Color32::from_rgb(23, 29, 39),
    header: Color32::from_rgb(32, 39, 50),
    tab_selected: Color32::from_rgb(44, 55, 70),
    tab_hover: Color32::from_rgb(41, 51, 65),
    tab_selected_hover: Color32::from_rgb(54, 66, 83),
    panel: Color32::from_rgb(28, 35, 46),
    raised: Color32::from_rgb(38, 48, 62),
    line: Color32::from_rgb(49, 61, 77),
    text: Color32::from_rgb(220, 228, 238),
    muted: Color32::from_rgb(144, 160, 181),
    accent: Color32::from_rgb(148, 188, 232),
    green: Color32::from_rgb(155, 197, 169),
    red: Color32::from_rgb(231, 151, 154),
    selection: Color32::from_rgb(57, 77, 104),
    ansi: [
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
    ],
};
/// The same muted hues, darkened to read on paper. White and bright white are mid
/// grays, so programs that print "white" text still show it on a light background.
pub const LIGHT: Palette = Palette {
    background: Color32::from_rgb(249, 250, 251),
    header: Color32::from_rgb(234, 237, 241),
    tab_selected: Color32::from_rgb(250, 251, 252),
    tab_hover: Color32::from_rgb(224, 228, 234),
    tab_selected_hover: Color32::from_rgb(244, 246, 248),
    panel: Color32::from_rgb(241, 243, 246),
    raised: Color32::from_rgb(228, 232, 238),
    line: Color32::from_rgb(213, 218, 226),
    text: Color32::from_rgb(33, 40, 51),
    muted: Color32::from_rgb(98, 111, 129),
    accent: Color32::from_rgb(42, 104, 172),
    green: Color32::from_rgb(40, 122, 76),
    red: Color32::from_rgb(180, 52, 62),
    selection: Color32::from_rgb(199, 216, 239),
    ansi: [
        [36, 43, 54],
        [181, 56, 66],
        [44, 124, 70],
        [146, 104, 16],
        [40, 98, 166],
        [130, 70, 164],
        [22, 118, 128],
        [104, 113, 126],
        [92, 102, 117],
        [204, 70, 80],
        [56, 146, 86],
        [172, 124, 26],
        [58, 120, 196],
        [152, 92, 188],
        [32, 140, 152],
        [138, 146, 158],
    ],
};
static DARK_MODE: AtomicBool = AtomicBool::new(true);
/// The palette in use. Readable from any thread (the parser answers color queries).
pub fn p() -> &'static Palette {
    if DARK_MODE.load(Ordering::Relaxed) {
        &DARK
    } else {
        &LIGHT
    }
}
pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}
/// Switches the palette. Returns true when it changed.
pub fn set_dark(dark: bool) -> bool {
    DARK_MODE.swap(dark, Ordering::Relaxed) != dark
}
pub fn indexed(index: usize) -> Color32 {
    if index < 16 {
        let [r, g, b] = p().ansi[index];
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
        Color::Named(NamedColor::Background) => p().background,
        Color::Named(NamedColor::Foreground) => p().text,
        Color::Named(NamedColor::Cursor) => p().accent,
        Color::Named(n) => {
            let index = n as usize;
            if index < 8 && bold {
                indexed(index + 8)
            } else if index < 16 {
                indexed(index)
            } else {
                p().muted
            }
        }
    }
}
fn visuals(palette: &Palette, mut visuals: egui::Visuals) -> egui::Visuals {
    visuals.panel_fill = palette.panel;
    visuals.window_fill = palette.panel;
    visuals.override_text_color = Some(palette.text);
    visuals.selection.bg_fill = palette.selection;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, palette.accent);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, palette.line);
    visuals.widgets.inactive.weak_bg_fill = palette.raised;
    visuals.widgets.hovered.weak_bg_fill = palette.selection;
    visuals.widgets.active.weak_bg_fill = palette.selection;
    visuals
}
pub fn install(ctx: &egui::Context) {
    // Lyn owns font and split shortcuts; egui's generic Cmd+/- handler also
    // matches extra modifiers and would zoom the entire UI during pane resizing.
    ctx.options_mut(|options| options.zoom_with_keyboard = false);
    ctx.set_visuals_of(egui::Theme::Dark, visuals(&DARK, egui::Visuals::dark()));
    ctx.set_visuals_of(egui::Theme::Light, visuals(&LIGHT, egui::Visuals::light()));
    ctx.set_theme(egui::ThemePreference::System);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(10.0, 6.0);
        s.animation_time = 0.0;
    });
    ctx.set_fonts(font_definitions(None));
}

/// Lyn's fonts: Menlo for the terminal (or `terminal`, a font file's bytes, in front of
/// it), San Francisco for the interface, and system fallbacks for symbols and scripts.
fn font_definitions(terminal: Option<Vec<u8>>) -> egui::FontDefinitions {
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
    if let Some(bytes) = terminal {
        fonts
            .font_data
            .insert("Terminal".into(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Monospace)
            .expect("egui always defines monospace")
            .insert(0, "Terminal".into());
    }
    fonts
}

/// Makes `family` the terminal font, if a font file by that name is installed; Menlo
/// otherwise. Returns whether it was found.
pub fn set_terminal_font(ctx: &egui::Context, family: &str) -> bool {
    let bytes = find_font(family).and_then(|path| std::fs::read(path).ok());
    let found = bytes.is_some();
    ctx.set_fonts(font_definitions(bytes));
    found
}

/// The regular face of an installed font family, matched on its file name with spaces
/// and dashes ignored: "JetBrains Mono" finds JetBrainsMono-Regular.ttf.
pub fn find_font(family: &str) -> Option<std::path::PathBuf> {
    let squash = |text: &str| -> String {
        text.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect()
    };
    let wanted = squash(family);
    if wanted.is_empty() {
        return None;
    }
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let folders = [
        home.join("Library/Fonts"),
        "/Library/Fonts".into(),
        "/System/Library/Fonts".into(),
        "/System/Library/Fonts/Supplemental".into(),
        "/System/Applications/Utilities/Terminal.app/Contents/Resources/Fonts".into(),
    ];
    let mut best: Option<(u8, std::path::PathBuf)> = None;
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(&folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if !matches!(
                extension.to_ascii_lowercase().as_str(),
                "ttf" | "otf" | "ttc"
            ) {
                continue;
            }
            let stem = squash(&path.file_stem().unwrap_or_default().to_string_lossy());
            let Some(style) = stem.strip_prefix(&wanted) else {
                continue;
            };
            // Prefer the plain face: exact name, then Regular, then anything upright.
            let rank = match style {
                "" => 0,
                "regular" => 1,
                s if s.contains("italic") || s.contains("bold") || s.contains("light") => 9,
                _ => 5,
            };
            if best.as_ref().is_none_or(|(r, _)| rank < *r) {
                best = Some((rank, path));
            }
        }
    }
    best.map(|(_, path)| path)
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
    /// WCAG contrast ratio between two colors.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let luminance = |c: Color32| {
            let channel = |v: u8| {
                let v = v as f32 / 255.0;
                if v <= 0.03928 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn both_palettes_keep_text_and_ansi_colors_readable() {
        for (name, p) in [("dark", &DARK), ("light", &LIGHT)] {
            assert!(contrast(p.text, p.background) >= 7.0, "{name} text");
            assert!(contrast(p.muted, p.background) >= 4.5, "{name} muted");
            assert!(contrast(p.text, p.selection) >= 4.5, "{name} selected text");
            for (index, [r, g, b]) in p.ansi.iter().enumerate().skip(1) {
                let minimum = if index < 8 { 4.5 } else { 3.0 };
                let ratio = contrast(Color32::from_rgb(*r, *g, *b), p.background);
                assert!(ratio >= minimum, "{name} ANSI {index}: {ratio:.1}");
            }
        }
    }
    #[test]
    fn font_families_are_found_by_file_name() {
        // Menlo ships with every Mac, in a collection file.
        let menlo = find_font("Menlo").expect("Menlo is installed");
        assert_eq!(menlo.file_name().unwrap(), "Menlo.ttc");
        assert_eq!(find_font("No Such Font Family"), None);
        assert_eq!(find_font(" "), None);
    }
    #[test]
    fn system_fonts_are_shared_borrows_not_heap_copies() {
        for font in &SYSTEM_FONTS {
            if let Some(data) = font.data() {
                assert!(matches!(data.font, std::borrow::Cow::Borrowed(_)));
            }
        }
    }
}
