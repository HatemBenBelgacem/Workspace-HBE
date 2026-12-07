//! Knöpfe, um ein Diagramm als Bild zu kopieren (PNG) oder herunterzuladen (PNG, JPG).
//!
//! Die Umwandlung macht `public/diagramm-bild.js` im Browser.

use std::time::Duration;

use leptos::{html, prelude::*};

#[cfg(feature = "hydrate")]
mod browser {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = hbeBild, js_name = ausgeben)]
        pub fn ausgeben(element: &JsValue, name: &str, aktion: &str, on_done: &JsValue);
    }
}

/// Knopfgruppe "Bild kopieren", "PNG", "JPG" mit Rückmeldung.
///
/// `ziel` ist das Element mit dem Diagramm: Es enthält ein `<svg>` oder ist die Zeichenfläche
/// des BPMN-Editors. `name` wird zum Dateinamen beim Herunterladen.
#[component]
pub fn BildAktionen(
    ziel: NodeRef<html::Div>,
    #[prop(into)] name: Signal<String>,
) -> impl IntoView {
    // Rückmeldung: (erfolgreich, Text); verschwindet nach einigen Sekunden.
    let status = RwSignal::new(None::<(bool, String)>);
    let counter = StoredValue::new(0u32);

    let melden = move |ok: bool, text: String| {
        let nummer = counter.get_value() + 1;
        counter.set_value(nummer);
        status.set(Some((ok, text)));
        set_timeout(
            move || {
                if counter.get_value() == nummer {
                    status.set(None);
                }
            },
            Duration::from_secs(if ok { 3 } else { 8 }),
        );
    };

    let ausgeben = move |aktion: &'static str| {
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen::prelude::*;
            let Some(el) = ziel.get_untracked() else { return };
            let on_done = Closure::<dyn FnMut(bool, String)>::new(melden).into_js_value();
            browser::ausgeben(el.as_ref(), &name.get_untracked(), aktion, &on_done);
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (aktion, ziel, name, melden);
    };

    view! {
        <div class="flex flex-wrap items-center gap-2">
            <div class="join">
                <button
                    class="btn btn-sm join-item"
                    title="Diagramm als PNG-Bild in die Zwischenablage kopieren, z. B. zum Einfügen in Word oder PowerPoint"
                    on:click=move |_| ausgeben("kopieren")
                >
                    "⧉ Bild kopieren"
                </button>
                <button
                    class="btn btn-sm join-item"
                    title="Als PNG-Bild herunterladen"
                    on:click=move |_| ausgeben("png")
                >
                    "Export .png"
                </button>
                <button
                    class="btn btn-sm join-item"
                    title="Als JPG-Bild herunterladen"
                    on:click=move |_| ausgeben("jpg")
                >
                    "Export .jpg"
                </button>
            </div>
            {move || {
                status.get().map(|(ok, text)| {
                    view! {
                        <span class="text-sm" class:text-success=ok class:text-error=!ok role="status">
                            {text}
                        </span>
                    }
                })
            }}
        </div>
    }
}
