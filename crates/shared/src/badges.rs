pub struct NeutralAvatar {
    pub id: &'static str,
    pub name: &'static str,
    pub bg: &'static str,
    pub icon: &'static str,
}

pub const NEUTRAL_AVATARS: &[NeutralAvatar] = &[
    NeutralAvatar { id: "neutral-slate", name: "Slate Steel", bg: "#cbd5e1", icon: "#475569" },
    NeutralAvatar { id: "neutral-blue", name: "Ocean Blue", bg: "#bfdbfe", icon: "#1d4ed8" },
    NeutralAvatar { id: "neutral-sage", name: "Sage Forest", bg: "#bbf7d0", icon: "#15803d" },
    NeutralAvatar { id: "neutral-amber", name: "Warm Amber", bg: "#fde68a", icon: "#b45309" },
    NeutralAvatar { id: "neutral-gray", name: "Neutral Taupe", bg: "#e5e7eb", icon: "#374151" },
    NeutralAvatar { id: "neutral-rose", name: "Dusty Rose", bg: "#fecdd3", icon: "#be123c" },
    NeutralAvatar { id: "neutral-teal", name: "Soft Teal", bg: "#99f6e4", icon: "#0f766e" },
    NeutralAvatar { id: "neutral-violet", name: "Muted Violet", bg: "#ddd6fe", icon: "#6d28d9" },
];

pub fn create_avatar_svg_uri(bg: &str, icon: &str) -> String {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' width='100' height='100'><rect width='100' height='100' rx='30' fill='{bg}'/><circle cx='50' cy='36' r='15' fill='{icon}'/><path d='M22 84 C22 66 34 58 50 58 C66 58 78 66 78 84 C78 88 74 90 70 90 L30 90 C26 90 22 88 22 84 Z' fill='{icon}'/></svg>"
    );
    format!("data:image/svg+xml;utf8,{}", urlencoding::encode(&svg))
}

pub fn default_avatar_uri() -> String {
    create_avatar_svg_uri("#cbd5e1", "#475569")
}

pub fn resolve_avatar_url(avatar: &str) -> String {
    if avatar.trim().is_empty() || avatar.contains("unsplash.com") {
        return default_avatar_uri();
    }
    if let Some(found) = NEUTRAL_AVATARS.iter().find(|a| a.id == avatar) {
        return create_avatar_svg_uri(found.bg, found.icon);
    }
    avatar.to_string()
}

pub const BADGE_SYMBOLS: &[&str] = &[
    "sword", "shield", "trophy", "crown", "skull", "star", "compass", "scroll",
    "flame", "gem", "heart", "key", "lightning", "potion", "dice", "feather", "planet",
];

