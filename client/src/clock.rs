//! The local time in the footer, ticking only while the tab is visible.

use crate::dom::*;
use js_sys::{Date, Object, Reflect};
use web_sys::HtmlElement;

pub fn start() -> Option<()> {
    let time = id::<HtmlElement>("clock")?;
    let date = id::<HtmlElement>("clockDate")?;
    let zone = time.get_attribute("data-zone")?;
    let options = |pairs: &[(&str, &str)]| {
        let o = Object::new();
        for (k, v) in pairs.iter().chain(&[("timeZone", zone.as_str())]) {
            let _ = Reflect::set(&o, &(*k).into(), &(*v).into());
        }
        o
    };
    let clock = options(&[("hour", "2-digit"), ("minute", "2-digit"), ("second", "2-digit"), ("hourCycle", "h23")]);
    let day = options(&[("weekday", "short"), ("day", "numeric"), ("month", "short"), ("year", "numeric")]);
    tick(time, date, clock, day);
    Some(())
}

fn tick(time: HtmlElement, date: HtmlElement, clock: Object, day: Object) {
    if !doc().hidden() {
        let now = Date::new_0();
        time.set_text_content(now.to_locale_time_string_with_options("en-GB", &clock).as_string().as_deref());
        date.set_text_content(now.to_locale_date_string("en-GB", &day).as_string().as_deref());
    }
    let wait = 1000 - (Date::now() % 1000.0) as i32;
    after(wait, move || tick(time, date, clock, day));
}
