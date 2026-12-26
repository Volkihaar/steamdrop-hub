use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub steam_cookie: String,
    pub steamgriddb_api_key: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub persona_name: Option<String>,
    #[serde(default)]
    pub cover_cache: HashMap<String, String>,
}

// never ship the actual cookie back to the frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicConfig {
    pub has_steam_cookie: bool,
    pub has_steamgriddb_key: bool,
    pub avatar_url: Option<String>,
    pub persona_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameDrop {
    pub app_id: u32,
    pub name: String,
    pub cards_remaining: u32,
    pub playtime_hours: f32,
    pub est_hours_left: f32,
    pub cover_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropsReport {
    pub games: Vec<GameDrop>,
    pub total_games: usize,
    pub total_cards_remaining: u32,
    pub total_est_hours: f32,
    pub avatar_url: Option<String>,
    pub persona_name: Option<String>,
}
