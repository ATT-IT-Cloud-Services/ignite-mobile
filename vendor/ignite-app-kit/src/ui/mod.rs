//! Native shell UI: header, embedded website, hoster switcher, settings.

mod hoster_panel;
mod icons;
mod settings_panel;
mod styles;

use dioxus::prelude::*;

use crate::brand::{self, AppKind, Brand};
use crate::capabilities::Capabilities;
use crate::hosters::{self, Hoster, HosterStore};
use crate::platform::Platform;
use crate::push;

pub use hoster_panel::HosterPanel;
pub use settings_panel::SettingsPanel;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Embed,
    Hosters,
    Settings,
}

#[derive(Clone, PartialEq)]
pub struct ShellState {
    pub store: HosterStore,
    pub route: Route,
    pub add_url: String,
    pub add_busy: bool,
    pub add_error: Option<String>,
    pub add_notice: Option<String>,
    pub frame_serial: u64,
    pub frame_loaded: bool,
}

impl ShellState {
    pub fn new(brand: Brand) -> Self {
        Self {
            store: HosterStore::load_or_seed(brand),
            route: Route::Embed,
            add_url: String::new(),
            add_busy: false,
            add_error: None,
            add_notice: None,
            frame_serial: 0,
            frame_loaded: false,
        }
    }

    pub fn active(&self) -> Option<&Hoster> {
        self.store.active()
    }

    pub fn reload(&mut self) {
        self.frame_serial = self.frame_serial.wrapping_add(1);
        self.frame_loaded = false;
        self.route = Route::Embed;
    }
}

/// Resolves the seeded/default hoster through its manifest in the background.
pub(crate) fn refresh_active(mut state: Signal<ShellState>, brand: Brand) {
    let target = state.read().store.active().cloned();
    let Some(target) = target else {
        return;
    };
    spawn(async move {
        if let Ok(updated) = hosters::refresh_hoster(&target, brand).await {
            state.write().store.upsert(updated);
        }
    });
}

/// Adds the URL from the form, replacing an existing entry with the same origin.
pub(crate) fn start_add(mut state: Signal<ShellState>, brand: Brand) {
    let input = state.read().add_url.trim().to_string();
    if input.is_empty() {
        state.write().add_error = Some("Bitte eine Adresse eingeben.".to_string());
        return;
    }
    {
        let mut current = state.write();
        current.add_busy = true;
        current.add_error = None;
        current.add_notice = None;
    }
    spawn(async move {
        match hosters::resolve_hoster(&input, brand).await {
            Ok(hoster) => {
                let target_url = hoster.web_base_url.clone();
                let name = hoster.brand_name.clone();
                let mut current = state.write();
                current.store.upsert(hoster);
                let actual_id = current
                    .store
                    .hosters
                    .iter()
                    .find(|entry| entry.web_base_url == target_url)
                    .map(|entry| entry.id.clone());
                if let Some(actual_id) = actual_id {
                    current.store.set_active(&actual_id);
                }
                current.add_busy = false;
                current.add_url.clear();
                current.add_notice = Some(format!("{name} hinzugefügt."));
                current.add_error = None;
                current.frame_serial = current.frame_serial.wrapping_add(1);
            }
            Err(error) => {
                let mut current = state.write();
                current.add_busy = false;
                current.add_error = Some(error);
            }
        }
    });
}

#[derive(serde::Deserialize)]
struct ShellAccount {
    id: String,
    name: String,
    email: Option<String>,
    role: Option<String>,
}

#[derive(serde::Deserialize)]
struct ShellEvent {
    #[serde(rename = "type")]
    kind: String,
    url: Option<String>,
    account: Option<ShellAccount>,
}

