//! Hours over minutes, ticking once a minute, with the date under them if
//! asked. A click opens the dash.

use std::rc::Rc;

use chrono::Timelike;
use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;

/// The date's two lines for a style.
fn pattern(style: &str) -> (&'static str, &'static str) {
    match style {
        "weekday" => ("%a", "%-d"),
        "full" => ("%a %-d", "%b"),
        _ => ("%-d", "%b"),
    }
}

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("bar-clock");
    root.set_halign(gtk::Align::Center);
    root.set_valign(gtk::Align::Center);
    let hours = gtk::Label::new(None);
    let minutes = gtk::Label::new(None);
    hours.add_css_class("clock-half");
    minutes.add_css_class("clock-half");
    root.append(&hours);
    root.append(&minutes);

    // the old switch showed the day under the hours
    let style = if !m.date.is_empty() {
        m.date.as_str()
    } else if m.text {
        "day"
    } else {
        ""
    };
    let english = crate::i18n::english();
    let lines = (!style.is_empty()).then(|| pattern(style));
    let date = gtk::Box::new(gtk::Orientation::Vertical, 0);
    date.add_css_class("clock-date-box");
    let first = gtk::Label::new(None);
    let second = gtk::Label::new(None);
    for label in [&first, &second] {
        label.add_css_class("clock-date");
        date.append(label);
    }
    date.set_visible(lines.is_some());
    root.append(&date);

    let twelve = m.variant == "12h";
    let tips = ctx.bar.tooltips;
    let r = root.clone();
    crate::shell::every_minute_for(&root, move |now| {
        let hour = if twelve { (now.hour() + 11) % 12 + 1 } else { now.hour() };
        hours.set_label(&format!("{hour:02}"));
        minutes.set_label(&format!("{:02}", now.minute()));
        let locale = crate::i18n::locale();
        let local = |f: &str| now.format_localized(f, locale).to_string().to_lowercase().trim_end_matches('.').to_owned();
        if let Some((top, bottom)) = lines {
            first.set_label(&local(top));
            second.set_label(&local(bottom));
        }
        if tips {
            r.set_tooltip_text(Some(&local(if english { "%A, %B %-d" } else { "%A, %-d de %B" })));
        }
    });
    super::left(&root, ctx.command("toggle dash"));
    root.upcast()
}
