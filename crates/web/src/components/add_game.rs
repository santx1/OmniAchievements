use crate::api;
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::models::SteamGridDbGame;
use serde_json::json;

#[component]
pub fn AddGameModal(
    on_close: Callback<()>,
    on_added: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    let title = RwSignal::new(String::new());
    let platform = RwSignal::new("playstation".to_string());
    let status = RwSignal::new("unplayed".to_string());
    let playtime = RwSignal::new("0".to_string());
    let cover_url = RwSignal::new(String::new());
    let hero_url = RwSignal::new(String::new());
    let steam_app_id = RwSignal::new(String::new());
    let submitting = RwSignal::new(false);

    let sgdb_results = RwSignal::new(Vec::<SteamGridDbGame>::new());
    let searching_art = RwSignal::new(false);

    let on_search_art = move |_| {
        let q = title.get_untracked();
        if q.trim().is_empty() {
            ctx.notify("Enter a game title first to search artwork", true);
            return;
        }
        searching_art.set(true);
        spawn_local(async move {
            match api::search_sgdb(&q).await {
                Ok(res) => sgdb_results.set(res.into_iter().take(6).collect()),
                Err(e) => ctx.notify(e, true),
            }
            searching_art.set(false);
        });
    };

    let pick_sgdb_game = move |gid: i64, gname: String| {
        if title.get_untracked().trim().is_empty() {
            title.set(gname);
        }
        sgdb_results.set(Vec::new());
        spawn_local(async move {
            if let Ok(grids) = api::get_sgdb_grids(gid).await {
                if let Some(first) = grids.first() {
                    cover_url.set(first.url.clone());
                }
            }
            if let Ok(heroes) = api::get_sgdb_heroes(gid).await {
                if let Some(first) = heroes.first() {
                    hero_url.set(first.url.clone());
                }
            }
            ctx.notify("Artwork attached!", false);
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        let t = title.get_untracked();
        if t.trim().is_empty() {
            ctx.notify("Game title is required", true);
            return;
        }
        let plat = platform.get_untracked();
        let st = status.get_untracked();
        let mins = playtime.get_untracked().parse::<i64>().unwrap_or(0);
        let cov = cover_url.get_untracked();
        let hero = hero_url.get_untracked();
        let app_id = steam_app_id.get_untracked();

        submitting.set(true);
        spawn_local(async move {
            let initial_achs = if !app_id.trim().is_empty() {
                api::get_steam_schema(app_id.trim()).await.unwrap_or_default()
            } else {
                Vec::new()
            };

            let body = json!({
                "title": t.trim(),
                "platform": plat,
                "status": st,
                "playtime_minutes": mins,
                "cover_image": cov.trim(),
                "hero_image": hero.trim(),
                "external_id": app_id.trim(),
                "initialAchievements": initial_achs
            });

            match api::create_game(&body).await {
                Ok(_) => {
                    ctx.bump_library();
                    ctx.notify("Game added to your library!", false);
                    on_added.run(());
                    on_close.run(());
                }
                Err(e) => ctx.notify(e, true),
            }
            submitting.set(false);
        });
    };

    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div class="modal" on:click=move |ev| ev.stop_propagation()>
                <div class="modal-header">
                    <div>
                        <h2 class="font-bold">"Add Game to Collection"</h2>
                        <p class="text-xs text-muted">"Add titles from console, emulator, or PC with custom or official Steam achievements"</p>
                    </div>
                    <button class="btn btn-ghost btn-sm" on:click=move |_| on_close.run(())>"✕"</button>
                </div>

                <form on:submit=on_submit>
                    <div class="modal-body">
                        <div class="field">
                            <label class="label">"Game Title"</label>
                            <div class="flex gap-2">
                                <input class="input" placeholder="e.g. Bloodborne, Zelda: Tears of the Kingdom"
                                    prop:value=move || title.get()
                                    on:input=move |ev| title.set(event_target_value(&ev))
                                    autofocus
                                />
                                <button type="button" class="btn btn-sm" disabled=move || searching_art.get() on:click=on_search_art>
                                    {move || if searching_art.get() { "..." } else { "Find Art" }}
                                </button>
                            </div>
                        </div>

                        {move || (!sgdb_results.get().is_empty()).then(|| view! {
                            <div class="panel mb-2">
                                <div class="text-xs text-muted mb-2">"Select a match to auto-fill cover & hero artwork:"</div>
                                <div class="flex flex-wrap gap-1">
                                    {sgdb_results.get().into_iter().map(|g| {
                                        let id = g.id;
                                        let n = g.name.clone();
                                        let n2 = g.name.clone();
                                        view! {
                                            <button type="button" class="pill" on:click=move |_| pick_sgdb_game(id, n2.clone())>
                                                {n}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        })}

                        <div class="two-col" style="margin-bottom: 0;">
                            <div class="field">
                                <label class="label">"Platform"</label>
                                <select class="select"
                                    prop:value=move || platform.get()
                                    on:change=move |ev| platform.set(event_target_value(&ev))
                                >
                                    <For
                                        each=move || ctx.platforms.get()
                                        key=|p| p.id.clone()
                                        children=|p| view! { <option value=p.id>{p.name}</option> }
                                    />
                                </select>
                            </div>
                            <div class="field">
                                <label class="label">"Initial Status"</label>
                                <select class="select"
                                    prop:value=move || status.get()
                                    on:change=move |ev| status.set(event_target_value(&ev))
                                >
                                    <option value="unplayed">"Backlog (Unplayed)"</option>
                                    <option value="playing">"Playing"</option>
                                    <option value="finished">"Finished"</option>
                                    <option value="completed_100">"100% Completed"</option>
                                </select>
                            </div>
                        </div>

                        <div class="two-col" style="margin-bottom: 0;">
                            <div class="field">
                                <label class="label">"Playtime (minutes)"</label>
                                <input class="input" type="number" min="0"
                                    prop:value=move || playtime.get()
                                    on:input=move |ev| playtime.set(event_target_value(&ev))
                                />
                            </div>
                            <div class="field">
                                <label class="label">"Steam AppID (Optional - Auto-Import Achievements)"</label>
                                <input class="input" placeholder="e.g. 1091500"
                                    prop:value=move || steam_app_id.get()
                                    on:input=move |ev| steam_app_id.set(event_target_value(&ev))
                                />
                            </div>
                        </div>

                        <div class="field">
                            <label class="label">"Cover Art URL (600x900)"</label>
                            <input class="input" placeholder="https://..."
                                prop:value=move || cover_url.get()
                                on:input=move |ev| cover_url.set(event_target_value(&ev))
                            />
                        </div>
                        <div class="field">
                            <label class="label">"Hero Banner URL (1920x620)"</label>
                            <input class="input" placeholder="https://..."
                                prop:value=move || hero_url.get()
                                on:input=move |ev| hero_url.set(event_target_value(&ev))
                            />
                        </div>
                    </div>

                    <div class="modal-footer">
                        <button type="button" class="btn" on:click=move |_| on_close.run(())>"Cancel"</button>
                        <button type="submit" class="btn btn-primary" disabled=move || submitting.get()>
                            {move || if submitting.get() { "Adding..." } else { "Add Game to Library" }}
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
