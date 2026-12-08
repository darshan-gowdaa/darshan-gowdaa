use portfolio_core::{smooth_step, text_pressure_attr, text_pressure_dist};
use std::cell::RefCell;
use std::fmt::Write as FmtWrite;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    MouseEvent, TouchEvent,
};

struct CharSpan {
    el: HtmlElement,
    x_pct: f64,
    y_pct: f64,
}

struct PressureState {
    container: HtmlElement,
    title: HtmlElement,
    spans: Vec<CharSpan>,
    mouse_x: f64,
    mouse_y: f64,
    cursor_x: f64,
    cursor_y: f64,
    prev_mouse_x: f64,
    prev_mouse_y: f64,
    is_touch: bool,
    visible: bool,
    title_rect: (f64, f64, f64, f64),
    last_timestamp: Option<f64>,
    font_size: Option<f64>,
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let Some(container_el) = document.get_element_by_id("text-pressure-container") else {
        return;
    };
    let Some(title_el) = document.get_element_by_id("text-pressure-title") else {
        return;
    };
    let Ok(container) = container_el.dyn_into::<HtmlElement>() else {
        return;
    };
    let Ok(title) = title_el.dyn_into::<HtmlElement>() else {
        return;
    };

    let Ok(node_list) = title.query_selector_all("span[data-char]") else {
        return;
    };
    let mut spans = Vec::new();
    for i in 0..node_list.length() {
        if let Some(node) = node_list.item(i) {
            if let Ok(el) = node.dyn_into::<HtmlElement>() {
                spans.push(CharSpan {
                    el,
                    x_pct: 0.0,
                    y_pct: 0.0,
                });
            }
        }
    }
    if spans.is_empty() {
        return;
    }

    let rect = container.get_bounding_client_rect();
    let cx = rect.left() + rect.width() / 2.0;
    let cy = rect.top() + rect.height() / 2.0;

    let state = Rc::new(RefCell::new(PressureState {
        container: container.clone(),
        title,
        spans,
        mouse_x: cx,
        mouse_y: cy,
        cursor_x: cx,
        cursor_y: cy,
        prev_mouse_x: cx - 1.0,
        prev_mouse_y: cy - 1.0,
        is_touch: false,
        visible: true,
        title_rect: (0.0, 0.0, 1.0, 1.0),
        last_timestamp: None,
        font_size: None,
    }));

    measure_layout(&mut state.borrow_mut());

