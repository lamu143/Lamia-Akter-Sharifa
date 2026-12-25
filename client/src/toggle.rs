//! Buttons that show or hide a panel, and buttons that copy something.

use crate::dom::*;
use web_sys::HtmlElement;

pub fn start() {
    for button in all("[data-toggle]") {
        let Some(panel) = button.get_attribute("data-toggle").and_then(|n| id::<HtmlElement>(&n)) else {
            continue;
        };
        let me = button.clone();
        on(&button, "click", move |_| {
            let open = panel.has_attribute("hidden");
            let _ = if open { panel.remove_attribute("hidden") } else { panel.set_attribute("hidden", "") };
            attr(&me, "aria-expanded", if open { "true" } else { "false" });
            if let Some(label) = one(&me, ".lbl") {
                label.set_text_content(me.get_attribute(if open { "data-less" } else { "data-more" }).as_deref());
            }
            run_size();
        });
    }
    for button in all("[data-copy]") {
        let text = button.get_attribute("data-copy").unwrap_or_default();
        on(&button, "click", move |_| copy(text.clone()));
    }
}
