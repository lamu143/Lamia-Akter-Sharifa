//! Safu, the assistant in the corner. The server answers through a language model that knows
//! content.json. When it cannot be reached, as on a plain static copy, the answers written in
//! content.json are used instead. The chat is remembered in this browser only.

use crate::{
    dom::*,
    markup::{paint, split_marker},
    matching::{best, Entry},
    safu::cheer,
    voice::Voice,
};
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Element, HtmlElement, HtmlTextAreaElement, KeyboardEvent, ReadableStreamDefaultReader, RequestInit, Response,
    TextDecodeOptions, TextDecoder,
};

const MEMORY: &str = "safu-chat";
const KEPT: usize = 60; // messages remembered in the browser
const SENT: usize = 30; // messages the model gets to see

#[derive(Serialize, Deserialize, Clone)]
struct Turn {
    role: String, // "me" or "bot"
    text: String,
}

struct Guide {
    panel: HtmlElement,
    log: HtmlElement,
    input: HtmlTextAreaElement,
    form: HtmlElement,
    chips: HtmlElement,
    entries: Vec<Entry>,
    turns: RefCell<Vec<Turn>>,
    busy: Cell<bool>,
    opener: RefCell<Option<HtmlElement>>,
    voice: Rc<Voice>,
}

/// The answer to a suggested question, written in content.json, and the recording of it.
#[derive(Clone)]
struct Ready {
    answer: String,
    voice: Option<String>,
}

/// What came back when there was no answer.
enum Trouble {
    Told(String), // the server explained itself
    Lost,
}

impl From<JsValue> for Trouble {
    fn from(_: JsValue) -> Self {
        Trouble::Lost
    }
}

impl Guide {
    fn open(self: &Rc<Self>, from: HtmlElement) {
        *self.opener.borrow_mut() = Some(from);
        self.panel.set_hidden(false);
        if let Some(body) = doc().body() {
            class(&body, "safu-open", true);
        }
        self.down();
        let _ = self.input.focus();
        self.voice.wake();
        if self.turns.borrow().is_empty() {
            self.voice.greet();
        }
    }

    fn close(&self) {
        self.voice.hush();
        self.panel.set_hidden(true);
        if let Some(body) = doc().body() {
            class(&body, "safu-open", false);
        }
        if let Some(from) = self.opener.borrow_mut().take() {
            let _ = from.focus();
        }
    }

    /// Draws every remembered message. Without any, the garden and the questions fill the panel.
    fn show_all(self: &Rc<Self>) {
        self.log.set_text_content(None);
        let turns = self.turns.borrow().clone();
        class(&self.panel, "has-chat", !turns.is_empty());
        for turn in &turns {
            self.show(&turn.role, &turn.text);
        }
        self.offer();
    }

    /// Hides the suggestions that were asked already.
    fn offer(&self) {
        let turns = self.turns.borrow();
        let mut left = false;
        for chip in all_in(&self.chips, "button") {
            let text = chip.text_content().unwrap_or_default();
            let asked = turns.iter().any(|t| t.role == "me" && t.text == text.trim());
            chip.set_hidden(asked);
            left |= !asked;
        }
        self.chips.set_hidden(!left);
    }

    fn show(self: &Rc<Self>, role: &str, text: &str) -> Option<Element> {
        let bubble = add(&self.log, "div")?;
        bubble.set_class_name(&format!("say {role}"));
        if role == "me" {
            bubble.set_text_content(Some(text));
        } else {
            self.fill(&bubble, text);
        }
        self.down();
        Some(bubble)
    }

    /// Writes an answer, and adds a button when it points at a section.
    fn fill(self: &Rc<Self>, bubble: &Element, text: &str) -> Option<()> {
        let (words, place) = split_marker(text);
        paint(bubble, words)?;
        let section = id::<HtmlElement>(place?)?;
        let button = add(bubble, "button")?;
        attr(&button, "type", "button");
        attr(&button, "class", "say-go");
        button.set_text_content(Some("Take me there"));
        let me = self.clone();
        on(&button, "click", move |_| {
            me.close();
            section.scroll_into_view();
        });
        Some(())
    }

    fn down(&self) {
        self.log.set_scroll_top(self.log.scroll_height());
    }

    fn remember(&self, role: &str, text: &str) {
        let mut turns = self.turns.borrow_mut();
        turns.push(Turn { role: role.into(), text: text.into() });
        let extra = turns.len().saturating_sub(KEPT);
        turns.drain(..extra);
        if let (Ok(Some(store)), Ok(json)) = (win().local_storage(), serde_json::to_string(&*turns)) {
            let _ = store.set_item(MEMORY, &json);
        }
    }

