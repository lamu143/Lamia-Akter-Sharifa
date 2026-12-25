//! What follows the scroll position: the top line, the back-to-top ring, the
//! drifting glows and the experience timeline.

use crate::dom::*;
use std::cell::Cell;
use web_sys::HtmlElement;

pub fn start() -> Option<()> {
    let bar = id::<HtmlElement>("progress")?;
    let top = id::<HtmlElement>("toTop")?;
    let percent = id::<HtmlElement>("toTopPct")?;
    let orbs = if fine_pointer() && motion() { all(".orb") } else { vec![] };
    on(&top, "click", |_| glide_to(0.0));

    let shown = Cell::new(-1);
    on_scroll(move |y| {
        let end = root().scroll_height() as f64 - view_height();
        let p = if end > 0.0 { (y / end).clamp(0.0, 1.0) } else { 0.0 };
        var(&bar, "transform", &format!("scaleX({p:.4})"));
        var(&top, "--scroll-p", &format!("{p:.4}"));
        let whole = (p * 100.0).round() as i32;
        if whole != shown.replace(whole) {
            percent.set_text_content(Some(&format!("{whole}%")));
        }
        class(&top, "show", y > 400.0);
        if let Some(body) = doc().body() {
            class(&body, "has-top", y > 400.0);
        }
        for (i, orb) in orbs.iter().enumerate() {
            var(orb, "transform", &format!("translate3d(0,{:.1}px,0)", -y * (0.04 + i as f64 * 0.03)));
        }
    });
    timeline()
}

fn timeline() -> Option<()> {
    let line = id::<HtmlElement>("tl")?;
    let fill = id::<HtmlElement>("tlFill")?;
    let nodes = all(".tl-node");
    if !motion() {
        var(&fill, "transform", "scaleY(1)");
        nodes.iter().for_each(|n| class(n, "is-past", true));
        return Some(());
    }
    on_scroll(move |_| {
        let r = line.get_bounding_client_rect();
        if r.top() > view_height() * 1.2 || r.bottom() < -200.0 {
            return;
        }
        let p = ((view_height() * 0.62 - r.top()) / r.height()).clamp(0.0, 1.0);
        let edge = r.top() + p * r.height();
        let past: Vec<_> = nodes
            .iter()
            .map(|n| {
                let n = n.get_bounding_client_rect();
                n.top() + n.height() / 2.0 <= edge + 1.0
            })
            .collect();
        var(&fill, "transform", &format!("scaleY({p:.4})"));
        nodes.iter().zip(past).for_each(|(n, past)| class(n, "is-past", past));
    });
    Some(())
}