fn symbol_path(symbol: &str) -> &'static str {
    match symbol {
        "sword" => "M14.5 17.5L3 6V3h3l11.5 11.5M13 19l6-6M19 13l2 2-7 7-2-2M7 17l-4 4M21 3l-6 6",
        "shield" => "M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z",
        "crown" => "M2 4l3 12h14l3-12-6 7-4-7-4 7-6-7zm3 16h14v2H5v-2z",
        "skull" => "M12 2a9 9 0 0 0-9 9c0 3.7 2.2 6.9 5.4 8.3L8 22h8l-.4-2.7C18.8 17.9 21 14.7 21 11a9 9 0 0 0-9-9zm-3 12a2 2 0 1 1 0-4 2 2 0 0 1 0 4zm6 0a2 2 0 1 1 0-4 2 2 0 0 1 0 4z",
        "star" => "M12 2l3.09 6.26L22 9.27l-5 4.87 1.18 6.88L12 17.77l-6.18 3.25L7 14.14 2 9.27l6.91-1.01L12 2z",
        "compass" => "M12 2a10 10 0 1 0 10 10A10 10 0 0 0 12 2zm4.24 7.76l-2.12 6.36-6.36 2.12 2.12-6.36 6.36-2.12z",
        "scroll" => "M19 17V5a2 2 0 0 0-2-2H4M8 21h12a2 2 0 0 0 2-2v-2H10a2 2 0 0 0-2 2v2zM4 21a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h13a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H4z",
        "flame" => "M8.5 14.5A2.5 2.5 0 0 0 11 12c0-1.38-.5-2-1-3-1.072-2.143-.224-4.054 2-6 .5 2.5 2 4.9 4 6.5 2 1.6 3 3.5 3 5.5a7 7 0 1 1-14 0c0-1.153.433-2.294 1-3a2.5 2.5 0 0 0 2.5 2.5z",
        "gem" => "M6 3h12l4 6-10 12L2 9l4-6zm0 0l6 6 6-6M2 9h20",
        "heart" => "M20.84 4.61a5.5 5.5 0 0 0-7.78 0L12 5.67l-1.06-1.06a5.5 5.5 0 0 0-7.78 7.78l1.06 1.06L12 21.23l7.78-7.78 1.06-1.06a5.5 5.5 0 0 0 0-7.78z",
        "key" => "M21 2l-2 2m-1.5 1.5L16 4l-2 2 2 2-1.5 1.5L13 8l-2 2 2 2-2.5 2.5A6.5 6.5 0 1 1 3 8a6.5 6.5 0 0 1 9.77-5.55L21 2z",
        "lightning" => "M13 2L3 14h9l-1 8 10-12h-9l1-8z",
        "potion" => "M10 2h4M12 2v4M8.5 8h7l4.5 11a2 2 0 0 1-1.85 2.76H5.85A2 2 0 0 1 4 19L8.5 8z",
        "dice" => "M4 4h16v16H4V4zm4 4h.01M16 8h.01M12 12h.01M8 16h.01M16 16h.01",
        "feather" => "M20.24 12.24a6 6 0 0 0-8.49-8.49L5 10.5V19h8.5zM16 8L2 22M17.5 15H9",
        "planet" => "M12 2a10 10 0 1 0 10 10A10 10 0 0 0 12 2zm-8.5 10c0-1.5.3-2.9.8-4.2l12.9 8.5c-.8.8-1.8 1.5-2.9 2L4.5 12.5c-.7-.1-.9-.3-1-.5z",
        _ => "M6 9H4.5a2.5 2.5 0 0 1 0-5H6M18 9h1.5a2.5 2.5 0 0 0 0-5H18M4 22h16M10 14.66V17c0 .55-.45 1-1 1H8c-.55 0-1 .45-1 1v1h10v-1c0-.55-.45-1-1-1h-1c-.55 0-1-.45-1-1v-2.34M6 4h12v6c0 3.31-2.69 6-6 6s-6-2.69-6-6V4z",
    }
}

struct TierStyle {
    outer: [&'static str; 3],
    inner_glow: &'static str,
    stars: usize,
    ribbon: &'static str,
}

fn tier_style(tier: &str) -> TierStyle {
    match tier {
        "silver" => TierStyle {
            outer: ["#cbd5e1", "#64748b", "#334155"],
            inner_glow: "#f8fafc",
            stars: 2,
            ribbon: "#475569",
        },
        "gold" => TierStyle {
            outer: ["#facc15", "#ca8a04", "#713f12"],
            inner_glow: "#fef08a",
            stars: 3,
            ribbon: "#eab308",
        },
        "platinum" => TierStyle {
            outer: ["#a855f7", "#06b6d4", "#1e1b4b"],
            inner_glow: "#e0e7ff",
            stars: 4,
            ribbon: "#6366f1",
        },
        "obsidian" => TierStyle {
            outer: ["#6366f1", "#312e81", "#0f172a"],
            inner_glow: "#c7d2fe",
            stars: 5,
            ribbon: "#4338ca",
        },
        _ => TierStyle {
            outer: ["#d97706", "#92400e", "#78350f"],
            inner_glow: "#fde68a",
            stars: 1,
            ribbon: "#b45309",
        },
    }
}

pub fn pick_symbol_from_text(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    if lower.contains("boss") || lower.contains("kill") || lower.contains("defeat") || lower.contains("strike") {
        "sword"
    } else if lower.contains("shield") || lower.contains("parry") || lower.contains("defend") {
        "shield"
    } else if lower.contains("secret") || lower.contains("hidden") || lower.contains("skull") {
        "skull"
    } else if lower.contains("final") || lower.contains("master") || lower.contains("100%") {
        "crown"
    } else if lower.contains("explore") || lower.contains("find") || lower.contains("map") {
        "compass"
    } else if lower.contains("treasure") || lower.contains("coin") || lower.contains("gem") {
        "gem"
    } else if lower.contains("lore") || lower.contains("story") || lower.contains("read") {
        "scroll"
    } else if lower.contains("speed") || lower.contains("fast") || lower.contains("fire") {
        "flame"
    } else if lower.contains("complete") || lower.contains("win") || lower.contains("victory") {
        "trophy"
    } else {
        "star"
    }
}

pub fn pick_color_for_tier(tier: &str) -> &'static str {
    match tier {
        "platinum" => "#a855f7",
        "gold" => "#eab308",
        "silver" => "#94a3b8",
        "obsidian" => "#6366f1",
        _ => "#f59e0b",
    }
}

