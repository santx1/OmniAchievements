use crate::api;
use crate::state::{apply_dom_theme, AppCtx};
use leptos::prelude::*;
use leptos::task::spawn_local;
use omni_shared::badges::{create_avatar_svg_uri, resolve_avatar_url, NEUTRAL_AVATARS};
use omni_shared::i18n::tr;
use omni_shared::models::{FamilyAccount, SystemSettings, ACCENT_PRESETS};
use serde_json::{json, Value};

#[component]
pub fn SettingsView() -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");
    let active_section = RwSignal::new("profile".to_string());

    // Profile form signals
    let prof_name = RwSignal::new(String::new());
    let prof_avatar = RwSignal::new(String::new());
    let prof_theme = RwSignal::new("dark".to_string());
    let prof_accent = RwSignal::new("#6366f1".to_string());
    let prof_lang = RwSignal::new("en".to_string());
    let new_pin = RwSignal::new(String::new());

    // Steam & Family signals
    let steam_id = RwSignal::new(String::new());
    let vanity_input = RwSignal::new(String::new());
    let profile_steam_key = RwSignal::new(String::new());
    let family_list = RwSignal::new(Vec::<FamilyAccount>::new());
    let fam_name = RwSignal::new(String::new());
    let fam_steam_id = RwSignal::new(String::new());

    // RetroAchievements signals
    let retro_user = RwSignal::new(String::new());
    let retro_key = RwSignal::new(String::new());

    // Decky signals
    let decky_token = RwSignal::new(String::new());
    let decky_server_url = RwSignal::new(
        web_sys::window()
            .and_then(|w| w.location().origin().ok())
            .unwrap_or_else(|| "http://192.168.1.100:3001".to_string()),
    );

    // Custom platforms signals
    let new_plat_name = RwSignal::new(String::new());
    let new_plat_color = RwSignal::new("#6366f1".to_string());

    // System Keys & Master Password signals
    let sys_settings = RwSignal::new(Option::<SystemSettings>::None);
    let global_steam_key = RwSignal::new(String::new());
    let global_sgdb_key = RwSignal::new(String::new());
    let global_gemini_key = RwSignal::new(String::new());
    let new_master_pw = RwSignal::new(String::new());

    // Backup restore text
    let restore_json = RwSignal::new(String::new());

    // Hydrate from active_profile and system settings
    Effect::new(move |_| {
        if let Some(p) = ctx.active_profile.get() {
            prof_name.set(p.name.clone());
            prof_avatar.set(p.avatar.clone());
            prof_theme.set(p.theme.clone());
            prof_accent.set(p.accent_color.clone());
            prof_lang.set(p.language.clone());
            steam_id.set(p.steam_id.clone());
            retro_user.set(p.retro_username.clone());
            let fams: Vec<FamilyAccount> = serde_json::from_str(&p.family_steam_ids).unwrap_or_default();
            family_list.set(fams);
        }
    });

    Effect::new(move |_| {
        spawn_local(async move {
            if let Ok(s) = api::get_system_settings().await {
                sys_settings.set(Some(s));
            }
        });
    });

    let save_profile = move |extra: Value| {
        let Some(p) = ctx.active_profile.get_untracked() else { return };
        spawn_local(async move {
            match api::update_profile(&p.id, &extra).await {
                Ok(updated) => {
                    ctx.apply_profile_preferences(&updated);
                    ctx.active_profile.set(Some(updated));
                    ctx.refresh_profiles();
                    ctx.notify("Settings saved!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    };

    let on_save_profile_ui = move |_| {
        let mut body = json!({
            "name": prof_name.get_untracked(),
            "avatar": prof_avatar.get_untracked(),
            "theme": prof_theme.get_untracked(),
            "accent_color": prof_accent.get_untracked(),
            "language": prof_lang.get_untracked(),
        });
        let pin = new_pin.get_untracked();
        if !pin.trim().is_empty() {
            body["pin"] = json!(pin.trim());
        }
        new_pin.set(String::new());
        save_profile(body);
    };

    let on_save_steam = move |_| {
        let mut body = json!({
            "steam_id": steam_id.get_untracked(),
            "family_steam_ids": family_list.get_untracked(),
        });
        let pkey = profile_steam_key.get_untracked();
        if !pkey.trim().is_empty() {
            body["steam_api_key"] = json!(pkey.trim());
        }
        save_profile(body);
    };

    let on_resolve_vanity = move |_| {
        let v = vanity_input.get_untracked();
        if v.trim().is_empty() {
            return;
        }
        spawn_local(async move {
            match api::resolve_steam_vanity(&v).await {
                Ok(resolved) => {
                    steam_id.set(resolved);
                    ctx.notify("Resolved SteamID64!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    };

    let on_save_retro = move |_| {
        let mut body = json!({ "retro_username": retro_user.get_untracked() });
        let k = retro_key.get_untracked();
        if !k.trim().is_empty() {
            body["retro_api_key"] = json!(k.trim());
        }
        save_profile(body);
    };

    let on_generate_decky = move |_| {
        let Some(p) = ctx.active_profile.get_untracked() else { return };
        spawn_local(async move {
            match api::generate_decky_token(&p.id).await {
                Ok(tok) => {
                    decky_token.set(tok);
                    ctx.notify("Decky pairing token generated!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    };

    let on_add_platform = move |_| {
        let name = new_plat_name.get_untracked();
        if name.trim().is_empty() {
            return;
        }
        let color = new_plat_color.get_untracked();
        spawn_local(async move {
            match api::create_platform(name.trim(), &color).await {
                Ok(_) => {
                    new_plat_name.set(String::new());
                    ctx.refresh_platforms();
                    ctx.notify("Platform tag added!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    };

    let on_save_system_keys = move |_| {
        let mut body = json!({});
        let mp = new_master_pw.get_untracked();
        if mp.trim().len() >= 6 { body["masterPassword"] = json!(mp.trim()); }
        let sk = global_steam_key.get_untracked();
        if !sk.trim().is_empty() { body["steamApiKey"] = json!(sk.trim()); }
        let sg = global_sgdb_key.get_untracked();
        if !sg.trim().is_empty() { body["steamGridDbApiKey"] = json!(sg.trim()); }
        let gk = global_gemini_key.get_untracked();
        if !gk.trim().is_empty() { body["geminiApiKey"] = json!(gk.trim()); }

        spawn_local(async move {
            match api::update_system_settings(&body).await {
                Ok(_) => {
                    new_master_pw.set(String::new());
                    global_steam_key.set(String::new());
                    global_sgdb_key.set(String::new());
                    global_gemini_key.set(String::new());
                    if let Ok(s) = api::get_system_settings().await {
                        sys_settings.set(Some(s));
                    }
                    ctx.notify("Server configuration updated!", false);
                }
                Err(e) => ctx.notify(e, true),
            }
        });
    };

    let one_line_cmd = move || {
        let url = decky_server_url.get().trim_end_matches('/').to_string();
        let tok = decky_token.get();
        let display_tok = if tok.is_empty() { "<GENERATE_TOKEN_FIRST>" } else { &tok };
        format!(
            "sudo mkdir -p ~/homebrew/settings/OmniAchievements ~/.config && echo '{{\"server_url\":\"{url}\",\"token\":\"{display_tok}\"}}' | sudo tee ~/homebrew/settings/OmniAchievements/config.json ~/.config/omni_achievements_decky.json >/dev/null && sudo systemctl restart plugin_loader.service"
        )
    };

    view! {
        <div>
            <div class="page-header">
                <div>
                    <h1 class="page-title">{move || tr(&ctx.lang.get(), "settings.title")}</h1>
                    <p class="page-subtitle">{move || tr(&ctx.lang.get(), "settings.subtitle")}</p>
                </div>
            </div>

            <div class="settings-layout">
                <div class="settings-tabs">
                    {[
                        ("profile", "settings.tab.profile"),
                        ("decky", "settings.tab.decky"),
                        ("platforms", "settings.tab.platforms"),
                        ("steam", "settings.tab.steam"),
                        ("retro", "settings.tab.retro"),
                        ("security", "settings.tab.security"),
                        ("backup", "settings.tab.backup"),
                    ].into_iter().map(|(id, key)| {
                        view! {
                            <button
                                class=move || if active_section.get() == id { "nav-item active" } else { "nav-item" }
                                on:click=move |_| active_section.set(id.to_string())
                            >
                                {move || tr(&ctx.lang.get(), key)}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="panel">
                    // 1. PROFILE & UI
                    {move || (active_section.get() == "profile").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Profile & UI Appearance"</h3>
                            <div class="two-col" style="margin-bottom: 0;">
                                <div class="field">
                                    <label class="label">"Display Name"</label>
                                    <input class="input" prop:value=move || prof_name.get() on:input=move |ev| prof_name.set(event_target_value(&ev))/>
                                </div>
                                <div class="field">
                                    <label class="label">"Language"</label>
                                    <select class="select" prop:value=move || prof_lang.get() on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        prof_lang.set(v.clone());
                                        ctx.lang.set(v);
                                    }>
                                        <option value="en">"English"</option>
                                        <option value="es">"Español"</option>
                                    </select>
                                </div>
                            </div>

                            <div class="field">
                                <label class="label">{move || if ctx.lang.get() == "es" { "Apariencia / Tema" } else { "Appearance / Theme" }}</label>
                                <div class="flex flex-wrap gap-2">
                                    <button type="button" class=move || if prof_theme.get() == "system" { "btn btn-primary btn-sm" } else { "btn btn-sm" } on:click=move |_| {
                                        prof_theme.set("system".into());
                                        ctx.theme.set("system".into());
                                        apply_dom_theme("system", &prof_accent.get_untracked());
                                        save_profile(json!({ "theme": "system" }));
                                    }>{move || if ctx.lang.get() == "es" { "Sistema" } else { "Sync with System" }}</button>
                                    <button type="button" class=move || if prof_theme.get() == "light" { "btn btn-primary btn-sm" } else { "btn btn-sm" } on:click=move |_| {
                                        prof_theme.set("light".into());
                                        ctx.theme.set("light".into());
                                        apply_dom_theme("light", &prof_accent.get_untracked());
                                        save_profile(json!({ "theme": "light" }));
                                    }>{move || if ctx.lang.get() == "es" { "Claro" } else { "Bright / Light" }}</button>
                                    <button type="button" class=move || if prof_theme.get() == "dark" { "btn btn-primary btn-sm" } else { "btn btn-sm" } on:click=move |_| {
                                        prof_theme.set("dark".into());
                                        ctx.theme.set("dark".into());
                                        apply_dom_theme("dark", &prof_accent.get_untracked());
                                        save_profile(json!({ "theme": "dark" }));
                                    }>{move || if ctx.lang.get() == "es" { "Oscuro OLED" } else { "OLED Dark" }}</button>
                                </div>
                            </div>

                            <div class="field">
                                <label class="label">"Accent Color"</label>
                                <div class="accent-grid">
                                    {ACCENT_PRESETS.iter().map(|preset| {
                                        let c = preset.color;
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if prof_accent.get() == c { "accent-dot active" } else { "accent-dot" }
                                                style=format!("background: {c};")
                                                title=preset.name
                                                on:click=move |_| {
                                                    prof_accent.set(c.to_string());
                                                    apply_dom_theme(&prof_theme.get_untracked(), c);
                                                }
                                            />
                                        }
                                    }).collect_view()}
                                </div>
                            </div>

                            <div class="field">
                                <label class="label">"Avatar Preset or Image URL"</label>
                                <div class="avatar-picker">
                                    {NEUTRAL_AVATARS.iter().map(|av| {
                                        let uri = create_avatar_svg_uri(av.bg, av.icon);
                                        let uri_set = uri.clone();
                                        let uri_check = uri.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if resolve_avatar_url(&prof_avatar.get()) == uri_check { "avatar-opt active" } else { "avatar-opt" }
                                                on:click=move |_| prof_avatar.set(uri_set.clone())
                                            >
                                                <img src=uri alt=av.name/>
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                                <input class="input mt-2" placeholder="Or paste custom avatar URL" prop:value=move || prof_avatar.get() on:input=move |ev| prof_avatar.set(event_target_value(&ev))/>
                            </div>

                            <div class="field">
                                <label class="label">"Change 6-Digit PIN (Optional)"</label>
                                <input class="input" type="password" maxlength="6" placeholder="Leave blank to keep current PIN" prop:value=move || new_pin.get() on:input=move |ev| new_pin.set(event_target_value(&ev))/>
                            </div>

                            <div class="flex justify-between items-center mt-2">
                                <button class="btn btn-danger btn-sm" on:click=move |_| {
                                    let Some(p) = ctx.active_profile.get_untracked() else { return };
                                    spawn_local(async move {
                                        match api::delete_profile(&p.id).await {
                                            Ok(_) => {
                                                ctx.switch_profile();
                                                ctx.refresh_profiles();
                                                ctx.notify("Profile deleted", false);
                                            }
                                            Err(e) => ctx.notify(e, true),
                                        }
                                    });
                                }>"Delete Profile"</button>
                                <button class="btn btn-primary" on:click=on_save_profile_ui>"Save Profile Settings"</button>
                            </div>
                        </div>
                    })}

                    // 2. STEAM DECK & HANDHELDS (DECKY)
                    {move || (active_section.get() == "decky").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Steam Deck & Handhelds (Decky Loader Plugin)"</h3>
                            <p class="text-sm text-muted mb-2">
                                "Supports Steam Deck LCD/OLED, Lenovo Legion Go, ASUS ROG Ally, MSI Claw, OneXPlayer & Ayaneo running SteamOS, Bazzite, or ChimeraOS. Displays achievements natively in the \"Your Stuff\" tab powered by a Rust backend binary."
                            </p>

                            <div class="field">
                                <label class="label">"Server URL reachable from your Handheld"</label>
                                <input class="input" prop:value=move || decky_server_url.get() on:input=move |ev| decky_server_url.set(event_target_value(&ev))/>
                            </div>

                            <div class="flex gap-2 mb-2">
                                <button class="btn btn-primary" on:click=on_generate_decky>"Generate Pairing Token (1 Year)"</button>
                                {move || (!decky_token.get().is_empty()).then(|| view! {
                                    <button class="btn" on:click=move |_| {
                                        api::copy_to_clipboard(&decky_token.get_untracked());
                                        ctx.notify("Token copied!", false);
                                    }>"Copy Token"</button>
                                })}
                            </div>

                            <div class="mt-2">
                                <label class="label">"1-Line Konsole / SSH Pairing Command (with sudo)"</label>
                                <div class="code-box">{one_line_cmd}</div>
                                <button class="btn btn-primary btn-sm" on:click=move |_| {
                                    api::copy_to_clipboard(&one_line_cmd());
                                    ctx.notify("1-Line pairing command copied!", false);
                                }>"Copy 1-Line Command"</button>
                            </div>

                            <div class="mt-3">
                                <label class="label">"Fix Permissions for In-Decky Self-Updater (if needed)"</label>
                                <div class="code-box">"sudo chown -R deck:deck ~/homebrew/plugins/OmniAchievements && sudo chmod -R 755 ~/homebrew/plugins/OmniAchievements"</div>
                            </div>
                        </div>
                    })}

                    // 3. CUSTOM PLATFORMS
                    {move || (active_section.get() == "platforms").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Custom Console & Platform Tags"</h3>
                            <div class="flex gap-2 mb-2">
                                <input class="input" placeholder="Platform name (e.g. PS5, GameCube, GBA)" prop:value=move || new_plat_name.get() on:input=move |ev| new_plat_name.set(event_target_value(&ev))/>
                                <input type="color" style="width: 48px; height: 42px; border: none; background: transparent;" prop:value=move || new_plat_color.get() on:input=move |ev| new_plat_color.set(event_target_value(&ev))/>
                                <button class="btn btn-primary" on:click=on_add_platform>"Add"</button>
                            </div>
                            <div class="ach-list mt-2">
                                <For
                                    each=move || ctx.platforms.get()
                                    key=|p| p.id.clone()
                                    children=move |plat| {
                                        let pid = plat.id.clone();
                                        let color = plat.color.clone();
                                        view! {
                                            <div class="ach-row">
                                                <span class="dot" style=format!("width: 14px; height: 14px; background: {color};")></span>
                                                <div class="ach-info">
                                                    <div class="ach-title">{plat.name}</div>
                                                    <div class="ach-desc">{format!("slug: {}", plat.id)}</div>
                                                </div>
                                                <button class="btn btn-danger btn-xs" on:click=move |_| {
                                                    let id = pid.clone();
                                                    spawn_local(async move {
                                                        if api::delete_platform(&id).await.is_ok() {
                                                            ctx.refresh_platforms();
                                                            ctx.notify("Platform removed", false);
                                                        }
                                                    });
                                                }>"Delete"</button>
                                            </div>
                                        }
                                    }
                                />
                            </div>
                        </div>
                    })}

                    // 4. STEAM & FAMILY SHARING
                    {move || (active_section.get() == "steam").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Steam Web API & Family Sharing"</h3>
                            <div class="field">
                                <label class="label">"Resolve Vanity Username / Profile URL"</label>
                                <div class="flex gap-2">
                                    <input class="input" placeholder="e.g. gabelogannewell or steamcommunity.com/id/..." prop:value=move || vanity_input.get() on:input=move |ev| vanity_input.set(event_target_value(&ev))/>
                                    <button class="btn btn-sm" on:click=on_resolve_vanity>"Resolve"</button>
                                </div>
                            </div>
                            <div class="field">
                                <label class="label">"64-Bit Steam ID (SteamID64)"</label>
                                <input class="input" placeholder="76561198..." prop:value=move || steam_id.get() on:input=move |ev| steam_id.set(event_target_value(&ev))/>
                            </div>
                            <div class="field">
                                <label class="label">"Profile-Specific Steam API Key (Optional override)"</label>
                                <input class="input" type="password" placeholder="Leave blank to use global server Steam API key" prop:value=move || profile_steam_key.get() on:input=move |ev| profile_steam_key.set(event_target_value(&ev))/>
                            </div>

                            <div class="panel mt-2 mb-2">
                                <label class="label">"Steam Family Sharing Accounts"</label>
                                <div class="flex gap-2 mb-2 flex-wrap">
                                    <input class="input" style="flex: 1;" placeholder="Family member name" prop:value=move || fam_name.get() on:input=move |ev| fam_name.set(event_target_value(&ev))/>
                                    <input class="input" style="flex: 1;" placeholder="SteamID64" prop:value=move || fam_steam_id.get() on:input=move |ev| fam_steam_id.set(event_target_value(&ev))/>
                                    <button class="btn btn-sm" on:click=move |_| {
                                        let sid = fam_steam_id.get_untracked();
                                        if sid.trim().is_empty() { return; }
                                        let n = fam_name.get_untracked();
                                        family_list.update(|list| list.push(FamilyAccount {
                                            name: if n.trim().is_empty() { "Family Member".into() } else { n.trim().into() },
                                            steam_id: sid.trim().into(),
                                        }));
                                        fam_name.set(String::new());
                                        fam_steam_id.set(String::new());
                                    }>"Add Member"</button>
                                </div>
                                <div class="ach-list">
                                    {move || family_list.get().into_iter().enumerate().map(|(idx, f)| view! {
                                        <div class="ach-row">
                                            <div class="ach-info">
                                                <div class="ach-title">{f.name}</div>
                                                <div class="ach-desc">{f.steam_id}</div>
                                            </div>
                                            <button class="btn btn-danger btn-xs" on:click=move |_| {
                                                family_list.update(|list| { if idx < list.len() { list.remove(idx); } });
                                            }>"Remove"</button>
                                        </div>
                                    }).collect_view()}
                                </div>
                            </div>

                            <button class="btn btn-primary" on:click=on_save_steam>"Save Steam & Family Settings"</button>
                        </div>
                    })}

                    // 5. RETROACHIEVEMENTS
                    {move || (active_section.get() == "retro").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"RetroAchievements Integration"</h3>
                            <p class="text-sm text-muted mb-2">"Connect your RetroAchievements.org account to search and sync retro console trophy sets."</p>
                            <div class="field">
                                <label class="label">"RetroAchievements Username"</label>
                                <input class="input" prop:value=move || retro_user.get() on:input=move |ev| retro_user.set(event_target_value(&ev))/>
                            </div>
                            <div class="field">
                                <label class="label">"RetroAchievements Web API Key"</label>
                                <input class="input" type="password" placeholder="Paste your Web API Key" prop:value=move || retro_key.get() on:input=move |ev| retro_key.set(event_target_value(&ev))/>
                            </div>
                            <button class="btn btn-primary" on:click=on_save_retro>"Save RetroAchievements Settings"</button>
                        </div>
                    })}

                    // 6. KEYS & SECURITY
                    {move || (active_section.get() == "security").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Global Server API Keys & Master Password"</h3>
                            {move || sys_settings.get().map(|s| view! {
                                <div class="flex flex-wrap gap-2 mb-2">
                                    <span class="badge">{format!("Steam Key: {}", if s.has_steam_api_key { &s.steam_api_key_masked } else { "Not Set" })}</span>
                                    <span class="badge">{format!("SteamGridDB: {}", if s.has_steam_griddb_api_key { &s.steam_griddb_api_key_masked } else { "Not Set" })}</span>
                                    <span class="badge">{format!("Gemini AI: {}", if s.has_gemini_api_key { &s.gemini_api_key_masked } else { "Not Set" })}</span>
                                </div>
                            })}
                            <div class="field">
                                <label class="label">"Global Steam Web API Key"</label>
                                <input class="input" type="password" placeholder="Leave blank to keep existing" prop:value=move || global_steam_key.get() on:input=move |ev| global_steam_key.set(event_target_value(&ev))/>
                            </div>
                            <div class="field">
                                <label class="label">"SteamGridDB API Key"</label>
                                <input class="input" type="password" placeholder="Leave blank to keep existing" prop:value=move || global_sgdb_key.get() on:input=move |ev| global_sgdb_key.set(event_target_value(&ev))/>
                            </div>
                            <div class="field">
                                <label class="label">"Google Gemini API Key"</label>
                                <input class="input" type="password" placeholder="Leave blank to keep existing" prop:value=move || global_gemini_key.get() on:input=move |ev| global_gemini_key.set(event_target_value(&ev))/>
                            </div>
                            <div class="field">
                                <label class="label">"New Master Gateway Password (min 6 chars)"</label>
                                <input class="input" type="password" placeholder="Leave blank to keep current password" prop:value=move || new_master_pw.get() on:input=move |ev| new_master_pw.set(event_target_value(&ev))/>
                            </div>
                            <button class="btn btn-primary" on:click=on_save_system_keys>"Save Server Configuration"</button>
                        </div>
                    })}

                    // 7. BACKUP & RESTORE
                    {move || (active_section.get() == "backup").then(|| view! {
                        <div>
                            <h3 class="font-bold mb-2">"Database Snapshots & JSON Backup"</h3>
                            <p class="text-sm text-muted mb-2">"Automated daily SQLite snapshots are stored in /app/data/backups with 30-day retention."</p>
                            <div class="flex flex-wrap gap-2 mb-3">
                                <button class="btn btn-primary" on:click=move |_| {
                                    spawn_local(async move {
                                        match api::export_backup_json().await {
                                            Ok(raw) => {
                                                api::trigger_json_download("omniachievements-backup.json", &raw);
                                                ctx.notify("Backup JSON downloaded!", false);
                                            }
                                            Err(e) => ctx.notify(e, true),
                                        }
                                    });
                                }>"Download JSON Backup"</button>
                                <button class="btn" on:click=move |_| {
                                    spawn_local(async move {
                                        match api::trigger_backup_snapshot().await {
                                            Ok(m) => ctx.notify(m, false),
                                            Err(e) => ctx.notify(e, true),
                                        }
                                    });
                                }>"Create SQLite Snapshot Now"</button>
                            </div>

                            <div class="field">
                                <label class="label">"Restore from JSON Backup"</label>
                                <textarea class="textarea" placeholder="Paste JSON backup contents here..." prop:value=move || restore_json.get() on:input=move |ev| restore_json.set(event_target_value(&ev))/>
                            </div>
                            <button class="btn btn-danger btn-sm" on:click=move |_| {
                                let raw = restore_json.get_untracked();
                                match serde_json::from_str::<Value>(&raw) {
                                    Ok(val) => {
                                        spawn_local(async move {
                                            match api::import_backup_json(&val).await {
                                                Ok(m) => {
                                                    restore_json.set(String::new());
                                                    ctx.refresh_profiles();
                                                    ctx.bump_library();
                                                    ctx.notify(m, false);
                                                }
                                                Err(e) => ctx.notify(e, true),
                                            }
                                        });
                                    }
                                    Err(e) => ctx.notify(format!("Invalid JSON: {e}"), true),
                                }
                            }>"Restore Backup JSON"</button>
                        </div>
                    })}
                </div>
            </div>
        </div>
    }
}
