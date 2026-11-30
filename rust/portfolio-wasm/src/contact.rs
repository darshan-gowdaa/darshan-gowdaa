use crate::analytics::track_custom_event;
use portfolio_core::{validate_contact_form, ContactFormInput};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Headers, HtmlButtonElement, HtmlFormElement, HtmlInputElement, HtmlTextAreaElement, Request,
    RequestInit, RequestMode, Response,
};

#[derive(Serialize)]
struct ApiContactPayload<'a> {
    name: &'a str,
    email: &'a str,
    subject: &'a str,
    message: &'a str,
}

#[derive(Deserialize)]
struct ApiContactResponse {
    ok: bool,
    message: String,
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(form_el) = document.get_element_by_id("contact-form") else {
        return;
    };
    let Ok(form) = form_el.dyn_into::<HtmlFormElement>() else {
        return;
    };

    let form_started = Rc::new(Cell::new(false));
    for id in ["name", "email", "subject", "message"] {
        if let Some(field) = document.get_element_by_id(id) {
            let started = Rc::clone(&form_started);
            let on_focus = Closure::<dyn FnMut()>::new(move || {
                if !started.get() {
                    started.set(true);
                    let mut fields = Map::new();
                    fields.insert(
                        "event_category".into(),
                        Value::String("form_engagement".into()),
                    );
                    fields.insert("event_label".into(), Value::String("contact_form".into()));
                    fields.insert("form_name".into(), Value::String("contact_form".into()));
                    track_custom_event("form_start", fields);
                }
            });
            let _ =
                field.add_event_listener_with_callback("focus", on_focus.as_ref().unchecked_ref());
            on_focus.forget();
        }
    }

    let started_submit = Rc::clone(&form_started);
    let on_submit = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
        e.prevent_default();
        let Some(win) = web_sys::window() else {
            return;
        };
        let Some(doc) = win.document() else {
            return;
        };

        let input = ContactFormInput {
            name: read_input(&doc, "name"),
            email: read_input(&doc, "email"),
            subject: read_input(&doc, "subject"),
            message: read_textarea(&doc, "message"),
        };

        if let Err(err) = validate_contact_form(&input) {
            let msg = err.to_string();
            track_form_submit(false, &msg, "");
            show_toast(false, &msg);
            return;
        }

        set_submitting(&doc, true);
        let started_flag = Rc::clone(&started_submit);
        wasm_bindgen_futures::spawn_local(async move {
            let result = send_contact(&input).await;
            if let Some(d) = web_sys::window().and_then(|w| w.document()) {
                set_submitting(&d, false);
                match result {
                    Ok(resp) if resp.ok => {
                        show_toast(true, &resp.message);
                        track_form_submit(true, "", &input.subject);
                        started_flag.set(false);
                        clear_form(&d);
                    }
                    Ok(resp) => {
                        show_toast(false, &resp.message);
                        track_form_submit(false, &resp.message, "");
                    }
                    Err(err_msg) => {
                        show_toast(false, "Failed to send message. Please try again later.");
                        track_form_submit(false, &err_msg, "");
                    }
                }
            }
        });
    });

    let _ = form.add_event_listener_with_callback("submit", on_submit.as_ref().unchecked_ref());
    on_submit.forget();
}

async fn send_contact(input: &ContactFormInput) -> Result<ApiContactResponse, String> {
    let window = web_sys::window().ok_or_else(|| "window missing".to_string())?;
    let form_el = window
        .document()
        .and_then(|d| d.get_element_by_id("contact-form"));

    let (service_id, template_id, public_key) = form_el
        .as_ref()
        .map(|el| {
            (
                el.get_attribute("data-emailjs-service").unwrap_or_default(),
                el.get_attribute("data-emailjs-template")
                    .unwrap_or_default(),
                el.get_attribute("data-emailjs-key").unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    if !service_id.is_empty() && !template_id.is_empty() && !public_key.is_empty() {
        let now_str = js_sys::Date::new_0()
            .to_locale_string("en-US", &JsValue::UNDEFINED)
            .as_string()
            .unwrap_or_default();
        let emailjs_body = serde_json::json!({
            "service_id": service_id,
            "template_id": template_id,
            "user_id": public_key,
            "template_params": {
                "name": input.name,
                "email": input.email,
                "title": input.subject,
                "message": format!(
                    "Name: {}\nEmail: {}\nSubject: {}\n\nMessage:\n{}",
                    input.name, input.email, input.subject, input.message
                ),
                "time": now_str,
            }
        });

        let opts = RequestInit::new();
        opts.set_method("POST");
        opts.set_mode(RequestMode::Cors);
        opts.set_body(&JsValue::from_str(&emailjs_body.to_string()));

        let headers = Headers::new().map_err(|e| format!("{e:?}"))?;
        headers
            .set("Content-Type", "application/json")
            .map_err(|e| format!("{e:?}"))?;
        opts.set_headers(&headers);

        let req =
            Request::new_with_str_and_init("https://api.emailjs.com/api/v1.0/email/send", &opts)
                .map_err(|e| format!("{e:?}"))?;
        let resp_val = JsFuture::from(window.fetch_with_request(&req))
            .await
            .map_err(|e| format!("{e:?}"))?;
        let resp: Response = resp_val
            .dyn_into()
            .map_err(|_| "invalid response".to_string())?;
        if resp.ok() {
            return Ok(ApiContactResponse {
                ok: true,
                message: "Message sent successfully!".into(),
            });
        }
        let err_text = JsFuture::from(resp.text().map_err(|e| format!("{e:?}"))?)
            .await
            .ok()
            .and_then(|v| v.as_string())
            .unwrap_or_else(|| "Email delivery failed".into());
        return Ok(ApiContactResponse {
            ok: false,
            message: if err_text.is_empty() {
                "Failed to send message. Please try again later.".into()
            } else {
                err_text
            },
        });
    }

    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::SameOrigin);
    let body = serde_json::to_string(&ApiContactPayload {
        name: &input.name,
        email: &input.email,
        subject: &input.subject,
        message: &input.message,
    })
    .map_err(|e| e.to_string())?;
    opts.set_body(&JsValue::from_str(&body));

    let headers = Headers::new().map_err(|e| format!("{e:?}"))?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|e| format!("{e:?}"))?;
    opts.set_headers(&headers);

    let req =
        Request::new_with_str_and_init("/api/contact", &opts).map_err(|e| format!("{e:?}"))?;
    let resp_val = JsFuture::from(window.fetch_with_request(&req))
        .await
        .map_err(|e| format!("{e:?}"))?;
    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "invalid response".to_string())?;
    let text_val = JsFuture::from(resp.text().map_err(|e| format!("{e:?}"))?)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let text = text_val.as_string().unwrap_or_default();
    serde_json::from_str::<ApiContactResponse>(&text).map_err(|e| e.to_string())
}

