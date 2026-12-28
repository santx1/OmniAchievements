use crate::icons::{ChartIcon, GamepadIcon, LockIcon, PlusIcon, RefreshIcon, SettingsIcon, TrophyIcon};
use crate::state::{ActiveTab, AppCtx};
use leptos::prelude::*;
use omni_shared::badges::resolve_avatar_url;
use omni_shared::i18n::tr;

#[component]
pub fn Navbar(
    on_open_add_game: Callback<()>,
    on_open_steam_sync: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    view! {
        <header class="navbar">
            <div class="brand" style="cursor: pointer;" on:click=move |_| ctx.active_tab.set(ActiveTab::Library)>
                <div class="brand-badge">
                    <TrophyIcon size=18/>
                </div>
                <span>"OmniAchievements"</span>
                <span class="version-tag hide-mobile">{format!("v{}", omni_shared::APP_VERSION)}</span>
            </div>

            <div class="nav-actions">
                <button class="btn btn-sm hide-mobile" on:click=move |_| on_open_steam_sync.run(())>
                    <RefreshIcon size=14/>
                    <span>{move || tr(&ctx.lang.get(), "nav.sync_steam")}</span>
                </button>
                <button class="btn btn-primary btn-sm hide-mobile" on:click=move |_| on_open_add_game.run(())>
                    <PlusIcon size=14/>
                    <span>{move || tr(&ctx.lang.get(), "nav.add_game")}</span>
                </button>

                {move || ctx.active_profile.get().map(|p| {
                    let avatar = resolve_avatar_url(&p.avatar);
                    view! {
                        <button
                            class="profile-chip"
                            title="Switch Profile"
                            on:click=move |_| ctx.switch_profile()
                        >
                            <img src=avatar alt=p.name.clone()/>
                            <span class="hide-mobile">{p.name}</span>
                        </button>
                    }
                })}

                <button class="btn btn-ghost btn-sm" title="Lock Server" on:click=move |_| ctx.lock_server()>
                    <LockIcon size=15/>
                </button>
            </div>
        </header>
    }
}

#[component]
pub fn Sidebar(
    on_open_add_game: Callback<()>,
    on_open_steam_sync: Callback<()>,
) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    view! {
        <aside class="sidebar">
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Library { "nav-item active" } else { "nav-item" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Library)
            >
                <GamepadIcon size=18/>
                <span>{move || tr(&ctx.lang.get(), "nav.library")}</span>
            </button>
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Stats { "nav-item active" } else { "nav-item" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Stats)
            >
                <ChartIcon size=18/>
                <span>{move || tr(&ctx.lang.get(), "nav.stats")}</span>
            </button>
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Settings { "nav-item active" } else { "nav-item" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Settings)
            >
                <SettingsIcon size=18/>
                <span>{move || tr(&ctx.lang.get(), "nav.settings")}</span>
            </button>

            <div class="sidebar-section">{move || tr(&ctx.lang.get(), "nav.quick_actions")}</div>
            <button class="nav-item" on:click=move |_| on_open_add_game.run(())>
                <PlusIcon size=17/>
                <span>{move || tr(&ctx.lang.get(), "nav.add_game")}</span>
            </button>
            <button class="nav-item" on:click=move |_| on_open_steam_sync.run(())>
                <RefreshIcon size=17/>
                <span>{move || tr(&ctx.lang.get(), "nav.sync_steam")}</span>
            </button>
        </aside>
    }
}

#[component]
pub fn BottomTabBar(on_open_add_game: Callback<()>) -> impl IntoView {
    let ctx = use_context::<AppCtx>().expect("AppCtx");

    view! {
        <nav class="bottom-nav">
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Library { "active" } else { "" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Library)
            >
                <GamepadIcon size=20/>
                <span>{move || tr(&ctx.lang.get(), "nav.library")}</span>
            </button>
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Stats { "active" } else { "" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Stats)
            >
                <ChartIcon size=20/>
                <span>{move || tr(&ctx.lang.get(), "nav.stats")}</span>
            </button>
            <button on:click=move |_| on_open_add_game.run(())>
                <PlusIcon size=20/>
                <span>{move || tr(&ctx.lang.get(), "common.add")}</span>
            </button>
            <button
                class=move || if ctx.active_tab.get() == ActiveTab::Settings { "active" } else { "" }
                on:click=move |_| ctx.active_tab.set(ActiveTab::Settings)
            >
                <SettingsIcon size=20/>
                <span>{move || tr(&ctx.lang.get(), "nav.settings")}</span>
            </button>
        </nav>
    }
}
