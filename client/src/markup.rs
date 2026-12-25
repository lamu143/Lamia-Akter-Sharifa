//! The little formatting the assistant uses: **bold**, "- " lists, and links.
//! Everything becomes text nodes, so an answer can never add markup of its own.

use crate::dom::*;
use web_sys::Element;

#[derive(Debug, PartialEq, Clone)]
pub enum Bit {
    Text(String),
    Bold(String),
    Link(String, String),
}

#[derive(Debug, PartialEq)]
pub enum Block {
    Line(Vec<Bit>),
    Item(Vec<Bit>),
}

/// Splits off a marker like [[go:skills]], also while it is still arriving.
pub fn split_marker(text: &str) -> (&str, Option<&str>) {
    let Some(at) = text.find("[[") else {
        return (text.strip_suffix('[').unwrap_or(text).trim_end(), None);
    };
    let place = text[at..].strip_prefix("[[go:").and_then(|rest| rest.split_once("]]")).map(|(place, _)| place.trim());
    (text[..at].trim_end(), place)
}

pub fn blocks(text: &str) -> Vec<Block> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let block = |line: &str| match ["- ", "* ", "• "].iter().find_map(|dash| line.strip_prefix(dash)) {
        Some(item) => Block::Item(bits(item)),
        None => Block::Line(bits(line.trim_start_matches('#').trim_start())),
    };
    lines.map(block).collect()
}

fn bits(line: &str) -> Vec<Bit> {
    let (mut out, mut plain, mut rest) = (vec![], String::new(), line);
    while let Some(c) = rest.chars().next() {
        let Some((bit, after)) = special(rest) else {
            plain.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };
        if !plain.is_empty() {
            out.push(Bit::Text(std::mem::take(&mut plain)));
        }
        out.push(bit);
        rest = after;
    }
    if !plain.is_empty() {
        out.push(Bit::Text(plain));
    }
    out
}

fn special(rest: &str) -> Option<(Bit, &str)> {
    if let Some(bold) = rest.strip_prefix("**") {
        let (inside, after) = bold.split_once("**")?;
        return (!inside.is_empty()).then(|| (Bit::Bold(inside.into()), after));
    }
    if let Some(link) = rest.strip_prefix('[') {
        let (name, after) = link.split_once("](")?;
        let (url, after) = after.split_once(')')?;
        return (web(url) && !name.contains('[')).then(|| (Bit::Link(name.into(), url.into()), after));
    }
    if web(rest) {
        let end = rest.find(|c: char| c.is_whitespace() || "<>\"।".contains(c)).unwrap_or(rest.len());
        let url = rest[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', '*']);
        return Some((Bit::Link(url.split_once("//")?.1.trim_end_matches('/').into(), url.into()), &rest[url.len()..]));
    }
    None
}

fn web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

/// Replaces what is in `into` with the formatted text.
pub fn paint(into: &Element, text: &str) -> Option<()> {
    into.set_text_content(None);
    let mut list: Option<Element> = None;
    for block in blocks(text) {
        let (home, bits) = match block {
            Block::Line(bits) => {
                list = None;
                (add(into, "p")?, bits)
            }
            Block::Item(bits) => {
                if list.is_none() {
                    list = add(into, "ul");
                }
                (add(list.as_ref()?, "li")?, bits)
            }
        };
        for bit in bits {
            let (tag, text) = match &bit {
                Bit::Text(text) => ("span", text),
                Bit::Bold(text) => ("strong", text),
                Bit::Link(text, _) => ("a", text),
            };
            let el = add(&home, tag)?;
            el.set_text_content(Some(text));
            if let Bit::Link(_, url) = &bit {
                attr(&el, "href", url);
                attr(&el, "target", "_blank");
                attr(&el, "rel", "noopener");
            }
        }
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_the_marker_even_half_way() {
        assert_eq!(split_marker("See it.\n[[go:skills]]"), ("See it.", Some("skills")));
        assert_eq!(split_marker("See it.\n[[go:sk"), ("See it.", None));
        assert_eq!(split_marker("See it.\n["), ("See it.", None));
        assert_eq!(split_marker("স্কিল"), ("স্কিল", None));
    }

    #[test]
    fn reads_bold_lists_and_links() {
        let text = |t: &str| Bit::Text(t.into());
        assert_eq!(
            blocks("**ShasthoGrid** is live.\n\n- বাংলা\n- see https://a.co/x."),
            [
                Block::Line(vec![Bit::Bold("ShasthoGrid".into()), text(" is live.")]),
                Block::Item(vec![text("বাংলা")]),
                Block::Item(vec![text("see "), Bit::Link("a.co/x".into(), "https://a.co/x".into()), text(".")]),
            ]
        );
        assert_eq!(
            blocks("[Code](https://b.co)"),
            [Block::Line(vec![Bit::Link("Code".into(), "https://b.co".into())])]
        );
    }

    #[test]
    fn leaves_odd_text_alone() {
        for odd in ["**", "2 ** 3", "[x](javascript:alert(1))", "a [b", "****"] {
            assert_eq!(blocks(odd), [Block::Line(vec![Bit::Text(odd.into())])], "{odd}");
        }
    }
}
