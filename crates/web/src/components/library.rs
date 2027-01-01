use crate::api;
use crate::components::game_detail::GameDetailModal;
use crate::icons::{CrownIcon, GamepadIcon, PlusIcon, RefreshIcon, SearchIcon};
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::badges::resolve_avatar_url;
use omni_shared::i18n::tr;
use omni_shared::models::Game;

#[component]
pub fn LibraryView(
    on_open_add_game: Callback<()>,
    on_open_steam_sync: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    let games = RwSignal::new(Vec::<Game>::new());
    let loading = RwSignal::new(true);
    let selected_platform = RwSignal::new("all".to_string());
    let selected_status = RwSignal::new("all".to_string());
    let search_query = RwSignal::new(String::new());
    let sort_by = RwSignal::new("last_played".to_string());
    let active_game_id = RwSignal::new(Option::<String>::None);

    // Reactively reload games when filters, sort, or library_version change
    Effect::new(move |_| {
        let p = selected_platform.get();
        let st = selected_status.get();
        let q = search_query.get();
        let s = sort_by.get();
        let _ver = ctx.library_version.get();

        loading.set(true);
        spawn_local(async move {
            match api::list_games(&p, &st, &q, &s).await {
                Ok(list) => games.set(list),
                Err(e) => ctx.notify(e, true),
            }
            loading.set(false);
        });
    });

    let platform_meta = move |pid: &str| -> (String, String) {
        let list = ctx.platforms.get();
        if let Some(found) = list.iter().find(|p| p.id == pid) {
            return (found.name.clone(), found.color.clone());
        }
        (pid.to_uppercase(), "#64748b".to_string())
    };

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">{move || tr(&ctx.lang.get(), "library.title")}</h1>
                    <p class="page-subtitle">{move || tr(&ctx.lang.get(), "library.subtitle")}</p>
                </div>
                <div class="flex gap-2">
                    <button class="btn btn-sm" on:click=move |_| on_open_steam_sync.run(())>
                        <RefreshIcon size=14/>
                        <span>{move || tr(&ctx.lang.get(), "nav.sync_steam")}</span>
                    </button>
                    <button class="btn btn-primary btn-sm" on:click=move |_| on_open_add_game.run(())>
                        <PlusIcon size=14/>
                        <span>{move || tr(&ctx.lang.get(), "nav.add_game")}</span>
                    </button>
                </div>
            </div>

            // Gaming Showcase Summary Banner
            {move || {
                let list = games.get();
                let total_games = list.len();
                let completed_100 = list.iter().filter(|g| g.status == "completed_100").count();
                let unlocked: i64 = list.iter().map(|g| g.unlocked_achievements).sum();
                let available: i64 = list.iter().map(|g| g.total_achievements).sum();
                let pct = if available > 0 { ((unlocked as f64 / available as f64) * 100.0).round() as i64 } else { 0 };
                let dash_total = 150.8_f64;
                let dash_offset = dash_total * (1.0 - (pct as f64 / 100.0));
                let prof = ctx.active_profile.get();
                let pname = prof.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| "Player".into());
                let avatar = prof.as_ref().map(|p| resolve_avatar_url(&p.avatar)).unwrap_or_default();

                view! {
                    <div class="summary-banner">
                        <div class="summary-left">
                            {(!avatar.is_empty()).then(|| view! { <img src=avatar class="summary-avatar" alt=pname.clone()/> })}
                            <div>
                                <div class="flex items-center gap-2 flex-wrap">
                                    <span class="font-bold" style="font-size: 1.08rem;">{pname}</span>
                                    {(completed_100 > 0).then(|| view! {
                                        <span class="badge badge-gold">
                                            <CrownIcon size=11/> {format!("{completed_100} × 100%")}
                                        </span>
                                    })}
                                </div>
                                <div class="summary-stats">
                                    <span>{format!("🎮 {total_games} {}", tr(&ctx.lang.get(), "common.all"))}</span>
                                    <span>{format!("🏆 {unlocked} / {available}")}</span>
                                </div>
                            </div>
                        </div>

                        <div class="ring-wrap" style="width: 58px; height: 58px;">
                            <svg width="58" height="58" viewBox="0 0 58 58" style="transform: rotate(-90deg);">
                                <circle cx="29" cy="29" r="24" fill="none" stroke="rgba(148,163,184,0.2)" stroke-width="5"/>
                                <circle
                                    cx="29" cy="29" r="24" fill="none"
                                    stroke=if pct == 100 { "#eab308" } else { "var(--accent)" }
                                    stroke-width="5" stroke-linecap="round"
                                    stroke-dasharray=format!("{dash_total}")
                                    stroke-dashoffset=format!("{dash_offset}")
                                />
                            </svg>
                            <div class="ring-label">{format!("{pct}%")}</div>
                        </div>
                    </div>
                }
            }}

            // Search & Sort Toolbar
            <div class="toolbar">
                <div class="search-wrap">
                    <span class="search-icon"><SearchIcon size=16/></span>
                    <input
                        class="input"
                        type="search"
                        placeholder=move || tr(&ctx.lang.get(), "library.search")
                        prop:value=move || search_query.get()
                        on:input=move |ev| search_query.set(event_target_value(&ev))
                    />
                </div>
                <select
                    class="select"
                    style="width: auto; min-width: 175px;"
                    prop:value=move || sort_by.get()
                    on:change=move |ev| sort_by.set(event_target_value(&ev))
                >
                    <option value="last_played">{move || tr(&ctx.lang.get(), "library.sort_recent")}</option>
                    <option value="title_asc">{move || tr(&ctx.lang.get(), "library.sort_title")}</option>
                    <option value="completion_desc">{move || tr(&ctx.lang.get(), "library.sort_completion")}</option>
                    <option value="playtime_desc">{move || tr(&ctx.lang.get(), "library.sort_playtime")}</option>
                    <option value="rating_desc">"Highest Rated"</option>
                </select>
            </div>

            // Platform Filter Pills
            <div class="pill-bar">
                <button
                    class=move || if selected_platform.get() == "all" { "pill active" } else { "pill" }
                    on:click=move |_| selected_platform.set("all".into())
                >
                    {move || tr(&ctx.lang.get(), "library.all_platforms")}
                </button>
                <For
                    each=move || ctx.platforms.get()
                    key=|p| p.id.clone()
                    children=move |plat| {
                        let pid = plat.id.clone();
                        let pid_click = plat.id.clone();
                        let color = plat.color.clone();
                        let name = plat.name.clone();
                        view! {
                            <button
                                class=move || if selected_platform.get() == pid { "pill active" } else { "pill" }
                                on:click=move |_| selected_platform.set(pid_click.clone())
                            >
                                <span class="dot" style=format!("background: {color};")></span>
                                <span>{name}</span>
                            </button>
                        }
                    }
                />
            </div>

            // Status Tabs
            <div class="pill-bar">
                {[
                    ("all", "library.status_all"),
                    ("unplayed", "library.status_unplayed"),
                    ("playing", "library.status_playing"),
                    ("finished", "library.status_finished"),
                    ("completed_100", "library.status_100"),
                ].into_iter().map(|(val, label_key)| {
                    view! {
                        <button
                            class=move || if selected_status.get() == val { "pill active" } else { "pill" }
                            on:click=move |_| selected_status.set(val.to_string())
                        >
                            {move || tr(&ctx.lang.get(), label_key)}
                        </button>
                    }
                }).collect_view()}
            </div>

            // Game Grid
            {move || {
                if loading.get() && games.get().is_empty() {
                    view! {
                        <div class="empty-state flex items-center justify-between" style="justify-content: center; flex-direction: column; gap: 0.75rem;">
                            <div class="spinner"></div>
                            <p>{tr(&ctx.lang.get(), "common.loading")}</p>
                        </div>
                    }.into_any()
                } else if games.get().is_empty() {
                    view! {
                        <div class="empty-state">
                            <GamepadIcon size=36/>
                            <h3 class="font-bold mt-2">{tr(&ctx.lang.get(), "library.empty")}</h3>
                            <p class="text-sm mt-1">{tr(&ctx.lang.get(), "library.empty_sub")}</p>
                            <div class="flex gap-2 mt-3" style="justify-content: center;">
                                <button class="btn btn-primary btn-sm" on:click=move |_| on_open_add_game.run(())>
                                    <PlusIcon size=14/> "Add Game"
                                </button>
                                <button class="btn btn-sm" on:click=move |_| on_open_steam_sync.run(())>
                                    <RefreshIcon size=14/> "Sync Steam"
                                </button>
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="game-grid">
                            <For
                                each=move || games.get()
                                key=|g| format!("{}-{}", g.id, g.updated_at)
                                children=move |game: Game| {
                                    let gid = game.id.clone();
                                    let is_100 = game.status == "completed_100";
                                    let pct = if game.total_achievements > 0 {
                                        ((game.unlocked_achievements as f64 / game.total_achievements as f64) * 100.0).round() as i64
                                    } else {
                                        0
                                    };
                                    let hours = ((game.playtime_minutes as f64 / 60.0) * 10.0).round() / 10.0;
                                    let (plat_name, plat_color) = platform_meta(&game.platform);
                                    let cover = game.cover_image.clone();
                                    let title = game.title.clone();
                                    let shared = game.is_family_shared == 1;
                                    let total_ach = game.total_achievements;
                                    let unlocked_ach = game.unlocked_achievements;

                                    view! {
                                        <div
                                            class=if is_100 { "game-card is-100" } else { "game-card" }
                                            on:click=move |_| active_game_id.set(Some(gid.clone()))
                                        >
                                            <div class="cover-box">
                                                {if !cover.is_empty() {
                                                    view! { <img src=cover alt=title.clone() loading="lazy"/> }.into_any()
                                                } else {
                                                    view! {
                                                        <div class="cover-placeholder">
                                                            <GamepadIcon size=28/>
                                                            <span>{title.clone()}</span>
                                                        </div>
                                                    }.into_any()
                                                }}

                                                <div class="card-badges-top">
                                                    <span class="badge">
                                                        <span class="dot" style=format!("background: {plat_color};")></span>
                                                        {plat_name}
                                                    </span>
                                                    <div class="flex gap-1">
                                                        {shared.then(|| view! {
                                                            <span class="badge badge-shared">"Shared"</span>
                                                        })}
                                                        {is_100.then(|| view! {
                                                            <span class="badge badge-gold">
                                                                <CrownIcon size=11/> "100%"
                                                            </span>
                                                        })}
                                                    </div>
                                                </div>
                                            </div>

                                            <div class="card-body">
                                                <div class="card-title">{title}</div>
                                                <div class="card-meta">
                                                    <span>{format!("{hours} hrs")}</span>
                                                    <span>{if total_ach > 0 { format!("{unlocked_ach}/{total_ach} ({pct}%)") } else { "—".into() }}</span>
                                                </div>
                                                {if total_ach > 0 {
                                                    view! {
                                                        <div class="progress-track">
                                                            <div
                                                                class=if is_100 { "progress-fill gold" } else { "progress-fill" }
                                                                style=format!("width: {pct}%;")
                                                            ></div>
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    view! { <div></div> }.into_any()
                                                }}
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    }.into_any()
                }
            }}

            // Game Detail Modal
            {move || active_game_id.get().map(|gid| view! {
                <GameDetailModal
                    game_id=gid
                    on_close=Callback::new(move |_| active_game_id.set(None))
                />
            })}
        </div>
    }
}
