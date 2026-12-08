use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

mod analytics;
mod contact;
mod light_rays;
mod logo_loop;
mod navbar;
mod reveal;
mod text_pressure;
mod tilted_card;

type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

/// Returns current window scroll offsets `(scroll_x, scroll_y)` in CSS pixels.
pub(crate) fn current_scroll() -> (f64, f64) {
    web_sys::window()
        .map(|w| (w.scroll_x().unwrap_or(0.0), w.scroll_y().unwrap_or(0.0)))
        .unwrap_or((0.0, 0.0))
}

/// Starts a recurring `requestAnimationFrame` loop without duplicating closure wiring.
pub(crate) fn start_raf_loop(mut tick: impl FnMut(f64) + 'static) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let f: RafCallback = Rc::new(RefCell::new(None));
    let g = Rc::clone(&f);

    *g.borrow_mut() = Some(Closure::new(move |ts: f64| {
        tick(ts);
        if let Some(win) = web_sys::window() {
            if let Some(cb) = f.borrow().as_ref() {
                let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
            }
        }
    }));

    if let Some(cb) = g.borrow().as_ref() {
        let _ = window.request_animation_frame(cb.as_ref().unchecked_ref());
    };
}

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    reveal::init();
    navbar::init();
    light_rays::init();
    text_pressure::init();
    tilted_card::init();
    logo_loop::init();
    contact::init();
    analytics::init_link_tracking();
}
