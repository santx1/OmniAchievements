use chrono::Utc;
use omni_shared::badges::{generate_badge_svg, pick_color_for_tier, pick_symbol_from_text};
use omni_shared::models::{AchievementLocalizations, AchievementPack, GeneratedAchievement, LocalizationEntry};
use reqwest::Client;
use serde_json::json;

pub struct GenerateParams {
    pub game_title: String,
    pub platform: String,
    pub genre: String,
    pub count: usize,
    pub difficulty: String,
    pub style: String,
    pub api_key: String,
}

pub async fn generate_achievements(http: &Client, params: GenerateParams) -> AchievementPack {
    let count = params.count.clamp(5, 50);
    let mut used_ai = false;

    let raw_list = if !params.api_key.trim().is_empty() {
        match call_gemini(http, &params, count).await {
            Ok(list) if !list.is_empty() => {
                used_ai = true;
                list
            }
            Ok(_) => generate_curated_fallback(&params.game_title, count),
            Err(err) => {
                tracing::warn!("[AI] Gemini call failed ({err}), using curated fallback.");
                generate_curated_fallback(&params.game_title, count)
            }
        }
    } else {
        generate_curated_fallback(&params.game_title, count)
    };

    let total_len = raw_list.len();
    let enriched: Vec<GeneratedAchievement> = raw_list
        .into_iter()
        .enumerate()
        .map(|(idx, mut ach)| {
            let tier = if ach.tier.trim().is_empty() {
                calculate_tier(idx, total_len).to_string()
            } else {
                ach.tier.to_lowercase()
            };
            let symbol = if ach.icon_symbol.trim().is_empty() {
                pick_symbol_from_text(&format!("{} {}", ach.display_name, ach.description)).to_string()
            } else {
                ach.icon_symbol.to_lowercase()
            };
            let color = if ach.icon_color.trim().is_empty() {
                pick_color_for_tier(&tier).to_string()
            } else {
                ach.icon_color.clone()
            };

            ach.tier = tier.clone();
            ach.icon_symbol = symbol.clone();
            ach.icon_color = color.clone();
            ach.icon_unlocked = Some(generate_badge_svg(&symbol, &tier, &color, true));
            ach.icon_locked = Some(generate_badge_svg(&symbol, &tier, &color, false));
            ach
        })
        .collect();

    let total_points: i64 = enriched.iter().map(|a| if a.points > 0 { a.points } else { 15 }).sum();

    AchievementPack {
        schema: "https://omniachievements.app/schema/v1/achievements.json".into(),
        format_version: "1.0".into(),
        game_title: params.game_title,
        platform: params.platform,
        genre: Some(params.genre),
        total_achievements: enriched.len(),
        total_points,
        generated_by: if used_ai {
            "OmniAchievements AI (Google Gemini 2.5 Flash)".into()
        } else {
            "OmniAchievements Curated Engine".into()
        },
        created_at: Utc::now().to_rfc3339(),
        achievements: enriched,
    }
}

async fn call_gemini(
    http: &Client,
    params: &GenerateParams,
    count: usize,
) -> Result<Vec<GeneratedAchievement>, String> {
    let prompt = format!(
        r#"You are an expert game designer, historian, and bilingual trophy architect.
Create an official, exciting, and authentic achievement/trophy list for the video game "{}" ({}, Genre: {}).

Requirements:
1. Generate exactly {} achievements.
2. Tone/Style: {} (authentic canonical game lore, witty titles, clear instructions).
3. Difficulty distribution: {} (story milestones, optional challenges, secrets, exploration, and a mastery completionist trophy).
4. For each achievement, select iconSymbol strictly from:
   ['sword','shield','trophy','crown','skull','star','compass','scroll','flame','gem','heart','key','lightning','potion','dice','feather','planet']
5. Assign a distinct hex iconColor (e.g. #3b82f6, #10b981, #f59e0b, #ef4444, #8b5cf6, #06b6d4, #ec4899).
6. Tiers: ~50% bronze (10-15 pts), ~30% silver (25-30 pts), ~15% gold (50-75 pts), ~5% platinum/obsidian (100 pts).
7. BILINGUAL LOCALIZATIONS: Every achievement MUST provide natural English and Spanish displayName/description.

Respond ONLY with a valid JSON array of objects with keys:
apiName, displayName, description, displayName_es, description_es, tier, points, category, iconSymbol, iconColor, secret."#,
        params.game_title, params.platform, params.genre, count, params.style, params.difficulty
    );

    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/gemini-2.5-flash:generateContent?key={}",
        urlencoding::encode(params.api_key.trim())
    );

    let body = json!({
        "contents": [{ "parts": [{ "text": prompt }] }],
        "generationConfig": {
            "temperature": 0.7,
            "responseMimeType": "application/json"
        }
    });

    let resp = http
        .post(&url)
        .json(&body)
        .timeout(std::time::Duration::from_secs(25))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("Gemini HTTP {}", resp.status()));
    }

    let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    let raw_text = json["candidates"][0]["content"]["parts"][0]["text"]
        .as_str()
        .ok_or_else(|| "Empty Gemini response".to_string())?;

    let mut list: Vec<GeneratedAchievement> =
        serde_json::from_str(raw_text).map_err(|e| format!("Invalid Gemini JSON: {e}"))?;

    for item in &mut list {
        let en_title = if !item.display_name.is_empty() {
            item.display_name.clone()
        } else {
            "Achievement".into()
        };
        let en_desc = item.description.clone();
        let es_title = item.display_name_es.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| en_title.clone());
        let es_desc = item.description_es.clone().filter(|s| !s.is_empty()).unwrap_or_else(|| en_desc.clone());

        item.display_name = en_title.clone();
        item.description = en_desc.clone();
        item.display_name_es = Some(es_title.clone());
        item.description_es = Some(es_desc.clone());
        item.localizations = Some(AchievementLocalizations {
            en: LocalizationEntry { display_name: en_title, description: en_desc },
            es: LocalizationEntry { display_name: es_title, description: es_desc },
        });
    }

    Ok(list)
}

