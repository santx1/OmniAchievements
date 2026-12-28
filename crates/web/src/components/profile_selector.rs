use crate::api;
use crate::icons::{LockIcon, PlusIcon};
use crate::state::AppCtx;
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::badges::{create_avatar_svg_uri, resolve_avatar_url, NEUTRAL_AVATARS};
use omni_shared::i18n::tr;
use omni_shared::models::{Profile, ACCENT_PRESETS};
use serde_json::json;

#[component]
pub fn ProfileSelector() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let selected_profile = RwSignal::new(Option::<Profile>::None);
    let pin_input = RwSignal::new(String::new());
    let pin_error = RwSignal::new(Option::<String>::None);
    let verifying = RwSignal::new(false);

    let show_create = RwSignal::new(false);
    let new_name = RwSignal::new(String::new());
    let new_pin = RwSignal::new(String::new());
    let new_avatar = RwSignal::new("neutral-slate".to_string());
    let custom_avatar_url = RwSignal::new(String::new());
    let new_accent = RwSignal::new("#6366f1".to_string());
    let creating = RwSignal::new(false);

    let submit_pin = move |prof: Profile, pin: String| {
        if verifying.get_untracked() {
            return;
        }
        verifying.set(true);
        pin_error.set(None);
        let pid = prof.id.clone();
        spawn_local(async move {
            match api::verify_profile_pin(&pid, &pin).await {
                Ok((token, verified_profile)) => {
                    api::set_active_profile_session(Some(&verified_profile.id), Some(&token));
                    ctx.apply_profile_preferences(&verified_profile);
                    ctx.active_profile.set(Some(verified_profile));
                    ctx.refresh_platforms();
                    selected_profile.set(None);
                    pin_input.set(String::new());
                }
                Err(e) => {
                    pin_error.set(Some(e));
                    pin_input.set(String::new());
                }
            }
            verifying.set(false);
        });
    };

    let push_digit = move |d: &'static str| {
        let mut cur = pin_input.get_untracked();
        if cur.len() < 6 {
            cur.push_str(d);
            pin_input.set(cur.clone());
            pin_error.set(None);
            if cur.len() == 6 {
                if let Some(prof) = selected_profile.get_untracked() {
                    submit_pin(prof, cur);
                }
            }
        }
    };

    let on_create_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        if creating.get_untracked() {
            return;
        }
        let name = new_name.get_untracked();
        let pin = new_pin.get_untracked();
        if name.trim().is_empty() || pin.trim().len() != 6 {
            ctx.notify("Name and a 6-digit PIN are required", true);
            return;
        }
        let custom_url = custom_avatar_url.get_untracked();
        let avatar_val = if !custom_url.trim().is_empty() {
            custom_url.trim().to_string()
        } else {
            resolve_avatar_url(&new_avatar.get_untracked())
        };
        let accent = new_accent.get_untracked();

        creating.set(true);
        spawn_local(async move {
            let body = json!({
                "name": name.trim(),
                "pin": pin.trim(),
                "avatar": avatar_val,
                "accent_color": accent,
                "theme": "dark",
                "language": ctx.lang.get_untracked(),
            });
            match api::create_profile(&body).await {
                Ok(_) => {
                    ctx.refresh_profiles();
                    ctx.notify("Profile created!", false);
                    show_create.set(false);
                    new_name.set(String::new());
                    new_pin.set(String::new());
                    custom_avatar_url.set(String::new());
                }
                Err(e) => ctx.notify(e, true),
            }
            creating.set(false);
        });
    };

    view! {
        <div class="center-screen" style="flex-direction: column;">
            <div style="text-align: center; max-width: 640px;">
                <h1 class="page-title" style="font-size: 2rem;">{move || tr(&ctx.lang.get(), "profiles.who")}</h1>
                <p class="page-subtitle">{move || tr(&ctx.lang.get(), "profiles.sub")}</p>
            </div>

            <div class="profiles-grid">
                <For
                    each=move || ctx.profiles.get()
                    key=|p| p.id.clone()
                    children=move |prof: Profile| {
                        let p_click = prof.clone();
                        let avatar_src = resolve_avatar_url(&prof.avatar);
                        let name = prof.name.clone();
                        let accent = prof.accent_color.clone();
                        view! {
                            <button
                                class="profile-tile"
                                on:click=move |_| {
                                    pin_input.set(String::new());
                                    pin_error.set(None);
                                    selected_profile.set(Some(p_click.clone()));
                                }
                            >
                                <img src=avatar_src alt=name.clone() style=format!("border-color: {accent};")/>
                                <div class="font-bold">{name}</div>
                                <span class="text-xs text-muted flex items-center gap-1">
                                    <LockIcon size=12/> "6-Digit PIN"
                                </span>
                            </button>
                        }
                    }
                />

                <button class="profile-tile" style="border-style: dashed;" on:click=move |_| show_create.set(true)>
                    <div style="width: 84px; height: 84px; border-radius: 24px; border: 2px dashed var(--border-strong); display: flex; align-items: center; justify-content: center; color: var(--text-muted);">
                        <PlusIcon size=28/>
                    </div>
                    <div class="font-bold">{move || tr(&ctx.lang.get(), "profiles.create")}</div>
                </button>
            </div>

            <button class="btn btn-ghost btn-sm text-muted" on:click=move |_| ctx.lock_server()>
                <LockIcon size=14/>
                <span>{move || tr(&ctx.lang.get(), "profiles.lock")}</span>
            </button>

            // 6-Digit PIN Pad Modal
            {move || selected_profile.get().map(|prof| {
                let avatar_src = resolve_avatar_url(&prof.avatar);
                let pname = prof.name.clone();
                view! {
                    <div class="modal-backdrop" on:click=move |_| selected_profile.set(None)>
                        <div class="modal modal-sm" on:click=move |ev| ev.stop_propagation()>
                            <div class="modal-header">
                                <div class="flex items-center gap-2">
                                    <img src=avatar_src style="width: 36px; height: 36px; border-radius: 10px;"/>
                                    <div>
                                        <div class="font-bold">{pname}</div>
                                        <div class="text-xs text-muted">{move || tr(&ctx.lang.get(), "profiles.pin_prompt")}</div>
                                    </div>
                                </div>
                                <button class="btn btn-ghost btn-sm" on:click=move |_| selected_profile.set(None)>"✕"</button>
                            </div>
                            <div class="modal-body" style="text-align: center;">
                                {move || pin_error.get().map(|e| view! { <div class="alert alert-error">{e}</div> })}

                                <div class="pin-dots">
                                    {(0..6).map(|i| {
                                        let filled = move || pin_input.get().len() > i;
                                        view! { <div class=move || if filled() { "pin-dot filled" } else { "pin-dot" }></div> }
                                    }).collect_view()}
                                </div>

                                <div class="pin-grid">
                                    {["1","2","3","4","5","6","7","8","9"].into_iter().map(|d| {
                                        view! {
                                            <button type="button" class="pin-key" on:click=move |_| push_digit(d)>{d}</button>
                                        }
                                    }).collect_view()}
                                    <button type="button" class="pin-key text-sm text-muted" on:click=move |_| pin_input.set(String::new())>"CLR"</button>
                                    <button type="button" class="pin-key" on:click=move |_| push_digit("0")>"0"</button>
                                    <button type="button" class="pin-key text-sm text-muted" on:click=move |_| {
                                        pin_input.update(|s| { s.pop(); });
                                    }>"⌫"</button>
                                </div>

                                <p class="text-xs text-muted mt-2">"Default PIN for Player One is 000000"</p>
                            </div>
                        </div>
                    </div>
                }
            })}

            // Create Profile Modal
            {move || show_create.get().then(|| view! {
                <div class="modal-backdrop" on:click=move |_| show_create.set(false)>
                    <div class="modal" on:click=move |ev| ev.stop_propagation()>
                        <div class="modal-header">
                            <h3 class="font-bold">{move || tr(&ctx.lang.get(), "profiles.create")}</h3>
                            <button class="btn btn-ghost btn-sm" on:click=move |_| show_create.set(false)>"✕"</button>
                        </div>
                        <form on:submit=on_create_submit>
                            <div class="modal-body">
                                <div class="field">
                                    <label class="label">"Profile Name"</label>
                                    <input class="input" placeholder="e.g. Santi, Alex, Player 2"
                                        prop:value=move || new_name.get()
                                        on:input=move |ev| new_name.set(event_target_value(&ev))
                                    />
                                </div>
                                <div class="field">
                                    <label class="label">"6-Digit Security PIN"</label>
                                    <input class="input" type="password" maxlength="6" placeholder="000000"
                                        prop:value=move || new_pin.get()
                                        on:input=move |ev| new_pin.set(event_target_value(&ev))
                                    />
                                </div>
                                <div class="field">
                                    <label class="label">"Avatar"</label>
                                    <div class="avatar-picker">
                                        {NEUTRAL_AVATARS.iter().map(|av| {
                                            let id = av.id;
                                            let uri = create_avatar_svg_uri(av.bg, av.icon);
                                            view! {
                                                <button
                                                    type="button"
                                                    class=move || if new_avatar.get() == id { "avatar-opt active" } else { "avatar-opt" }
                                                    on:click=move |_| {
                                                        new_avatar.set(id.to_string());
                                                        custom_avatar_url.set(String::new());
                                                    }
                                                >
                                                    <img src=uri alt=av.name/>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <input class="input mt-2" placeholder="Or paste custom image URL (https://...)"
                                        prop:value=move || custom_avatar_url.get()
                                        on:input=move |ev| custom_avatar_url.set(event_target_value(&ev))
                                    />
                                </div>
                                <div class="field">
                                    <label class="label">"Accent Color"</label>
                                    <div class="accent-grid">
                                        {ACCENT_PRESETS.iter().map(|preset| {
                                            let c = preset.color;
                                            view! {
                                                <button
                                                    type="button"
                                                    class=move || if new_accent.get() == c { "accent-dot active" } else { "accent-dot" }
                                                    style=format!("background: {c};")
                                                    title=preset.name
                                                    on:click=move |_| new_accent.set(c.to_string())
                                                />
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </div>
                            <div class="modal-footer">
                                <button type="button" class="btn" on:click=move |_| show_create.set(false)>"Cancel"</button>
                                <button type="submit" class="btn btn-primary" disabled=move || creating.get()>
                                    {move || if creating.get() { "Creating..." } else { "Create Profile" }}
                                </button>
                            </div>
                        </form>
                    </div>
                </div>
            })}
        </div>
    }
}
