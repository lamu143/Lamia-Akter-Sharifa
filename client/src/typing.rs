//! Lines that type themselves out, erase, and go on to the next one.

use crate::dom::*;
use web_sys::HtmlElement;

#[derive(Clone, Copy)]
struct Pace {
    start: i32,
    letter: i32,
    erase: i32,
    pause: i32,
}

pub fn start() {
    run("typed", Pace { start: 2500, letter: 95, erase: 55, pause: 1800 });
    run("roleTyped", Pace { start: 5200, letter: 100, erase: 55, pause: 2600 });
}

fn run(name: &str, pace: Pace) {
    let Some(el) = id::<HtmlElement>(name) else {
        return;
    };
    let lines: Vec<String> =
        el.get_attribute("data-lines").and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    if lines.len() > 1 && motion() {
        let typist = Typist { chars: lines[0].chars().count(), lines, line: 0, erasing: true };
        after(pace.start, move || tick(el, typist, pace));
    }
}

fn tick(el: HtmlElement, mut typist: Typist, pace: Pace) {
    let wait = typist.step(pace);
    el.set_text_content(Some(&typist.text()));
    after(wait, move || tick(el, typist, pace));
}

struct Typist {
    lines: Vec<String>,
    line: usize,
    chars: usize,
    erasing: bool,
}

impl Typist {
    /// Adds or removes one letter, and says how long to wait before the next.
    fn step(&mut self, pace: Pace) -> i32 {
        if self.erasing {
            self.chars = self.chars.saturating_sub(1);
            if self.chars > 0 {
                return pace.erase;
            }
            self.erasing = false;
            self.line = (self.line + 1) % self.lines.len();
            return 360;
        }
        self.chars += 1;
        if self.chars < self.lines[self.line].chars().count() {
            return pace.letter;
        }
        self.erasing = true;
        pace.pause
    }

    fn text(&self) -> String {
        match self.chars {
            0 => "\u{200B}".into(), // keeps the line's height while it is empty
            n => self.lines[self.line].chars().take(n).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_whole_characters_in_any_script() {
        let mut t = Typist { lines: vec!["ab".into(), "কখ".into()], line: 0, chars: 2, erasing: true };
        let pace = Pace { start: 0, letter: 1, erase: 2, pause: 3 };
        let seen: Vec<_> = (0..5).map(|_| (t.step(pace), t.text())).collect();
        let want = [(2, "a"), (360, "\u{200B}"), (1, "ক"), (3, "কখ"), (2, "ক")];
        assert_eq!(seen, want.map(|(n, s)| (n, s.to_string())));
    }
}