    fn forget(self: &Rc<Self>) {
        if self.busy.get() {
            return;
        }
        self.voice.hush();
        self.turns.borrow_mut().clear();
        if let Ok(Some(store)) = win().local_storage() {
            let _ = store.remove_item(MEMORY);
        }
        self.show_all();
        let _ = self.input.focus();
    }

    /// Returns whether the question was taken.
    fn ask(self: &Rc<Self>, question: &str, ready: Option<Ready>) -> bool {
        let question = question.trim().to_string();
        if question.is_empty() || self.busy.replace(true) {
            return false;
        }
        self.voice.hush();
        self.voice.wake();
        class(&self.panel, "has-chat", true);
        class(&self.panel, "is-thinking", true);
        attr(&self.log, "aria-busy", "true");
        self.show("me", &question);
        self.remember("me", &question);
        self.offer();
        let me = self.clone();
        spawn_local(async move {
            me.answer(&question, ready).await;
            class(&me.panel, "is-thinking", false);
            class(&me.panel, "is-talking", false);
            attr(&me.log, "aria-busy", "false");
            me.busy.set(false);
        });
        true
    }

    async fn answer(self: &Rc<Self>, question: &str, ready: Option<Ready>) -> Option<()> {
        let bubble = self.show("bot", "")?;
        class(&bubble, "is-waiting", true);
        for _ in 0..5 {
            add(&bubble, "i")?;
        }
        self.down();
        let mut text = String::new();
        let (known, recording) = ready.map_or((None, None), |r| (Some(r.answer), r.voice));
        let end = match known {
            Some(answer) => {
                pause(650).await; // a moment to think, so the answer does not jump in
                text = answer;
                Ok(())
            }
            None => self.stream(&bubble, &mut text).await,
        };
        class(&bubble, "is-waiting", false);
        let mut real = !text.trim().is_empty();
        if !real {
            let known = best(&self.entries, question);
            real = known.is_some();
            text = match (end, known) {
                (Err(Trouble::Told(why)), _) => why,
                (_, Some(e)) => format!("{}\n[[go:{}]]", e.answer, e.go),
                _ => "I can't reach my thoughts right now. Please try again in a moment.".into(),
            };
        }
        self.fill(&bubble, &text);
        self.down();
        if !self.panel.hidden() {
            self.voice.say(&text, recording);
        }
        if real {
            cheer(&self.panel);
            self.remember("bot", &text);
        }
        Some(())
    }

    /// Shows the answer word by word while it arrives.
    async fn stream(&self, bubble: &Element, text: &mut String) -> Result<(), Trouble> {
        let all = self.turns.borrow();
        let turns = serde_json::json!({ "turns": all[all.len().saturating_sub(SENT)..] }).to_string();
        drop(all);
        let options = RequestInit::new();
        options.set_method("POST");
        options.set_body(&turns.into());
        let url = self.form.get_attribute("data-chat").unwrap_or_default();
        let response: Response = JsFuture::from(win().fetch_with_str_and_init(&url, &options)).await?.dyn_into()?;
        if !response.ok() {
            let why = JsFuture::from(response.text()?).await?.as_string().unwrap_or_default();
            // Too many questions, or one that is too long: the visitor should know.
            let told = matches!(response.status(), 422 | 429).then(|| serde_json::from_str::<serde_json::Value>(&why));
            let told = told.and_then(|v| v.ok()?["text"].as_str().map(String::from));
            return Err(told.map_or(Trouble::Lost, Trouble::Told));
        }
        let reader: ReadableStreamDefaultReader =
            response.body().ok_or(Trouble::Lost)?.get_reader().dyn_into().map_err(|_| Trouble::Lost)?;
        let decoder = TextDecoder::new()?;
        let more = TextDecodeOptions::new();
        more.set_stream(true);
        loop {
            let chunk = JsFuture::from(reader.read()).await?;
            if js_sys::Reflect::get(&chunk, &"done".into())?.is_truthy() {
                return Ok(());
            }
            let bytes: js_sys::Uint8Array = js_sys::Reflect::get(&chunk, &"value".into())?.dyn_into()?;
            *text += &decoder.decode_with_js_u8_array_and_options(&bytes, &more)?;
            let words = split_marker(text).0;
            if !words.is_empty() {
                class(bubble, "is-waiting", false);
                class(&self.panel, "is-thinking", false);
                class(&self.panel, "is-talking", true);
                let near = self.log.scroll_height() - self.log.scroll_top() - self.log.client_height() < 80;
                paint(bubble, words);
                if near {
                    self.down();
                }
            }
        }
    }

