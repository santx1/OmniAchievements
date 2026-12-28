use crate::api;
use crate::icons::SparklesIcon;
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::models::AchievementPack;
use serde_json::json;

#[component]
pub fn AiAchievementModal(
    game_id: String,
    game_title: String,
    platform: String,
    on_close: Callback<()>,
    on_applied: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    let genre = RwSignal::new("Action RPG".to_string());
    let count = RwSignal::new("15".to_string());
    let difficulty = RwSignal::new("balanced".to_string());
    let style = RwSignal::new("canonical".to_string());
    let replace_existing = RwSignal::new(false);

    let generating = RwSignal::new(false);
    let applying = RwSignal::new(false);
    let pack = RwSignal::new(Option::<AchievementPack>::None);
    let import_json_text = RwSignal::new(String::new());
    let show_import = RwSignal::new(false);

    let title_for_gen = game_title.clone();
    let plat_for_gen = platform.clone();
    let on_generate = move |_| {
        if generating.get_untracked() {
            return;
        }
        generating.set(true);
        let t = title_for_gen.clone();
        let p = plat_for_gen.clone();
        let g = genre.get_untracked();
        let c = count.get_untracked().parse::<usize>().unwrap_or(15);
        let d = difficulty.get_untracked();
        let s = style.get_untracked();

        spawn_local(async move {
            let body = json!({
                "gameTitle": t,
                "platform": p,
                "genre": g,
                "count": c,
                "difficulty": d,
                "style": s
            });
            match api::generate_ai_pack(&body).await {
                Ok(result) => {
                    pack.set(Some(result));
                    ctx.notify("Achievement pack generated with SVG vector badges!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
            generating.set(false);
        });
    };

    let on_parse_import = move |_| {
        let raw = import_json_text.get_untracked();
        match serde_json::from_str::<AchievementPack>(&raw) {
            Ok(parsed) => {
                pack.set(Some(parsed));
                show_import.set(false);
                ctx.notify("Loaded .omniachievements.json pack!", false);
            }
            Err(e) => ctx.notify(format!("Invalid pack JSON: {e}"), true),
        }
    };

    let gid_apply = game_id.clone();
    let on_apply = move |_| {
        let Some(p) = pack.get_untracked() else { return };
        if applying.get_untracked() {
            return;
        }
        applying.set(true);
        let gid = gid_apply.clone();
        let rep = replace_existing.get_untracked();
        spawn_local(async move {
            match api::apply_ai_pack(&gid, &p.achievements, rep).await {
                Ok(_) => {
                    ctx.bump_library();
                    ctx.notify("Achievements applied to game!", false);
                    on_applied.run(());
                    on_close.run(());
                }
                Err(e) => ctx.notify(e, true),
            }
            applying.set(false);
        });
    };

    let on_download_pack = move |_| {
        if let Some(p) = pack.get_untracked() {
            if let Ok(pretty) = serde_json::to_string_pretty(&p) {
                let filename = format!(
                    "{}.omniachievements.json",
                    p.game_title.replace(|c: char| !c.is_ascii_alphanumeric(), "_")
                );
                api::trigger_json_download(&filename, &pretty);
            }
        }
    };

    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div class="modal modal-lg" on:click=move |ev| ev.stop_propagation()>
                <div class="modal-header">
                    <div class="flex items-center gap-2">
                        <SparklesIcon size=20/>
                        <div>
                            <h2 class="font-bold">{format!("AI Achievement Architect — {}", game_title)}</h2>
                            <p class="text-xs text-muted">"Generate bilingual achievements & procedural SVG badges via Gemini 2.5 Flash or offline curated engine"</p>
                        </div>
                    </div>
                    <button class="btn btn-ghost btn-sm" on:click=move |_| on_close.run(())>"✕"</button>
                </div>

                <div class="modal-body">
                    <div class="two-col" style="margin-bottom: 0.75rem;">
                        <div class="field">
                            <label class="label">"Genre"</label>
                            <input class="input" prop:value=move || genre.get() on:input=move |ev| genre.set(event_target_value(&ev))/>
                        </div>
                        <div class="field">
                            <label class="label">"Count (5-40)"</label>
                            <input class="input" type="number" min="5" max="40" prop:value=move || count.get() on:input=move |ev| count.set(event_target_value(&ev))/>
                        </div>
                    </div>

                    <div class="two-col" style="margin-bottom: 0.9rem;">
                        <div class="field">
                            <label class="label">"Difficulty"</label>
                            <select class="select" prop:value=move || difficulty.get() on:change=move |ev| difficulty.set(event_target_value(&ev))>
                                <option value="casual">"Casual"</option>
                                <option value="balanced">"Balanced"</option>
                                <option value="hardcore">"Hardcore"</option>
                            </select>
                        </div>
                        <div class="field">
                            <label class="label">"Style"</label>
                            <select class="select" prop:value=move || style.get() on:change=move |ev| style.set(event_target_value(&ev))>
                                <option value="canonical">"Canonical Lore"</option>
                                <option value="witty">"Witty & Fun"</option>
                                <option value="speedrun">"Speedrun & Challenge"</option>
                                <option value="lore">"Deep Exploration"</option>
                            </select>
                        </div>
                    </div>

                    <div class="flex flex-wrap gap-2 mb-2">
                        <button class="btn btn-primary" disabled=move || generating.get() on:click=on_generate>
                            <SparklesIcon size=15/>
                            <span>{move || if generating.get() { "Generating..." } else { "Generate Achievement Pack" }}</span>
                        </button>
                        <button class="btn" on:click=move |_| show_import.update(|v| *v = !*v)>
                            "Import .omniachievements.json"
                        </button>
                        {move || pack.get().is_some().then(|| view! {
                            <button class="btn" on:click=on_download_pack>"Download Pack JSON"</button>
                        })}
                    </div>

                    {move || show_import.get().then(|| view! {
                        <div class="panel mb-2">
                            <label class="label">"Paste .omniachievements.json content"</label>
                            <textarea class="textarea" placeholder="{ \"$schema\": ... }"
                                prop:value=move || import_json_text.get()
                                on:input=move |ev| import_json_text.set(event_target_value(&ev))
                            />
                            <button class="btn btn-primary btn-sm mt-2" on:click=on_parse_import>"Load Pack"</button>
                        </div>
                    })}

                    {move || pack.get().map(|p| {
                        let lang = ctx.lang.get();
                        view! {
                            <div class="panel mt-2">
                                <div class="flex justify-between items-center mb-2 flex-wrap gap-2">
                                    <div>
                                        <span class="font-bold">{format!("{} Achievements • {} pts", p.total_achievements, p.total_points)}</span>
                                        <span class="text-xs text-muted" style="margin-left: 0.6rem;">{p.generated_by.clone()}</span>
                                    </div>
                                    <label class="flex items-center gap-1 text-sm">
                                        <input type="checkbox"
                                            prop:checked=move || replace_existing.get()
                                            on:change=move |ev| replace_existing.set(event_target_checked(&ev))
                                        />
                                        <span>"Replace existing achievements"</span>
                                    </label>
                                </div>

                                <div class="ach-list" style="max-height: 320px; overflow-y: auto;">
                                    {p.achievements.into_iter().map(|a| {
                                        let icon = a.icon_unlocked.unwrap_or_default();
                                        let title = if lang == "es" {
                                            a.display_name_es.clone().filter(|s| !s.is_empty()).unwrap_or(a.display_name.clone())
                                        } else {
                                            a.display_name.clone()
                                        };
                                        let desc = if lang == "es" {
                                            a.description_es.clone().filter(|s| !s.is_empty()).unwrap_or(a.description.clone())
                                        } else {
                                            a.description.clone()
                                        };
                                        view! {
                                            <div class="ach-row unlocked">
                                                {(!icon.is_empty()).then(|| view! { <img src=icon class="ach-icon"/> })}
                                                <div class="ach-info">
                                                    <div class="ach-title">{title}</div>
                                                    <div class="ach-desc">{desc}</div>
                                                </div>
                                                <span class="badge">{format!("{} • {}pts", a.tier.to_uppercase(), a.points)}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    })}
                </div>

                <div class="modal-footer">
                    <button class="btn" on:click=move |_| on_close.run(())>"Cancel"</button>
                    <button
                        class="btn btn-primary"
                        disabled=move || pack.get().is_none() || applying.get()
                        on:click=on_apply
                    >
                        {move || if applying.get() { "Applying..." } else { "Apply Pack to Game" }}
                    </button>
                </div>
            </div>
        </div>
    }
}
