mod api;
mod components;
mod icons;
mod state;

use components::add_game::AddGameModal;
use components::layout::{BottomTabBar, Navbar, Sidebar};
use components::library::LibraryView;
use components::master_gate::MasterPasswordGate;
use components::profile_selector::ProfileSelector;
use components::settings::SettingsView;
use components::stats::StatisticsView;
use components::steam_sync::SteamSyncModal;
use leptos::prelude::*;
use leptos::task::spawn_local;
use state::{apply_dom_theme, ActiveTab, AppCtx};

#[component]
fn App() -> impl IntoView {
    let ctx = AppCtx::new();
    provide_context(ctx);

    let show_add_game = RwSignal::new(false);
    let show_steam_sync = RwSignal::new(false);

    // Bootstrap session from LocalStorage on startup
    Effect::new(move |_| {
        apply_dom_theme("system", "#6366f1");
        spawn_local(async move {
            let authed = api::check_auth_status().await;
            ctx.is_master_auth.set(authed);
            if authed {
                if let Ok(profiles) = api::list_profiles().await {
                    ctx.profiles.set(profiles.clone());
                    if let Some(saved_pid) = api::get_profile_id() {
                        if let Some(found) = profiles.into_iter().find(|p| p.id == saved_pid) {
                            ctx.apply_profile_preferences(&found);
                            ctx.active_profile.set(Some(found));
                            ctx.refresh_platforms();
                        }
                    }
                }
            }
            ctx.is_loading.set(false);
        });
    });

    view! {
        <>
            {move || {
                if ctx.is_loading.get() {
                    view! {
                        <div class="center-screen" style="flex-direction: column; gap: 1rem;">
                            <div class="spinner"></div>
                            <p class="text-xs text-muted" style="letter-spacing: 0.12em; text-transform: uppercase;">"Loading OmniAchievements..."</p>
                        </div>
                    }.into_any()
                } else if !ctx.is_master_auth.get() {
                    view! { <MasterPasswordGate/> }.into_any()
                } else if ctx.active_profile.get().is_none() {
                    view! { <ProfileSelector/> }.into_any()
                } else {
                    view! {
                        <div class="app-shell">
                            <Navbar
                                on_open_add_game=Callback::new(move |_| show_add_game.set(true))
                                on_open_steam_sync=Callback::new(move |_| show_steam_sync.set(true))
                            />

                            <div class="workspace">
                                <Sidebar
                                    on_open_add_game=Callback::new(move |_| show_add_game.set(true))
                                    on_open_steam_sync=Callback::new(move |_| show_steam_sync.set(true))
                                />

                                <main class="main-content">
                                    {move || match ctx.active_tab.get() {
                                        ActiveTab::Library => view! {
                                            <LibraryView
                                                on_open_add_game=Callback::new(move |_| show_add_game.set(true))
                                                on_open_steam_sync=Callback::new(move |_| show_steam_sync.set(true))
                                            />
                                        }.into_any(),
                                        ActiveTab::Stats => view! { <StatisticsView/> }.into_any(),
                                        ActiveTab::Settings => view! { <SettingsView/> }.into_any(),
                                    }}
                                </main>
                            </div>

                            <BottomTabBar
                                on_open_add_game=Callback::new(move |_| show_add_game.set(true))
                            />

                            {move || show_add_game.get().then(|| view! {
                                <AddGameModal
                                    on_close=Callback::new(move |_| show_add_game.set(false))
                                    on_added=Callback::new(move |_| ctx.active_tab.set(ActiveTab::Library))
                                />
                            })}

                            {move || show_steam_sync.get().then(|| view! {
                                <SteamSyncModal
                                    on_close=Callback::new(move |_| show_steam_sync.set(false))
                                    on_synced=Callback::new(move |_| {})
                                />
                            })}
                        </div>
                    }.into_any()
                }
            }}

            {move || ctx.show_confetti.get().then(|| {
                let colors = ["#facc15", "#6366f1", "#06b6d4", "#10b981", "#f43f5e", "#a855f7"];
                view! {
                    <div class="confetti-layer">
                        {(0..32).map(|i| {
                            let left = (i * 31 + 7) % 98;
                            let delay = (i % 7) as f64 * 0.08;
                            let color = colors[i % colors.len()];
                            view! {
                                <div
                                    class="confetti-piece"
                                    style=format!("left: {left}%; background: {color}; animation-delay: {delay}s;")
                                ></div>
                            }
                        }).collect_view()}
                    </div>
                }
            })}

            {move || ctx.trophy_banner.get().map(|b| {
                let es = ctx.lang.get() == "es";
                let kicker = if b.is_platinum {
                    if es { "¡PLATINO 100% DESBLOQUEADO!" } else { "PLATINUM 100% UNLOCKED!" }
                } else {
                    if es { "LOGRO DESBLOQUEADO" } else { "TROPHY UNLOCKED" }
                };
                view! {
                    <div class=if b.is_platinum { "trophy-banner platinum" } else { "trophy-banner" }>
                        <div class="trophy-banner-badge">
                            {if !b.icon.is_empty() {
                                view! { <img src=b.icon alt="trophy"/> }.into_any()
                            } else {
                                view! { <span>{if b.is_platinum { "👑" } else { "🏆" }}</span> }.into_any()
                            }}
                        </div>
                        <div style="min-width: 0;">
                            <div class="trophy-kicker">{kicker}</div>
                            <div class="font-bold text-sm" style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{b.title}</div>
                            <div class="text-xs text-muted" style="white-space: nowrap; overflow: hidden; text-overflow: ellipsis;">{b.subtitle}</div>
                        </div>
                    </div>
                }
            })}

            {move || ctx.toast.get().map(|(msg, is_err)| view! {
                <div class=if is_err { "toast error" } else { "toast" }>{msg}</div>
            })}
        </>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
}
