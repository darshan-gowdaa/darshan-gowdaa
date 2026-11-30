use js_sys::{Array, Object, Reflect};
use serde_json::{Map, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

/// Wires click analytics for elements carrying `data-track-event` and `data-track-payload`.
pub fn init_link_tracking() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(nodes) = document.query_selector_all("[data-track-event]") else {
        return;
    };
    for i in 0..nodes.length() {
        let Some(node) = nodes.item(i) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<web_sys::Element>() else {
            continue;
        };
        let event_name = el.get_attribute("data-track-event").unwrap_or_default();
        let payload_str = el.get_attribute("data-track-payload").unwrap_or_default();
        if event_name.is_empty() {
            continue;
        }
        let on_click = Closure::<dyn FnMut()>::new(move || {
            let fields: Map<String, Value> = serde_json::from_str(&payload_str).unwrap_or_default();
            track_custom_event(&event_name, fields);
        });
        let _ = el.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref());
        on_click.forget();
    }
}

/// Pushes an analytics event object onto `window.dataLayer` and invokes `window.gtag` if present.
pub fn track_custom_event(event_name: &str, mut fields: Map<String, Value>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    if let Ok(href) = window.location().href() {
        fields.insert("page_location".into(), Value::String(href));
    }
    if let Ok(path) = window.location().pathname() {
        fields.insert("page_path".into(), Value::String(path));
    }

    let obj = Object::new();
    let _ = Reflect::set(
        &obj,
        &JsValue::from_str("event"),
        &JsValue::from_str(event_name),
    );
    for (k, v) in &fields {
        let js_val = json_to_js(v);
        let _ = Reflect::set(&obj, &JsValue::from_str(k), &js_val);
    }

    if let Ok(existing) = Reflect::get(&window, &JsValue::from_str("dataLayer")) {
        if existing.is_undefined() || existing.is_null() {
            let arr = Array::new();
            let _ = arr.push(&obj);
            let _ = Reflect::set(&window, &JsValue::from_str("dataLayer"), &arr);
        } else {
            let arr = Array::from(&existing);
            let _ = arr.push(&obj);
        }
    }

    if let Ok(gtag_val) = Reflect::get(&window, &JsValue::from_str("gtag")) {
        if let Ok(func) = gtag_val.dyn_into::<js_sys::Function>() {
            let ga_obj = Object::new();
            for (k, v) in &fields {
                let _ = Reflect::set(&ga_obj, &JsValue::from_str(k), &json_to_js(v));
            }
            let _ = func.call3(
                &JsValue::NULL,
                &JsValue::from_str("event"),
                &JsValue::from_str(event_name),
                &ga_obj,
            );
        }
    }
}

fn json_to_js(v: &Value) -> JsValue {
    match v {
        Value::Null => JsValue::NULL,
        Value::Bool(b) => JsValue::from_bool(*b),
        Value::Number(n) => n.as_f64().map(JsValue::from_f64).unwrap_or(JsValue::NULL),
        Value::String(s) => JsValue::from_str(s),
        _ => JsValue::from_str(&v.to_string()),
    }
}
