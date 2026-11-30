use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, Window,
};

fn apply_reveal(target: &Element, visible: bool) {
    if let Ok(html_el) = target.clone().dyn_into::<HtmlElement>() {
        let style = html_el.style();
        if visible {
            if let Some(delay) = target.get_attribute("data-reveal-delay") {
                let _ = style.set_property("transition-delay", &format!("{delay}ms"));
            } else {
                let _ = style.remove_property("transition-delay");
            }
        } else {
            // Reset instantly on reverse-out so scrolling up doesn't stall behind stagger delays.
            let _ = style.set_property("transition-delay", "0ms");
        }
    }

    let classes = target.class_list();
    if visible {
        let _ = classes.add_1("is-visible");
    } else {
        let _ = classes.remove_1("is-visible");
    }
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    init_scroll_reveals(&document);
    init_timeline_spine(&window, &document);
}

fn init_scroll_reveals(document: &web_sys::Document) {
    let Ok(elements) = document.query_selector_all("[data-reveal]") else {
        return;
    };

    let cb = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new(
        move |entries: js_sys::Array, obs: IntersectionObserver| {
            for i in 0..entries.length() {
                let raw = entries.get(i);
                let Some(entry) = raw.dyn_ref::<IntersectionObserverEntry>() else {
                    continue;
                };
                let target = entry.target();
                let once = target
                    .get_attribute("data-reveal-once")
                    .is_some_and(|v| v == "true");

                if entry.is_intersecting() {
                    apply_reveal(&target, true);
                    if once {
                        obs.unobserve(&target);
                    }
                } else if entry.bounding_client_rect().top() <= 0.0 {
                    // Element scrolled past the top of viewport; keep visible so sections above never vanish.
                    apply_reveal(&target, true);
                } else if !once {
                    // GSAP ScrollTrigger `play none none reverse` behavior on scroll-back-up.
                    apply_reveal(&target, false);
                }
            }
        },
    );

    let opts = IntersectionObserverInit::new();
    opts.set_threshold(&JsValue::from_f64(0.01));
    opts.set_root_margin("0px 0px -10% 0px");

    if let Ok(observer) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &opts)
    {
        for i in 0..elements.length() {
            if let Some(node) = elements.item(i) {
                if let Ok(el) = node.dyn_into::<Element>() {
                    observer.observe(&el);
                }
            }
        }
        std::mem::forget(observer);
    }
    cb.forget();
}

fn update_spine(window: &Window, section: &Element, spine: &HtmlElement) {
    let vh = window
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    let rect = section.get_bounding_client_rect();
    let height = rect.height().max(1.0);
    let trigger_y = vh * 0.72;
    let progress = ((trigger_y - rect.top()) / height).clamp(0.0, 1.0);
    let _ = spine
        .style()
        .set_property("transform", &format!("scaleY({progress:.4})"));
}

fn init_timeline_spine(window: &Window, document: &web_sys::Document) {
    let Some(section) = document.get_element_by_id("experience") else {
        return;
    };
    let Some(spine_el) = document.get_element_by_id("experience-timeline-spine") else {
        return;
    };
    let Ok(spine) = spine_el.dyn_into::<HtmlElement>() else {
        return;
    };

    update_spine(window, &section, &spine);

    let scheduled = Rc::new(Cell::new(false));
    let win_raf = window.clone();
    let sec_raf = section.clone();
    let spine_raf = spine.clone();
    let sched_raf = Rc::clone(&scheduled);

    let raf_cb = Rc::new(Closure::<dyn FnMut(f64)>::new(move |_| {
        sched_raf.set(false);
        update_spine(&win_raf, &sec_raf, &spine_raf);
    }));

    let win_evt = window.clone();
    let sched_evt = Rc::clone(&scheduled);
    let raf_evt = Rc::clone(&raf_cb);
    let on_scroll_or_resize = Closure::<dyn FnMut()>::new(move || {
        if !sched_evt.replace(true) {
            let _ = win_evt.request_animation_frame((*raf_evt).as_ref().unchecked_ref());
        }
    });

    let _ = window
        .add_event_listener_with_callback("scroll", on_scroll_or_resize.as_ref().unchecked_ref());
    let _ = window
        .add_event_listener_with_callback("resize", on_scroll_or_resize.as_ref().unchecked_ref());
    on_scroll_or_resize.forget();
    std::mem::forget(raf_cb);
}
