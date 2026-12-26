use crate::models::AppConfig;
use std::fs;
use std::path::PathBuf;

fn config_path() -> Result<PathBuf, String> {
    let base = dirs::config_dir().ok_or("cant find config dir..")?;
    Ok(base.join("steamdrop-hub").join("config.json"))
}

pub fn load_config() -> AppConfig {
    let Ok(path) = config_path() else {
        return AppConfig::default();
    };
    let Ok(content) = fs::read_to_string(path) else {
        return AppConfig::default();
    };
    // corrupted json? thwn start fresh
    serde_json::from_str(&content).unwrap_or_default()
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("failed to create config dir: {e}"))?;
    }
    let data = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("failed to serialize config: {e}"))?;
    fs::write(path, data).map_err(|e| format!("failed to write config: {e}"))
}
