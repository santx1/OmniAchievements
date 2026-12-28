use crate::api;
use crate::icons::{LockIcon, TrophyIcon};
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::i18n::tr;

#[component]
pub fn MasterPasswordGate() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let password = RwSignal::new(String::new());
    let error_msg = RwSignal::new(Option::<String>::None);
    let submitting = RwSignal::new(false);

    let show_server = RwSignal::new(false);
    let server_url = RwSignal::new(api::get_server_url());
    let conn_status = RwSignal::new(Option::<(String, bool)>::None);

    let on_test = move |_| {
        api::set_server_url(&server_url.get_untracked());
        conn_status.set(Some(("Testing...".into(), false)));
        spawn_local(async move {
            match api::check_health().await {
                Ok(v) => {
                    let ver = v["version"].as_str().unwrap_or("1.0.0");
                    conn_status.set(Some((format!("Online (v{ver})"), false)));
                }
                Err(e) => conn_status.set(Some((format!("Unreachable: {e}"), true))),
            }
        });
    };

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if submitting.get_untracked() {
            return;
        }
        api::set_server_url(&server_url.get_untracked());
        let pw = password.get_untracked();
        if pw.trim().is_empty() {
            error_msg.set(Some("Please enter the master password.".into()));
            return;
        }
        submitting.set(true);
        error_msg.set(None);
        spawn_local(async move {
            match api::master_login(&pw).await {
                Ok(_) => {
                    ctx.is_master_auth.set(true);
                    ctx.refresh_profiles();
                }
                Err(e) => {
                    error_msg.set(Some(e));
                }
            }
            submitting.set(false);
        });
    };

    view! {
        <div class="center-screen">
            <div class="glass auth-card">
                <div class="auth-header">
                    <div class="auth-logo">
                        <TrophyIcon size=32/>
                    </div>
                    <h1 class="page-title">"OmniAchievements"</h1>
                    <p class="page-subtitle">{move || tr(&ctx.lang.get(), "auth.gateway")}</p>
                    <div class="mt-1">
                        <span class="version-tag">{format!("v{} Rust", omni_shared::APP_VERSION)}</span>
                    </div>
                </div>

                {move || error_msg.get().map(|err| view! {
                    <div class="alert alert-error">{err}</div>
                })}

                <form on:submit=on_submit>
                    <div class="field">
                        <label class="label">{move || tr(&ctx.lang.get(), "auth.title")}</label>
                        <input
                            type="password"
                            class="input"
                            placeholder=move || tr(&ctx.lang.get(), "auth.placeholder")
                            prop:value=move || password.get()
                            on:input=move |ev| password.set(event_target_value(&ev))
                            autofocus
                        />
                        <p class="text-xs text-muted mt-1">{move || tr(&ctx.lang.get(), "auth.help")}</p>
                    </div>

                    <button type="submit" class="btn btn-primary btn-block" disabled=move || submitting.get()>
                        <LockIcon size=15/>
                        <span>{move || if submitting.get() { "Connecting..." } else { tr(&ctx.lang.get(), "auth.submit") }}</span>
                    </button>
                </form>

                <div class="mt-3">
                    <button
                        type="button"
                        class="btn btn-ghost btn-sm btn-block text-muted"
                        on:click=move |_| show_server.update(|v| *v = !*v)
                    >
                        {move || if show_server.get() { "Hide Server Connection" } else { "Server Connection (Optional)" }}
                    </button>

                    {move || show_server.get().then(|| view! {
                        <div class="panel mt-2">
                            <label class="label">"Custom Server URL"</label>
                            <div class="flex gap-2">
                                <input
                                    type="text"
                                    class="input"
                                    placeholder="Leave blank for same origin (e.g. http://192.168.1.100:3001)"
                                    prop:value=move || server_url.get()
                                    on:input=move |ev| server_url.set(event_target_value(&ev))
                                />
                                <button type="button" class="btn btn-sm" on:click=on_test>"Test"</button>
                            </div>
                            {move || conn_status.get().map(|(msg, is_err)| view! {
                                <p class=if is_err { "text-xs mt-1 alert alert-error" } else { "text-xs mt-1 alert alert-success" }>
                                    {msg}
                                </p>
                            })}
                        </div>
                    })}
                </div>
            </div>
        </div>
    }
}
