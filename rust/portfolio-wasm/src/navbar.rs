use crate::analytics::track_custom_event;
use portfolio_core::{NAV_LINKS, PAGE_TITLE};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
    ScrollBehavior, ScrollIntoViewOptions, ScrollLogicalPosition, ScrollToOptions,
};

#[derive(Default)]
struct SpringAxis {
    pos: f64,
    vel: f64,
    target: f64,
}

impl SpringAxis {
    fn snap(&mut self, value: f64) {
        self.pos = value;
        self.vel = 0.0;
        self.target = value;
    }

    fn step(&mut self, dt: f64) -> bool {
        if self.pos == self.target && self.vel == 0.0 {
            return false;
        }
        // Matches Framer Motion spring { stiffness: 380, damping: 28, mass: 0.6 }
        const STIFFNESS: f64 = 380.0;
        const DAMPING: f64 = 28.0;
        const MASS: f64 = 0.6;

        let disp = self.pos - self.target;
        let accel = (-STIFFNESS * disp - DAMPING * self.vel) / MASS;
        self.vel += accel * dt;
        self.pos += self.vel * dt;

        if disp.abs() < 0.08 && self.vel.abs() < 0.08 {
            self.pos = self.target;
            self.vel = 0.0;
        }
        true
    }
}

#[derive(Default)]
struct BubbleSpring {
    el: Option<HtmlElement>,
    initialized: bool,
    /// When true, keeps CSS `left` and `width` (e.g. centered `left:10%;width:80%`) and only springs Y & height.
    horizontal_auto: bool,
    x: SpringAxis,
    y: SpringAxis,
    w: SpringAxis,
    h: SpringAxis,
}

impl BubbleSpring {
    fn set_target(&mut self, rect: (f64, f64, f64, f64)) {
        if matches!(scroll_behavior(), ScrollBehavior::Auto) {
            self.x.snap(rect.0);
            self.y.snap(rect.1);
            self.w.snap(rect.2);
            self.h.snap(rect.3);
            self.initialized = true;
            self.apply(true);
            return;
        }
        if !self.initialized {
            self.x.snap(rect.0);
            self.y.snap(rect.1);
            self.w.snap(rect.2);
            self.h.snap(rect.3);
            self.initialized = true;
            self.apply(true);
        } else {
            self.x.target = rect.0;
            self.y.target = rect.1;
            self.w.target = rect.2;
            self.h.target = rect.3;
        }
    }

    fn step(&mut self, dt: f64) {
        if !self.initialized {
            return;
        }
        let moving = self.x.step(dt) | self.y.step(dt) | self.w.step(dt) | self.h.step(dt);
        if moving {
            self.apply(false);
        }
    }

    fn apply(&self, reveal: bool) {
        let Some(el) = &self.el else {
            return;
        };
        let s = el.style();
        if self.horizontal_auto {
            let _ = s.set_property(
                "transform",
                &format!("translate3d(0, {:.2}px, 0)", self.y.pos),
            );
        } else {
            let _ = s.set_property(
                "transform",
                &format!("translate3d({:.2}px, {:.2}px, 0)", self.x.pos, self.y.pos),
            );
            let _ = s.set_property("width", &format!("{:.2}px", self.w.pos));
        }
        let _ = s.set_property("height", &format!("{:.2}px", self.h.pos));
        if reveal {
            let _ = s.set_property("opacity", "1");
        }
    }
}

struct NavState {
    active: String,
    mobile_open: bool,
    heading_visible: bool,
    is_programmatic_scroll: bool,
    desktop_bubble: BubbleSpring,
    mobile_bubble: BubbleSpring,
    last_ts: Option<f64>,
}

