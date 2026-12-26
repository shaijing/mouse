use std::{env, fs, path::PathBuf};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub vertical_reverse: bool,
    pub horizontal_reverse: bool,
    pub scroll_sensitivity: i64,
    pub mouse_reverse: bool,
    pub trackpad_reverse: bool,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        if let Some(path) = env::var_os("MOUSE_CONFIG") {
            return Self::read(path.into());
        }

        let home = env::home_dir();
        let config_dir = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| home.as_ref().map(|dir| dir.join(".config")));

        let paths = [
            config_dir.map(|dir| dir.join("mouse/mouse.toml")),
            env::current_exe()
                .ok()
                .map(|exe| exe.with_file_name("mouse.toml")),
            home.map(|dir| dir.join(".scripts/mouse/mouse.toml")),
        ];
        for path in paths.into_iter().flatten() {
            if path
                .try_exists()
                .map_err(|err| format!("{}: {err}", path.display()))?
            {
                return Self::read(path);
            }
        }
        Ok(Self::default())
    }

    fn read(path: PathBuf) -> Result<Self, String> {
        let content =
            fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        toml::from_str(&content).map_err(|err| format!("{}: {err}", path.display()))
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            vertical_reverse: true,
            horizontal_reverse: false,
            scroll_sensitivity: 1,
            mouse_reverse: true,
            trackpad_reverse: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.vertical_reverse);
        assert!(!config.horizontal_reverse);
        assert_eq!(config.scroll_sensitivity, 1);
        assert!(config.mouse_reverse);
        assert!(!config.trackpad_reverse);
    }

    #[test]
    fn partial_config_uses_defaults() {
        let config: Config = toml::from_str("horizontal_reverse = true").unwrap();
        assert!(config.horizontal_reverse);
        assert!(config.vertical_reverse);
        assert_eq!(config.scroll_sensitivity, 1);
    }

    #[test]
    fn test_parse_config() {
        let config_content = r#"
vertical_reverse = false
horizontal_reverse = true
scroll_sensitivity = 2
mouse_reverse = false
trackpad_reverse = true
"#;
        let config: Config = toml::from_str(config_content).unwrap();
        assert!(!config.vertical_reverse);
        assert!(config.horizontal_reverse);
        assert_eq!(config.scroll_sensitivity, 2);
        assert!(!config.mouse_reverse);
        assert!(config.trackpad_reverse);
    }
}
