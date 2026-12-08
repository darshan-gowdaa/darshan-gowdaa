use std::cell::RefCell;
use std::fmt::Write as FmtWrite;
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
    rect_doc: (f64, f64, f64, f64),
    buf: String,
    value: [f64; 3],
    velocity: [f64; 3],
    target: [f64; 3],
    last_timestamp: Option<f64>,
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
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
        rect_doc: (0.0, 0.0, 0.0, 0.0),
        buf: String::with_capacity(64),
        value: [0.0, 0.0, 1.0],
        velocity: [0.0; 3],
        target: [0.0, 0.0, 1.0],
        last_timestamp: None,
    }));
    let _ = state
        .borrow()
        .card
        .style()
        .set_property("transition", "none");
    cache_rect(&mut state.borrow_mut());

    let s_res = Rc::clone(&state);
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        cache_rect(&mut s_res.borrow_mut());
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    let s_move = Rc::clone(&state);
    let on_mouse_move = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        let mut s = s_move.borrow_mut();
        if s.rect_doc.2 <= 0.0 {
            cache_rect(&mut s);
        }
        apply_tilt(&mut s, e.client_x() as f64, e.client_y() as f64);
    });
    let _ = figure
        .add_event_listener_with_callback("mousemove", on_mouse_move.as_ref().unchecked_ref());
    on_mouse_move.forget();

    let s_enter = Rc::clone(&state);
    let on_mouse_enter = Closure::<dyn FnMut()>::new(move || {
        let mut s = s_enter.borrow_mut();
        cache_rect(&mut s);
        set_hovered(&s, true);
    });
    let _ = figure
        .add_event_listener_with_callback("mouseenter", on_mouse_enter.as_ref().unchecked_ref());
    on_mouse_enter.forget();

    let s_leave = Rc::clone(&state);
    let on_mouse_leave = Closure::<dyn FnMut()>::new(move || {
        reset_tilt(&mut s_leave.borrow_mut());
    });
    let _ = figure
        .add_event_listener_with_callback("mouseleave", on_mouse_leave.as_ref().unchecked_ref());
    on_mouse_leave.forget();

    let s_tstart = Rc::clone(&state);
    let on_touch_start = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        let mut s = s_tstart.borrow_mut();
        cache_rect(&mut s);
        set_hovered(&s, true);
        if let Some(t) = e.touches().get(0) {
            apply_tilt(&mut s, t.client_x() as f64, t.client_y() as f64);
        }
    });
    let _ = figure
        .add_event_listener_with_callback("touchstart", on_touch_start.as_ref().unchecked_ref());
    on_touch_start.forget();

    let s_tmove = Rc::clone(&state);
    let on_touch_move = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        e.prevent_default();
        if let Some(t) = e.touches().get(0) {
            apply_tilt(
                &mut s_tmove.borrow_mut(),
                t.client_x() as f64,
                t.client_y() as f64,
            );
        }
    });
    let _ = figure
        .add_event_listener_with_callback("touchmove", on_touch_move.as_ref().unchecked_ref());
    on_touch_move.forget();

    let s_tend = Rc::clone(&state);
    let on_touch_end = Closure::<dyn FnMut()>::new(move || {
        reset_tilt(&mut s_tend.borrow_mut());
    });
    let _ =
        figure.add_event_listener_with_callback("touchend", on_touch_end.as_ref().unchecked_ref());
    let _ = figure
        .add_event_listener_with_callback("touchcancel", on_touch_end.as_ref().unchecked_ref());
    on_touch_end.forget();

    let s_raf = Rc::clone(&state);
    crate::start_raf_loop(move |timestamp| {
        let mut s = s_raf.borrow_mut();
        let dt = s.last_timestamp.map_or(1.0 / 60.0, |last| {
            ((timestamp - last) / 1000.0).clamp(0.0, 0.05)
        });
        s.last_timestamp = Some(timestamp);
        if (0..3).all(|i| (s.value[i] - s.target[i]).abs() < 0.0001 && s.velocity[i].abs() < 0.0001)
        {
            return;
        }
        for i in 0..3 {
            let (value, velocity) =
                portfolio_core::spring_step(s.value[i], s.velocity[i], s.target[i], 20.0, dt);
            s.value[i] = value;
            s.velocity[i] = velocity;
        }
        let [x, y, scale] = s.value;
        s.buf.clear();
        let _ = write!(
            s.buf,
            "rotateX({x:.3}deg) rotateY({y:.3}deg) scale({scale:.4})"
        );
        let _ = s.card.style().set_property("transform", &s.buf);
    });
}

fn cache_rect(s: &mut TiltState) {
    let (sx, sy) = crate::current_scroll();
    let rect = s.figure.get_bounding_client_rect();
    s.rect_doc = (
        rect.left() + sx,
        rect.top() + sy,
        rect.width(),
        rect.height(),
    );
}

fn apply_tilt(s: &mut TiltState, client_x: f64, client_y: f64) {
    let (left, top, width, height) = s.rect_doc;
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let (sx, sy) = crate::current_scroll();
    let offset_x = (client_x + sx) - left - width / 2.0;
    let offset_y = (client_y + sy) - top - height / 2.0;
    let rot_x = (offset_y / (height / 2.0)) * -s.rotate_amplitude;
    let rot_y = (offset_x / (width / 2.0)) * s.rotate_amplitude;

    s.target = [rot_x, rot_y, s.scale_on_hover];
}

fn set_hovered(s: &TiltState, hovered: bool) {
    if let Some(glow) = &s.glow {
        let dur = if hovered { "1s" } else { "4s" };
        let _ = glow.style().set_property("animation-duration", dur);
    }
}

fn reset_tilt(s: &mut TiltState) {
    set_hovered(s, false);
    s.target = [0.0, 0.0, 1.0];
}