pub fn init() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };

    let desktop_bubble_el = document
        .get_element_by_id("desktop-nav-bubble")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());
    let mobile_bubble_el = document
        .get_element_by_id("mobile-nav-bubble")
        .and_then(|e| e.dyn_into::<HtmlElement>().ok());

    let state = Rc::new(RefCell::new(NavState {
        active: "Home".into(),
        mobile_open: false,
        heading_visible: false,
        is_programmatic_scroll: false,
        desktop_bubble: BubbleSpring {
            el: desktop_bubble_el,
            ..Default::default()
        },
        mobile_bubble: BubbleSpring {
            el: mobile_bubble_el,
            horizontal_auto: true,
            ..Default::default()
        },
        last_ts: None,
    }));

    // Reveal navbar after 500ms matching Hero onComplete
    if let (Some(desktop), Some(mobile)) = (
        document.get_element_by_id("desktop-navbar"),
        document.get_element_by_id("mobile-navbar"),
    ) {
        let s_reveal = Rc::clone(&state);
        let cb = Closure::<dyn FnMut()>::once(move || {
            let _ = desktop
                .class_list()
                .remove_2("-translate-y-20", "opacity-0");
            let _ = desktop.class_list().add_2("translate-y-0", "opacity-100");
            let _ = mobile.class_list().remove_2("-translate-y-20", "opacity-0");
            let _ = mobile.class_list().add_2("translate-y-0", "opacity-100");
            let active = s_reveal.borrow().active.clone();
            update_bubble_targets(&mut s_reveal.borrow_mut(), &active);
        });
        let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            500,
        );
        cb.forget();
    }

    // Wait for fonts & resize to re-measure bubble bounds
    if let Ok(ready) = document.fonts().ready() {
        let s_fonts = Rc::clone(&state);
        let on_fonts = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            let mut s = s_fonts.borrow_mut();
            let active = s.active.clone();
            s.desktop_bubble.initialized = false;
            s.mobile_bubble.initialized = false;
            update_bubble_targets(&mut s, &active);
        });
        let _ = ready.then(&on_fonts);
        on_fonts.forget();
    }

    let s_resize = Rc::clone(&state);
    let on_resize = Closure::<dyn FnMut()>::new(move || {
        let mut s = s_resize.borrow_mut();
        let active = s.active.clone();
        s.desktop_bubble.initialized = false;
        s.mobile_bubble.initialized = false;
        update_bubble_targets(&mut s, &active);
    });
    let _ = window.add_event_listener_with_callback("resize", on_resize.as_ref().unchecked_ref());
    on_resize.forget();

    // Spring animation RAF loop for smooth gliding pill
    let s_raf = Rc::clone(&state);
    crate::start_raf_loop(move |ts| {
        let mut s = s_raf.borrow_mut();
        if let Some(prev) = s.last_ts {
            let dt = ((ts - prev) / 1000.0).clamp(0.001, 0.032);
            s.desktop_bubble.step(dt);
            s.mobile_bubble.step(dt);
        }
        s.last_ts = Some(ts);
    });

    // Wire nav buttons
    if let Ok(buttons) = document.query_selector_all("[data-nav-target]") {
        for i in 0..buttons.length() {
            if let Some(node) = buttons.item(i) {
                if let Ok(btn) = node.dyn_into::<HtmlElement>() {
                    let target = btn.get_attribute("data-nav-target").unwrap_or_default();
                    let s_click = Rc::clone(&state);
                    let on_click =
                        Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
                            e.stop_propagation();
                            navigate_to_section(&target, &s_click);
                        });
                    let _ = btn.add_event_listener_with_callback(
                        "click",
                        on_click.as_ref().unchecked_ref(),
                    );
                    on_click.forget();
                }
            }
        }
    }

    // Hero CTA & data-scroll-target buttons
    if let Ok(ctas) = document.query_selector_all("[data-scroll-target]") {
        for i in 0..ctas.length() {
            if let Some(node) = ctas.item(i) {
                if let Ok(btn) = node.dyn_into::<HtmlElement>() {
                    let target = btn.get_attribute("data-scroll-target").unwrap_or_default();
                    let label = btn.get_attribute("data-cta-label").unwrap_or_default();
                    let on_click = Closure::<dyn FnMut()>::new(move || {
                        if !label.is_empty() {
                            let mut fields = Map::new();
                            fields.insert(
                                "event_category".into(),
                                Value::String("cta_interaction".into()),
                            );
                            fields.insert("event_label".into(), Value::String(label.clone()));
                            fields.insert("button_name".into(), Value::String(label.clone()));
                            fields
                                .insert("destination".into(), Value::String(format!("#{target}")));
                            fields
                                .insert("component_location".into(), Value::String("hero".into()));
                            track_custom_event("cta_click", fields);
                        }
                        scroll_to_id(&target);
                    });
                    let _ = btn.add_event_listener_with_callback(
                        "click",
                        on_click.as_ref().unchecked_ref(),
                    );
                    on_click.forget();
                }
            }
        }
    }

    // Mobile toggle button & backdrop
    if let Some(toggle) = document.get_element_by_id("mobile-nav-toggle") {
        let s_tog = Rc::clone(&state);
        let on_toggle =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let mut s = s_tog.borrow_mut();
                s.mobile_open = !s.mobile_open;
                let active = s.active.clone();
                // Apply open/closed shell classes BEFORE measuring button bounds.
                sync_mobile_menu(&s);
                if s.mobile_open {
                    s.mobile_bubble.initialized = false;
                    update_bubble_targets(&mut s, &active);
                    if event.detail() == 0 {
                        if let Some(first) = web_sys::window()
                            .and_then(|w| w.document())
                            .and_then(|d| {
                                d.query_selector("#mobile-nav-drawer [data-nav-target]")
                                    .ok()
                                    .flatten()
                            })
                            .and_then(|el| el.dyn_into::<HtmlElement>().ok())
                        {
                            let _ = first.focus();
                        }
                    }
                }
            });
        let _ =
            toggle.add_event_listener_with_callback("click", on_toggle.as_ref().unchecked_ref());
        on_toggle.forget();
    }

    let s_keys = Rc::clone(&state);
    let on_key =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            if event.key() != "Escape" || !s_keys.borrow().mobile_open {
                return;
            }
            s_keys.borrow_mut().mobile_open = false;
            sync_mobile_menu(&s_keys.borrow());
            if let Some(toggle) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("mobile-nav-toggle"))
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            {
                let _ = toggle.focus();
            }
            event.prevent_default();
        });
    let _ = document.add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref());
    on_key.forget();

    if let Some(backdrop) = document.get_element_by_id("mobile-nav-backdrop") {
        let s_bg = Rc::clone(&state);
        let on_bg = Closure::<dyn FnMut()>::new(move || {
            s_bg.borrow_mut().mobile_open = false;
            sync_mobile_menu(&s_bg.borrow());
        });
        let _ = backdrop.add_event_listener_with_callback("click", on_bg.as_ref().unchecked_ref());
        on_bg.forget();
    }

    // Scroll to top button
    if let Some(scroll_btn) = document.get_element_by_id("scroll-to-top-btn") {
        let btn_clone = scroll_btn.clone();
        let on_scroll = Closure::<dyn FnMut()>::new(move || {
            let y = web_sys::window()
                .and_then(|w| w.scroll_y().ok())
                .unwrap_or(0.0);
            if y > 300.0 {
                let _ = btn_clone
                    .class_list()
                    .remove_2("opacity-0", "pointer-events-none");
                let _ = btn_clone.class_list().add_1("opacity-100");
            } else {
                let _ = btn_clone
                    .class_list()
                    .add_2("opacity-0", "pointer-events-none");
                let _ = btn_clone.class_list().remove_1("opacity-100");
            }
        });
        let _ =
            window.add_event_listener_with_callback("scroll", on_scroll.as_ref().unchecked_ref());
        on_scroll.forget();

        let on_top_click = Closure::<dyn FnMut()>::new(move || {
            let mut fields = Map::new();
            fields.insert("event_category".into(), Value::String("navigation".into()));
            track_custom_event("scroll_to_top", fields);
            if let Some(w) = web_sys::window() {
                let opts = ScrollToOptions::new();
                opts.set_top(0.0);
                opts.set_behavior(scroll_behavior());
                w.scroll_to_with_scroll_to_options(&opts);
            }
        });
        let _ = scroll_btn
            .add_event_listener_with_callback("click", on_top_click.as_ref().unchecked_ref());
        on_top_click.forget();
    }

    // Section IntersectionObserver
    let s_sec = Rc::clone(&state);
    let sec_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        if s_sec.borrow().is_programmatic_scroll {
            return;
        }
        for i in 0..entries.length() {
            if let Some(entry) = entries.get(i).dyn_ref::<IntersectionObserverEntry>() {
                if entry.is_intersecting() {
                    let id = entry.target().id();
                    if let Some(name) = NAV_LINKS.iter().find(|l| l.eq_ignore_ascii_case(&id)) {
                        let mut s = s_sec.borrow_mut();
                        if s.active != *name {
                            s.active = (*name).into();
                            update_bubble_targets(&mut s, name);
                            drop(s);
                            sync_active_section(name);
                        }
                    }
                }
            }
        }
    });
    let sec_opts = IntersectionObserverInit::new();
    sec_opts.set_root_margin("-35% 0px -65% 0px");
    sec_opts.set_threshold(&JsValue::from_f64(0.0));
    if let Ok(observer) =
        IntersectionObserver::new_with_options(sec_cb.as_ref().unchecked_ref(), &sec_opts)
    {
        for link in NAV_LINKS {
            if let Some(el) = document.get_element_by_id(&link.to_lowercase()) {
                observer.observe(&el);
            }
        }
        std::mem::forget(observer);
    }
    sec_cb.forget();

    // Hide mobile nav when section headings intersect
    let s_head = Rc::clone(&state);
    let visible_headings = js_sys::Set::new(&JsValue::UNDEFINED);
    let head_cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for i in 0..entries.length() {
            if let Some(entry) = entries.get(i).dyn_ref::<IntersectionObserverEntry>() {
                if entry.is_intersecting() {
                    visible_headings.add(entry.target().as_ref());
                } else {
                    visible_headings.delete(entry.target().as_ref());
                }
            }
        }
        s_head.borrow_mut().heading_visible = visible_headings.size() > 0;
        sync_mobile_menu(&s_head.borrow());
    });
    let head_opts = IntersectionObserverInit::new();
    head_opts.set_root_margin("0px 0px -20% 0px");
    head_opts.set_threshold(&JsValue::from_f64(0.0));
    if let Ok(observer) =
        IntersectionObserver::new_with_options(head_cb.as_ref().unchecked_ref(), &head_opts)
    {
        if let Ok(headings) = document.query_selector_all("h2.glass-heading") {
            for i in 0..headings.length() {
                if let Some(node) = headings.item(i) {
                    if let Ok(el) = node.dyn_into::<web_sys::Element>() {
                        observer.observe(&el);
                    }
                }
            }
        }
        std::mem::forget(observer);
    }
    head_cb.forget();
}

