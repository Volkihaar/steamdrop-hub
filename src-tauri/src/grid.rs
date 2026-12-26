use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
struct GridResponse {
    data: Vec<GridItem>,
}

#[derive(Debug, Deserialize)]
struct GridItem {
    url: String,
}

pub fn steam_fallback_cover(app_id: u32) -> String {
    format!("https://steamcdn-a.akamaihd.net/steam/apps/{app_id}/library_600x900.jpg")
}

pub async fn resolve_cover(
    client: &reqwest::Client,
    app_id: u32,
    api_key: &str,
    cache: &mut HashMap<String, String>,
) -> String {
    let key = app_id.to_string();
    if let Some(cached) = cache.get(&key) {
        return cached.clone();
    }

    let fallback = steam_fallback_cover(app_id);
    if api_key.trim().is_empty() {
        return fallback;
    }

    let url = format!(
        "https://www.steamgriddb.com/api/v2/grids/steam/{app_id}?dimensions=600x900&types=static"
    );

    // sgdb down or no art? just bail to steam cdn
    let Ok(resp) = client.get(&url).bearer_auth(api_key.trim()).send().await else {
        return fallback;
    };
    if !resp.status().is_success() {
        return fallback;
    }

    if let Ok(body) = resp.json::<GridResponse>().await {
        if let Some(item) = body.data.into_iter().next() {
            cache.insert(key, item.url.clone());
            return item.url;
        }
    }

    fallback
}
