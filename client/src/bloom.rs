//! The skill flower. Picking a petal works without this, since petals are radio
//! buttons. This holds the flower on screen while the page scrolls and turns it from
//! petal to petal, and adds spinning by hand and a slight tilt toward the mouse.

use crate::dom::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlInputElement, PointerEvent, ScrollBehavior, ScrollToOptions};

#[derive(Clone, Copy)]
struct Grip {
    angle: f64, // where the pointer was last, seen from the middle
    moved: f64, // degrees so far, to tell a spin from a tap
}

struct Bloom {
    track: HtmlElement, // much taller than the screen while pinned; its scroll turns the flower
    flower: HtmlElement,
    side: HtmlElement,
    picks: Vec<HtmlInputElement>,
    turn: Cell<f64>,
    grip: Cell<Option<Grip>>,
    spun: Cell<bool>,
    pinned: Cell<bool>,
}

const TAP: f64 = 4.0;
const JUMP: f64 = 25.0; // degrees; smaller steps follow the scroll closely, larger ones swing round
const TILT: f64 = 5.0;

/// The petal closest to the side that faces the text.
fn nearest(turn: f64, face: f64, count: usize) -> usize {
    let step = 360.0 / count as f64;
    ((face - turn) / step).round().rem_euclid(count as f64) as usize
}

/// The turn that brings a petal to the text, as close to the current turn as possible.
fn settle(turn: f64, face: f64, petal: f64, count: usize) -> f64 {
    let base = face - petal * 360.0 / count as f64;
    base + 360.0 * ((turn - base) / 360.0).round()
}

/// Which petal faces the text after this share of the scroll. Between two petals it is a
/// fraction, and it rests a while on each one so there is time to read.
fn petal_at(share: f64, count: usize) -> f64 {
    let at = (share * count as f64 - 0.5).clamp(0.0, count as f64 - 1.0);
    let step = ((at.fract() - 0.25) / 0.5).clamp(0.0, 1.0);
    at.floor() + step * step * (3.0 - 2.0 * step)
}

/// The short way between two angles, -180 to 180.
fn between(from: f64, to: f64) -> f64 {
    (to - from + 180.0).rem_euclid(360.0) - 180.0
}

impl Bloom {
    /// Petals face right on wide screens and down on narrow ones. The stylesheet decides.
    fn face(&self) -> f64 {
        let style = win().get_computed_style(&self.flower).ok().flatten();
        let face = style.and_then(|s| s.get_property_value("--face").ok());
        face.and_then(|f| f.trim().trim_end_matches("deg").parse().ok()).unwrap_or(0.0)
    }

    fn picked(&self) -> usize {
        self.picks.iter().position(|p| p.checked()).unwrap_or(0)
    }

    fn set(&self, turn: f64) {
        self.turn.set(turn);
        var(&self.flower, "--turn", &format!("{turn:.2}deg"));
    }

    fn pick(&self, petal: usize) {
        if petal != self.picked() {
            self.picks[petal].set_checked(true);
        }
    }

    /// Turns the flower to the picked petal, and moves the page to the matching place.
    /// The flower is pinned, so that jump cannot be seen.
    fn rest(&self) {
        let petal = self.picked();
        class(&self.flower, "is-rolling", false);
        self.set(settle(self.turn.get(), self.face(), petal as f64, self.picks.len()));
        if self.pinned.get() {
            let (start, length) = self.run();
            let to = ScrollToOptions::new();
            to.set_top(start + length * (petal as f64 + 0.5) / self.picks.len() as f64);
            to.set_behavior(ScrollBehavior::Instant);
            win().scroll_to_with_scroll_to_options(&to);
        }
    }

    /// Where the pinned scroll starts, and how long it is.
    fn run(&self) -> (f64, f64) {
        let nav = nav_height();
        let length = self.track.offset_height() as f64 - (view_height() - nav);
        (page_top(&self.track) - nav, length.max(1.0))
    }

    /// Pins only when flower and text fit on the screen together.
    fn fit(&self) {
        let (flower, side) = (self.flower.offset_height() as f64, self.side.offset_height() as f64);
        let stacked = self.face() != 0.0;
        let need = if stacked { flower + side + 24.0 } else { flower.max(side) };
        let pinned = motion() && need <= view_height() - nav_height();
        self.pinned.set(pinned);
        class(&self.track, "is-pinned", pinned);
    }

    fn follow(&self, y: f64) {
        if !self.pinned.get() || self.grip.get().is_some() {
            return;
        }
        let (start, length) = self.run();
        let petal = petal_at((y - start) / length, self.picks.len());
        let turn = settle(self.turn.get(), self.face(), petal, self.picks.len());
        class(&self.flower, "is-rolling", (turn - self.turn.get()).abs() < JUMP);
        self.set(turn);
        self.pick(petal.round() as usize);
    }

