use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub const APP_ID: &str = "dev.washkinazy.NiriWorkspaceApplet";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    #[default]
    Numbers,
    Glyphs,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub display_mode: DisplayMode,
    pub glyph_active: String,
    pub glyph_inactive: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Numbers,
            glyph_active: "●".into(),
            glyph_inactive: "○".into(),
        }
    }
}

pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|path| path.join("niri-workspace-applet/config.toml"))
}

pub fn load(path: &Path) -> io::Result<AppConfig> {
    match fs::read_to_string(path) {
        Ok(contents) => {
            let mut config: AppConfig = toml::from_str(&contents).map_err(io::Error::other)?;
            let defaults = AppConfig::default();
            if config.glyph_active.is_empty() {
                config.glyph_active = defaults.glyph_active;
            }
            if config.glyph_inactive.is_empty() {
                config.glyph_inactive = defaults.glyph_inactive;
            }
            Ok(config)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(AppConfig::default()),
        Err(error) => Err(error),
    }
}
