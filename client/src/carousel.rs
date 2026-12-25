//! The project row: drag it, use the arrows, or use the arrow keys.

use crate::dom::*;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlButtonElement, HtmlElement, KeyboardEvent, PointerEvent, ScrollBehavior, ScrollToOptions};

struct Row {
    row: HtmlElement,
    cards: Vec<HtmlElement>,
    count: HtmlElement,
    prev: HtmlButtonElement,
    next: HtmlButtonElement,
    /// Where an arrow press is heading, until the scroll gets there.
    heading: Cell<Option<usize>>,
    timer: Cell<i32>,
}

impl Row {
    fn spans(&self) -> Vec<(f64, f64)> {
        self.cards.iter().map(|c| (c.offset_left() as f64, c.offset_width() as f64)).collect()
    }

    fn view(&self) -> (f64, f64) {
        let width = self.row.client_width() as f64;
        (width, (self.row.scroll_width() as f64 - width).max(0.0))
    }

    fn at(&self) -> usize {
        let (width, end) = self.view();
        self.heading.get().unwrap_or_else(|| nearest(&self.spans(), self.row.scroll_left() as f64, width, end))
    }

    fn show(&self) {
        let (at, end) = (self.at(), self.view().1);
        self.count.set_text_content(Some(&format!("{:02} / {:02}", at + 1, self.cards.len())));
        self.prev.set_disabled(at == 0);
        self.next.set_disabled(end <= 8.0 || at + 1 >= self.cards.len());
    }

    fn step(self: &Rc<Self>, by: isize) {
        let to = self.at().saturating_add_signed(by).min(self.cards.len() - 1);
        self.heading.set(Some(to));
        cancel(self.timer.get());
        let me = self.clone();
        self.timer.set(after(900, move || {
            me.heading.set(None);
            me.show();
        }));
        self.show();
        let (width, end) = self.view();
        let options = ScrollToOptions::new();
        options.set_left(target(&self.spans(), to, width, end));
        options.set_behavior(if motion() { ScrollBehavior::Smooth } else { ScrollBehavior::Auto });
        self.row.scroll_to_with_scroll_to_options(&options);
    }
}

/// The card closest to the middle; the ends always count as first and last.
fn nearest(cards: &[(f64, f64)], left: f64, width: f64, end: f64) -> usize {
    if left <= 6.0 {
        return 0;
    }
    if end > 10.0 && left >= end - 8.0 {
        return cards.len().saturating_sub(1);
    }
    let middle = left + width / 2.0;
    let gap = |(x, w): &(f64, f64)| (x + w / 2.0 - middle).abs();
    (0..cards.len()).min_by(|a, b| gap(&cards[*a]).total_cmp(&gap(&cards[*b]))).unwrap_or(0)
}

/// Where to scroll so that a card sits in the middle.
fn target(cards: &[(f64, f64)], to: usize, width: f64, end: f64) -> f64 {
    if to == 0 || end <= 8.0 {
        return 0.0;
    }
    if to + 1 >= cards.len() {
        return end;
    }
    let centered = (cards[to].0 + cards[to].1 / 2.0 - width / 2.0).clamp(0.0, end);
    if centered <= 4.0 {
        end * to as f64 / (cards.len() - 1) as f64 // still visibly move on wide screens
    } else {
        centered
    }
}

pub fn start() -> Option<()> {
    all(".proj-row").iter().for_each(drag);

    let el = id::<HtmlElement>("projRow1")?;
    let row = Rc::new(Row {
        cards: all_in(&el, ".proj-card"),
        row: el,
        count: id("projIdx")?,
        prev: id("projPrev")?,
        next: id("projNext")?,
        heading: Cell::new(None),
        timer: Cell::new(0),
    });
    if row.cards.is_empty() {
        return None;
    }
    let show = Rc::new(once_per_frame({
        let row = row.clone();
        move || row.show()
    }));
    on(&row.row, "scroll", {
        let show = show.clone();
        move |_| show()
    });
    on_size(move || show());
    for name in ["pointerdown", "wheel"] {
        let me = row.clone();
        on(&row.row, name, move |_| me.heading.set(None));
    }
    for (button, by) in [(&row.prev, -1), (&row.next, 1)] {
        let me = row.clone();
        on(button, "click", move |_| me.step(by));
    }
    let me = row.clone();
    on(&row.row, "keydown", move |e| {
        let by = match e.unchecked_ref::<KeyboardEvent>().key().as_str() {
            "ArrowRight" => 1,
            "ArrowLeft" => -1,
            _ => return,
        };
        e.prevent_default();
        me.step(by);
    });
    Some(())
}

/// Mouse dragging. Touch already scrolls on its own.
fn drag(row: &HtmlElement) {
    let from = Rc::new(Cell::new(None::<(f64, f64)>));
    let moved = Rc::new(Cell::new(false));
    on(row, "pointerdown", {
        let (row, from, moved) = (row.clone(), from.clone(), moved.clone());
        move |e| {
            let e: &PointerEvent = e.unchecked_ref();
            if e.pointer_type() == "mouse" && e.button() == 0 {
                from.set(Some((e.client_x() as f64, row.scroll_left() as f64)));
                moved.set(false);
            }
        }
    });
    on(&win(), "pointermove", {
        let (row, from, moved) = (row.clone(), from.clone(), moved.clone());
        move |e| {
            let Some((x, left)) = from.get() else { return };
            let dx = e.unchecked_ref::<PointerEvent>().client_x() as f64 - x;
            if dx.abs() > 5.0 {
                moved.set(true);
                class(&row, "dragging", true);
            }
            if moved.get() {
                row.set_scroll_left((left - dx) as i32);
                e.prevent_default();
            }
        }
    });
    for name in ["pointerup", "pointercancel"] {
        let (row, from) = (row.clone(), from.clone());
        on(&win(), name, move |_| {
            from.set(None);
            class(&row, "dragging", false);
        });
    }
    on(row, "dragstart", |e| e.prevent_default());
    // Letting go over a link should not open it.
    on(row, "click", move |e| {
        if moved.replace(false) {
            e.prevent_default();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARDS: [(f64, f64); 5] = [(0.0, 400.0), (426.0, 400.0), (852.0, 400.0), (1278.0, 400.0), (1704.0, 400.0)];

    #[test]
    fn arrows_reach_every_card() {
        let (width, end) = (1000.0, 1104.0);
        let mut last = -1.0;
        for i in 0..CARDS.len() {
            let x = target(&CARDS, i, width, end);
            assert!(x > last, "card {i} did not move the row");
            last = x;
        }
        assert_eq!(last, end);
    }

    #[test]
    fn ends_are_first_and_last() {
        assert_eq!(nearest(&CARDS, 0.0, 1000.0, 1104.0), 0);
        assert_eq!(nearest(&CARDS, 1100.0, 1000.0, 1104.0), 4);
        assert_eq!(nearest(&CARDS, 552.0, 1000.0, 1104.0), 2);
    }
}