fn slugify(text: &str) -> String {
    let mut s: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    while s.contains("__") {
        s = s.replace("__", "_");
    }
    s.trim_matches('_').chars().take(24).collect()
}

fn calculate_tier(index: usize, total: usize) -> &'static str {
    if total > 0 && index == total - 1 {
        "platinum"
    } else if total >= 3 && index >= total - 3 {
        "gold"
    } else if index * 2 >= total {
        "silver"
    } else {
        "bronze"
    }
}

fn make_curated(
    slug: &str,
    suffix: &str,
    en_title: &str,
    en_desc: String,
    es_title: &str,
    es_desc: String,
    tier: &str,
    points: i64,
    category: &str,
    symbol: &str,
    color: &str,
    secret: bool,
) -> GeneratedAchievement {
    GeneratedAchievement {
        api_name: format!("{slug}_{suffix}"),
        display_name: en_title.into(),
        description: en_desc.clone(),
        display_name_es: Some(es_title.into()),
        description_es: Some(es_desc.clone()),
        localizations: Some(AchievementLocalizations {
            en: LocalizationEntry { display_name: en_title.into(), description: en_desc },
            es: LocalizationEntry { display_name: es_title.into(), description: es_desc },
        }),
        tier: tier.into(),
        points,
        category: category.into(),
        icon_symbol: symbol.into(),
        icon_color: color.into(),
        secret,
        icon_unlocked: None,
        icon_locked: None,
    }
}

fn generate_curated_fallback(game_title: &str, count: usize) -> Vec<GeneratedAchievement> {
    let slug = slugify(game_title);
    let mut list = vec![
        make_curated(&slug, "first_steps", "First Steps", format!("Complete the tutorial or prologue in {game_title}."), "Primeros Pasos", format!("Completa el tutorial o prólogo en {game_title}."), "bronze", 10, "story", "compass", "#3b82f6", false),
        make_curated(&slug, "first_blood", "Proof of Mettle", "Defeat your first major enemy or boss encounter.".into(), "Prueba de Temple", "Derrota a tu primer enemigo importante o jefe.".into(), "bronze", 15, "combat", "sword", "#ef4444", false),
        make_curated(&slug, "explorer", "Uncharted Territory", "Discover your first hidden area or secret cache.".into(), "Territorio Desconocido", "Descubre tu primera zona oculta o alijo secreto.".into(), "bronze", 15, "exploration", "key", "#10b981", false),
        make_curated(&slug, "halfway_there", "Point of No Return", "Reach the midpoint of the main quest or narrative.".into(), "Punto de No Retorno", "Alcanza el punto medio de la trama principal.".into(), "silver", 30, "story", "scroll", "#8b5cf6", false),
        make_curated(&slug, "arsenal", "Armed to the Teeth", "Acquire all core equipment, abilities, or weapon upgrades.".into(), "Armado Hasta los Dientes", "Consigue todo el equipamiento clave, habilidades o mejoras.".into(), "silver", 30, "mastery", "shield", "#06b6d4", false),
        make_curated(&slug, "speedy", "Adrenaline Rush", "Clear a challenging stage or boss without taking critical damage.".into(), "Subidón de Adrenalina", "Supera una fase desafiante o jefe sin sufrir daños críticos.".into(), "silver", 35, "combat", "lightning", "#f59e0b", false),
        make_curated(&slug, "treasure", "Deep Pockets", "Collect 100% of the collectible treasures or special tokens.".into(), "Bolsillos Llenos", "Consigue el 100% de los tesoros coleccionables.".into(), "gold", 50, "exploration", "gem", "#ec4899", false),
        make_curated(&slug, "conqueror", "Legendary Champion", format!("Defeat the final boss and view the end credits of {game_title}."), "Campeón Legendario", format!("Derrota al jefe final y contempla los créditos de {game_title}."), "gold", 75, "story", "trophy", "#eab308", false),
        make_curated(&slug, "secret_lore", "Keeper of Secrets", "Uncover the optional secret post-game dungeon or hidden boss.".into(), "Guardián de Secretos", "Descubre la mazmorra secreta opcional o jefe oculto.".into(), "obsidian", 90, "secret", "skull", "#6366f1", true),
        make_curated(&slug, "perfection", "Absolute Completion", format!("Unlock all other achievements in {game_title}. A true masterpiece achieved!"), "Perfección Absoluta", format!("Desbloquea todos los demás logros en {game_title}. ¡Una obra maestra!"), "platinum", 100, "mastery", "crown", "#a855f7", false),
    ];

    let extra_symbols = ["star", "flame", "heart", "potion", "dice", "feather", "planet"];
    while list.len() < count {
        let num = list.len() + 1;
        let sym = extra_symbols[num % extra_symbols.len()];
        let tier = if num % 5 == 0 { "gold" } else if num % 2 == 0 { "silver" } else { "bronze" };
        let pts = if num % 5 == 0 { 50 } else { 25 };
        let item = make_curated(
            &slug,
            &format!("milestone_{num}"),
            &format!("Heroic Feat #{num}"),
            format!("Overcome stage challenge {num} with skill and finesse in {game_title}."),
            &format!("Proeza Heroica #{num}"),
            format!("Supera el desafío de fase {num} con destreza en {game_title}."),
            tier,
            pts,
            "mastery",
            sym,
            "#6366f1",
            false,
        );
        let insert_idx = list.len().saturating_sub(1);
        list.insert(insert_idx, item);
    }

    list.truncate(count);
    list
}
