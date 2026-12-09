use dioxus::prelude::*;

use super::icons;
use super::{start_add, Route, ShellState};
use crate::brand::Brand;
use crate::capabilities::Capabilities;
use crate::platform::Platform;

#[component]
pub fn HosterPanel(state: Signal<ShellState>, brand: Brand) -> Element {
    let mut state = state;
    let platform = Platform::current();
    let hosters = state.read().store.hosters.clone();
    let active_id = state.read().store.active.clone();
    let add_url = state.read().add_url.clone();
    let add_busy = state.read().add_busy;
    let add_error = state.read().add_error.clone();
    let add_notice = state.read().add_notice.clone();
    let fixed = brand.fixed_hoster;
    let admin_mode = brand.kind.is_admin();
    let can_remove = hosters.len() > 1 && !fixed;
    let placeholder = if admin_mode {
        "https://elizon.app"
    } else {
        "https://ihr-hoster.de"
    };
    let add_hint = if admin_mode {
        "Geben Sie die normale Adresse des Hosters ein (z. B. https://elizon.app). Die App ermittelt daraus die Admin-Adresse und speichert sie."
    } else {
        "Geben Sie die Adresse der Website oder der API des Hosters ein. Die App liest die Marke, das Theme und die Zahlungsarten aus dem Hoster-Verzeichnis."
    };

    rsx! {
        section { class: "ig-overlay", "aria-label": "Hoster wechseln",
            div { class: "ig-panel",
                div { class: "ig-panel-head",
                    h2 { "Hoster" }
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
                    p { class: "ig-hint",
                        "Die App öffnet die Website des gewählten Hosters. Auf iPhone, iPad, Mac und Android bleiben Shop, Warenkorb und Checkout ausgeblendet; Bestellungen sind dort nicht möglich."
                    }

                    if let Some(notice) = add_notice {
                        p { class: "ig-success", "{notice}" }
                    }

                    p { class: "ig-section-label", "Verbunden" }
                    div { class: "ig-list",
                        for hoster in hosters {
                            {
                                let id_for_select = hoster.id.clone();
                                let id_for_remove = hoster.id.clone();
                                let is_active = active_id.as_deref() == Some(hoster.id.as_str());
                                let summary = Capabilities::for_hoster(brand, &hoster, platform).summary();
                                rsx! {
                                    div { class: if is_active { "ig-card is-active" } else { "ig-card" },
                                        div { class: "ig-card-top",
                                            span { class: "ig-card-title", "{hoster.brand_name}" }
                                            if is_active {
                                                span { class: "ig-badge", "Aktiv" }
                                            }
                                            span { class: "ig-url", style: "margin-left:auto", "{hoster.theme_slug}" }
                                        }
                                        span { class: "ig-url", "{hoster.embed_base(brand)}" }
                                        span { class: "ig-url",
                                            if let Some(account) = &hoster.account {
                                                "Konto: {account.name}"
                                            } else {
                                                "Nicht angemeldet"
                                            }
                                        }
                                        span { class: "ig-url", "{summary}" }
                                        div { class: "ig-row",
                                            if !is_active {
                                                button {
                                                    r#type: "button",
                                                    class: "ig-btn primary",
                                                    onclick: move |_| {
                                                        let mut current = state.write();
                                                        current.store.set_active(&id_for_select);
                                                        current.reload();
                                                    },
                                                    "Verbinden"
                                                }
                                            }
                                            if can_remove {
                                                button {
                                                    r#type: "button",
                                                    class: "ig-btn danger",
                                                    onclick: move |_| {
                                                        let mut current = state.write();
                                                        if current.store.remove(&id_for_remove) {
                                                            current.reload();
                                                        }
                                                    },
                                                    "Entfernen"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if !fixed {
                        p { class: "ig-section-label", "Hoster hinzufügen" }
                        input {
                            class: "ig-input",
                            r#type: "url",
                            inputmode: "url",
                            autocomplete: "off",
                            spellcheck: "false",
                            placeholder: "{placeholder}",
                            value: "{add_url}",
                            disabled: add_busy,
                            oninput: move |event| {
                                let mut current = state.write();
                                current.add_url = event.value();
                                current.add_error = None;
                            },
                        }
                        p { class: "ig-hint", "{add_hint}" }
                        if let Some(error) = add_error {
                            p { class: "ig-error", "{error}" }
                        }
                        button {
                            r#type: "button",
                            class: "ig-btn primary",
                            disabled: add_busy,
                            onclick: move |_| start_add(state, brand),
                            if add_busy {
                                span { class: "ig-spinner" }
                                "Wird geprüft …"
                            } else {
                                {icons::plus_icon()}
                                "Hoster hinzufügen"
                            }
                        }
                    } else {
                        p { class: "ig-hint",
                            "Diese Marken-App ist fest mit ihrem Hoster verbunden."
                        }
                    }
                }
            }
        }
    }
}