    // Resize listener
    let state_resize = Rc::clone(&state);
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        measure_layout(&mut state_resize.borrow_mut());
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    // Wait for fonts ready
    if let Ok(ready) = document.fonts().ready() {
        let state_fonts = Rc::clone(&state);
        let on_fonts = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            measure_layout(&mut state_fonts.borrow_mut());
        });
        let _ = ready.then(&on_fonts);
        on_fonts.forget();
    }

    // Re-measure once hero entrance scale animation settles
    {
        let state_settle = Rc::clone(&state);
        let cb = Closure::<dyn FnMut()>::once(move || {
            measure_layout(&mut state_settle.borrow_mut());
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            800,
        );
        cb.forget();
    }

    // Mouse / touch tracking (document coordinates so scroll never shifts pressure center)
    let state_mouse = Rc::clone(&state);
    let on_mouse = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
        let (sx, sy) = crate::current_scroll();
        let mut s = state_mouse.borrow_mut();
        s.is_touch = false;
        s.cursor_x = e.client_x() as f64 + sx;
        s.cursor_y = e.client_y() as f64 + sy;
    });
    let _ = window.add_event_listener_with_callback("mousemove", on_mouse.as_ref().unchecked_ref());
    on_mouse.forget();

    let state_touch = Rc::clone(&state);
    let on_touch = Closure::<dyn FnMut(TouchEvent)>::new(move |e: TouchEvent| {
        if let Some(touch) = e.touches().get(0) {
            let (sx, _) = crate::current_scroll();
            let mut s = state_touch.borrow_mut();
            s.is_touch = true;
            s.cursor_x = touch.client_x() as f64 + sx;
        }
    });
    let _ = window.add_event_listener_with_callback("touchmove", on_touch.as_ref().unchecked_ref());
    on_touch.forget();

    // IntersectionObserver
    let state_obs = Rc::clone(&state);
    let obs_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        if let Some(entry) = entries.get(0).dyn_ref::<IntersectionObserverEntry>() {
            state_obs.borrow_mut().visible = entry.is_intersecting();
        }
    });
    let opts = IntersectionObserverInit::new();
    opts.set_threshold(&JsValue::from_f64(0.0));
    if let Ok(observer) =
        IntersectionObserver::new_with_options(obs_cb.as_ref().unchecked_ref(), &opts)
    {
        observer.observe(&container);
        std::mem::forget(observer);
    }
    obs_cb.forget();

    let state_raf = Rc::clone(&state);
    let reduced_motion = window
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten();
    crate::start_raf_loop(move |timestamp| {
        if reduced_motion.as_ref().is_some_and(|media| media.matches()) {
            return;
        }
        let mut s = state_raf.borrow_mut();
        if s.visible {
            let dt = s.last_timestamp.map_or(1.0 / 60.0, |last| {
                ((timestamp - last) / 1000.0).clamp(0.0, 0.05)
            });
            s.last_timestamp = Some(timestamp);
            s.mouse_x = smooth_step(s.mouse_x, s.cursor_x, dt, 0.08);
            s.mouse_y = smooth_step(s.mouse_y, s.cursor_y, dt, 0.08);

            // Skip DOM writes when cursor hasn't meaningfully moved
            let dx = s.mouse_x - s.prev_mouse_x;
            let dy = s.mouse_y - s.prev_mouse_y;
            if dx * dx + dy * dy < 0.01 {
                return;
            }
            s.prev_mouse_x = s.mouse_x;
            s.prev_mouse_y = s.mouse_y;

            let (tx, ty, tw, th) = s.title_rect;
            let max_dist = (tw / 2.0).max(1.0);
            if s.is_touch {
                s.cursor_y = ty + th / 2.0;
                s.mouse_y = s.cursor_y;
            }

            let mx = s.mouse_x;
            let my = s.mouse_y;

            // Index loop: s.spans borrowed per-index so we can use a local buf (no borrow conflict)
            let mut buf = String::with_capacity(48);
            #[allow(clippy::needless_range_loop)]
            for i in 0..s.spans.len() {
                let cx = tx + s.spans[i].x_pct * tw;
                let cy = ty + s.spans[i].y_pct * th;
                let d = text_pressure_dist(mx, my, cx, cy);
                let wdth = text_pressure_attr(d, max_dist, 5.0, 200.0);
                let wght = text_pressure_attr(d, max_dist, 100.0, 900.0);
                let ital = text_pressure_attr(d, max_dist, 0.0, 1.0);
                buf.clear();
                let _ = write!(buf, "'wght' {wght:.2}, 'wdth' {wdth:.2}, 'ital' {ital:.2}");
                let _ = s.spans[i]
                    .el
                    .style()
                    .set_property("font-variation-settings", &buf);
            }
        } else {
            s.last_timestamp = None;
        }
    });
}

fn measure_layout(s: &mut PressureState) {
    s.prev_mouse_x = f64::INFINITY;
    let container_rect = s.container.get_bounding_client_rect();
    let count = (s.spans.len() as f64 / 2.0).max(1.0);
    let font_size = (container_rect.width() / count).max(24.0);
    if s.font_size != Some(font_size) {
        let _ = s
            .title
            .style()
            .set_property("font-size", &format!("{font_size}px"));
        s.font_size = Some(font_size);
    }

    let (sx, sy) = crate::current_scroll();
    let parent_rect = s.title.get_bounding_client_rect();
    s.title_rect = (
        parent_rect.left() + sx,
        parent_rect.top() + sy,
        parent_rect.width(),
        parent_rect.height(),
    );

    let pw = parent_rect.width().max(1.0);
    let ph = parent_rect.height().max(1.0);
    for span in &mut s.spans {
        let r = span.el.get_bounding_client_rect();
        span.x_pct = (r.left() + r.width() / 2.0 - parent_rect.left()) / pw;
        span.y_pct = (r.top() + r.height() / 2.0 - parent_rect.top()) / ph;
    }
}
