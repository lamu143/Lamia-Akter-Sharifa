//! The contact form. It is sent to the Go server; on a static copy of the site
//! there is no server, so the message is prepared for the visitor to send.

use crate::dom::*;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    HtmlButtonElement, HtmlElement, HtmlFormElement, HtmlInputElement, HtmlTextAreaElement, RequestInit, Response,
};

#[derive(Serialize, Clone, Default)]
struct Message {
    name: String,
    email: String,
    message: String,
    website: String,
}

#[derive(Deserialize)]
struct Reply {
    ok: bool,
    text: String,
    #[serde(default)]
    fields: HashMap<String, String>,
}

impl Message {
    /// The same rules as the server, so most mistakes show up without a trip.
    fn problems(&self) -> HashMap<String, String> {
        let mut p = HashMap::new();
        if self.name.chars().count() < 2 {
            p.insert("name".into(), "Add your name so I know who is writing.".into());
        }
        if !email_like(&self.email) {
            p.insert("email".into(), "Enter an email address like name@company.com.".into());
        }
        if self.message.chars().count() < 10 {
            p.insert("message".into(), "Add a sentence or two about what you need.".into());
        }
        p
    }

    fn letter(&self) -> String {
        format!("{}\n\n{}\n{}", self.message, self.name, self.email)
    }
}

fn email_like(s: &str) -> bool {
    let Some((user, host)) = s.split_once('@') else {
        return false;
    };
    let dotted = host.rsplit_once('.').is_some_and(|(a, b)| !a.is_empty() && b.len() >= 2);
    !user.is_empty() && dotted && !host.contains('@') && !s.contains(char::is_whitespace)
}

struct Form {
    form: HtmlFormElement,
    name: HtmlInputElement,
    email: HtmlInputElement,
    message: HtmlTextAreaElement,
    note: HtmlElement,
    send: HtmlButtonElement,
}

impl Form {
    fn read(&self) -> Message {
        let trap = one(&self.form, "[name=website]").and_then(|t| t.dyn_into::<HtmlInputElement>().ok());
        Message {
            name: self.name.value().trim().into(),
            email: self.email.value().trim().into(),
            message: self.message.value().trim().into(),
            website: trap.map(|t| t.value()).unwrap_or_default(),
        }
    }

    fn mark(&self, problems: &HashMap<String, String>) {
        let mut first = true;
        let fields: [(&str, &HtmlElement); 3] =
            [("name", &self.name), ("email", &self.email), ("message", &self.message)];
        for (name, field) in fields {
            let Some(line) = id::<HtmlElement>(&format!("err-{name}")) else {
                continue;
            };
            let problem = problems.get(name);
            line.set_text_content(problem.map(String::as_str));
            line.set_hidden(problem.is_none());
            attr(field, "aria-invalid", if problem.is_some() { "true" } else { "false" });
            if problem.is_some() && std::mem::take(&mut first) {
                let _ = field.focus();
            }
        }
    }

    fn say(&self, text: &str, bad: bool) {
        class(&self.note, "is-bad", bad);
        self.note.set_text_content(Some(text));
    }

    async fn deliver(&self, message: Message) {
        self.send.set_disabled(true);
        self.say("Sending…", false);
        match post(&self.form.get_attribute("action").unwrap_or_default(), &message).await {
            Ok(reply) => {
                self.mark(&reply.fields);
                self.say(&reply.text, !reply.ok);
                if reply.ok {
                    self.form.reset();
                    count(0);
                }
            }
            Err(_) => self.say("The message did not go through. Check your connection and try again.", true),
        }
        self.send.set_disabled(false);
    }

    fn prepare(&self, message: &Message) -> Option<()> {
        let letter = message.letter();
        id::<HtmlElement>("readyText")?.set_text_content(Some(&letter));
        let subject = js_sys::encode_uri_component(&format!("Hello from {}", message.name));
        // There is no such link while the site has no address of its own.
        if let (Some(link), Some(to)) = (id::<HtmlElement>("mailLink"), self.form.get_attribute("data-email")) {
            let body = js_sys::encode_uri_component(&letter);
            attr(&link, "href", &format!("mailto:{to}?subject={subject}&body={body}"));
        }
        id::<HtmlElement>("ready")?.set_hidden(false);
        run_size();
        Some(())
    }
}

async fn post(url: &str, message: &Message) -> Result<Reply, JsValue> {
    let options = RequestInit::new();
    options.set_method("POST");
    options.set_body(&serde_json::to_string(message).unwrap_or_default().into());
    let headers = web_sys::Headers::new()?;
    headers.set("Content-Type", "application/json")?;
    options.set_headers(&headers);
    let response: Response = JsFuture::from(win().fetch_with_str_and_init(url, &options)).await?.dyn_into()?;
    let text = JsFuture::from(response.text()?).await?.as_string().unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| e.to_string().into())
}

fn count(letters: usize) {
    if let Some(el) = id::<HtmlElement>("cfCount") {
        class(&el, "is-ok", (10..1850).contains(&letters));
        class(&el, "is-warn", letters >= 1850);
        el.set_text_content(Some(&match letters {
            0..10 => format!("{letters} / 10+ chars"),
            10..1850 => format!("{letters} chars · Ready"),
            _ => format!("{letters} / 2000 chars"),
        }));
    }
}

pub fn start() -> Option<()> {
    let form = Rc::new(Form {
        form: id("contactForm")?,
        name: id("cf-name")?,
        email: id("cf-email")?,
        message: id("cf-msg")?,
        note: id("formNote")?,
        send: id("cfSend")?,
    });
    form.form.set_no_validate(true); // our own messages from here on
    let me = form.clone();
    on(&form.message, "input", move |_| count(me.message.value().trim().chars().count()));
    let me = form.clone();
    on(&form.form, "submit", move |e| {
        e.prevent_default();
        let message = me.read();
        let problems = message.problems();
        me.mark(&problems);
        if !problems.is_empty() {
            me.say("Please check the form.", true);
        } else if me.form.has_attribute("data-static") {
            me.say("", false);
            me.prepare(&message);
        } else {
            let me = me.clone();
            spawn_local(async move { me.deliver(message).await });
        }
    });
    on(&id::<HtmlElement>("copyMsg")?, "click", |_| {
        copy(id::<HtmlElement>("readyText").and_then(|p| p.text_content()).unwrap_or_default());
    });
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_shapes() {
        assert!(["a@b.co", "first.last+tag@mail.example.com"].iter().all(|s| email_like(s)));
        assert!(!["", "a", "a@b", "@b.co", "a@.co", "a b@c.co", "a@b@c.co", "a@b.c"].iter().any(|s| email_like(s)));
    }

    #[test]
    fn letters_not_bytes() {
        let m = Message {
            name: "রি".into(),
            email: "a@b.co".into(),
            message: "কেমন আছেন আপনি".into(),
            ..Default::default()
        };
        assert!(m.problems().is_empty());
    }
}
