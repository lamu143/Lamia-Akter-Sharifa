//! Shakes the design's stylesheet down to the rules this page can use.
//!
//! A selector stays only if every class and id in it appears somewhere in the
//! templates or the client source. Anything inside :is(), :not() and friends is
//! left alone, since one unused option there does not make the rule dead.

use crate::Result;
use std::{collections::HashSet, fs, path::Path};

pub fn build() -> Result<()> {
    let own = fs::read_to_string("source/extra.css")?;
    let mut used = HashSet::new();
    for dir in ["templates", "templates/art", "templates/thumbs", "client/src", "web"] {
        collect(Path::new(dir), &mut used)?;
    }
    let design = fs::read_to_string("source/style.css")?;
    let mut out = String::from("/* Made by kit from source/style.css and source/extra.css. Edit those instead. */\n");
    shake(&strip_comments(&design), &used, &mut out);
    let out = drop_idle_keyframes(&out);
    println!("css: {} KB to {} KB", design.len() / 1024, (out.len() + own.len()) / 1024);
    Ok(fs::write("static/site.css", out + &own)?)
}

fn collect(dir: &Path, used: &mut HashSet<String>) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_file() {
            let text = fs::read_to_string(&path)?;
            used.extend(text.split(|c: char| !is_name(c)).filter(|w| !w.is_empty()).map(str::to_owned));
        }
    }
    Ok(())
}

fn is_name(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '-' || c == '_'
}

fn strip_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = rest[i + 2..].find("*/").map_or("", |j| &rest[i + 2 + j + 2..]);
    }
    out + rest
}

/// Walks one level of rules, going into @media and @supports blocks.
fn shake(css: &str, used: &HashSet<String>, out: &mut String) {
    let mut rest = css;
    while let Some(open) = find_outside_strings(rest, &['{', ';']) {
        let head = rest[..open].trim();
        if rest.as_bytes()[open] == b';' {
            out.push_str(head);
            out.push_str(";\n");
            rest = &rest[open + 1..];
            continue;
        }
        let close = matching_brace(rest, open);
        let body = &rest[open + 1..close];
        rest = rest.get(close + 1..).unwrap_or("");

        if head.starts_with("@media") || head.starts_with("@supports") || head.starts_with("@container") {
            let mut inner = String::new();
            shake(body, used, &mut inner);
            if !inner.is_empty() {
                out.push_str(&format!("{head}{{\n{inner}}}\n"));
            }
        } else if head.starts_with('@') {
            out.push_str(&format!("{head}{{{}}}\n", body.trim()));
        } else {
            let live: Vec<_> = split_selectors(head).into_iter().filter(|s| is_live(s, used)).collect();
            if !live.is_empty() {
                out.push_str(&format!("{}{{{}}}\n", live.join(","), body.trim()));
            }
        }
    }
}

fn find_outside_strings(css: &str, wanted: &[char]) -> Option<usize> {
    let mut quote = None;
    let mut depth = 0;
    let mut skip = false;
    for (i, c) in css.char_indices() {
        if skip {
            skip = false;
            continue;
        }
        match (quote, c) {
            (_, '\\') => skip = true,
            (Some(q), _) if q == c => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, _) if depth == 0 && wanted.contains(&c) => return Some(i),
            _ => {}
        }
    }
    None
}

fn matching_brace(css: &str, open: usize) -> usize {
    let (mut at, mut depth) = (open + 1, 1);
    while let Some(i) = find_outside_strings(&css[at..], &['{', '}']) {
        depth += if css.as_bytes()[at + i] == b'{' { 1 } else { -1 };
        at += i + 1;
        if depth == 0 {
            return at - 1;
        }
    }
    css.len()
}

fn split_selectors(head: &str) -> Vec<&str> {
    let mut parts = vec![];
    let mut rest = head;
    while let Some(i) = find_outside_strings(rest, &[',']) {
        parts.push(rest[..i].trim());
        rest = &rest[i + 1..];
    }
    parts.push(rest.trim());
    parts
}

fn is_live(selector: &str, used: &HashSet<String>) -> bool {
    let mut depth = 0;
    let bare: String = selector
        .chars()
        .filter(|c| {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => depth -= 1,
                _ => return depth == 0,
            }
            false
        })
        .collect();
    bare.match_indices(['.', '#'])
        .map(|(i, _)| bare[i + 1..].split(|c| !is_name(c)).next().unwrap_or(""))
        .all(|name| name.is_empty() || used.contains(name))
}

fn drop_idle_keyframes(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("@keyframes ") {
        out.push_str(&rest[..i]);
        let open = i + rest[i..].find('{').unwrap_or(0);
        let name = rest[i + 11..open].trim();
        let close = matching_brace(rest, open);
        // Once is the definition itself; an animation that uses it makes two.
        if css.split(|c| !is_name(c)).filter(|w| *w == name).count() > 1 {
            out.push_str(&rest[i..=close]);
            out.push('\n');
        }
        rest = rest[close + 1..].trim_start_matches('\n');
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(css: &str, used: &[&str]) -> String {
        let mut out = String::new();
        shake(css, &used.iter().map(|s| s.to_string()).collect(), &mut out);
        out.replace('\n', "")
    }

    #[test]
    fn keeps_used_and_drops_unused() {
        assert_eq!(run(".a,.b .c{x:1}.d{y:2}p{z:3}", &["a", "d"]), ".a{x:1}.d{y:2}p{z:3}");
    }

    #[test]
    fn empty_media_blocks_disappear() {
        assert_eq!(run("@media (x){.b{c:1}}@media (y){.a{c:1}}", &["a"]), "@media (y){.a{c:1}}");
    }

    #[test]
    fn options_inside_is_do_not_count() {
        assert_eq!(run(".a:is(.b,.c){x:1}", &["a"]), ".a:is(.b,.c){x:1}");
    }

    #[test]
    fn braces_in_strings_are_text() {
        assert_eq!(run(".a{content:\"}\"}.b{x:1}", &["a"]), ".a{content:\"}\"}");
    }

    #[test]
    fn unused_keyframes_go() {
        assert_eq!(
            drop_idle_keyframes("@keyframes x{0%{a:1}}@keyframes y{0%{a:1}}.a{animation:y 1s}"),
            "@keyframes y{0%{a:1}}\n.a{animation:y 1s}"
        );
    }
}