    /// Turns the voice on or off. When it comes on, it reads the last answer, so it can be heard.
    fn speak(self: &Rc<Self>) {
        if !self.voice.switch() || self.busy.get() {
            return;
        }
        let last = self.turns.borrow().last().filter(|t| t.role == "bot").map(|t| t.text.clone());
        match last {
            Some(text) => self.voice.say(&text, None),
            None => self.voice.hello(),
        }
    }

    /// The box grows with the question.
    fn grow(&self) {
        class(&self.form, "has-text", !self.input.value().trim().is_empty());
        unset(&self.input, "height");
        var(&self.input, "height", &format!("{}px", self.input.scroll_height() + 2));
    }

    /// Keeps Tab inside the open panel.
    fn trap(&self, e: &KeyboardEvent) {
        let stops: Vec<_> =
            all_in(&self.panel, "button, textarea, a").into_iter().filter(|b| b.offset_width() > 0).collect();
        let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
            return;
        };
        let now = doc().active_element();
        let (edge, other) = if e.shift_key() { (first, last) } else { (last, first) };
        if now.as_ref() == Some(edge.as_ref()) {
            e.prevent_default();
            let _ = other.focus();
        }
    }
}

fn remembered() -> Vec<Turn> {
    let saved = win().local_storage().ok().flatten().and_then(|store| store.get_item(MEMORY).ok()?);
    saved.and_then(|json| serde_json::from_str(&json).ok()).unwrap_or_default()
}

pub fn start() -> Option<()> {
    let data = id::<HtmlElement>("guideData")?.text_content()?;
    let (panel, form): (HtmlElement, HtmlElement) = (id("guidePanel")?, id("guideForm")?);
    let sound = id::<HtmlElement>("guideVoice")?;
    let voice = Voice::new(panel.clone(), sound.clone(), form.get_attribute("data-chat").unwrap_or_default());
    let guide = Rc::new(Guide {
        panel,
        log: id("guideLog")?,
        input: id("guideInput")?,
        form,
        chips: id("guideChips")?,
        entries: serde_json::from_str(&data).ok()?,
        turns: RefCell::new(remembered()),
        busy: Cell::new(false),
        opener: RefCell::default(),
        voice,
    });
    for opener in all("#guideOpen, [data-open-guide]") {
        let (me, from) = (guide.clone(), opener.clone());
        on(&opener, "click", move |_| me.open(from.clone()));
    }
    guide.show_all();
    let me = guide.clone();
    on(&id::<HtmlElement>("guideClose")?, "click", move |_| me.close());
    let me = guide.clone();
    on(&sound, "click", move |_| me.speak());
    let me = guide.clone();
    on(&id::<HtmlElement>("guideNew")?, "click", move |_| me.forget());
    for chip in all("#guideChips button") {
        let (me, text) = (guide.clone(), chip.text_content().unwrap_or_default());
        let ready =
            chip.get_attribute("data-answer").map(|answer| Ready { answer, voice: chip.get_attribute("data-voice") });
        on(&chip, "click", move |_| {
            if me.ask(&text, ready.clone()) {
                let _ = me.input.focus();
            }
        });
    }
    let me = guide.clone();
    let send = Rc::new(move || {
        if me.ask(&me.input.value(), None) {
            me.input.set_value("");
            me.grow();
        }
    });
    let submit = send.clone();
    on(&guide.form, "submit", move |e| {
        e.prevent_default();
        submit();
    });
    let me = guide.clone();
    on(&guide.input, "input", move |_| me.grow());
    on(&guide.input, "keydown", move |e| {
        let key: &KeyboardEvent = e.unchecked_ref();
        // While a Bangla or other input method is composing, Enter belongs to it.
        if key.key() == "Enter" && !key.shift_key() && !key.is_composing() {
            e.prevent_default();
            send();
        }
    });
    let me = guide.clone();
    on(&guide.panel, "keydown", move |e| {
        let key: &KeyboardEvent = e.unchecked_ref();
        match key.key().as_str() {
            "Escape" => me.close(),
            "Tab" => me.trap(key),
            _ => {}
        }
    });
    let me = guide.clone();
    on(&guide.panel, "click", move |e| {
        if e.target().as_ref() == Some(me.panel.as_ref()) {
            me.close();
        }
    });
    Some(())
}
