mod config;
mod grid;
mod models;
mod steam;

use models::{DropsReport, GameDrop, PublicConfig};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, Url, WebviewUrl, WebviewWindowBuilder};

fn public_from_cfg(cfg: &models::AppConfig) -> PublicConfig {
    PublicConfig {
        has_steam_cookie: !cfg.steam_cookie.trim().is_empty(),
        has_steamgriddb_key: !cfg.steamgriddb_api_key.trim().is_empty(),
        avatar_url: cfg.avatar_url.clone(),
        persona_name: cfg.persona_name.clone(),
    }
}

#[tauri::command]
fn get_config() -> PublicConfig {
    let cfg = config::load_config();
    public_from_cfg(&cfg)
}

#[tauri::command]
fn save_settings(steam_cookie: String, steamgriddb_api_key: String) -> Result<PublicConfig, String> {
    let mut cfg = config::load_config();
    if !steam_cookie.trim().is_empty() {
        cfg.steam_cookie = steam_cookie.trim().to_string();
    }
    cfg.steamgriddb_api_key = steamgriddb_api_key.trim().to_string();
    config::save_config(&cfg)?;
    Ok(public_from_cfg(&cfg))
}

#[tauri::command]
fn clear_settings() -> Result<(), String> {
    let mut cfg = config::load_config();
    cfg.steam_cookie.clear();
    cfg.steamgriddb_api_key.clear();
    cfg.avatar_url = None;
    cfg.persona_name = None;
    cfg.cover_cache.clear();
    config::save_config(&cfg)
}

#[tauri::command]
async fn open_steam_login(app: AppHandle) -> Result<(), String> {
    // if the login window is already somewhere focus it
    if let Some(existing) = app.get_webview_window("steam-login") {
        let _ = existing.set_focus();
        return Ok(());
    }

    let login_url: Url = "https://steamcommunity.com/login/home/"
        .parse()
        .map_err(|_| "bad login url")?;

    let win = WebviewWindowBuilder::new(&app, "steam-login", WebviewUrl::External(login_url))
        .title("Sign in to Steam")
        .inner_size(520.0, 680.0)
        .center()
        .build()
        .map_err(|e| format!("couldnt open steam login window: {e}"))?;

    // babysit the login window until steam drops the session cookie or user closes it
    let app_handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let target: Url = "https://steamcommunity.com".parse().unwrap();
        loop {
            tokio::time::sleep(Duration::from_millis(800)).await;

            if app_handle.get_webview_window("steam-login").is_none() {
                break;
            }

            if let Ok(cookies) = win.cookies_for_url(target.clone()) {
                if let Some(cookie) = cookies.iter().find(|c| c.name() == "steamLoginSecure") {
                    let value = cookie.value().trim().to_string();
                    if !value.is_empty() {
                        let mut cfg = config::load_config();
                        cfg.steam_cookie = value;
                        let _ = config::save_config(&cfg);
                        let _ = app_handle.emit("steam-login-success", ());
                        let _ = win.close();
                        break;
                    }
                }
            }
        }
    });

    Ok(())
}

#[tauri::command]
async fn fetch_drops() -> Result<DropsReport, String> {
    let mut cfg = config::load_config();
    if cfg.steam_cookie.trim().is_empty() {
        return Err("no steam session yet, sign in or paste your cookie in settings".into());
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| format!("failed to build http client: {e}"))?;

    let badges = steam::fetch_all_drops(&client, &cfg.steam_cookie).await?;
    if badges.avatar_url.is_some() {
        cfg.avatar_url = badges.avatar_url.clone();
    }
    if badges.persona_name.is_some() {
        cfg.persona_name = badges.persona_name.clone();
    }

    let mut games = Vec::with_capacity(badges.games.len());
    let mut total_cards_remaining = 0u32;
    let mut total_est_hours = 0.0f32;

    for raw in badges.games {
        total_cards_remaining += raw.cards_remaining;
        total_est_hours += raw.est_hours_left;

        let cover_url = grid::resolve_cover(
            &client,
            raw.app_id,
            &cfg.steamgriddb_api_key,
            &mut cfg.cover_cache,
        )
        .await;

        games.push(GameDrop {
            app_id: raw.app_id,
            name: raw.name,
            cards_remaining: raw.cards_remaining,
            playtime_hours: raw.playtime_hours,
            est_hours_left: raw.est_hours_left,
            cover_url,
        });
    }

    // ignore cache write errors, not worth blowing up the whole refresh
    let _ = config::save_config(&cfg);
    let total_games = games.len();
    let total_est_hours = (total_est_hours * 10.0).round() / 10.0;

    Ok(DropsReport {
        games,
        total_games,
        total_cards_remaining,
        total_est_hours,
        avatar_url: cfg.avatar_url,
        persona_name: cfg.persona_name,
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_settings,
            clear_settings,
            open_steam_login,
            fetch_drops
        ])
        .run(tauri::generate_context!())
        .expect("tauri blew up while starting");
}