    fn angle(&self, e: &PointerEvent) -> f64 {
        let r = self.flower.get_bounding_client_rect();
        let (x, y) = (r.left() + r.width() / 2.0, r.top() + r.height() / 2.0);
        (e.client_y() as f64 - y).atan2(e.client_x() as f64 - x).to_degrees()
    }

    fn drag(&self, e: &PointerEvent) {
        let Some(grip) = self.grip.get() else {
            return;
        };
        let angle = self.angle(e);
        let step = between(grip.angle, angle);
        let moved = grip.moved + step;
        self.grip.set(Some(Grip { angle, moved }));
        if !self.spun.get() {
            if moved.abs() < TAP {
                return;
            }
            self.spun.set(true);
            class(&self.flower, "is-held", true);
            let _ = self.flower.set_pointer_capture(e.pointer_id());
        }
        self.set(self.turn.get() + step);
        self.pick(nearest(self.turn.get(), self.face(), self.picks.len()));
    }

    fn release(&self) {
        if self.grip.take().is_some() && self.spun.get() {
            class(&self.flower, "is-held", false);
            self.rest();
        }
    }
}

fn nav_height() -> f64 {
    id::<HtmlElement>("nav").map_or(0.0, |nav| nav.offset_height() as f64)
}

pub fn start() -> Option<()> {
    let flower = id::<HtmlElement>("bloom")?;
    let track = id::<HtmlElement>("bloomTrack")?;
    let side = one(&track, ".bloom-side")?;
    let picks: Vec<HtmlInputElement> = all("[name=skill]").into_iter().filter_map(|p| p.dyn_into().ok()).collect();
    if picks.is_empty() {
        return None;
    }
    let bloom = Rc::new(Bloom {
        track,
        flower,
        side,
        picks,
        turn: Cell::new(0.0),
        grip: Cell::new(None),
        spun: Cell::new(false),
        pinned: Cell::new(false),
    });
    bloom.fit();
    for pick in &bloom.picks {
        let me = bloom.clone();
        on(pick, "change", move |_| me.rest());
    }
    let me = bloom.clone();
    on_size(move || {
        me.fit();
        if !me.pinned.get() {
            me.rest();
        }
    });
    let me = bloom.clone();
    on_scroll(move |y| me.follow(y));
    let me = bloom.clone();
    on(&bloom.flower, "pointerdown", move |e| {
        let e: &PointerEvent = e.unchecked_ref();
        me.spun.set(false);
        if e.is_primary() && e.button() == 0 {
            me.grip.set(Some(Grip { angle: me.angle(e), moved: 0.0 }));
        }
    });
    let me = bloom.clone();
    on(&bloom.flower, "pointermove", move |e| {
        let e: &PointerEvent = e.unchecked_ref();
        me.drag(e);
        if motion() && e.pointer_type() == "mouse" {
            let r = me.flower.get_bounding_client_rect();
            let x = (e.client_x() as f64 - r.left()) / r.width() - 0.5;
            let y = (e.client_y() as f64 - r.top()) / r.height() - 0.5;
            var(&me.flower, "--tilt-x", &format!("{:.1}deg", -y * TILT));
            var(&me.flower, "--tilt-y", &format!("{:.1}deg", x * TILT));
        }
    });
    let me = bloom.clone();
    on(&bloom.flower, "pointerleave", move |_| {
        unset(&me.flower, "--tilt-x");
        unset(&me.flower, "--tilt-y");
    });
    for end in ["pointerup", "pointercancel"] {
        let me = bloom.clone();
        on(&win(), end, move |_| me.release());
    }
    // Letting go over a petal after a spin should not pick that petal.
    let me = bloom.clone();
    on(&bloom.flower, "click", move |e| {
        if me.spun.replace(false) {
            e.prevent_default();
        }
    });
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_petal_can_face_the_text() {
        for face in [0.0, 90.0] {
            for petal in 0..6 {
                assert_eq!(nearest(settle(500.0, face, petal as f64, 6), face, 6), petal);
            }
        }
    }

    #[test]
    fn turns_the_short_way() {
        assert_eq!(settle(0.0, 0.0, 5.0, 6), 60.0);
        assert_eq!(settle(-300.0, 0.0, 0.0, 6), -360.0);
        assert_eq!(between(170.0, -170.0), 20.0);
    }

    #[test]
    fn scrolling_shows_every_petal_in_order() {
        assert_eq!(petal_at(-1.0, 6), 0.0);
        assert_eq!(petal_at(2.0, 6), 5.0);
        for petal in 0..6 {
            assert_eq!(petal_at((petal as f64 + 0.5) / 6.0, 6).round(), petal as f64);
        }
        let way: Vec<f64> = (0..=600).map(|n| petal_at(n as f64 / 600.0, 6)).collect();
        assert!(way.windows(2).all(|w| w[0] <= w[1]));
    }
}
