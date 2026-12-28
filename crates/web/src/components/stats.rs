use crate::api;
use crate::icons::CrownIcon;
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::i18n::tr;
use omni_shared::models::StatsData;

#[component]
pub fn StatisticsView() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let stats = RwSignal::new(Option::<StatsData>::None);
    let loading = RwSignal::new(true);

    Effect::new(move |_| {
        let _ = ctx.library_version.get();
        loading.set(true);
        spawn_local(async move {
            match api::get_stats().await {
                Ok(data) => stats.set(Some(data)),
                Err(e) => ctx.notify(e, true),
            }
            loading.set(false);
        });
    });

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">{move || tr(&ctx.lang.get(), "stats.title")}</h1>
                    <p class="page-subtitle">{move || tr(&ctx.lang.get(), "stats.subtitle")}</p>
                </div>
            </div>

            {move || {
                if loading.get() && stats.get().is_none() {
                    return view! {
                        <div class="empty-state"><div class="spinner" style="margin: 0 auto;"></div></div>
                    }.into_any();
                }

                let Some(data) = stats.get() else {
                    return view! { <div class="empty-state">"No statistics available yet."</div> }.into_any();
                };

                let s = data.summary;
                let total_games = s.total_games.max(1) as f64;
                let lang = ctx.lang.get();

                view! {
                    <>
                        <div class="kpi-grid">
                            <div class="kpi-card">
                                <div class="kpi-label">{tr(&lang, "stats.total_games")}</div>
                                <div class="kpi-value">{s.total_games}</div>
                                <div class="kpi-sub">{format!("{} playing • {} backlog", s.playing, s.unplayed)}</div>
                            </div>
                            <div class="kpi-card">
                                <div class="kpi-label">{tr(&lang, "stats.playtime")}</div>
                                <div class="kpi-value">{format!("{}h", s.total_playtime_hours)}</div>
                                <div class="kpi-sub">"Across all platforms"</div>
                            </div>
                            <div class="kpi-card">
                                <div class="kpi-label">{tr(&lang, "stats.trophies")}</div>
                                <div class="kpi-value">{s.total_unlocked_achievements}</div>
                                <div class="kpi-sub">{format!("of {} available", s.total_available_achievements)}</div>
                            </div>
                            <div class="kpi-card">
                                <div class="kpi-label">{tr(&lang, "stats.completion")}</div>
                                <div class="kpi-value" style="color: var(--gold);">{format!("{}%", s.completion_percentage)}</div>
                                <div class="kpi-sub">{format!("{} games at 100%", s.completed_100)}</div>
                            </div>
                        </div>

                        <div class="two-col">
                            <div class="panel">
                                <h3 class="font-bold mb-2">{tr(&lang, "stats.backlog")}</h3>
                                {[
                                    ("100% Completed", s.completed_100, "#eab308"),
                                    ("Finished", s.finished, "#10b981"),
                                    ("Playing", s.playing, "#6366f1"),
                                    ("Backlog (Unplayed)", s.unplayed, "#64748b"),
                                ].into_iter().map(|(label, count, color)| {
                                    let pct = ((count as f64 / total_games) * 100.0).round() as i64;
                                    view! {
                                        <div class="bar-row">
                                            <div class="bar-row-head">
                                                <span>{label}</span>
                                                <span class="text-muted">{format!("{count} ({pct}%)")}</span>
                                            </div>
                                            <div class="progress-track">
                                                <div class="progress-fill" style=format!("width: {pct}%; background: {color};")></div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>

                            <div class="panel">
                                <h3 class="font-bold mb-2">{tr(&lang, "stats.platforms")}</h3>
                                {if data.platforms.is_empty() {
                                    view! { <p class="text-sm text-muted">"No games added yet."</p> }.into_any()
                                } else {
                                    view! {
                                        <div>
                                            {data.platforms.into_iter().map(|p| {
                                                let pct = ((p.count as f64 / total_games) * 100.0).round() as i64;
                                                view! {
                                                    <div class="bar-row">
                                                        <div class="bar-row-head">
                                                            <span>{p.platform.to_uppercase()}</span>
                                                            <span class="text-muted">{format!("{} ({pct}%)", p.count)}</span>
                                                        </div>
                                                        <div class="progress-track">
                                                            <div class="progress-fill" style=format!("width: {pct}%;")></div>
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        </div>

                        <div class="two-col">
                            <div class="panel">
                                <h3 class="font-bold mb-2 flex items-center gap-2">
                                    <span style="color: var(--gold);"><CrownIcon size=18/></span>
                                    <span>{tr(&lang, "stats.hall_of_fame")}</span>
                                </h3>
                                {if data.hall_of_fame.is_empty() {
                                    view! { <p class="text-sm text-muted">"Unlock 100% of achievements in a game to feature it here!"</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="ach-list">
                                            {data.hall_of_fame.into_iter().map(|g| view! {
                                                <div class="ach-row unlocked">
                                                    {(!g.cover_image.is_empty()).then(|| view! {
                                                        <img src=g.cover_image class="ach-icon"/>
                                                    })}
                                                    <div class="ach-info">
                                                        <div class="ach-title">{g.title}</div>
                                                        <div class="ach-desc">{format!("{} • {} achievements", g.platform.to_uppercase(), g.total_achievements)}</div>
                                                    </div>
                                                    <span class="badge badge-gold">"100%"</span>
                                                </div>
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="panel">
                                <h3 class="font-bold mb-2">{tr(&lang, "stats.recent")}</h3>
                                {if data.recent_achievements.is_empty() {
                                    view! { <p class="text-sm text-muted">"No recent trophy unlocks recorded."</p> }.into_any()
                                } else {
                                    view! {
                                        <div class="ach-list">
                                            {data.recent_achievements.into_iter().map(|a| {
                                                let title = if lang == "es" && !a.display_name_es.is_empty() {
                                                    a.display_name_es
                                                } else {
                                                    a.display_name
                                                };
                                                view! {
                                                    <div class="ach-row">
                                                        {(!a.icon_unlocked.is_empty()).then(|| view! {
                                                            <img src=a.icon_unlocked class="ach-icon"/>
                                                        })}
                                                        <div class="ach-info">
                                                            <div class="ach-title">{title}</div>
                                                            <div class="ach-desc">{a.game_title}</div>
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        </div>
                    </>
                }.into_any()
            }}
        </div>
    }
}
