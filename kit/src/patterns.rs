//! Draws the favicon, and the faint logo tile behind each skill drawing.

use crate::Result;
use std::{fmt::Write, fs};

const SLOTS: [(u32, u32); 4] = [(8, 8), (54, 22), (20, 54), (66, 68)];

pub fn favicon(initial: &str) -> Result<()> {
    let letter: String = initial.chars().take(2).filter(|c| c.is_alphanumeric()).collect();
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect width="64" height="64" rx="15" fill="#FFF1E2"/><ellipse cx="32" cy="32" rx="27" ry="9" fill="none" stroke="#C58B50" stroke-width="2" transform="rotate(-12 32 32)"/><text x="32" y="46" text-anchor="middle" font-family="Georgia,serif" font-size="40" fill="#4A2C1D">{letter}</text><circle cx="56" cy="21" r="4" fill="#3478F6"/></svg>"##
    );
    Ok(fs::write("static/img/favicon.svg", svg)?)
}

/// One repeating tile per skill stage, made from that stage's own logos.
pub fn tiles(stages: &[&[String]]) -> Result<()> {
    for (i, logos) in stages.iter().enumerate() {
        let mut tile = String::from(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="92" height="92" viewBox="0 0 92 92">"#,
        );
        for (k, (x, y)) in SLOTS.iter().enumerate().filter(|_| !logos.is_empty()) {
            let path = format!("static/tech/{}.svg", logos[k % logos.len()]);
            let logo = fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?;
            tile.push_str(&place(&logo, *x, *y, k));
        }
        tile.push_str("</svg>");
        fs::write(format!("static/img/tile-{}.svg", i + 1), tile)?;
    }
    Ok(())
}

/// Nests a logo at a position. Ids get a prefix so two logos cannot share one.
fn place(logo: &str, x: u32, y: u32, k: usize) -> String {
    let Some(start) = logo.find("<svg") else {
        return String::new();
    };
    let Some(end) = logo[start..].find('>').map(|i| start + i) else {
        return String::new();
    };
    let (tag, body) = (&logo[start + 4..end], &logo[end..]);
    let mut out = format!(r#"<svg x="{x}" y="{y}" width="20" height="20""#);
    for (name, value) in attributes(tag) {
        if !matches!(name, "x" | "y" | "width" | "height" | "xmlns" | "xmlns:xlink" | "id" | "class") {
            let _ = write!(out, r#" {name}="{value}""#);
        }
    }
    if !tag.contains("viewBox") {
        let size = |n| attributes(tag).find(|(a, _)| *a == n).map_or("24", |(_, v)| v.trim_end_matches("px"));
        let _ = write!(out, r#" viewBox="0 0 {} {}""#, size("width"), size("height"));
    }
    out.push_str(
        &body
            .replace(" id=\"", &format!(" id=\"k{k}"))
            .replace("url(#", &format!("url(#k{k}"))
            .replace("href=\"#", &format!("href=\"#k{k}")),
    );
    out
}

fn attributes(tag: &str) -> impl Iterator<Item = (&str, &str)> {
    let mut rest = tag;
    std::iter::from_fn(move || {
        let eq = rest.find('=')?;
        let name = rest[..eq].trim();
        let after = rest[eq + 1..].trim_start();
        let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let close = after[1..].find(quote)?;
        let value = &after[1..1 + close];
        rest = &after[close + 2..];
        Some((name, value))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logos_keep_their_shape_and_lose_shared_ids() {
        let out =
            place(r##"<svg width="32px" height="16px" fill="none"><g id="a"/><path fill="url(#a)"/></svg>"##, 1, 2, 3);
        assert!(
            out.starts_with(r#"<svg x="1" y="2" width="20" height="20" fill="none" viewBox="0 0 32 16">"#),
            "{out}"
        );
        assert!(out.contains(r##"id="k3a""##) && out.contains("url(#k3a)"));
    }
}