fn navigate_to_section(section: &str, state: &Rc<RefCell<NavState>>) {
    let mut fields = Map::new();
    fields.insert("event_category".into(), Value::String("navigation".into()));
    fields.insert("event_label".into(), Value::String(section.into()));
    fields.insert(
        "destination_section".into(),
        Value::String(section.to_lowercase()),
    );
    track_custom_event("navigation_click", fields);

    {
        let mut s = state.borrow_mut();
        s.mobile_open = false;
        s.active = section.into();
        s.is_programmatic_scroll = true;
        update_bubble_targets(&mut s, section);
    }
    sync_mobile_menu(&state.borrow());
    sync_active_section(section);
    scroll_to_id(&section.to_lowercase());

    if let Some(win) = web_sys::window() {
        let s_done = Rc::clone(state);
        let cb = Closure::<dyn FnMut()>::once(move || {
            s_done.borrow_mut().is_programmatic_scroll = false;
        });
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            900,
        );
        cb.forget();
    }
}

fn update_bubble_targets(s: &mut NavState, active: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let desktop = doc
        .query_selector(&format!("#desktop-navbar [data-nav-target=\"{active}\"]"))
        .ok()
        .flatten()
        .and_then(|btn| btn.dyn_into::<HtmlElement>().ok())
        .and_then(|el| {
            let w = el.offset_width() as f64;
            let h = el.offset_height() as f64;
            if w > 0.0 && h > 0.0 {
                Some((el.offset_left() as f64, el.offset_top() as f64, w, h))
            } else {
                None
            }
        });
    let mobile = doc
        .query_selector(&format!(
            "#mobile-nav-drawer [data-nav-target=\"{active}\"]"
        ))
        .ok()
        .flatten()
        .and_then(|btn| btn.dyn_into::<HtmlElement>().ok())
        .and_then(|el| {
            let h = el.offset_height() as f64;
            if h > 0.0 {
                Some((0.0, el.offset_top() as f64, 0.0, h))
            } else {
                None
            }
        });
    if let Some(rect) = desktop {
        s.desktop_bubble.set_target(rect);
    }
    if let Some(rect) = mobile {
        s.mobile_bubble.set_target(rect);
    }
}

