//! The chevron that opens the tray panel, on a spring like Waybar's
//! tray-arrow.c had it; gone while nothing sits in the tray.

use std::rc::Rc;

use gtk::prelude::*;

use super::arrow::Arrow;
use super::Ctx;
use crate::i18n::tf;

pub fn build(ctx: &Rc<Ctx>) -> gtk::Widget {
    let glyph = super::icon("keyboard_arrow_down");
    let arrow = Arrow::new(&glyph);
    arrow.add_css_class("bar-tray");
    arrow.set_halign(gtk::Align::Center);
    let right = ctx.bar.right();

    let a = arrow.clone();
    ctx.tray_open.subscribe_for(&arrow, move |open| a.turn(*open, right));
    let (a, c) = (arrow.clone(), ctx.clone());
    ctx.services.tray.items.subscribe_for(&arrow, move |items| {
        let count = items.iter().filter(|i| !i.passive).count();
        a.set_visible(count > 0);
        c.tip(&a, &tf("{} na bandeja", count));
    });
    // turns at once on the click, like the C module did, without waiting
    // for the panel to say it opened
    let (a, run) = (arrow.clone(), ctx.run.clone());
    super::left(&arrow, move || {
        a.turn(!a.target_open(), right);
        run("toggle tray");
    });
    arrow.upcast()
}
