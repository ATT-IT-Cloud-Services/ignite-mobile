use dioxus::prelude::*;

use super::icons;
use super::{app_kind_label, Route, ShellState};
use crate::brand::Brand;
use crate::capabilities::Capabilities;
use crate::hosters::PaymentPolicy;
use crate::platform::Platform;
use crate::push;

#[component]
pub fn SettingsPanel(
    state: Signal<ShellState>,
    brand: Brand,
    platform: Platform,
    capabilities: Option<Capabilities>,
) -> Element {
    let mut state = state;
    let push_enabled = state.read().store.push_enabled;
    let active = state.read().store.active().cloned();
    let summary = capabilities
        .as_ref()
        .map(|caps| caps.summary())
        .unwrap_or_else(|| "Kein Hoster verbunden".to_string());
    let brand_name = active
        .as_ref()
        .map(|hoster| hoster.brand_name.clone())
        .unwrap_or_else(|| "—".to_string());
    let theme_slug = active
        .as_ref()
        .map(|hoster| hoster.theme_slug.clone())
        .unwrap_or_else(|| "—".to_string());
    let host_url = active
        .as_ref()
        .map(|hoster| hoster.embed_base(brand).to_string())
        .unwrap_or_else(|| "—".to_string());
    let account_name = active
        .as_ref()
        .and_then(|hoster| hoster.account.as_ref())
        .map(|account| account.name.clone())
        .unwrap_or_else(|| "Nicht angemeldet".to_string());
    let account_email = active
        .as_ref()
        .and_then(|hoster| {
            hoster
                .account
                .as_ref()
                .and_then(|account| account.email.clone())
        })
        .unwrap_or_default();
    let push_hint = if platform.is_desktop() {
        "Benachrichtigungen aus der App und Ihrem Hoster-Konto."
    } else {
        "Benachrichtigungen über den Push-Dienst Ihres Geräts."
    };
    let version = env!("CARGO_PKG_VERSION");
    let bundle_id = brand.bundle_id;
    let payment_policy = state.read().store.payment_policy;
    let commerce = capabilities
        .as_ref()
        .map(|caps| caps.commerce)
        .unwrap_or(false);

    rsx! {
        section { class: "ig-overlay", "aria-label": "Einstellungen",
            div { class: "ig-panel",
                div { class: "ig-panel-head",
                    h2 { "Einstellungen" }
                    button {
                        r#type: "button",
                        class: "ig-icon-btn",
                        title: "Schließen",
                        style: "margin-left:auto",
                        onclick: move |_| state.write().route = Route::Embed,
                        {icons::close_icon()}
                    }
                }
                div { class: "ig-panel-body",
                    div { class: "ig-toggle-row",
                        div {
                            strong { "Push-Benachrichtigungen" }
                            span { "{push_hint}" }
                        }
                        button {
                            r#type: "button",
                            class: if push_enabled { "ig-switch on" } else { "ig-switch" },
                            "aria-pressed": if push_enabled { "true" } else { "false" },
                            title: if push_enabled { "Ausschalten" } else { "Einschalten" },
                            onclick: move |_| {
                                let next = !state.read().store.push_enabled;
                                if !next {
                                    if let Some(registration) = push::registration() {
                                        let script = push::remove_script(&registration);
                                        spawn(async move {
                                            let _ = document::eval(&script);
                                        });
                                    }
                                }
                                state.write().store.mark_push(next);
                                state.write().reload();
                            }
                        }
                    }

                    p { class: "ig-section-label", "Zahlungsverfügbarkeit" }
                    p { class: "ig-hint",
                        "Die App gibt diese Auswahl an die Website und die API weiter. Auf iPhone, iPad, Mac und Android ist sie unabhängig davon immer ausgeschaltet."
                    }
                    div { class: "ig-row",
                        for policy in [PaymentPolicy::All, PaymentPolicy::BalanceOnly, PaymentPolicy::None] {
                            button {
                                r#type: "button",
                                class: if payment_policy == policy { "ig-btn primary" } else { "ig-btn" },
                                disabled: !commerce,
                                title: if commerce { policy.label() } else { "Auf dieser Plattform nicht verfügbar" },
                                onclick: move |_| {
                                    state.write().store.mark_payment_policy(policy);
                                    state.write().reload();
                                },
                                "{policy.label()}"
                            }
                        }
                    }

                    p { class: "ig-section-label", "Verbindung" }
                    div { class: "ig-card",
                        div { class: "ig-kv", span { "App" } span { "{app_kind_label(brand.kind)}" } }
                        div { class: "ig-kv", span { "Plattform" } span { "{platform}" } }
                        div { class: "ig-kv", span { "Hoster" } span { "{brand_name}" } }
                        div { class: "ig-kv", span { "Adresse" } span { "{host_url}" } }
                        div { class: "ig-kv", span { "Konto" } span { "{account_name}" } }
                        if !account_email.is_empty() {
                            div { class: "ig-kv", span { "E-Mail" } span { "{account_email}" } }
                        }
                        div { class: "ig-kv", span { "Theme" } span { "{theme_slug}" } }
                        div { class: "ig-kv", span { "Berechtigungen" } span { "{summary}" } }
                    }

                    p { class: "ig-section-label", "Aktionen" }
                    div { class: "ig-row",
                        button {
                            r#type: "button",
                            class: "ig-btn",
                            onclick: move |_| state.write().reload(),
                            {icons::reload_icon()}
                            "Neu laden"
                        }
                        if platform.can_open_external_browser() {
                            button {
                                r#type: "button",
                                class: "ig-btn",
                                onclick: move |_| {
                                    if let Some(hoster) = state.read().store.active() {
                                        let base = hoster.embed_base(brand).to_string();
                                        let url = format!("{}{}", base.trim_end_matches('/'), brand.entry_path);
                                        let _ = webbrowser::open(&url);
                                    }
                                },
                                {icons::external_icon()}
                                "Im Browser"
                            }
                        }
                        if !brand.fixed_hoster {
                            button {
                                r#type: "button",
                                class: "ig-btn",
                                onclick: move |_| state.write().route = Route::Hosters,
                                {icons::hosts_icon()}
                                "Hoster"
                            }
                        }
                    }

                    p { class: "ig-section-label", "Über" }
                    div { class: "ig-card",
                        div { class: "ig-kv", span { "Version" } span { "{version}" } }
                        div { class: "ig-kv", span { "Kennung" } span { "{bundle_id}" } }
                        p { class: "ig-hint",
                            "Diese App ist ein nativer Rahmen um die Website Ihres Hosters. Sie speichert kein Passwort und kein Sitzungs-Token; die Anmeldung bleibt in der Webview, das öffentliche Profil (Name/E-Mail) wird für die Anbieterauswahl lokal gespeichert."
                        }
                    }
                }
            }
        }
    }
}
