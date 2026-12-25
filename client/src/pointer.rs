//! Cards that lean toward the mouse, and light that follows it.

use crate::dom::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, PointerEvent};

const LEAN: [(&str, f64); 6] =
    [(".proj-card", 3.2), (".rs-card", 4.0), (".ach", 1.8), (".tl-block", 3.8), (".edu", 2.5), (".bx-card", 2.8)];

pub fn start() {
    if !fine_pointer() {
        return;
    }
    for el in all(".nav-pill, .nav .sq-btn, .hire, .brand, .rail-btn, .badge, .roles span") {
        follow(&el, |el, x, y, _, _| {
            var(el, "--lx", &format!("{x:.0}px"));
            var(el, "--ly", &format!("{y:.0}px"));
            class(el, "lit", true);
        });
        let me = el.clone();
        on(&el, "pointerleave", move |_| class(&me, "lit", false));
    }
    for el in all(".proj-card, .rs-card, .tl-block, .edu, .ach, .c-row, .form") {
        follow(&el, |el, x, y, _, _| {
            var(el, "--mx", &format!("{x:.0}px"));
            var(el, "--my", &format!("{y:.0}px"));
        });
    }
    if !motion() {
        return;
    }
    for (selector, degrees) in LEAN {
        for el in all(selector) {
            follow(&el, move |el, _, _, px, py| {
                let (rx, ry) = (-py * degrees * 2.0, px * degrees * 2.0);
                var(el, "transform", &format!("perspective(1000px) rotateX({rx:.2}deg) rotateY({ry:.2}deg)"));
            });
            let me = el.clone();
            on(&el, "pointerleave", move |_| unset(&me, "transform"));
        }
    }
}

/// Calls back with the pointer's place in pixels, and as -0.5 to 0.5 of the size.
fn follow(el: &HtmlElement, f: impl Fn(&HtmlElement, f64, f64, f64, f64) + 'static) {
    let me = el.clone();
    on(el, "pointermove", move |e| {
        let e: &PointerEvent = e.unchecked_ref();
        if e.pointer_type() != "mouse" {
            return;
        }
        let r = me.get_bounding_client_rect();
        let (x, y) = (e.client_x() as f64 - r.left(), e.client_y() as f64 - r.top());
        f(&me, x, y, x / r.width() - 0.5, y / r.height() - 0.5);
    });
}