fn scroll_behavior() -> ScrollBehavior {
    let reduced = web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|media| media.matches());
    if reduced {
        ScrollBehavior::Auto
    } else {
        ScrollBehavior::Smooth
    }
}

fn scroll_to_id(id: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Some(el) = doc.get_element_by_id(id) {
        let opts = ScrollIntoViewOptions::new();
        opts.set_behavior(scroll_behavior());
        opts.set_block(ScrollLogicalPosition::Start);
        el.scroll_into_view_with_scroll_into_view_options(&opts);
    }
}

fn sync_active_section(active: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if active == "Home" {
        doc.set_title(PAGE_TITLE);
    } else {
        doc.set_title(&format!("{active} | Darshan Gowda G S"));
    }

    if let Some(label) = doc.get_element_by_id("mobile-active-label") {
        label.set_text_content(Some(active));
    }
    if let Some(toggle) = doc.get_element_by_id("mobile-nav-toggle") {
        let _ = toggle.set_attribute("aria-label", &format!("{active} navigation menu"));
    }

    if let Ok(buttons) = doc.query_selector_all("[data-nav-target]") {
        for i in 0..buttons.length() {
            if let Some(node) = buttons.item(i) {
                if let Ok(el) = node.dyn_into::<web_sys::Element>() {
                    let target = el.get_attribute("data-nav-target").unwrap_or_default();
                    let is_active = target == active;
                    let _ =
                        el.set_attribute("data-active", if is_active { "true" } else { "false" });
                    if is_active {
                        let _ = el.class_list().add_1("text-white");
                        let _ = el.class_list().remove_1("text-gray-300");
                    } else {
                        let _ = el.class_list().remove_1("text-white");
                        let _ = el.class_list().add_1("text-gray-300");
                    }
                }
            }
        }
    }
}

