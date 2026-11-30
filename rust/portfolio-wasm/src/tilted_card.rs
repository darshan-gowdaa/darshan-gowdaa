use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, MouseEvent, TouchEvent};

struct TiltState {
    figure: HtmlElement,
    card: HtmlElement,
    glow: Option<HtmlElement>,
    rotate_amplitude: f64,
    scale_on_hover: f64,
}

pub fn init() {
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(fig_el) = document.get_element_by_id("tilted-card") else {
        return;
    };
    let Some(card_el) = document.get_element_by_id("tilted-card-inner") else {
        return;
    };
    let Ok(figure) = fig_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let Ok(card) = card_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let glow = document
        .get_element_by_id("tilted-card-glow")
        .and_then(|el| el.dyn_into::<HtmlElement>().ok());

    let state = Rc::new(RefCell::new(TiltState {
        figure: figure.clone(),
        card,
        glow,
        rotate_amplitude: 30.0,
        scale_on_hover: 1.15,
    }));

    let s_move = Rc::clone(&state);
    let on_mouse_move = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        apply_tilt(&s_move.borrow(), e.client_x() as f64, e.client_y() as f64);
    });
    let _ = figure
        .add_event_listener_with_callback("mousemove", on_mouse_move.as_ref().unchecked_ref());
    on_mouse_move.forget();

    let s_enter = Rc::clone(&state);
    let on_mouse_enter = Closure::<dyn FnMut()>::new(move || {
        set_hovered(&s_enter.borrow(), true);
    });
    let _ = figure
        .add_event_listener_with_callback("mouseenter", on_mouse_enter.as_ref().unchecked_ref());
    on_mouse_enter.forget();

    let s_leave = Rc::clone(&state);
    let on_mouse_leave = Closure::<dyn FnMut()>::new(move || {
        reset_tilt(&s_leave.borrow());
    });
    let _ = figure
        .add_event_listener_with_callback("mouseleave", on_mouse_leave.as_ref().unchecked_ref());
    on_mouse_leave.forget();

    let s_tstart = Rc::clone(&state);
    let on_touch_start = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        let s = s_tstart.borrow();
        set_hovered(&s, true);
        if let Some(t) = e.touches().get(0) {
            apply_tilt(&s, t.client_x() as f64, t.client_y() as f64);
        }
    });
    let _ = figure
        .add_event_listener_with_callback("touchstart", on_touch_start.as_ref().unchecked_ref());
    on_touch_start.forget();

    let s_tmove = Rc::clone(&state);
    let on_touch_move = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        e.prevent_default();
        if let Some(t) = e.touches().get(0) {
            apply_tilt(&s_tmove.borrow(), t.client_x() as f64, t.client_y() as f64);
        }
    });
    let _ = figure
        .add_event_listener_with_callback("touchmove", on_touch_move.as_ref().unchecked_ref());
    on_touch_move.forget();

    let s_tend = Rc::clone(&state);
    let on_touch_end = Closure::<dyn FnMut()>::new(move || {
        reset_tilt(&s_tend.borrow());
    });
    let _ =
        figure.add_event_listener_with_callback("touchend", on_touch_end.as_ref().unchecked_ref());
    let _ = figure
        .add_event_listener_with_callback("touchcancel", on_touch_end.as_ref().unchecked_ref());
    on_touch_end.forget();
}

fn apply_tilt(s: &TiltState, client_x: f64, client_y: f64) {
    let rect = s.figure.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let offset_x = client_x - rect.left() - rect.width() / 2.0;
    let offset_y = client_y - rect.top() - rect.height() / 2.0;
    let rot_x = (offset_y / (rect.height() / 2.0)) * -s.rotate_amplitude;
    let rot_y = (offset_x / (rect.width() / 2.0)) * s.rotate_amplitude;

    let transform = format!(
        "rotateX({rot_x:.2}deg) rotateY({rot_y:.2}deg) scale({})",
        s.scale_on_hover
    );
    let _ = s.card.style().set_property("transform", &transform);
}

fn set_hovered(s: &TiltState, hovered: bool) {
    if let Some(glow) = &s.glow {
        let dur = if hovered { "1s" } else { "4s" };
        let _ = glow.style().set_property("animation-duration", dur);
    }
}

fn reset_tilt(s: &TiltState) {
    set_hovered(s, false);
    let _ = s
        .card
        .style()
        .set_property("transform", "rotateX(0deg) rotateY(0deg) scale(1)");
}