#[component]
pub fn AppShell() -> Element {
    let brand = brand::current();
    let platform = Platform::current();
    let mut state = use_signal(|| ShellState::new(brand));

    use_hook(move || refresh_active(state, brand));

    // External links never open inside the embedded website. The page forwards
    // them here; the shell hands them to the system browser. This is what keeps
    // the app from being usable as a general-purpose browser.
    use_hook(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.addEventListener('message', function (event) {
                  var frame = document.getElementById('ignite-embed');
                  if (!frame || event.source !== frame.contentWindow) return;
                  var data = event.data || {};
                  if (data.type === 'ignite.openExternal' && typeof data.url === 'string') {
                    dioxus.send({ type: 'openExternal', url: data.url });
                  }
                  if (data.type === 'ignite.account') {
                    dioxus.send({ type: 'account', account: data.account || null });
                  }
                });
                "#,
            );
            while let Ok(event) = eval.recv::<ShellEvent>().await {
                if event.kind == "account" {
                    match event.account {
                        Some(account) => {
                            state.write().store.set_active_account(hosters::Account {
                                id: account.id,
                                name: account.name,
                                email: account.email,
                                role: account.role,
                                connected_at: hosters::now_secs(),
                            });
                        }
                        None => {
                            state.write().store.clear_active_account();
                        }
                    }
                    continue;
                }
                if event.kind != "openExternal" {
                    continue;
                }
                let Some(raw) = event.url else { continue };
                let Ok(parsed) = url::Url::parse(&raw) else {
                    continue;
                };
                if matches!(parsed.scheme(), "https" | "http") {
                    let _ = webbrowser::open(parsed.as_str());
                }
            }
        });
    });

    let capabilities = use_memo(move || {
        let current = state.read();
        current.store.active().map(|hoster| {
            let mut capabilities = Capabilities::for_hoster(brand, hoster, platform);
            capabilities.apply_payment_policy(current.store.payment_policy);
            capabilities
        })
    });

    let embed_url = use_memo(move || {
        let current = state.read();
        let hoster = current.store.active()?;
        let mut capabilities = Capabilities::for_hoster(brand, hoster, platform);
        capabilities.apply_payment_policy(current.store.payment_policy);
        Some(capabilities.embed_url(hoster.embed_base(brand), brand.entry_path))
    });

    let active_brand = state
        .read()
        .store
        .active()
        .map(|hoster| hoster.brand_name.clone())
        .unwrap_or_else(|| "Kein Hoster".to_string());
    let active_host = state
        .read()
        .store
        .active()
        .map(|hoster| hoster.embed_base(brand).to_string())
        .unwrap_or_default();
    let active_account = state
        .read()
        .store
        .active()
        .and_then(|hoster| hoster.account.as_ref().map(|account| account.name.clone()));
    let route = state.read().route;
    let frame_serial = state.read().frame_serial;
    let frame_loaded = state.read().frame_loaded;
    let css_vars = state
        .read()
        .store
        .active()
        .map(|hoster| {
            let tokens = &hoster.tokens;
            format!(
                ":root{{--bg-base:{};--bg-card:{};--bg-elevated:{};--text-primary:{};--text-secondary:{};--text-muted:{};--border:{};--primary:{};--on-primary:{};}}",
                tokens.bg_base,
                tokens.bg_card,
                tokens.bg_elevated,
                tokens.text_primary,
                tokens.text_secondary,
                tokens.text_muted,
                tokens.border,
                tokens.primary,
                tokens.on_primary
            )
        })
        .unwrap_or_else(|| format!(":root{{--primary:{};}}", brand.fallback_primary));
    let css = format!("{css_vars}\n{}", styles::SHELL_CSS);

    let on_iframe_load = move |_| {
        state.write().frame_loaded = true;
        if !state.read().store.push_enabled {
            return;
        }
        let Some(registration) = push::registration() else {
            return;
        };
        let script = push::inject_script(&registration);
        spawn(async move {
            let _ = document::eval(&script);
        });
    };

    rsx! {
        document::Title { "{brand.app_name}" }
        document::Style { {css} }
        div { class: "ig-root",
            header { class: "ig-header",
                div { class: "ig-brand",
                    span { class: "ig-mark", "{brand.short_name.chars().next().unwrap_or('I')}" }
                    div { class: "ig-brand-text",
                        span { class: "ig-app-name", "{brand.app_name}" }
                        span { class: "ig-subtitle",
                            if let Some(account) = active_account {
                                "{active_brand} · {account}"
                            } else {
                                "{active_brand} · {active_host}"
                            }
                        }
                    }
                }
                nav { class: "ig-actions", "aria-label": "App-Navigation",
                    if !brand.fixed_hoster {
                        button {
                            r#type: "button",
                            class: if route == Route::Hosters { "ig-icon-btn is-active" } else { "ig-icon-btn" },
                            title: "Hoster wechseln",
                            onclick: move |_| {
                                let next = if state.read().route == Route::Hosters { Route::Embed } else { Route::Hosters };
                                state.write().route = next;
                            },
                            {icons::hosts_icon()}
                            span { class: "ig-label", "Hoster" }
                        }
                    }
                    button {
                        r#type: "button",
                        class: if route == Route::Settings { "ig-icon-btn is-active" } else { "ig-icon-btn" },
                        title: "Einstellungen",
                        onclick: move |_| {
                            let next = if state.read().route == Route::Settings { Route::Embed } else { Route::Settings };
                            state.write().route = next;
                        },
                        {icons::settings_icon()}
                        span { class: "ig-label", "Einstellungen" }
                    }
                    button {
                        r#type: "button",
                        class: "ig-icon-btn",
                        title: "Seite neu laden",
                        onclick: move |_| state.write().reload(),
                        {icons::reload_icon()}
                        span { class: "ig-label", "Neu laden" }
                    }
                    if platform.can_open_external_browser() {
                        button {
                            r#type: "button",
                            class: "ig-icon-btn",
                            title: "Im Browser öffnen",
                            onclick: move |_| {
                                if let Some(hoster) = state.read().store.active() {
                                    let base = hoster.embed_base(brand).to_string();
                                    let url = format!("{}{}", base.trim_end_matches('/'), brand.entry_path);
                                    let _ = webbrowser::open(&url);
                                }
                            },
                            {icons::external_icon()}
                            span { class: "ig-label", "Browser" }
                        }
                    }
                }
            }

            main { class: "ig-stage",
                if let Some(url) = embed_url() {
                    iframe {
                        id: "ignite-embed",
                        key: "{frame_serial}",
                        class: "ig-frame",
                        src: "{url}",
                        title: "{active_brand}",
                        allow: "clipboard-read; clipboard-write; fullscreen",
                        onload: on_iframe_load,
                    }
                    if !frame_loaded {
                        div { class: "ig-loading", "aria-live": "polite",
                            span { class: "ig-spinner" }
                            span { "Website wird geladen …" }
                            span { class: "ig-loading-hint",
                                "Bleibt diese Meldung, erlaubt der Hoster das Einbetten nicht (IGNITE_EMBED_ORIGINS)."
                            }
                        }
                    }
                } else if route == Route::Embed {
                    div { class: "ig-empty",
                        h2 { "Kein Hoster verbunden" }
                        p { "Fügen Sie die Adresse Ihres Hosting-Unternehmens hinzu, um fortzufahren." }
                        button {
                            r#type: "button",
                            class: "ig-btn primary",
                            onclick: move |_| state.write().route = Route::Hosters,
                            {icons::plus_icon()}
                            "Hoster hinzufügen"
                        }
                    }
                }

                if route == Route::Hosters {
                    HosterPanel { state, brand }
                }
                if route == Route::Settings {
                    SettingsPanel { state, brand, platform, capabilities: capabilities() }
                }
            }
        }
    }
}

/// Small helper used by the settings screen.
pub(crate) fn app_kind_label(kind: AppKind) -> &'static str {
    match kind {
        AppKind::Mobile => "Ignite Mobile",
        AppKind::AdminMobile => "Ignite Admin",
        AppKind::Discoverer => "Marken-App",
    }
}
