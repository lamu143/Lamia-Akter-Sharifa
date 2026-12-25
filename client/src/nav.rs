//! The top bar: a drop that slides to the current section, the phone menu, and
//! the Hire Me button that opens up in two steps.

use crate::dom::*;
use std::{cell::Cell, cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, KeyboardEvent, Node, PointerEvent};

struct Bar {
    pill: HtmlElement,
    drop: HtmlElement,
    links: Vec<HtmlElement>,
    hire: Option<HtmlElement>,
    sections: Vec<(String, HtmlElement)>,
    tops: RefCell<Vec<f64>>,
    active: Cell<usize>,
}

impl Bar {
    fn measure(&self) {
        *self.tops.borrow_mut() = self.sections.iter().map(|(_, s)| page_top(s)).collect();
        self.slide();
    }

    fn spy(&self, y: f64) {
        let now = current(&self.tops.borrow(), y + view_height() * 0.45);
        if now == self.active.replace(now) {
            return;
        }
        let hash = format!("#{}", self.sections[now].0);
        for a in &self.links {
            let on = a.get_attribute("href").as_deref() == Some(&hash);
            class(a, "active", on);
            if on {
                attr(a, "aria-current", "true");
            } else {
                let _ = a.remove_attribute("aria-current");
            }
        }
        if let Some(hire) = &self.hire {
            class(hire, "is-current", hash == "#contact");
        }
        self.slide();
        if motion() {
            class(&self.drop, "moving", false);
            let _ = self.drop.offset_width(); // restarts the animation
            class(&self.drop, "moving", true);
        }
    }

    /// Moves the drop under the active link. Contact has no visible link of its
    /// own on wide screens, so there the drop steps aside.
    fn slide(&self) {
        let link = self.links.iter().find(|a| a.class_list().contains("active") && a.offset_width() > 0);
        class(&self.pill, "ind-off", link.is_none());
        let Some(a) = link else { return };
        let (p, l) = (self.pill.get_bounding_client_rect(), a.get_bounding_client_rect());
        var(&self.pill, "--ind-x", &format!("{:.1}px", l.left() - p.left() - self.pill.client_left() as f64));
        var(&self.pill, "--ind-w", &format!("{:.1}px", l.width()));
        let pill = self.pill.clone();
        next_frame(move || class(&pill, "ind-on", true));
    }
}

/// The last section whose top is above the reading line.
fn current(tops: &[f64], line: f64) -> usize {
    tops.iter().rposition(|t| *t <= line).unwrap_or(0)
}

pub fn start() -> Option<()> {
    let nav = id::<HtmlElement>("nav")?;
    let links = all("#navLinks a");
    let sections = links
        .iter()
        .filter_map(|a| {
            let name = a.get_attribute("href")?.trim_start_matches('#').to_owned();
            Some((name.clone(), id(&name)?))
        })
        .collect();
    let bar = Rc::new(Bar {
        pill: id("navPill")?,
        drop: id("navInd")?,
        links: links.clone(),
        hire: id("hireBtn"),
        sections,
        tops: RefCell::default(),
        active: Cell::new(0),
    });
    on_size({
        let bar = bar.clone();
        move || bar.measure()
    });
    let shell = nav.clone();
    on_scroll(move |y| {
        class(&shell, "scrolled", y > 40.0);
        bar.spy(y);
    });

    menu(&nav, links)?;
    if let Some(hire) = id::<HtmlElement>("hireBtn") {
        unfold(&hire);
    }
    Some(())
}

fn menu(nav: &HtmlElement, links: Vec<HtmlElement>) -> Option<()> {
    let button = id::<HtmlElement>("menuBtn")?;
    let set = {
        let (nav, button) = (nav.clone(), button.clone());
        Rc::new(move |open: bool| {
            class(&nav, "open", open);
            attr(&button, "aria-expanded", if open { "true" } else { "false" });
            attr(&button, "aria-label", if open { "Close menu" } else { "Open menu" });
        })
    };
    on(&button, "click", {
        let (nav, set) = (nav.clone(), set.clone());
        move |_| set(!nav.class_list().contains("open"))
    });
    for a in links {
        let set = set.clone();
        on(&a, "click", move |_| set(false));
    }
    on(&doc(), "click", {
        let (nav, set) = (nav.clone(), set.clone());
        move |e| {
            let inside = e.target().and_then(|t| t.dyn_into::<Node>().ok()).is_some_and(|n| nav.contains(Some(&n)));
            if !inside {
                set(false);
            }
        }
    });
    let nav = nav.clone();
    on(&doc(), "keydown", move |e| {
        if e.dyn_ref::<KeyboardEvent>().is_some_and(|k| k.key() == "Escape") && nav.class_list().contains("open") {
            set(false);
            let _ = button.focus();
        }
    });
    Some(())
}

/// idle, then paired (photo + YOU), then engaged (Start a Build).
fn unfold(hire: &HtmlElement) {
    let timer = Rc::new(Cell::new(0));
    let open = {
        let (hire, timer) = (hire.clone(), timer.clone());
        move || {
            if !motion() || hire.class_list().contains("is-current") {
                return;
            }
            cancel(timer.get());
            attr(&hire, "data-stage", "paired");
            let hire = hire.clone();
            timer.set(after(320, move || attr(&hire, "data-stage", "engaged")));
        }
    };
    let close = {
        let hire = hire.clone();
        move || {
            cancel(timer.get());
            attr(&hire, "data-stage", "idle");
        }
    };
    for name in ["pointerenter", "focus"] {
        let open = open.clone();
        on(hire, name, move |e| {
            if e.dyn_ref::<PointerEvent>().is_none_or(|p| p.pointer_type() != "touch") {
                open();
            }
        });
    }
    for name in ["pointerleave", "blur", "click"] {
        let close = close.clone();
        on(hire, name, move |_| close());
    }
}

#[cfg(test)]
mod tests {
    use super::current;

    #[test]
    fn follows_the_reading_line() {
        let tops = [0.0, 800.0, 1600.0];
        assert_eq!([0.0, 799.0, 800.0, 9000.0].map(|l| current(&tops, l)), [0, 0, 1, 2]);
        assert_eq!(current(&tops, -40.0), 0); // rubber-band scrolling on phones
    }
}
