//! Hours over minutes, ticking once a minute; with `text`, the day under
//! them. A click opens the dash.

use std::rc::Rc;

use chrono::{Datelike, Timelike};
use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;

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
    let day = super::value("");
    day.add_css_class("clock-day");
    day.set_visible(m.text);
    root.append(&day);

    let twelve = m.variant == "12h";
    let english = crate::i18n::english();
    let tips = ctx.bar.tooltips;
    let r = root.clone();
    crate::shell::every_minute_for(&root, move |now| {
        let hour = if twelve { (now.hour() + 11) % 12 + 1 } else { now.hour() };
        hours.set_label(&format!("{hour:02}"));
        minutes.set_label(&format!("{:02}", now.minute()));
        day.set_label(&now.day().to_string());
        if tips {
            let date = now.format_localized(
                if english { "%A, %B %-d" } else { "%A, %-d de %B" },
                crate::i18n::locale(),
            );
            r.set_tooltip_text(Some(&date.to_string()));
        }
    });
    super::left(&root, ctx.command("toggle dash"));
    root.upcast()
}
