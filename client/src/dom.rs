//! Short names for the browser calls every module needs.

use std::{cell::Cell, cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, ScrollBehavior, ScrollToOptions, Window};

pub fn win() -> Window {
    web_sys::window().expect("runs in a window")
}

pub fn doc() -> Document {
    win().document().expect("window has a document")
}

pub fn root() -> HtmlElement {
    doc().document_element().expect("document has a root").unchecked_into()
}

pub fn id<T: JsCast>(name: &str) -> Option<T> {
    doc().get_element_by_id(name)?.dyn_into().ok()
}

pub fn all(selector: &str) -> Vec<HtmlElement> {
    collect(doc().query_selector_all(selector))
}

pub fn all_in(parent: &Element, selector: &str) -> Vec<HtmlElement> {
    collect(parent.query_selector_all(selector))
}

fn collect(list: Result<web_sys::NodeList, JsValue>) -> Vec<HtmlElement> {
    let Ok(list) = list else { return vec![] };
    (0..list.length()).filter_map(|i| list.get(i)?.dyn_into().ok()).collect()
}

/// Adds a new, empty element at the end of `parent`.
pub fn add(parent: &Element, tag: &str) -> Option<Element> {
    let el = doc().create_element(tag).ok()?;
    parent.append_child(&el).ok()?;
    Some(el)
}

pub fn one(parent: &Element, selector: &str) -> Option<HtmlElement> {
    parent.query_selector(selector).ok()??.dyn_into().ok()
}

/// Listens for as long as the page is open.
pub fn on(target: &impl AsRef<EventTarget>, name: &str, f: impl FnMut(Event) + 'static) {
    let f = Closure::<dyn FnMut(Event)>::new(f);
    let _ = target.as_ref().add_event_listener_with_callback(name, f.as_ref().unchecked_ref());
    f.forget();
}

pub fn after(ms: i32, f: impl FnOnce() + 'static) -> i32 {
    let f = Closure::once_into_js(f);
    win().set_timeout_with_callback_and_timeout_and_arguments_0(f.unchecked_ref(), ms).unwrap_or(0)
}

/// Waits inside an async function.
pub async fn pause(ms: i32) {
    let timer = js_sys::Promise::new(&mut |done, _| {
        let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(timer).await;
}

pub fn cancel(timer: i32) {
    win().clear_timeout_with_handle(timer);
}

pub fn next_frame(f: impl FnOnce() + 'static) {
    let f = Closure::once_into_js(f);
    let _ = win().request_animation_frame(f.unchecked_ref());
}

/// Wraps a callback so many calls in one frame become one.
pub fn once_per_frame(f: impl Fn() + 'static) -> impl Fn() + 'static {
    let (f, waiting) = (Rc::new(f), Rc::new(Cell::new(false)));
    move || {
        if !waiting.replace(true) {
            let (f, waiting) = (f.clone(), waiting.clone());
            next_frame(move || {
                waiting.set(false);
                f();
            });
        }
    }
}

fn matches(query: &str) -> bool {
    win().match_media(query).ok().flatten().is_some_and(|m| m.matches())
}

pub fn motion() -> bool {
    !matches("(prefers-reduced-motion: reduce)")
}

pub fn fine_pointer() -> bool {
    matches("(hover: hover) and (pointer: fine)")
}

pub fn class(el: &Element, name: &str, state: bool) {
    let _ = el.class_list().toggle_with_force(name, state);
}

pub fn var(el: &HtmlElement, name: &str, value: &str) {
    let _ = el.style().set_property(name, value);
}

pub fn unset(el: &HtmlElement, name: &str) {
    let _ = el.style().remove_property(name);
}

pub fn attr(el: &impl AsRef<Element>, name: &str, value: &str) {
    let _ = el.as_ref().set_attribute(name, value);
}

pub fn scroll_y() -> f64 {
    win().scroll_y().unwrap_or(0.0)
}

pub fn view_height() -> f64 {
    win().inner_height().ok().and_then(|v| v.as_f64()).unwrap_or(800.0)
}

pub fn view_width() -> f64 {
    win().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0)
}

/// Distance from the top of the page, however far it is scrolled.
pub fn page_top(el: &Element) -> f64 {
    el.get_bounding_client_rect().top() + scroll_y()
}

pub fn glide_to(y: f64) {
    let to = ScrollToOptions::new();
    to.set_top(y.max(0.0));
    to.set_behavior(if motion() { ScrollBehavior::Smooth } else { ScrollBehavior::Auto });
    win().scroll_to_with_scroll_to_options(&to);
}

type Hook = Box<dyn Fn(f64)>;
thread_local! {
    static SCROLL: RefCell<Vec<Hook>> = const { RefCell::new(vec![]) };
    static SIZE: RefCell<Vec<Box<dyn Fn()>>> = const { RefCell::new(vec![]) };
}

/// Runs on every scrolled frame, with the scroll position.
pub fn on_scroll(f: impl Fn(f64) + 'static) {
    SCROLL.with_borrow_mut(|hooks| hooks.push(Box::new(f)));
}

/// Runs when the page may have changed size: resize, late fonts, opened panels.
pub fn on_size(f: impl Fn() + 'static) {
    SIZE.with_borrow_mut(|hooks| hooks.push(Box::new(f)));
}

pub fn run_size() {
    SIZE.with_borrow(|hooks| hooks.iter().for_each(|f| f()));
    SCROLL.with_borrow(|hooks| hooks.iter().for_each(|f| f(scroll_y())));
}

/// Attaches the shared listeners. Called once, after every module has signed up.
pub fn run_scroll() {
    let frame = once_per_frame(|| SCROLL.with_borrow(|hooks| hooks.iter().for_each(|f| f(scroll_y()))));
    on(&win(), "scroll", move |_| frame());
    let size = Rc::new(once_per_frame(run_size));
    let again = size.clone();
    on(&win(), "resize", move |_| size());
    on(&win(), "load", {
        let again = again.clone();
        move |_| again()
    });
    if let Ok(ready) = doc().fonts().ready() {
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
            again();
        });
    }
    run_size();
}

/// A short note at the bottom of the screen.
pub fn toast(text: &str) {
    thread_local!(static TIMER: Cell<i32> = const { Cell::new(0) });
    let Some(el) = id::<HtmlElement>("toast") else {
        return;
    };
    el.set_text_content(Some(text));
    class(&el, "show", true);
    TIMER.with(|t| {
        cancel(t.get());
        t.set(after(2600, move || class(&el, "show", false)));
    });
}

/// Copies text, and says so either way.
pub fn copy(text: String) {
    wasm_bindgen_futures::spawn_local(async move {
        let clipboard = js_sys::Reflect::get(&win().navigator(), &"clipboard".into()).unwrap_or(JsValue::UNDEFINED);
        let copied = match clipboard.is_undefined() {
            true => false, // pages without https have no clipboard
            false => {
                wasm_bindgen_futures::JsFuture::from(win().navigator().clipboard().write_text(&text)).await.is_ok()
            }
        };
        toast(if copied { "Copied to clipboard" } else { "Could not copy. Please select the text instead." });
    });
}
