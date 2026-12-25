//! Achievement photos, opened large, with arrows to step through the set.

use crate::dom::*;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::JsCast;
use web_sys::{HtmlDialogElement, HtmlElement, HtmlImageElement, KeyboardEvent};

struct Viewer {
    dialog: HtmlDialogElement,
    image: HtmlImageElement,
    caption: HtmlElement,
    count: HtmlElement,
    set: RefCell<(Vec<HtmlElement>, usize)>,
}

impl Viewer {
    fn show(&self) {
        let (photos, at) = &*self.set.borrow();
        let Some(photo) = photos.get(*at) else { return };
        let read = |name| photo.get_attribute(name).unwrap_or_default();
        self.image.set_src(&read("data-photo"));
        self.image.set_alt(&read("data-alt"));
        self.caption.set_text_content(Some(&read("data-cap")));
        self.count.set_text_content(Some(&format!("{} / {}", at + 1, photos.len())));
    }

    fn step(&self, by: isize) {
        {
            let (photos, at) = &mut *self.set.borrow_mut();
            *at = (*at as isize + by).rem_euclid(photos.len().max(1) as isize) as usize;
        }
        self.show();
    }
}

pub fn start() -> Option<()> {
    let viewer = Rc::new(Viewer {
        dialog: id("lightbox")?,
        image: id("lbImg")?,
        caption: id("lbCap")?,
        count: id("lbCount")?,
        set: RefCell::default(),
    });
    for set in all("[data-set]") {
        let photos = all_in(&set, "[data-photo]");
        for (i, button) in photos.iter().enumerate() {
            let (viewer, photos) = (viewer.clone(), photos.clone());
            on(button, "click", move |_| {
                *viewer.set.borrow_mut() = (photos.clone(), i);
                viewer.show();
                let _ = viewer.dialog.show_modal();
            });
        }
    }
    let me = viewer.clone();
    on(&id::<HtmlElement>("lbClose")?, "click", move |_| me.dialog.close());
    for (name, by) in [("lbPrev", -1), ("lbNext", 1)] {
        let me = viewer.clone();
        on(&id::<HtmlElement>(name)?, "click", move |_| me.step(by));
    }
    let me = viewer.clone();
    on(&viewer.dialog, "keydown", move |e| match e.unchecked_ref::<KeyboardEvent>().key().as_str() {
        "ArrowRight" => me.step(1),
        "ArrowLeft" => me.step(-1),
        _ => {}
    });
    let me = viewer.clone();
    on(&viewer.dialog, "click", move |e| {
        // A click on the dialog itself is a click on the dark area around the photo.
        if e.target().as_ref() == Some(me.dialog.as_ref()) {
            me.dialog.close();
        }
    });
    Some(())
}