fn read_input(doc: &web_sys::Document, id: &str) -> String {
    doc.get_element_by_id(id)
        .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
        .map(|i| i.value())
        .unwrap_or_default()
}

fn read_textarea(doc: &web_sys::Document, id: &str) -> String {
    doc.get_element_by_id(id)
        .and_then(|el| el.dyn_into::<HtmlTextAreaElement>().ok())
        .map(|t| t.value())
        .unwrap_or_default()
}

fn clear_form(doc: &web_sys::Document) {
    for id in ["name", "email", "subject"] {
        if let Some(el) = doc
            .get_element_by_id(id)
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
        {
            el.set_value("");
        }
    }
    if let Some(el) = doc
        .get_element_by_id("message")
        .and_then(|e| e.dyn_into::<HtmlTextAreaElement>().ok())
    {
        el.set_value("");
    }
}

fn set_submitting(doc: &web_sys::Document, submitting: bool) {
    if let Some(btn) = doc
        .get_element_by_id("contact-submit-btn")
        .and_then(|e| e.dyn_into::<HtmlButtonElement>().ok())
    {
        btn.set_disabled(submitting);
        if let Some(label) = doc.get_element_by_id("contact-submit-label") {
            label.set_text_content(Some(if submitting {
                "Sending..."
            } else {
                "Send Message"
            }));
        }
    }
}

fn show_toast(success: bool, message: &str) {
    let Some(win) = web_sys::window() else {
        return;
    };
    let Some(doc) = win.document() else {
        return;
    };
    let Some(toast) = doc.get_element_by_id("contact-toast") else {
        return;
    };
    let Some(msg_el) = doc.get_element_by_id("contact-toast-message") else {
        return;
    };
    msg_el.set_text_content(Some(message));

    if success {
        let _ = toast
            .class_list()
            .remove_3("bg-red-500/10", "border-red-500/20", "text-red-400");
        let _ =
            toast
                .class_list()
                .add_3("bg-green-500/10", "border-green-500/20", "text-green-400");
    } else {
        let _ =
            toast
                .class_list()
                .remove_3("bg-green-500/10", "border-green-500/20", "text-green-400");
        let _ = toast
            .class_list()
            .add_3("bg-red-500/10", "border-red-500/20", "text-red-400");
    }
    let _ = toast
        .class_list()
        .remove_3("opacity-0", "-translate-y-4", "pointer-events-none");
    let _ = toast.class_list().add_2("opacity-100", "translate-y-0");

    let cb = Closure::<dyn FnMut()>::once(move || {
        if let Some(t) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("contact-toast"))
        {
            let _ = t
                .class_list()
                .add_3("opacity-0", "-translate-y-4", "pointer-events-none");
            let _ = t.class_list().remove_2("opacity-100", "translate-y-0");
        }
    });
    let _ = win
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), 5000);
    cb.forget();
}

fn track_form_submit(success: bool, error_message: &str, subject: &str) {
    let mut fields = Map::new();
    fields.insert("form_name".into(), Value::String("contact_form".into()));
    if success {
        fields.insert(
            "event_category".into(),
            Value::String("lead_generation".into()),
        );
        fields.insert("event_label".into(), Value::String("contact_form".into()));
        fields.insert("form_status".into(), Value::String("success".into()));
        fields.insert(
            "lead_type".into(),
            Value::String("portfolio_contact".into()),
        );
        fields.insert("inquiry_subject".into(), Value::String(subject.into()));
        track_custom_event("generate_lead", fields);
    } else {
        fields.insert(
            "event_category".into(),
            Value::String("form_engagement".into()),
        );
        fields.insert(
            "event_label".into(),
            Value::String("contact_form_error".into()),
        );
        fields.insert("form_status".into(), Value::String("failure".into()));
        fields.insert(
            "error_message".into(),
            Value::String(if error_message.is_empty() {
                "Validation error".into()
            } else {
                error_message.into()
            }),
        );
        track_custom_event("form_error", fields);
    }
}
