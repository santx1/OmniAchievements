use omni_shared::models::{SteamGridAuthor, SteamGridDbGame, SteamGridItem};
use reqwest::Client;

const BASE_URL: &str = "https://www.steamgriddb.com/api/v2";

pub async fn search_games(http: &Client, query: &str, api_key: &str) -> Vec<SteamGridDbGame> {
    if api_key.trim().is_empty() {
        return fallback_search_steam(http, query).await;
    }

    let encoded = urlencoding::encode(query);
    let url = format!("{BASE_URL}/search/autocomplete/{encoded}");
    let res = http
        .get(&url)
        .bearer_auth(api_key)
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await;

    if let Ok(resp) = res {
        if let Ok(json) = resp.json::<serde_json::Value>().await {
            if json["success"].as_bool() == Some(true) {
                if let Ok(items) = serde_json::from_value::<Vec<SteamGridDbGame>>(json["data"].clone()) {
                    return items;
                }
            }
        }
    }

    fallback_search_steam(http, query).await
}

pub async fn get_grids(http: &Client, game_id: &str, api_key: &str) -> Vec<SteamGridItem> {
    if api_key.trim().is_empty() {
        if let Ok(num) = game_id.parse::<i64>() {
            let url = format!("https://cdn.akamai.steamstatic.com/steam/apps/{num}/library_600x900.jpg");
            return vec![SteamGridItem {
                id: num,
                score: 100,
                style: "alternate".into(),
                width: 600,
                height: 900,
                nsfw: false,
                humor: false,
                url: url.clone(),
                thumb: url,
                author: SteamGridAuthor { name: "Steam".into(), ..Default::default() },
            }];
        }
        return Vec::new();
    }

    let url = format!("{BASE_URL}/grids/game/{game_id}");
    fetch_sgdb_items(http, &url, api_key, &[("dimensions", "600x900"), ("nsfw", "false")]).await
}

pub async fn get_heroes(http: &Client, game_id: &str, api_key: &str) -> Vec<SteamGridItem> {
    if api_key.trim().is_empty() {
        if let Ok(num) = game_id.parse::<i64>() {
            let url = format!("https://cdn.akamai.steamstatic.com/steam/apps/{num}/library_hero.jpg");
            return vec![SteamGridItem {
                id: num,
                score: 100,
                style: "alternate".into(),
                width: 1920,
                height: 620,
                nsfw: false,
                humor: false,
                url: url.clone(),
                thumb: url,
                author: SteamGridAuthor { name: "Steam".into(), ..Default::default() },
            }];
        }
        return Vec::new();
    }

    let url = format!("{BASE_URL}/heroes/game/{game_id}");
    fetch_sgdb_items(http, &url, api_key, &[("nsfw", "false")]).await
}

pub async fn get_icons(http: &Client, game_id: &str, api_key: &str) -> Vec<SteamGridItem> {
    if api_key.trim().is_empty() {
        if let Ok(num) = game_id.parse::<i64>() {
            let url = format!("https://cdn.akamai.steamstatic.com/steam/apps/{num}/logo.png");
            return vec![SteamGridItem {
                id: num,
                score: 100,
                style: "official".into(),
                width: 128,
                height: 128,
                nsfw: false,
                humor: false,
                url: url.clone(),
                thumb: url,
                author: SteamGridAuthor { name: "Steam".into(), ..Default::default() },
            }];
        }
        return Vec::new();
    }

    let url = format!("{BASE_URL}/icons/game/{game_id}");
    fetch_sgdb_items(http, &url, api_key, &[("nsfw", "false")]).await
}

async fn fetch_sgdb_items(
    http: &Client,
    url: &str,
    api_key: &str,
    params: &[(&str, &str)],
) -> Vec<SteamGridItem> {
    let Ok(resp) = http
        .get(url)
        .bearer_auth(api_key)
        .query(params)
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
    else {
        return Vec::new();
    };

    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };

    serde_json::from_value(json["data"].clone()).unwrap_or_default()
}

async fn fallback_search_steam(http: &Client, query: &str) -> Vec<SteamGridDbGame> {
    let Ok(resp) = http
        .get("https://store.steampowered.com/api/storesearch/")
        .query(&[("term", query), ("l", "english"), ("cc", "US")])
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
    else {
        return Vec::new();
    };

    let Ok(json) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };

    json["items"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    Some(SteamGridDbGame {
                        id: item["id"].as_i64()?,
                        name: item["name"].as_str()?.to_string(),
                        types: vec!["steam".to_string()],
                        verified: true,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}
