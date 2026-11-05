use eframe::egui::Color32;

// A small fixed palette. Color is only an identifying dot, never a terminal theme.
pub const TAB_COLORS: [(&str, [u8; 3]); 6] = [
    ("Sky", [127, 183, 217]),
    ("Sage", [150, 201, 173]),
    ("Sand", [220, 193, 138]),
    ("Rose", [216, 157, 166]),
    ("Lavender", [182, 166, 217]),
    ("Slate", [148, 169, 198]),
];

#[derive(Clone, Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TabStyle {
    pub name: Option<String>,
    pub color: Option<usize>,
}
impl TabStyle {
    pub fn new(name: &str, color: i32) -> Self {
        let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
        let name = name.trim();
        Self {
            name: (!name.is_empty()).then(|| name.to_owned()),
            color: usize::try_from(color)
                .ok()
                .filter(|&i| i < TAB_COLORS.len()),
        }
    }
    pub fn dot(&self) -> Option<Color32> {
        self.color
            .and_then(|i| TAB_COLORS.get(i))
            .map(|(_, [r, g, b])| Color32::from_rgb(*r, *g, *b))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blank_name_restores_automatic_title_and_invalid_colors_are_unset() {
        assert_eq!(TabStyle::new(" \n\t ", 99), TabStyle::default());
        assert_eq!(TabStyle::new(" API \n", 2).name.as_deref(), Some("API"));
        assert_eq!(TabStyle::new("API", -1).color, None);
    }
    #[test]
    fn names_support_unicode_and_cannot_inject_control_sequences() {
        let style = TabStyle::new("Byg ⚡\u{1b}\n", 5);
        assert_eq!(style.name.as_deref(), Some("Byg ⚡"));
        assert!(style.dot().is_some());
        assert_eq!(
            TabStyle::new(&"ø".repeat(100), 0)
                .name
                .unwrap()
                .chars()
                .count(),
            80
        );
    }
}
