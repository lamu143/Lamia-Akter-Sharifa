//! Light and dark, remembered for the next visit.

use crate::dom::*;
use web_sys::HtmlElement;

pub fn start() -> Option<()> {
    let button = id::<HtmlElement>("themeBtn")?;
    show(&button, is_dark());
    let me = button.clone();
    on(&button, "click", move |_| {
        let dark = !is_dark();
        attr(&root(), "data-theme", if dark { "dark" } else { "light" });
        if let Ok(Some(store)) = win().local_storage() {
            let _ = store.set_item("theme", if dark { "dark" } else { "light" });
        }
        class(&me, "theme-changing", true);
        let done = me.clone();
        after(480, move || class(&done, "theme-changing", false));
        show(&me, dark);
    });
    Some(())
}

fn is_dark() -> bool {
    root().get_attribute("data-theme").as_deref() == Some("dark")
}

fn show(button: &HtmlElement, dark: bool) {
    attr(button, "aria-label", if dark { "Switch to light theme" } else { "Switch to dark theme" });
    if let Ok(Some(meta)) = doc().query_selector("meta[name=theme-color]") {
        attr(&meta, "content", if dark { "#2B1618" } else { "#FBEEE9" });
    }
}
