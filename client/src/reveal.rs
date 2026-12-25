//! Sections rise into place as they come into view, titles word by word.

use crate::dom::*;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit, Node};

pub fn start() {
    if !motion() {
        return;
    }
    all(".sec-head h2, .foot-cta h2").iter().for_each(|h| {
        let _ = split_words(h);
    });
    let seen = Closure::<dyn FnMut(js_sys::Array)>::new(|entries: js_sys::Array| {
        for entry in entries.iter() {
            let entry: IntersectionObserverEntry = entry.unchecked_into();
            let (el, inside) = (entry.target(), entry.is_intersecting());
            class(&el, "in", inside);
            class(&el, "out-up", !inside && entry.bounding_client_rect().top() < 0.0);
        }
    });
    let options = IntersectionObserverInit::new();
    options.set_threshold(&0.07.into());
    options.set_root_margin("0px 0px -36px 0px");
    if let Ok(watch) = IntersectionObserver::new_with_options(seen.as_ref().unchecked_ref(), &options) {
        seen.forget();
        class(&root(), "reveal-on", true);
        all(".reveal").iter().for_each(|el| watch.observe(el));
    }
}

fn split_words(title: &HtmlElement) -> Result<(), JsValue> {
    let nodes: Vec<Node> = (0..title.child_nodes().length()).filter_map(|i| title.child_nodes().get(i)).collect();
    title.set_text_content(None);
    let mut n = 0;
    let mut add = |inner: &Node| -> Result<(), JsValue> {
        let (mask, word) = (doc().create_element("span")?, doc().create_element("span")?);
        mask.set_class_name("wm");
        word.set_class_name("w");
        var(word.unchecked_ref(), "--wi", &n.to_string());
        n += 1;
        word.append_child(inner)?;
        mask.append_child(&word)?;
        title.append_child(&mask)?;
        Ok(())
    };
    for node in nodes {
        if node.is_instance_of::<Element>() {
            add(&node)?;
            continue;
        }
        for word in node.text_content().unwrap_or_default().split_whitespace() {
            add(&doc().create_text_node(word))?;
            title.append_child(&doc().create_text_node(" "))?;
        }
    }
    class(title, "words", true);
    Ok(())
}
