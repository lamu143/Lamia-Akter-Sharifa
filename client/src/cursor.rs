//! The letter pointer: a small badge with the owner's initial, a fading trail and a ring on click.
//! The normal pointer is hidden only while this one runs; fields and dialogs keep the normal one.

use crate::dom::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, PointerEvent};

const FIELD: &str = "input:not([type=radio]), textarea, dialog";
const LINK: &str = "a, button, .petal, [role=button]";
const TEXT: &str = "p, h1, h2, h3, li, dt, dd, label, small";
const TRAIL_EVERY: f64 = 48.0; // milliseconds between two dots

/// A few elements used in turn, so nothing is created while the pointer moves.
struct Pool {
    els: Vec<HtmlElement>,
    next: Cell<usize>,
}

impl Pool {
    fn new(layer: &Element, name: &str, size: usize) -> Option<Pool> {
        let els = (0..size).map(|_| span(layer, name)).collect::<Option<_>>()?;
        Some(Pool { els, next: Cell::new(0) })
    }

    /// Plays the next element at this spot. Two equal animations take turns, so it always restarts.
    fn play(&self, (x, y): (f64, f64)) {
        let n = self.next.replace(self.next.get() + 1);
        let el = &self.els[n % self.els.len()];
        let odd = n / self.els.len() % 2 == 1;
        var(el, "translate", &format!("{x}px {y}px"));
        class(el, "go-a", !odd);
        class(el, "go-b", odd);
    }
}

fn span(parent: &Element, name: &str) -> Option<HtmlElement> {
    let el: HtmlElement = doc().create_element("span").ok()?.unchecked_into();
    el.set_class_name(name);
    parent.append_child(&el).ok()?;
    Some(el)
}

fn tilt(dx: f64, dy: f64) -> f64 {
    (dx * 0.36 + dy * 0.12).clamp(-16.0, 16.0)
}

fn mode(over: Option<Element>) -> &'static str {
    let inside = |list| over.as_ref().and_then(|t| t.closest(list).ok().flatten()).is_some();
    match () {
        _ if inside(FIELD) => "is-field",
        _ if inside(LINK) => "is-link",
        _ if inside(TEXT) => "is-text",
        _ => "",
    }
}

pub fn start() -> Option<()> {
    if !fine_pointer() || !motion() {
        return None;
    }
    let letter = one(&root(), ".bn-first")?.text_content()?.trim().chars().next()?;
    let layer = span(doc().body()?.as_ref(), "cursor-layer")?;
    let cursor = span(doc().body()?.as_ref(), "cursor")?;
    attr(&layer, "aria-hidden", "true");
    attr(&cursor, "aria-hidden", "true");
    let tip = span(&cursor, "cursor-tip")?;
    let mark = span(&tip, "cursor-letter")?;
    mark.set_text_content(Some(&letter.to_string()));

    let dots = Pool::new(&layer, "trail", 8)?;
    for (i, dot) in dots.els.iter().enumerate() {
        var(dot, "background", &format!("var(--trail-{})", i % 4 + 1));
    }
    let rings = Pool::new(&layer, "click-ring", 3)?;

    let spot = Rc::new(Cell::new((0.0, 0.0)));
    let lean = Rc::new(Cell::new(0.0));
    let draw = {
        let (cursor, spot, lean) = (cursor.clone(), spot.clone(), lean.clone());
        once_per_frame(move || {
            let (x, y) = spot.get();
            var(&cursor, "translate", &format!("{x}px {y}px"));
            var(&cursor, "--tilt", &format!("{:.1}deg", lean.get()));
        })
    };

    let (me, at) = (cursor.clone(), spot.clone());
    let (now, last) = (Cell::new(""), Cell::new(0.0));
    on(&win(), "pointermove", move |e| {
        let p: &PointerEvent = e.unchecked_ref();
        let mouse = p.pointer_type() != "touch";
        class(&root(), "has-cursor", mouse);
        class(&me, "is-on", mouse);
        if !mouse {
            return;
        }
        let ((x, y), (px, py)) = ((p.client_x() as f64, p.client_y() as f64), at.get());
        at.set((x, y));
        lean.set(tilt(x - px, y - py));
        draw();
        let new = mode(e.target().and_then(|t| t.dyn_into().ok()));
        let old = now.replace(new);
        if old != new {
            [old, new].iter().filter(|m| !m.is_empty()).for_each(|m| class(&me, m, *m == new));
        }
        if new.is_empty() && e.time_stamp() - last.get() > TRAIL_EVERY {
            last.set(e.time_stamp());
            dots.play((x, y));
        }
    });

    let me = cursor.clone();
    on(&win(), "pointerdown", move |e| {
        if e.unchecked_ref::<PointerEvent>().pointer_type() != "touch" {
            class(&me, "is-down", true);
            rings.play(spot.get());
        }
    });
    for name in ["pointerup", "pointercancel"] {
        let me = cursor.clone();
        on(&win(), name, move |_| class(&me, "is-down", false));
    }
    on(&root(), "pointerleave", move |_| class(&cursor, "is-on", false));
    Some(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn leans_with_the_hand_but_never_far() {
        assert_eq!(super::tilt(0.0, 0.0), 0.0);
        assert_eq!(super::tilt(500.0, 0.0), 16.0);
        assert_eq!(super::tilt(-500.0, 0.0), -16.0);
    }
}
