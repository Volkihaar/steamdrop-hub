use regex::Regex;
use reqwest::header::{COOKIE, USER_AGENT};
use std::collections::HashSet;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct RawGameDrop {
    pub app_id: u32,
    pub name: String,
    pub cards_remaining: u32,
    pub playtime_hours: f32,
    pub est_hours_left: f32,
}

#[derive(Debug, Clone)]
pub struct SteamBadgesResult {
    pub games: Vec<RawGameDrop>,
    pub avatar_url: Option<String>,
    pub persona_name: Option<String>,
}

// regex scraping html in 2026 because valve wont give us an api endpoint
fn drop_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d+)\s+card\s+drops?\s+remaining").unwrap())
}

fn app_id_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"gamecards/(\d+)").unwrap())
}

fn title_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"class="badge_title">\s*([^<]+?)\s*(?:&nbsp;|<)"#).unwrap())
}

fn playtime_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"([\d.,]+)\s+hrs\s+on\s+record").unwrap())
}

fn page_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\?p=(\d+)").unwrap())
}

fn avatar_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"class="user_avatar[^"]*"[\s\S]{0,220}?<img[^>]+src="([^"]+)""#).unwrap()
    })
}

fn persona_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"class="whiteLink persona_name_text_content"[^>]*>([^<]+)<"#).unwrap())
}

fn decode_html(input: &str) -> String {
    input
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .trim()
        .to_string()
}

// super rough guess: cards usually start dropping after about 2h, then at least 30m each
// I know that exist a thing that make old & trusted accounts drop cards under 2h, but we wont consider this here
fn estimate_hours(playtime_hours: f32, cards_remaining: u32) -> f32 {
    let warmup = if playtime_hours < 2.0 {
        2.0 - playtime_hours
    } else {
        0.0
    };
    ((warmup + (cards_remaining as f32 * 0.5)) * 10.0).round() / 10.0
}

fn parse_profile(html: &str) -> (Option<String>, Option<String>) {
    let avatar_url = avatar_re()
        .captures(html)
        .map(|c| c[1].replace("_medium.", "_full."));
    let persona_name = persona_re().captures(html).map(|c| decode_html(&c[1]));
    (avatar_url, persona_name)
}

pub fn parse_badges_html(html: &str) -> Vec<RawGameDrop> {
    let mut results = Vec::new();
    for block in html.split(r#"class="badge_row "#).skip(1) {
        let Some(drop_cap) = drop_re().captures(block) else {
            continue;
        };
        let cards_remaining: u32 = drop_cap[1].parse().unwrap_or(0);
        if cards_remaining == 0 {
            continue;
        }

        let Some(id_cap) = app_id_re().captures(block) else {
            continue;
        };
        let Ok(app_id) = id_cap[1].parse::<u32>() else {
            continue;
        };

        let name = title_re()
            .captures(block)
            .map(|c| decode_html(&c[1]))
            .unwrap_or_else(|| format!("App {app_id}"));

        let playtime_hours = playtime_re()
            .captures(block)
            .and_then(|c| c[1].replace(',', "").parse::<f32>().ok())
            .unwrap_or(0.0);

        let est_hours_left = estimate_hours(playtime_hours, cards_remaining);

        results.push(RawGameDrop {
            app_id,
            name,
            cards_remaining,
            playtime_hours,
            est_hours_left,
        });
    }
    results
}

fn max_page(html: &str) -> u32 {
    // capped at 50 pages so nobody accidentally melts their cpu or gets rate limited
    page_re()
        .captures_iter(html)
        .filter_map(|c| c[1].parse::<u32>().ok())
        .max()
        .unwrap_or(1)
        .min(50)
}

pub async fn fetch_all_drops(
    client: &reqwest::Client,
    steam_cookie: &str,
) -> Result<SteamBadgesResult, String> {
    let raw = steam_cookie.trim();
    let cookie = if raw.contains("steamLoginSecure=") {
        raw.to_string()
    } else {
        format!("steamLoginSecure={raw}")
    };

    let first_html = fetch_badges_page(client, &cookie, 1).await?;
    let (avatar_url, persona_name) = parse_profile(&first_html);
    let total_pages = max_page(&first_html);
    let mut games = parse_badges_html(&first_html);

    for page in 2..=total_pages {
        if let Ok(html) = fetch_badges_page(client, &cookie, page).await {
            games.extend(parse_badges_html(&html));
        }
    }

    // dedupe just in case steam repeats a row across pages
    let mut seen = HashSet::new();
    games.retain(|g| seen.insert(g.app_id));

    games.sort_by(|a, b| b.cards_remaining.cmp(&a.cards_remaining).then(a.name.cmp(&b.name)));
    Ok(SteamBadgesResult {
        games,
        avatar_url,
        persona_name,
    })
}

async fn fetch_badges_page(
    client: &reqwest::Client,
    cookie: &str,
    page: u32,
) -> Result<String, String> {
    let url = format!("https://steamcommunity.com/my/badges/?l=english&p={page}");

    // one quick retry if steam hiccups
    let mut last_err = String::new();
    for attempt in 0..2 {
        let res = client
            .get(&url)
            .header(COOKIE, cookie)
            .header(USER_AGENT, "SteamDropHub/0.1")
            .send()
            .await;

        match res {
            Ok(resp) => {
                if resp.url().path().contains("/login") {
                    return Err("steam session expired or cookie is busted".into());
                }
                if !resp.status().is_success() {
                    last_err = format!("steam returned http {}", resp.status());
                    if attempt == 0 {
                        continue;
                    }
                    return Err(last_err);
                }

                let html = resp
                    .text()
                    .await
                    .map_err(|e| format!("couldnt read steam response: {e}"))?;

                if html.contains(r#"id="login_form""#) && !html.contains("badge_row") {
                    return Err("steam session expired or cookie is busted".into());
                }

                return Ok(html);
            }
            Err(e) => {
                last_err = format!("network error hitting steam: {e}");
            }
        }
    }

    Err(last_err)
}
