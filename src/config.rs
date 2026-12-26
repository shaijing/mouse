use std::{env, fs, path::PathBuf};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub vertical_reverse: bool,
    pub horizontal_reverse: bool,
    pub scroll_sensitivity: i64,
    pub mouse_reverse: bool,
    pub trackpad_reverse: bool,
}

impl Config {
    pub fn load(explicit: Option<PathBuf>) -> Result<(Self, Option<PathBuf>), String> {
        let explicit = explicit.or_else(|| env::var_os("MOUSE_CONFIG").map(PathBuf::from));
        let optional = explicit.is_none();
        let path = explicit.or_else(|| {
            env::var_os("XDG_CONFIG_HOME")
                .map(PathBuf::from)
                .filter(|path| path.is_absolute())
                .or_else(|| env::home_dir().map(|dir| dir.join(".config")))
                .map(|dir| dir.join("mouse/mouse.toml"))
        });
        let Some(path) = path else {
            return Ok((Self::default(), None));
        };
        let content = match fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) if optional && err.kind() == std::io::ErrorKind::NotFound => {
                return Ok((Self::default(), None));
            }
            Err(err) => return Err(format!("{}: {err}", path.display())),
        };
        let config = Self::parse(&content).map_err(|err| format!("{}: {err}", path.display()))?;
        Ok((config, Some(path)))
    }

    fn parse(content: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(content).map_err(|err| err.to_string())?;
        if !(1..=100).contains(&config.scroll_sensitivity) {
            return Err("scroll_sensitivity must be an integer from 1 to 100".into());
        }
        Ok(config)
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
        let config: Config = Config::parse("horizontal_reverse = true").unwrap();
        assert!(config.horizontal_reverse);
        assert!(config.vertical_reverse);
        assert_eq!(config.scroll_sensitivity, 1);
    }

    #[test]
    fn reject_invalid_settings() {
        for input in [
            "trackpad_revers = true",
            "vertical_reverse = 1",
            "scroll_sensitivity = 0",
            "scroll_sensitivity = -1",
            "scroll_sensitivity = 101",
        ] {
            assert!(Config::parse(input).is_err(), "{input}");
        }
        assert!(Config::parse("scroll_sensitivity = 100").is_ok());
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
        let config: Config = Config::parse(config_content).unwrap();
        assert!(!config.vertical_reverse);
        assert!(config.horizontal_reverse);
        assert_eq!(config.scroll_sensitivity, 2);
        assert!(!config.mouse_reverse);
        assert!(config.trackpad_reverse);
    }
}
