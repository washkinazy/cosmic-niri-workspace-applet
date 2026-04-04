use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const APP_ID: &str = "dev.washkinazy.NiriWorkspaceApplet";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    Numbers,
    Glyphs,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::Numbers
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub display_mode: DisplayMode,
    pub glyph_active: String,
    pub glyph_inactive: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Numbers,
            glyph_active: "\u{f111}".into(),
            glyph_inactive: "\u{f10c}".into(),
        }
    }
}

const DEFAULT_CONFIG: &str = r#"# Niri Workspace Applet Configuration
# Changes are picked up live — no restart needed.

# Display mode: "numbers" or "glyphs"
#   numbers - show workspace index (1, 2, 3, ...)
#   glyphs  - show nerd font icons for active/inactive
display_mode = "numbers"

# Glyph shown for the focused workspace (glyph mode only)
# Default: "" (nf-fa-circle, U+F111)
glyph_active = ""

# Glyph shown for unfocused workspaces (glyph mode only)
# Default: "" (nf-fa-circle_o, U+F10C)
glyph_inactive = ""

# Example nerd font glyph pairs:
#   "" / "" - filled / empty circle
#   "" / "" - dot circle / empty circle
#   "" / "" - filled / empty square
"#;

/// Path to the config file.
pub fn config_path() -> Option<PathBuf> {
    dirs::config_dir()
        .map(|d| d.join("niri-workspace-applet").join("config.toml"))
}

/// Load config from disk, writing defaults if missing.
pub fn load() -> AppConfig {
    let Some(path) = config_path() else {
        tracing::error!("no config directory available");
        return AppConfig::default();
    };

    if !path.exists() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(e) = fs::write(&path, DEFAULT_CONFIG) {
            tracing::error!("failed to write default config: {e}");
        }
        return AppConfig::default();
    }

    match fs::read_to_string(&path) {
        Ok(contents) => match toml::from_str(&contents) {
            Ok(config) => config,
            Err(e) => {
                tracing::error!("failed to parse config: {e}");
                AppConfig::default()
            }
        },
        Err(e) => {
            tracing::error!("failed to read config: {e}");
            AppConfig::default()
        }
    }
}
