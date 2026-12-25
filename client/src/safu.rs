//! Gives Safu a gaze. The face turns to the pointer or the last touch, and to the words being typed.

use crate::dom::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, HtmlTextAreaElement, PointerEvent};

const FAR: f64 = 260.0; // from this distance on, the eyes are turned all the way

/// How far to turn toward something `dx`, `dy` away: 1 is all the way.
fn gaze(dx: f64, dy: f64) -> (f64, f64) {
    let distance = dx.hypot(dy).max(1.0);
    let turn = (distance / FAR).min(1.0).sqrt();
    (dx / distance * turn, dy / distance * turn)
}

pub fn start() -> Option<()> {
    if !motion() {
        return None;
    }
    let faces = all(".safu-fab, .safu-av");
    let target = Rc::new(Cell::new((0.0, 0.0)));
    let look = {
        let target = target.clone();
        Rc::new(once_per_frame(move || {
            for face in faces.iter().filter(|f| f.offset_width() > 0) {
                let (at, (x, y)) = (face.get_bounding_client_rect(), target.get());
                let (dx, dy) = gaze(x - at.left() - at.width() / 2.0, y - at.top() - at.height() / 2.0);
                var(face, "--gx", &format!("{dx:.2}"));
                var(face, "--gy", &format!("{dy:.2}"));
            }
        }))
    };
    for name in ["pointermove", "pointerdown"] {
        let (target, look) = (target.clone(), look.clone());
        on(&win(), name, move |e| {
            let e: &PointerEvent = e.unchecked_ref();
            target.set((e.client_x().into(), e.client_y().into()));
            look();
        });
    }
    let input = id::<HtmlTextAreaElement>("guideInput")?;
    let field = input.clone();
    on(&input, "input", move |_| {
        let at = field.get_bounding_client_rect();
        let written = (field.value().chars().count() as f64 * 8.0).min(at.width());
        target.set((at.left() + written, at.top() + 20.0));
        look();
    });
    let face = id::<HtmlElement>("guideFace")?;
    let panel = id::<HtmlElement>("guidePanel")?;
    on(&face, "click", move |_| cheer(&panel));
    Some(())
}

/// A short, happy moment.
pub fn cheer(panel: &HtmlElement) {
    class(panel, "is-happy", true);
    let panel = panel.clone();
    after(1700, move || class(&panel, "is-happy", false));
}

#[cfg(test)]
mod tests {
    use super::gaze;

    #[test]
    fn looks_the_right_way_and_never_too_far() {
        let (x, y) = gaze(-900.0, 0.0);
        assert!(x == -1.0 && y == 0.0);
        let (x, y) = gaze(3000.0, 4000.0);
        assert!((x.hypot(y) - 1.0).abs() < 1e-9 && x > 0.0 && y > x);
        assert_eq!(gaze(0.0, 0.0), (0.0, 0.0));
    }
}