fn sync_mobile_menu(s: &NavState) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if let Some(shell) = doc.get_element_by_id("mobile-nav-shell") {
        if s.mobile_open {
            let _ = shell.class_list().remove_1("nav-mobile-closed");
            let _ = shell.class_list().add_1("nav-mobile-open");
        } else {
            let _ = shell.class_list().remove_1("nav-mobile-open");
            let _ = shell.class_list().add_1("nav-mobile-closed");
        }

        if !s.mobile_open && s.heading_visible {
            let _ =
                shell
                    .class_list()
                    .add_3("-translate-y-[200%]", "opacity-0", "pointer-events-none");
        } else {
            let _ = shell.class_list().remove_3(
                "-translate-y-[200%]",
                "opacity-0",
                "pointer-events-none",
            );
        }
    }
    if let Some(toggle) = doc.get_element_by_id("mobile-nav-toggle") {
        let _ = toggle.set_attribute(
            "aria-expanded",
            if s.mobile_open { "true" } else { "false" },
        );
        if s.mobile_open {
            let _ = toggle
                .class_list()
                .add_2("opacity-0", "pointer-events-none");
        } else {
            let _ = toggle
                .class_list()
                .remove_2("opacity-0", "pointer-events-none");
        }
    }
    if let Some(drawer) = doc.get_element_by_id("mobile-nav-drawer") {
        if s.mobile_open {
            let _ = drawer.remove_attribute("inert");
            let _ = drawer
                .class_list()
                .remove_2("opacity-0", "pointer-events-none");
            let _ = drawer.class_list().add_1("opacity-100");
        } else {
            let _ = drawer.set_attribute("inert", "");
            let _ = drawer
                .class_list()
                .add_2("opacity-0", "pointer-events-none");
            let _ = drawer.class_list().remove_1("opacity-100");
        }
    }
    if let Some(backdrop) = doc.get_element_by_id("mobile-nav-backdrop") {
        if s.mobile_open {
            let _ = backdrop.class_list().remove_1("hidden");
        } else {
            let _ = backdrop.class_list().add_1("hidden");
        }
    }
}
