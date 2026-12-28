use crate::api;
use crate::icons::RefreshIcon;
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::models::BlacklistItem;

#[component]
pub fn SteamSyncModal(
    on_close: Callback<()>,
    on_synced: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let syncing = RwSignal::new(false);
    let result_msg = RwSignal::new(Option::<(String, bool)>::None);
    let show_blacklist = RwSignal::new(false);
    let blacklist = RwSignal::new(Vec::<BlacklistItem>::new());

    let load_blacklist = move || {
        spawn_local(async move {
            if let Ok(items) = api::list_blacklist().await {
                blacklist.set(items);
            }
        });
    };

    let on_sync = move |_| {
        if syncing.get_untracked() {
            return;
        }
        syncing.set(true);
        result_msg.set(None);
        spawn_local(async move {
            match api::sync_steam(None, None).await {
                Ok((msg, _stats)) => {
                    result_msg.set(Some((msg.clone(), false)));
                    ctx.bump_library();
                    ctx.notify("Steam library synchronized!", false);
                    on_synced.run(());
                }
                Err(e) => {
                    result_msg.set(Some((e, true)));
                }
            }
            syncing.set(false);
        });
    };

    view! {
        <div class="modal-backdrop" on:click=move |_| on_close.run(())>
            <div class="modal" on:click=move |ev| ev.stop_propagation()>
                <div class="modal-header">
                    <div>
                        <h2 class="font-bold">"Sync Steam Library & Family Sharing"</h2>
                        <p class="text-xs text-muted">"Imports owned games, family-shared games, playtime, and official achievements via Valve Web API"</p>
                    </div>
                    <button class="btn btn-ghost btn-sm" on:click=move |_| on_close.run(())>"✕"</button>
                </div>

                <div class="modal-body">
                    {move || ctx.active_profile.get().map(|p| view! {
                        <div class="panel mb-2">
                            <div class="text-sm font-bold">{format!("Active Profile: {}", p.name)}</div>
                            <div class="text-xs text-muted mt-1">
                                {if p.steam_id.is_empty() {
                                    "SteamID64 not set yet — configure it in Settings > Steam & Family.".to_string()
                                } else {
                                    format!("SteamID64: {}", p.steam_id)
                                }}
                            </div>
                        </div>
                    })}

                    {move || result_msg.get().map(|(msg, is_err)| view! {
                        <div class=if is_err { "alert alert-error" } else { "alert alert-success" }>{msg}</div>
                    })}

                    <div class="flex flex-wrap gap-2">
                        <button class="btn btn-primary" disabled=move || syncing.get() on:click=on_sync>
                            <RefreshIcon size=15/>
                            <span>{move || if syncing.get() { "Synchronizing with Steam..." } else { "Start Steam Sync" }}</span>
                        </button>
                        <button class="btn" on:click=move |_| {
                            let next = !show_blacklist.get_untracked();
                            show_blacklist.set(next);
                            if next { load_blacklist(); }
                        }>
                            "Manage Steam Blacklist"
                        </button>
                    </div>

                    {move || show_blacklist.get().then(|| view! {
                        <div class="panel mt-3">
                            <div class="font-bold text-sm mb-2">"Steam Blacklist (Skipped on Sync)"</div>
                            {move || if blacklist.get().is_empty() {
                                view! { <p class="text-xs text-muted">"No blacklisted games."</p> }.into_any()
                            } else {
                                view! {
                                    <div class="ach-list">
                                        {blacklist.get().into_iter().map(|item| {
                                            let app_id = item.steam_app_id.clone();
                                            view! {
                                                <div class="ach-row">
                                                    <div class="ach-info">
                                                        <div class="ach-title">{item.title}</div>
                                                        <div class="ach-desc">{format!("AppID {} • {}", item.steam_app_id, item.reason)}</div>
                                                    </div>
                                                    <button class="btn btn-xs" on:click=move |_| {
                                                        let aid = app_id.clone();
                                                        spawn_local(async move {
                                                            if api::remove_blacklist(&aid).await.is_ok() {
                                                                load_blacklist();
                                                                ctx.notify("Removed from blacklist", false);
                                                            }
                                                        });
                                                    }>"Restore"</button>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    })}
                </div>

                <div class="modal-footer">
                    <button class="btn" on:click=move |_| on_close.run(())>"Close"</button>
                </div>
            </div>
        </div>
    }
}
