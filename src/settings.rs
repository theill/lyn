use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// Light or dark colors. System follows macOS, including automatic switching.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}
impl Appearance {
    /// The value used across the C boundary to native Settings and the menu.
    pub fn code(self) -> i32 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(Self::System),
            1 => Some(Self::Light),
            2 => Some(Self::Dark),
            _ => None,
        }
    }
}
/// The cursor's shape when no program asks for another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CursorStyle {
    #[default]
    Block,
    Bar,
    Underline,
}

/// Default prompt prepended when sending one pane's output to another pane for cross-checking.
pub const DEFAULT_CROSS_CHECK_PREFIX: &str =
    "Another AI gave me this answer. Is it accurate, and where do you disagree?";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: f32,
    pub scrollback: usize,
    pub shell: String,
    pub show_history: bool,
    pub option_as_alt: bool,
    pub appearance: Appearance,
    /// The terminal font by family name, such as "JetBrains Mono" or "SF Mono"; empty
    /// for Menlo. Found in the user's, the system's and Terminal's font folders.
    pub font_family: String,
    /// Row height as a multiple of the font's own line height, 1.0 to 2.0.
    pub line_height: f32,
    pub cursor_style: CursorStyle,
    pub cursor_blink: bool,
    /// Programs may change the cursor's shape and blinking (DECSCUSR), as vim does.
    pub program_cursor: bool,
    /// A macOS notification when a command that ran `notify_after` seconds or more
    /// finishes out of sight.
    pub notify_finished: bool,
    pub notify_after: u64,
    /// Notifications programs ask for (OSC 9, OSC 777, OSC 99), as Claude Code sends.
    pub notify_programs: bool,
    /// Bounce the Dock icon once when a pane needs you while Lyn is in the background.
    pub bounce_dock: bool,
    pub notification_sound: bool,
    /// When Lyn › Check for Updates… last got an answer, in seconds since 1970; 0 for never.
    pub last_update_check: u64,
    /// Prefix added when sending one pane's output to another pane. Set empty for raw paste.
    pub cross_check_prefix: String,
    /// Download a project's icon from the website its files name when the folder has none.
    /// Off, Lyn goes online only to check for updates.
    pub website_icons: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            scrollback: 20_000,
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into()),
            show_history: true,
            option_as_alt: false,
            appearance: Appearance::System,
            font_family: String::new(),
            line_height: 1.0,
            cursor_style: CursorStyle::Block,
            cursor_blink: false,
            program_cursor: true,
            notify_finished: true,
            notify_after: 10,
            notify_programs: true,
            bounce_dock: true,
            notification_sound: true,
            last_update_check: 0,
            cross_check_prefix: DEFAULT_CROSS_CHECK_PREFIX.into(),
            website_icons: false,
        }
    }
}
impl Settings {
    /// The field names config.toml and native/Settings.swift share, in order.
    pub const FIELDS: [&'static str; 19] = [
        "font_size",
        "scrollback",
        "shell",
        "show_history",
        "option_as_alt",
        "appearance",
        "font_family",
        "line_height",
        "cursor_style",
        "cursor_blink",
        "program_cursor",
        "notify_finished",
        "notify_after",
        "notify_programs",
        "bounce_dock",
        "notification_sound",
        "last_update_check",
        "cross_check_prefix",
        "website_icons",
    ];
    pub fn directory() -> PathBuf {
        PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
            .join("Library/Application Support/Lyn")
    }
    pub fn path() -> PathBuf {
        Self::directory().join("config.toml")
    }
    pub fn load() -> Result<Self, String> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let value: Self =
            toml::from_str(&source).map_err(|e| format!("Invalid config.toml: {e}"))?;
        Ok(value.clamped())
    }
    /// Every number brought inside the range Lyn supports.
    pub fn clamped(mut self) -> Self {
        self.font_size = if self.font_size.is_finite() {
            self.font_size.clamp(10.0, 28.0)
        } else {
            14.0
        };
        self.scrollback = self.scrollback.clamp(100, 100_000);
        self.line_height = if self.line_height.is_finite() {
            self.line_height.clamp(1.0, 2.0)
        } else {
            1.0
        };
        self.notify_after = self.notify_after.clamp(1, 3600);
        self
    }
    pub fn save(&self) -> Result<(), String> {
        fs::create_dir_all(Self::directory()).map_err(|e| e.to_string())?;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = Self::directory().join("config.toml.tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        fs::rename(tmp, Self::path()).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// native/Settings.swift's SettingsState mirrors these names; a new field needs both.
    #[test]
    fn json_fields_match_the_swift_settings() {
        let value = serde_json::to_value(Settings::default()).unwrap();
        let keys: Vec<&str> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        let mut expected = Settings::FIELDS.to_vec();
        expected.sort_unstable();
        let mut keys = keys;
        keys.sort_unstable();
        assert_eq!(keys, expected);
        let swift = include_str!("../native/Settings.swift");
        for field in Settings::FIELDS {
            let camel: String = field
                .split('_')
                .enumerate()
                .map(|(i, part)| {
                    if i == 0 {
                        part.to_string()
                    } else {
                        part[..1].to_uppercase() + &part[1..]
                    }
                })
                .collect();
            assert!(
                swift.contains(&format!("var {camel}")),
                "SettingsState has no {camel}"
            );
        }
    }

    /// The privacy policy promises it: Lyn contacts no website until you turn this on.
    #[test]
    fn website_icons_are_off_unless_chosen() {
        assert!(!Settings::default().website_icons);
        let older: Settings = toml::from_str("font_size = 13.0").unwrap();
        assert!(!older.website_icons);
    }

    #[test]
    fn numbers_are_clamped() {
        let settings = Settings {
            line_height: 9.0,
            notify_after: 0,
            font_size: 3.0,
            ..Settings::default()
        }
        .clamped();
        assert_eq!(
            (
                settings.line_height,
                settings.notify_after,
                settings.font_size
            ),
            (2.0, 1, 10.0)
        );
    }
}
