use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub font_size: f32,
    pub scrollback: usize,
    pub shell: String,
    pub show_history: bool,
    pub option_as_alt: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: 14.0,
            scrollback: 20_000,
            shell: std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into()),
            show_history: true,
            option_as_alt: false,
        }
    }
}
impl Settings {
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
        let mut value: Self =
            toml::from_str(&source).map_err(|e| format!("Invalid config.toml: {e}"))?;
        value.font_size = if value.font_size.is_finite() {
            value.font_size.clamp(10.0, 28.0)
        } else {
            14.0
        };
        value.scrollback = value.scrollback.clamp(100, 100_000);
        Ok(value)
    }
    pub fn save(&self) -> Result<(), String> {
        fs::create_dir_all(Self::directory()).map_err(|e| e.to_string())?;
        let text = toml::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = Self::directory().join("config.toml.tmp");
        fs::write(&tmp, text).map_err(|e| e.to_string())?;
        fs::rename(tmp, Self::path()).map_err(|e| e.to_string())
    }
}
