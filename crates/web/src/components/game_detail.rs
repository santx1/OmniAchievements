use crate::api;
use crate::components::ai_modal::AiAchievementModal;
use crate::icons::{CrownIcon, PlusIcon, SparklesIcon};
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::i18n::tr;
use omni_shared::models::{Achievement, Game, RetroSearchResult, SteamGridDbGame, SteamGridItem};
use serde_json::json;

#[component]
pub fn GameDetailModal(
    game_id: String,
    on_close: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let gid_val = StoredValue::new(game_id);

    let game = RwSignal::new(Option::<Game>::None);
    let achievements = RwSignal::new(Vec::<Achievement>::new());
    let loading = RwSignal::new(true);
    let tab = RwSignal::new("achievements".to_string());
    let ach_filter = RwSignal::new("all".to_string());
    let reload_tick = RwSignal::new(0u64);

    // Sub-modals / inline drawers
    let show_ai = RwSignal::new(false);
    let show_add_ach = RwSignal::new(false);
    let show_steam_import = RwSignal::new(false);
    let show_retro = RwSignal::new(false);

    // Custom achievement form
    let new_ach_name = RwSignal::new(String::new());
    let new_ach_desc = RwSignal::new(String::new());

    // Steam import
    let import_app_id = RwSignal::new(String::new());
    let importing_steam = RwSignal::new(false);

    // RetroAchievements
    let ra_query = RwSignal::new(String::new());
    let ra_results = RwSignal::new(Vec::<RetroSearchResult>::new());
    let ra_game_id = RwSignal::new(String::new());
    let syncing_ra = RwSignal::new(false);

    // Overview edit fields
    let edit_title = RwSignal::new(String::new());
    let edit_platform = RwSignal::new(String::new());
    let edit_status = RwSignal::new("unplayed".to_string());
    let edit_playtime = RwSignal::new("0".to_string());
    let edit_rating = RwSignal::new("0".to_string());
    let edit_notes = RwSignal::new(String::new());
    let edit_cover = RwSignal::new(String::new());
    let edit_hero = RwSignal::new(String::new());
    let saving = RwSignal::new(false);

    // SteamGridDB Artwork tab
    let art_query = RwSignal::new(String::new());
    let art_games = RwSignal::new(Vec::<SteamGridDbGame>::new());
    let art_grids = RwSignal::new(Vec::<SteamGridItem>::new());
    let art_heroes = RwSignal::new(Vec::<SteamGridItem>::new());
    let art_loading = RwSignal::new(false);

    Effect::new(move |_| {
        let _ = reload_tick.get();
        let gid = gid_val.get_value();
        loading.set(true);
        spawn_local(async move {
            match api::get_game_detail(&gid).await {
                Ok((g, achs)) => {
                    edit_title.set(g.title.clone());
                    edit_platform.set(g.platform.clone());
                    edit_status.set(g.status.clone());
                    edit_playtime.set(g.playtime_minutes.to_string());
                    edit_rating.set(format!("{}", g.user_rating));
                    edit_notes.set(g.notes.clone());
                    edit_cover.set(g.cover_image.clone());
                    edit_hero.set(g.hero_image.clone());
                    art_query.set(g.title.clone());
                    ra_query.set(g.title.clone());
                    game.set(Some(g));
                    achievements.set(achs);
                }
                Err(e) => ctx.notify(e, true),
            }
            loading.set(false);
        });
    });

    let on_add_ach = Callback::new(move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let name = new_ach_name.get_untracked();
        if name.trim().is_empty() {
            return;
        }
        let desc = new_ach_desc.get_untracked();
        let gid = gid_val.get_value();
        spawn_local(async move {
            let body = json!({ "display_name": name.trim(), "description": desc.trim() });
            match api::create_achievement(&gid, &body).await {
                Ok(_) => {
                    new_ach_name.set(String::new());
                    new_ach_desc.set(String::new());
                    show_add_ach.set(false);
                    reload_tick.update(|v| *v += 1);
                    ctx.bump_library();
                    ctx.notify("Achievement added!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    });

    let on_import_steam = Callback::new(move |_: ()| {
        let app_id = import_app_id.get_untracked();
        if app_id.trim().is_empty() {
            ctx.notify("Enter a numeric Steam AppID", true);
            return;
        }
        importing_steam.set(true);
        let gid = gid_val.get_value();
        spawn_local(async move {
            match api::import_steam_to_game(&gid, app_id.trim()).await {
                Ok(msg) => {
                    show_steam_import.set(false);
                    reload_tick.update(|v| *v += 1);
                    ctx.bump_library();
                    ctx.notify(msg, false);
                }
                Err(e) => ctx.notify(e, true),
            }
            importing_steam.set(false);
        });
    });

    let on_search_ra = Callback::new(move |_: ()| {
        let q = ra_query.get_untracked();
        if q.trim().is_empty() {
            return;
        }
        spawn_local(async move {
            match api::search_retro(&q).await {
                Ok(res) => ra_results.set(res.into_iter().take(8).collect()),
                Err(e) => ctx.notify(e, true),
            }
        });
    });

    let on_sync_ra = Callback::new(move |target_ra_id: String| {
        if target_ra_id.trim().is_empty() {
            return;
        }
        syncing_ra.set(true);
        let gid = gid_val.get_value();
        spawn_local(async move {
            match api::sync_retro(&gid, target_ra_id.trim()).await {
                Ok(msg) => {
                    show_retro.set(false);
                    reload_tick.update(|v| *v += 1);
                    ctx.bump_library();
                    ctx.notify(msg, false);
                }
                Err(e) => ctx.notify(e, true),
            }
            syncing_ra.set(false);
        });
    });

    let on_export_pack = Callback::new(move |_: ()| {
        let gid = gid_val.get_value();
        let gtitle = game.get_untracked().map(|g| g.title).unwrap_or_else(|| "game".into());
        spawn_local(async move {
            match api::export_ai_pack_json(&gid).await {
                Ok(raw) => {
                    let safe = gtitle.replace(|c: char| !c.is_ascii_alphanumeric(), "_");
                    api::trigger_json_download(&format!("{safe}.omniachievements.json"), &raw);
                    ctx.notify("Exported .omniachievements.json!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    });

    let on_save_overview = Callback::new(move |_: ()| {
        saving.set(true);
        let gid = gid_val.get_value();
        let body = json!({
            "title": edit_title.get_untracked(),
            "platform": edit_platform.get_untracked(),
            "status": edit_status.get_untracked(),
            "playtime_minutes": edit_playtime.get_untracked().parse::<i64>().unwrap_or(0),
            "user_rating": edit_rating.get_untracked().parse::<f64>().unwrap_or(0.0).clamp(0.0, 10.0),
            "notes": edit_notes.get_untracked(),
            "cover_image": edit_cover.get_untracked(),
            "hero_image": edit_hero.get_untracked(),
        });
        spawn_local(async move {
            match api::update_game(&gid, &body).await {
                Ok(updated) => {
                    game.set(Some(updated));
                    ctx.bump_library();
                    ctx.notify("Game details saved!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
            saving.set(false);
        });
    });

    let do_delete = Callback::new(move |blacklist: bool| {
        let gid = gid_val.get_value();
        spawn_local(async move {
            match api::delete_game(&gid, blacklist).await {
                Ok(_) => {
                    ctx.bump_library();
                    ctx.notify(
                        if blacklist { "Game deleted & blacklisted from future Steam syncs" } else { "Game deleted" },
                        false,
                    );
                    on_close.run(());
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    });

    let on_search_sgdb = Callback::new(move |_: ()| {
        let q = art_query.get_untracked();
        if q.trim().is_empty() {
            return;
        }
        art_loading.set(true);
        spawn_local(async move {
            match api::search_sgdb(&q).await {
                Ok(res) => art_games.set(res.into_iter().take(8).collect()),
                Err(e) => ctx.notify(e, true),
            }
            art_loading.set(false);
        });
    });

    let load_sgdb_assets = Callback::new(move |sgdb_id: i64| {
        art_loading.set(true);
        spawn_local(async move {
            let (g_res, h_res) = (api::get_sgdb_grids(sgdb_id).await, api::get_sgdb_heroes(sgdb_id).await);
            if let Ok(grids) = g_res { art_grids.set(grids.into_iter().take(12).collect()); }
            if let Ok(heroes) = h_res { art_heroes.set(heroes.into_iter().take(8).collect()); }
            art_loading.set(false);
        });
    });

    let apply_artwork = Callback::new(move |(is_hero, url): (bool, String)| {
        let gid = gid_val.get_value();
        if is_hero { edit_hero.set(url.clone()); } else { edit_cover.set(url.clone()); }
        let body = if is_hero { json!({ "hero_image": url }) } else { json!({ "cover_image": url }) };
        spawn_local(async move {
            match api::update_game(&gid, &body).await {
                Ok(updated) => {
                    game.set(Some(updated));
                    ctx.bump_library();
                    ctx.notify("Artwork updated!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    });

    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div class="modal modal-lg" on:click=move |ev| ev.stop_propagation()>
                {move || {
                    if loading.get() && game.get().is_none() {
                        return view! {
                            <div class="modal-body" style="padding: 3rem; display: flex; justify-content: center;">
                                <div class="spinner"></div>
                            </div>
                        }.into_any();
                    }

                    let Some(g) = game.get() else {
                        return view! { <div class="modal-body">"Game not found"</div> }.into_any();
                    };

                    let hero_bg = if !g.hero_image.is_empty() {
                        format!("background-image: url('{}');", g.hero_image)
                    } else if !g.banner_image.is_empty() {
                        format!("background-image: url('{}');", g.banner_image)
                    } else {
                        String::new()
                    };
                    let is_100 = g.status == "completed_100";
                    let pct = if g.total_achievements > 0 {
                        ((g.unlocked_achievements as f64 / g.total_achievements as f64) * 100.0).round() as i64
                    } else {
                        0
                    };
                    let hours = ((g.playtime_minutes as f64 / 60.0) * 10.0).round() / 10.0;
                    let is_steam = g.platform == "steam";
                    let g_title_for_ai = StoredValue::new(g.title.clone());
                    let g_plat_for_ai = StoredValue::new(g.platform.clone());

                    view! {
                        <>
                            <div class="hero-header" style=hero_bg>
                                <button
                                    class="btn btn-sm"
                                    style="position: absolute; top: 0.85rem; right: 0.85rem; z-index: 3; background: rgba(11,15,25,0.75); color: #fff;"
                                    on:click=move |_| on_close.run(())
                                >"✕"</button>
                                <div class="hero-content">
                                    {(!g.cover_image.is_empty()).then(|| view! {
                                        <img src=g.cover_image.clone() class="hero-thumb"/>
                                    })}
                                    <div style="flex: 1; min-width: 0;">
                                        <div class="flex items-center gap-2 flex-wrap">
                                            <span class="badge">{g.platform.to_uppercase()}</span>
                                            {is_100.then(|| view! {
                                                <span class="badge badge-gold"><CrownIcon size=11/> "100% Completed"</span>
                                            })}
                                            <span class="badge">{format!("{hours} hrs")}</span>
                                        </div>
                                        <h2 class="page-title mt-1" style="font-size: 1.45rem; color: #fff;">{g.title.clone()}</h2>
                                        <div class="flex items-center gap-2 mt-1">
                                            <div class="progress-track" style="max-width: 240px;">
                                                <div class=if is_100 { "progress-fill gold" } else { "progress-fill" } style=format!("width: {pct}%;")></div>
                                            </div>
                                            <span class="text-xs font-bold">{format!("{}/{} ({pct}%)", g.unlocked_achievements, g.total_achievements)}</span>
                                        </div>
                                    </div>
                                </div>
                            </div>

                            // Tabs
                            <div class="flex gap-1" style="padding: 0.75rem 1.35rem 0; border-bottom: 1px solid var(--border);">
                                {[
                                    ("achievements", "detail.achievements"),
                                    ("overview", "detail.overview"),
                                    ("artwork", "detail.artwork"),
                                ].into_iter().map(|(t_id, t_key)| {
                                    view! {
                                        <button
                                            class=move || if tab.get() == t_id { "btn btn-primary btn-sm" } else { "btn btn-ghost btn-sm" }
                                            style="border-bottom-left-radius: 0; border-bottom-right-radius: 0;"
                                            on:click=move |_| tab.set(t_id.to_string())
                                        >
                                            {move || tr(&ctx.lang.get(), t_key)}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>

                            <div class="modal-body">
                                {move || (tab.get() == "achievements").then(|| {
                                    let lang = ctx.lang.get();
                                    let all_achs = achievements.get();
                                    let f = ach_filter.get();
                                    let filtered: Vec<Achievement> = all_achs.iter().cloned().filter(|a| match f.as_str() {
                                        "unlocked" => a.is_unlocked == 1,
                                        "locked" => a.is_unlocked == 0,
                                        _ => true,
                                    }).collect();

                                    view! {
                                        <div>
                                            <div class="flex flex-wrap justify-between items-center gap-2 mb-2">
                                                <div class="flex gap-1">
                                                    <button class=move || if ach_filter.get() == "all" { "pill active" } else { "pill" } on:click=move |_| ach_filter.set("all".into())>{format!("All ({})", all_achs.len())}</button>
                                                    <button class=move || if ach_filter.get() == "unlocked" { "pill active" } else { "pill" } on:click=move |_| ach_filter.set("unlocked".into())>"Unlocked"</button>
                                                    <button class=move || if ach_filter.get() == "locked" { "pill active" } else { "pill" } on:click=move |_| ach_filter.set("locked".into())>"Locked"</button>
                                                </div>
                                                <div class="flex flex-wrap gap-1">
                                                    <button class="btn btn-primary btn-xs" on:click=move |_| show_ai.set(true)>
                                                        <SparklesIcon size=13/> "AI Architect"
                                                    </button>
                                                    <button class="btn btn-xs" on:click=move |_| show_add_ach.update(|v| *v = !*v)>
                                                        <PlusIcon size=13/> "Add"
                                                    </button>
                                                    <button class="btn btn-xs" on:click=move |_| show_steam_import.update(|v| *v = !*v)>"Steam Schema"</button>
                                                    <button class="btn btn-xs" on:click=move |_| show_retro.update(|v| *v = !*v)>"RetroAchievements"</button>
                                                    <button class="btn btn-xs" on:click=move |_| on_export_pack.run(())>"Export JSON"</button>
                                                </div>
                                            </div>

                                            {move || show_add_ach.get().then(|| view! {
                                                <form class="panel mb-2" on:submit=move |ev| on_add_ach.run(ev)>
                                                    <div class="two-col" style="margin-bottom: 0.5rem;">
                                                        <input class="input" placeholder="Achievement title" prop:value=move || new_ach_name.get() on:input=move |ev| new_ach_name.set(event_target_value(&ev))/>
                                                        <input class="input" placeholder="How to unlock..." prop:value=move || new_ach_desc.get() on:input=move |ev| new_ach_desc.set(event_target_value(&ev))/>
                                                    </div>
                                                    <button type="submit" class="btn btn-primary btn-sm">"Create Achievement"</button>
                                                </form>
                                            })}

                                            {move || show_steam_import.get().then(|| view! {
                                                <div class="panel mb-2">
                                                    <label class="label">"Import Official Steam Schema by AppID"</label>
                                                    <div class="flex gap-2">
                                                        <input class="input" placeholder="e.g. 1245620 (Elden Ring)" prop:value=move || import_app_id.get() on:input=move |ev| import_app_id.set(event_target_value(&ev))/>
                                                        <button class="btn btn-primary btn-sm" disabled=move || importing_steam.get() on:click=move |_| on_import_steam.run(())>
                                                            {move || if importing_steam.get() { "Importing..." } else { "Import" }}
                                                        </button>
                                                    </div>
                                                </div>
                                            })}

                                            {move || show_retro.get().then(|| view! {
                                                <div class="panel mb-2">
                                                    <label class="label">"Sync RetroAchievements"</label>
                                                    <div class="flex gap-2 mb-2">
                                                        <input class="input" placeholder="Search title on RetroAchievements..." prop:value=move || ra_query.get() on:input=move |ev| ra_query.set(event_target_value(&ev))/>
                                                        <button class="btn btn-sm" on:click=move |_| on_search_ra.run(())>"Search"</button>
                                                    </div>
                                                    <div class="flex gap-2 mb-2">
                                                        <input class="input" placeholder="Or enter RA Game ID directly" prop:value=move || ra_game_id.get() on:input=move |ev| ra_game_id.set(event_target_value(&ev))/>
                                                        <button class="btn btn-primary btn-sm" disabled=move || syncing_ra.get() on:click=move |_| on_sync_ra.run(ra_game_id.get_untracked())>
                                                            {move || if syncing_ra.get() { "Syncing..." } else { "Sync ID" }}
                                                        </button>
                                                    </div>
                                                    {move || (!ra_results.get().is_empty()).then(|| view! {
                                                        <div class="flex flex-wrap gap-1">
                                                            {ra_results.get().into_iter().map(|r| {
                                                                let rid = r.id.to_string();
                                                                view! {
                                                                    <button class="pill" on:click=move |_| on_sync_ra.run(rid.clone())>
                                                                        {format!("{} ({})", r.title, r.console)}
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    })}
                                                </div>
                                            })}

                                            {if filtered.is_empty() {
                                                view! {
                                                    <div class="empty-state" style="padding: 2rem;">
                                                        <p>"No achievements yet. Use AI Architect, Steam Schema, RetroAchievements, or Add Custom!"</p>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="ach-list">
                                                        {filtered.into_iter().map(|a| {
                                                            let aid = a.id.clone();
                                                            let aid_del = a.id.clone();
                                                            let unlocked = a.is_unlocked == 1;
                                                            let icon = if unlocked {
                                                                if !a.icon_unlocked.is_empty() { a.icon_unlocked.clone() } else { a.icon_locked.clone() }
                                                            } else {
                                                                if !a.icon_locked.is_empty() { a.icon_locked.clone() } else { a.icon_unlocked.clone() }
                                                            };
                                                            let name = a.localized_name(&lang).to_string();
                                                            let name_for_pop = name.clone();
                                                            let icon_for_pop = if !a.icon_unlocked.is_empty() { a.icon_unlocked.clone() } else { icon.clone() };
                                                            let desc = a.localized_description(&lang).to_string();
                                                            let unlocked_at = a.unlocked_at.clone();

                                                            view! {
                                                                <div class=if unlocked { "ach-row unlocked" } else { "ach-row" }>
                                                                    {(!icon.is_empty()).then(|| view! {
                                                                        <img src=icon class=if unlocked { "ach-icon" } else { "ach-icon locked" }/>
                                                                    })}
                                                                    <div class="ach-info">
                                                                        <div class="ach-title">{name}</div>
                                                                        <div class="ach-desc">{desc}</div>
                                                                        {(unlocked && !unlocked_at.is_empty()).then(|| view! {
                                                                            <div class="text-xs text-muted mt-1">{format!("✓ {}", &unlocked_at[..unlocked_at.len().min(10)])}</div>
                                                                        })}
                                                                    </div>
                                                                    <div class="flex gap-1">
                                                                        <button
                                                                            class=if unlocked { "btn btn-gold btn-xs" } else { "btn btn-primary btn-xs" }
                                                                            on:click=move |_| {
                                                                                let id = aid.clone();
                                                                                let next = !unlocked;
                                                                                let ach_title = name_for_pop.clone();
                                                                                let ach_icon = icon_for_pop.clone();
                                                                                let g_title = g_title_for_ai.get_value();
                                                                                let cur_game = game.get_untracked();
                                                                                spawn_local(async move {
                                                                                    if api::toggle_achievement(&id, next).await.is_ok() {
                                                                                        if next {
                                                                                            let reached_100 = cur_game
                                                                                                .map(|cg| cg.total_achievements > 0 && cg.unlocked_achievements + 1 >= cg.total_achievements)
                                                                                                .unwrap_or(false);
                                                                                            ctx.trigger_trophy_unlock(ach_title, g_title, ach_icon, reached_100);
                                                                                        }
                                                                                        reload_tick.update(|v| *v += 1);
                                                                                        ctx.bump_library();
                                                                                    }
                                                                                });
                                                                            }
                                                                        >
                                                                            {if unlocked { "✓ Unlocked" } else { "Unlock" }}
                                                                        </button>
                                                                        <button
                                                                            class="btn btn-ghost btn-xs text-muted"
                                                                            title="Delete achievement"
                                                                            on:click=move |_| {
                                                                                let id = aid_del.clone();
                                                                                spawn_local(async move {
                                                                                    if api::delete_achievement(&id).await.is_ok() {
                                                                                        reload_tick.update(|v| *v += 1);
                                                                                        ctx.bump_library();
                                                                                    }
                                                                                });
                                                                            }
                                                                        >"🗑"</button>
                                                                    </div>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    }
                                })}

                                {move || (tab.get() == "overview").then(|| view! {
                                    <div>
                                        <div class="two-col" style="margin-bottom: 0;">
                                            <div class="field">
                                                <label class="label">"Title"</label>
                                                <input class="input" prop:value=move || edit_title.get() on:input=move |ev| edit_title.set(event_target_value(&ev))/>
                                            </div>
                                            <div class="field">
                                                <label class="label">"Platform"</label>
                                                <select class="select" prop:value=move || edit_platform.get() on:change=move |ev| edit_platform.set(event_target_value(&ev))>
                                                    <For
                                                        each=move || ctx.platforms.get()
                                                        key=|p| p.id.clone()
                                                        children=|p| view! { <option value=p.id>{p.name}</option> }
                                                    />
                                                </select>
                                            </div>
                                        </div>

                                        <div class="two-col" style="margin-bottom: 0;">
                                            <div class="field">
                                                <label class="label">{tr(&ctx.lang.get(), "detail.status")}</label>
                                                <select class="select" prop:value=move || edit_status.get() on:change=move |ev| edit_status.set(event_target_value(&ev))>
                                                    <option value="unplayed">"Backlog (Unplayed)"</option>
                                                    <option value="playing">"Playing"</option>
                                                    <option value="finished">"Finished"</option>
                                                    <option value="completed_100">"100% Completed"</option>
                                                </select>
                                            </div>
                                            <div class="field">
                                                <label class="label">{tr(&ctx.lang.get(), "detail.playtime")}</label>
                                                <input class="input" type="number" min="0" prop:value=move || edit_playtime.get() on:input=move |ev| edit_playtime.set(event_target_value(&ev))/>
                                            </div>
                                        </div>

                                        <div class="field">
                                            <label class="label">{tr(&ctx.lang.get(), "detail.rating")}</label>
                                            <input class="input" type="number" step="0.5" min="0" max="10" prop:value=move || edit_rating.get() on:input=move |ev| edit_rating.set(event_target_value(&ev))/>
                                        </div>

                                        <div class="field">
                                            <label class="label">{tr(&ctx.lang.get(), "detail.notes")}</label>
                                            <textarea class="textarea" prop:value=move || edit_notes.get() on:input=move |ev| edit_notes.set(event_target_value(&ev))/>
                                        </div>

                                        <div class="flex flex-wrap justify-between gap-2 mt-2">
                                            <div class="flex gap-2">
                                                <button class="btn btn-danger btn-sm" on:click=move |_| do_delete.run(false)>
                                                    {tr(&ctx.lang.get(), "detail.delete_game")}
                                                </button>
                                                {is_steam.then(|| view! {
                                                    <button class="btn btn-danger btn-sm" on:click=move |_| do_delete.run(true)>
                                                        {tr(&ctx.lang.get(), "detail.delete_blacklist")}
                                                    </button>
                                                })}
                                            </div>
                                            <button class="btn btn-primary" disabled=move || saving.get() on:click=move |_| on_save_overview.run(())>
                                                {move || if saving.get() { "Saving..." } else { "Save Details" }}
                                            </button>
                                        </div>
                                    </div>
                                })}

                                {move || (tab.get() == "artwork").then(|| view! {
                                    <div>
                                        <div class="two-col" style="margin-bottom: 0.75rem;">
                                            <div class="field">
                                                <label class="label">"Custom Cover URL (600x900)"</label>
                                                <input class="input" prop:value=move || edit_cover.get() on:input=move |ev| edit_cover.set(event_target_value(&ev))/>
                                            </div>
                                            <div class="field">
                                                <label class="label">"Custom Hero Banner URL (1920x620)"</label>
                                                <input class="input" prop:value=move || edit_hero.get() on:input=move |ev| edit_hero.set(event_target_value(&ev))/>
                                            </div>
                                        </div>
                                        <button class="btn btn-primary btn-sm mb-2" on:click=move |_| on_save_overview.run(())>"Save Custom URLs"</button>

                                        <div class="panel mt-2">
                                            <label class="label">"Search SteamGridDB Artwork"</label>
                                            <div class="flex gap-2">
                                                <input class="input" prop:value=move || art_query.get() on:input=move |ev| art_query.set(event_target_value(&ev))/>
                                                <button class="btn btn-primary btn-sm" disabled=move || art_loading.get() on:click=move |_| on_search_sgdb.run(())>
                                                    {move || if art_loading.get() { "..." } else { "Search" }}
                                                </button>
                                            </div>

                                            {move || (!art_games.get().is_empty()).then(|| view! {
                                                <div class="flex flex-wrap gap-1 mt-2">
                                                    {art_games.get().into_iter().map(|ag| {
                                                        let id = ag.id;
                                                        view! { <button class="pill" on:click=move |_| load_sgdb_assets.run(id)>{ag.name}</button> }
                                                    }).collect_view()}
                                                </div>
                                            })}

                                            {move || (!art_grids.get().is_empty()).then(|| view! {
                                                <div class="mt-3">
                                                    <div class="label">"Vertical Covers (Click to Apply)"</div>
                                                    <div class="artwork-grid">
                                                        {art_grids.get().into_iter().map(|item| {
                                                            let u = item.url.clone();
                                                            let thumb = if !item.thumb.is_empty() { item.thumb } else { item.url };
                                                            view! {
                                                                <button class="artwork-tile" style="aspect-ratio: 2/3;" on:click=move |_| apply_artwork.run((false, u.clone()))>
                                                                    <img src=thumb loading="lazy"/>
                                                                </button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            })}

                                            {move || (!art_heroes.get().is_empty()).then(|| view! {
                                                <div class="mt-3">
                                                    <div class="label">"Hero Wide Banners (Click to Apply)"</div>
                                                    <div class="artwork-grid wide">
                                                        {art_heroes.get().into_iter().map(|item| {
                                                            let u = item.url.clone();
                                                            let thumb = if !item.thumb.is_empty() { item.thumb } else { item.url };
                                                            view! {
                                                                <button class="artwork-tile" style="aspect-ratio: 1920/620;" on:click=move |_| apply_artwork.run((true, u.clone()))>
                                                                    <img src=thumb loading="lazy"/>
                                                                </button>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                </div>
                                            })}
                                        </div>
                                    </div>
                                })}
                            </div>

                            {move || show_ai.get().then(|| view! {
                                <AiAchievementModal
                                    game_id=gid_val.get_value()
                                    game_title=g_title_for_ai.get_value()
                                    platform=g_plat_for_ai.get_value()
                                    on_close=Callback::new(move |_| show_ai.set(false))
                                    on_applied=Callback::new(move |_| reload_tick.update(|v| *v += 1))
                                />
                            })}
                        </>
                    }.into_any()
                }}
            </div>
        </div>
    }
}
