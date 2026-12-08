use std::cell::RefCell;
use std::fmt::Write as FmtWrite;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    MouseEvent, TouchEvent,
};

struct LoopState {
    container: HtmlElement,
    track: HtmlElement,
    seq: HtmlElement,
    seq_width: f64,
    offset: f64,
    velocity: f64,
    target_speed: f64,
    hover_speed: f64,
    is_hovered: bool,
    is_dragging: bool,
    visible: bool,
    last_drag_x: f64,
    last_drag_time: f64,
    drag_velocity: f64,
    last_timestamp: Option<f64>,
    reduced_motion: bool,
    buf: String,
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(container_el) = document.get_element_by_id("logo-loop-container") else {
        return;
    };
    let Some(track_el) = document.get_element_by_id("logo-loop-track") else {
        return;
    };
    let Some(seq_el) = document.get_element_by_id("logo-loop-seq-0") else {
        return;
    };
    let Ok(container) = container_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let Ok(track) = track_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let Ok(seq) = seq_el.dyn_into::<HtmlElement>() else {
        return;
    };

    let is_mobile = window
        .match_media("(hover: none) and (pointer: coarse)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);
    let reduced_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .map(|m| m.matches())
        .unwrap_or(false);

    let target_speed = if is_mobile { 140.0 } else { 180.0 };
    let hover_speed = if is_mobile { 80.0 } else { 100.0 };

    let state = Rc::new(RefCell::new(LoopState {
        container: container.clone(),
        track,
        seq,
        seq_width: 1.0,
        offset: 0.0,
        velocity: target_speed,
        target_speed,
        hover_speed,
        is_hovered: false,
        is_dragging: false,
        visible: true,
        last_drag_x: 0.0,
        last_drag_time: 0.0,
        drag_velocity: 0.0,
        last_timestamp: None,
        reduced_motion,
        buf: String::with_capacity(48),
    }));

    measure_seq(&mut state.borrow_mut());

    let s_res = Rc::clone(&state);
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        measure_seq(&mut s_res.borrow_mut());
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    let s_enter = Rc::clone(&state);
    let on_enter = Closure::<dyn FnMut()>::new(move || {
        s_enter.borrow_mut().is_hovered = true;
    });
    let _ =
        container.add_event_listener_with_callback("mouseenter", on_enter.as_ref().unchecked_ref());
    on_enter.forget();

    let s_leave = Rc::clone(&state);
    let on_leave = Closure::<dyn FnMut()>::new(move || {
        s_leave.borrow_mut().is_hovered = false;
    });
    let _ =
        container.add_event_listener_with_callback("mouseleave", on_leave.as_ref().unchecked_ref());
    on_leave.forget();

    // Mouse drag
    let s_down = Rc::clone(&state);
    let on_down = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        if is_mobile {
            return;
        }
        e.prevent_default();
        let mut s = s_down.borrow_mut();
        s.is_dragging = true;
        s.drag_velocity = 0.0;
        s.last_drag_x = e.client_x() as f64;
        s.last_drag_time = js_sys::Date::now();
        let _ = s.container.style().set_property("cursor", "grabbing");
    });
    let _ =
        container.add_event_listener_with_callback("mousedown", on_down.as_ref().unchecked_ref());
    on_down.forget();

    let s_move = Rc::clone(&state);
    let on_move = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        drag_move(&mut s_move.borrow_mut(), e.client_x() as f64);
    });
    let _ = window.add_event_listener_with_callback("mousemove", on_move.as_ref().unchecked_ref());
    on_move.forget();

    let s_up = Rc::clone(&state);
    let on_up = Closure::<dyn FnMut()>::new(move || {
        drag_end(&mut s_up.borrow_mut());
    });
    let _ = window.add_event_listener_with_callback("mouseup", on_up.as_ref().unchecked_ref());
    on_up.forget();

    // Touch drag
    let s_tstart = Rc::clone(&state);
    let on_tstart = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        if let Some(t) = e.touches().get(0) {
            let mut s = s_tstart.borrow_mut();
            s.is_dragging = true;
            s.drag_velocity = 0.0;
            s.last_drag_x = t.client_x() as f64;
            s.last_drag_time = js_sys::Date::now();
        }
    });
    let _ = container
        .add_event_listener_with_callback("touchstart", on_tstart.as_ref().unchecked_ref());
    on_tstart.forget();

    let s_tmove = Rc::clone(&state);
    let on_tmove = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        if let Some(t) = e.touches().get(0) {
            drag_move(&mut s_tmove.borrow_mut(), t.client_x() as f64);
        }
    });
    let _ =
        container.add_event_listener_with_callback("touchmove", on_tmove.as_ref().unchecked_ref());
    on_tmove.forget();

    let s_tend = Rc::clone(&state);
    let on_tend = Closure::<dyn FnMut()>::new(move || {
        drag_end(&mut s_tend.borrow_mut());
    });
    let _ =
        container.add_event_listener_with_callback("touchend", on_tend.as_ref().unchecked_ref());
    on_tend.forget();

    // Pause offscreen loop updates to eliminate background CPU/DOM writes.
    let s_vis = Rc::clone(&state);
    let obs_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        let raw = entries.get(0);
        if let Some(entry) = raw.dyn_ref::<IntersectionObserverEntry>() {
            let mut s = s_vis.borrow_mut();
            s.visible = entry.is_intersecting();
            if !s.visible {
                s.last_timestamp = None;
            }
        }
    });
    let obs_opts = IntersectionObserverInit::new();
    obs_opts.set_threshold(&JsValue::from_f64(0.0));
    if let Ok(obs) =
        IntersectionObserver::new_with_options(obs_cb.as_ref().unchecked_ref(), &obs_opts)
    {
        obs.observe(&container);
        std::mem::forget(obs);
    }
    obs_cb.forget();

    let s_raf = Rc::clone(&state);
    crate::start_raf_loop(move |ts| {
        let mut s = s_raf.borrow_mut();
        if !s.reduced_motion && s.visible {
            if let Some(prev) = s.last_timestamp {
                let dt = ((ts - prev) / 1000.0).clamp(0.0, 0.1);
                let target = if s.is_dragging {
                    0.0
                } else if s.drag_velocity.abs() > 1.0 {
                    s.drag_velocity *= 0.94;
                    s.drag_velocity
                } else if s.is_hovered {
                    s.hover_speed
                } else {
                    s.target_speed
                };
                let easing = 1.0 - (-dt / 0.1).exp();
                s.velocity += (target - s.velocity) * easing;
                if !s.is_dragging && s.seq_width > 0.0 {
                    s.offset = (s.offset + s.velocity * dt).rem_euclid(s.seq_width);
                    let neg_offset = -s.offset;
                    s.buf.clear();
                    let _ = write!(s.buf, "translate3d({neg_offset:.2}px, 0, 0)");
                    let _ = s.track.style().set_property("transform", &s.buf);
                }
            }
            s.last_timestamp = Some(ts);
        }
    });
}

fn measure_seq(s: &mut LoopState) {
    let rect = s.seq.get_bounding_client_rect();
    if rect.width() > 0.0 {
        s.seq_width = rect.width().ceil();
    }
}

fn drag_move(s: &mut LoopState, client_x: f64) {
    if !s.is_dragging || s.seq_width <= 0.0 {
        return;
    }
    let now = js_sys::Date::now();
    let dt = (now - s.last_drag_time).max(1.0) / 1000.0;
    let delta = client_x - s.last_drag_x;
    s.drag_velocity = (-delta / dt).clamp(-500.0, 500.0);
    s.offset = (s.offset - delta).rem_euclid(s.seq_width);
    let _ = s.track.style().set_property(
        "transform",
        &format!("translate3d({:.2}px, 0, 0)", -s.offset),
    );
    s.last_drag_x = client_x;
    s.last_drag_time = now;
}

fn drag_end(s: &mut LoopState) {
    if !s.is_dragging {
        return;
    }
    s.is_dragging = false;
    let _ = s.container.style().set_property("cursor", "grab");
}
