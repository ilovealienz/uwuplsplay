use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Config {
    pub mpv_path: String,
    #[serde(default)]
    pub auto_delete: bool,
}

pub fn config_dir() -> PathBuf {
    #[cfg(windows)]
    {
        let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(appdata).join("uwuplsplay")
    }
    #[cfg(not(windows))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".config").join("uwuplsplay")
    }
}

fn config_file() -> PathBuf {
    config_dir().join("config.json")
}

pub fn load() -> Config {
    let Ok(data) = fs::read_to_string(config_file()) else {
        return Config::default();
    };
    serde_json::from_str(&data).unwrap_or_default()
}

pub fn save(cfg: &Config) {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(config_file(), json);
    }
}
