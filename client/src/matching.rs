//! Picks the best answer for a question by counting the words they share.

use serde::Deserialize;

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub ask: String,
    pub keys: Vec<String>,
    pub answer: String,
    pub go: String,
}

pub fn best<'a>(entries: &'a [Entry], question: &str) -> Option<&'a Entry> {
    let q = question.to_lowercase();
    let words: Vec<_> = q.split(|c: char| c.is_whitespace() || "?.,!।".contains(c)).filter(|w| !w.is_empty()).collect();
    let score = |e: &Entry| {
        // Starts-with covers plurals in English and case endings in Bangla.
        let hits = e.keys.iter().filter(|k| words.iter().any(|w| w.starts_with(&k.to_lowercase()))).count();
        hits * 2 + usize::from(words.contains(&e.ask.to_lowercase().as_str()))
    };
    // max_by_key keeps the last of equals, so go backwards to prefer the first.
    entries.iter().rev().max_by_key(|e| score(e)).filter(|e| score(e) > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ask: &str, keys: &[&str]) -> Entry {
        Entry {
            ask: ask.into(),
            keys: keys.iter().map(|k| k.to_string()).collect(),
            answer: String::new(),
            go: String::new(),
        }
    }

    #[test]
    fn finds_answers_in_both_languages() {
        let all = [entry("Projects", &["project", "কাজ"]), entry("Contact", &["contact", "ইমেইল"])];
        let ask = |q| best(&all, q).map(|e| e.ask.as_str());
        assert_eq!(ask("Which PROJECTS did you build?"), Some("Projects"));
        assert_eq!(ask("ইমেইলটা কী?"), Some("Contact"));
        assert_eq!(ask("কাজগুলো দেখাও।"), Some("Projects"));
        assert_eq!(ask("what is the weather"), None);
        assert_eq!(ask(""), None);
    }
}
