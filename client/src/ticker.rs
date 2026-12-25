//! Rows of tools that drift sideways forever. A copy of the row follows the
//! original, and the animation jumps back exactly one row width.

use crate::dom::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const PIXELS_PER_SECOND: f64 = 38.0;

pub fn start() {
    if !motion() {
        return;
    }
    for row in all(".ticker") {
        let seen = Rc::new(Cell::new(0.0));
        on_size(move || {
            // Phones fire resize when the address bar hides; only width matters here.
            if view_width() != seen.replace(view_width()) {
                loop_row(&row);
            }
        });
    }
}

fn loop_row(row: &HtmlElement) -> Option<()> {
    let track = one(row, ".track")?;
    all_in(&track, ".clone").iter().for_each(|c| c.remove());
    class(row, "looping", true);

    let gap = win().get_computed_style(&track).ok()??.get_property_value("column-gap").ok()?;
    let gap: f64 = gap.trim_end_matches("px").parse().unwrap_or(12.0);
    let originals = all_in(&track, ".tech");
    let (first, last) = (originals.first()?, originals.last()?);
    let width = (last.offset_left() + last.offset_width() - first.offset_left()) as f64 + gap;
    if width < 60.0 {
        return None;
    }
    for _ in 0..copies(row.client_width() as f64, width) {
        for item in &originals {
            let copy: HtmlElement = item.clone_node_with_deep(true).ok()?.unchecked_into();
            class(&copy, "clone", true);
            attr(&copy, "aria-hidden", "true");
            let _ = track.append_child(&copy);
        }
    }
    var(&track, "--loop", &format!("{width}px"));
    var(&track, "--dur", &format!("{:.1}s", width / PIXELS_PER_SECOND));
    Some(())
}

/// Enough copies that the row never shows its end.
fn copies(view: f64, row: f64) -> usize {
    (view / row).ceil().max(1.0) as usize
}

#[cfg(test)]
mod tests {
    #[test]
    fn copies_fill_the_view() {
        assert_eq!(super::copies(390.0, 1400.0), 1);
        assert_eq!(super::copies(2560.0, 1000.0), 3);
    }
}