pub fn generate_badge_svg(symbol: &str, tier: &str, theme_color: &str, unlocked: bool) -> String {
    let t = tier_style(tier);
    let path = symbol_path(symbol);

    let (grad_start, grad_mid, grad_end) = if unlocked {
        (t.outer[0], t.outer[1], t.outer[2])
    } else {
        ("#475569", "#334155", "#1e293b")
    };
    let icon_color = if unlocked {
        if theme_color.trim().is_empty() { "#ffffff" } else { theme_color }
    } else {
        "#94a3b8"
    };
    let bg_radial = if unlocked { "rgba(15, 23, 42, 0.95)" } else { "rgba(15, 23, 42, 0.98)" };
    let glow_opacity = if unlocked { "0.45" } else { "0.1" };
    let bevel_opacity = if unlocked { "0.25" } else { "0.08" };
    let ring_opacity = if unlocked { "0.3" } else { "0.1" };
    let ribbon_opacity = if unlocked { "1" } else { "0.4" };
    let star_opacity = if unlocked { "0.9" } else { "0.3" };

    let mut stars_svg = String::new();
    for i in 0..t.stars {
        let offset = (i as f64 - (t.stars as f64 - 1.0) / 2.0) * 8.0;
        let cx = 60.0 + offset;
        stars_svg.push_str(&format!(
            "<circle cx='{cx}' cy='103' r='1.5' fill='#ffffff' opacity='{star_opacity}'/>"
        ));
    }

    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 120 120' width='120' height='120'>\
         <defs>\
           <linearGradient id='rimGrad_{tier}_{unlocked}' x1='0%' y1='0%' x2='100%' y2='100%'>\
             <stop offset='0%' stop-color='{grad_start}'/>\
             <stop offset='50%' stop-color='{grad_mid}'/>\
             <stop offset='100%' stop-color='{grad_end}'/>\
           </linearGradient>\
           <radialGradient id='innerGlow_{tier}_{unlocked}' cx='50%' cy='40%' r='60%'>\
             <stop offset='0%' stop-color='{inner_glow}' stop-opacity='{glow_opacity}'/>\
             <stop offset='100%' stop-color='#020617' stop-opacity='0.95'/>\
           </radialGradient>\
           <filter id='shadow' x='-20%' y='-20%' width='140%' height='140%'>\
             <feDropShadow dx='0' dy='4' stdDeviation='4' flood-color='#000000' flood-opacity='0.6'/>\
           </filter>\
         </defs>\
         <polygon points='60,6 98,22 114,60 98,98 60,114 22,98 6,60 22,22' fill='url(#rimGrad_{tier}_{unlocked})' filter='url(#shadow)'/>\
         <polygon points='60,10 94,24 108,60 94,96 60,110 26,96 12,60 26,24' fill='none' stroke='#ffffff' stroke-opacity='{bevel_opacity}' stroke-width='1.5'/>\
         <polygon points='60,14 90,26 102,60 90,94 60,106 30,94 18,60 30,26' fill='{bg_radial}'/>\
         <polygon points='60,14 90,26 102,60 90,94 60,106 30,94 18,60 30,26' fill='url(#innerGlow_{tier}_{unlocked})'/>\
         <circle cx='60' cy='58' r='30' fill='none' stroke='{icon_color}' stroke-opacity='{ring_opacity}' stroke-dasharray='2,3'/>\
         <g transform='translate(40, 38) scale(1.66)' fill='none' stroke='{icon_color}' stroke-width='1.75' stroke-linecap='round' stroke-linejoin='round'>\
           <path d='{path}'/>\
         </g>\
         <path d='M40 102 L60 97 L80 102 L76 110 L60 107 L44 110 Z' fill='{ribbon}' opacity='{ribbon_opacity}'/>\
         {stars_svg}\
         </svg>",
        inner_glow = t.inner_glow,
        ribbon = t.ribbon,
    );

    format!("data:image/svg+xml;utf8,{}", urlencoding::encode(&svg))
}
