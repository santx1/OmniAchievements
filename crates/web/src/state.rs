use crate::api;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::models::{accent_hover_for, CustomPlatform, Profile};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActiveTab {
    Library,
    Stats,
    Settings,
}

#[derive(Clone, PartialEq)]
pub struct TrophyBanner {
    pub title: String,
    pub subtitle: String,
    pub icon: String,
    pub is_platinum: bool,
}

#[derive(Clone, Copy)]
pub struct AppCtx {
    pub is_loading: RwSignal<bool>,
    pub is_master_auth: RwSignal<bool>,
    pub active_profile: RwSignal<Option<Profile>>,
    pub profiles: RwSignal<Vec<Profile>>,
    pub platforms: RwSignal<Vec<CustomPlatform>>,
    pub active_tab: RwSignal<ActiveTab>,
    pub theme: RwSignal<String>,
    pub accent: RwSignal<String>,
    pub lang: RwSignal<String>,
    pub library_version: RwSignal<u64>,
    pub toast: RwSignal<Option<(String, bool)>>,
    pub trophy_banner: RwSignal<Option<TrophyBanner>>,
    pub show_confetti: RwSignal<bool>,
}

impl AppCtx {
    pub fn new() -> Self {
        Self {
            is_loading: RwSignal::new(true),
            is_master_auth: RwSignal::new(false),
            active_profile: RwSignal::new(None),
            profiles: RwSignal::new(Vec::new()),
            platforms: RwSignal::new(Vec::new()),
            active_tab: RwSignal::new(ActiveTab::Library),
            theme: RwSignal::new("system".to_string()),
            accent: RwSignal::new("#6366f1".to_string()),
            lang: RwSignal::new("en".to_string()),
            library_version: RwSignal::new(0),
            toast: RwSignal::new(None),
            trophy_banner: RwSignal::new(None),
            show_confetti: RwSignal::new(false),
        }
    }

    pub fn notify(&self, msg: impl Into<String>, is_error: bool) {
        let toast = self.toast;
        toast.set(Some((msg.into(), is_error)));
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3200).await;
            toast.set(None);
        });
    }

    pub fn trigger_trophy_unlock(&self, title: String, game_title: String, icon: String, is_platinum: bool) {
        let banner_sig = self.trophy_banner;
        let confetti_sig = self.show_confetti;
        let es = self.lang.get_untracked() == "es";
        let subtitle = if is_platinum {
            if es { format!("¡100% Platino Completado! • {game_title}") } else { format!("100% Platinum Completed! • {game_title}") }
        } else {
            game_title
        };

        banner_sig.set(Some(TrophyBanner {
            title,
            subtitle,
            icon,
            is_platinum,
        }));

        if is_platinum {
            confetti_sig.set(true);
            spawn_local(async move {
                gloo_timers::future::TimeoutFuture::new(2600).await;
                confetti_sig.set(false);
            });
        }

        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(3400).await;
            banner_sig.set(None);
        });
    }

    pub fn bump_library(&self) {
        self.library_version.update(|v| *v += 1);
    }

    pub fn apply_profile_preferences(&self, p: &Profile) {
        let t = match p.theme.as_str() {
            "light" | "dark" | "system" => p.theme.clone(),
            _ => "system".into(),
        };
        self.theme.set(t);
        self.accent.set(if p.accent_color.is_empty() { "#6366f1".into() } else { p.accent_color.clone() });
        self.lang.set(if p.language == "es" { "es".into() } else { "en".into() });
        apply_dom_theme(&self.theme.get_untracked(), &self.accent.get_untracked());
    }

    pub fn refresh_profiles(&self) {
        let profiles_sig = self.profiles;
        spawn_local(async move {
            if let Ok(list) = api::list_profiles().await {
                profiles_sig.set(list);
            }
        });
    }

    pub fn refresh_platforms(&self) {
        let plats_sig = self.platforms;
        spawn_local(async move {
            if let Ok(list) = api::list_platforms().await {
                plats_sig.set(list);
            }
        });
    }

    pub fn switch_profile(&self) {
        api::set_active_profile_session(None, None);
        self.active_profile.set(None);
    }

    pub fn lock_server(&self) {
        api::set_master_token(None);
        api::set_active_profile_session(None, None);
        self.active_profile.set(None);
        self.is_master_auth.set(false);
    }
}

pub fn resolve_effective_theme(theme: &str) -> &'static str {
    match theme {
        "light" => "light",
        "dark" => "dark",
        _ => {
            let prefers_dark = web_sys::window()
                .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
                .map(|mql| mql.matches())
                .unwrap_or(true);
            if prefers_dark { "dark" } else { "light" }
        }
    }
}

pub fn apply_dom_theme(theme: &str, accent: &str) {
    let Some(window) = web_sys::window() else { return };
    let Some(doc) = window.document() else { return };
    let effective = resolve_effective_theme(theme);

    if let Some(root) = doc.document_element() {
        let list = root.class_list();
        let _ = list.remove_2("dark", "light");
        let _ = list.add_1(effective);

        if let Ok(html) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(root) {
            let style = html.style();
            let _ = style.set_property("--accent", accent);
            let _ = style.set_property("--accent-hover", accent_hover_for(accent));
        }
    }
}
