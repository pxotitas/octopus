//! The control group: the control center's chip, and wi-fi, bluetooth,
//! sound and power. In a drawer they slide out while the pointer is over the
//! group; open, they are always there.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;
use crate::i18n::t;
use crate::icons;
use crate::services::audio::Kind;

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let root = gtk::Box::new(gtk::Orientation::Vertical, ctx.bar.spacing as i32);
    root.add_css_class("bar-controls");
    let drawer = gtk::Box::new(gtk::Orientation::Vertical, ctx.bar.spacing as i32);
    let revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideUp)
        .transition_duration(if ctx.bar.animations { 320 } else { 0 })
        .child(&drawer)
        .build();
    let open = m.variant == "open";
    revealer.set_reveal_child(open);

    let mut chip: Option<gtk::Widget> = None;
    for item in &m.items {
        let Some(button) = control(item, ctx) else { continue };
        if item == "control-center" && !open && chip.is_none() {
            chip = Some(button);
        } else {
            drawer.append(&button);
        }
    }
    if open {
        if let Some(c) = &chip {
            root.append(c);
        }
        root.append(&revealer);
    } else {
        root.append(&revealer);
        match &chip {
            Some(c) => root.append(c),
            None => {
                let handle = super::icon("tune");
                handle.add_css_class("bar-button");
                root.append(&handle);
            }
        }
        let hover = gtk::EventControllerMotion::new();
        let r = revealer.clone();
        hover.connect_enter(move |_, _, _| r.set_reveal_child(true));
        let r = revealer.clone();
        hover.connect_leave(move |_| r.set_reveal_child(false));
        root.add_controller(hover);
    }
    root.upcast()
}

fn control(item: &str, ctx: &Rc<Ctx>) -> Option<gtk::Widget> {
    let button = super::icon("tune");
    button.add_css_class("bar-button");
    match item {
        "control-center" => {
            button.add_css_class("bar-chip");
            ctx.tip(&button, t("central de controle"));
            super::left(&button, ctx.command("toggle control-center"));
        }
        "network" => {
            let (b, c) = (button.clone(), ctx.clone());
            ctx.services.wifi.state.subscribe_for(&button, move |state| {
                let (glyph, tip) = match (state.enabled, state.active()) {
                    (false, _) => ("wifi_off", t("wi-fi desligado").to_owned()),
                    (true, Some(n)) => (icons::wifi(n.signal), format!("{} · {}%", n.ssid, n.signal)),
                    (true, None) => ("wifi_find", t("desconectado").to_owned()),
                };
                b.set_label(glyph);
                c.tip(&b, &tip);
            });
            super::left(&button, ctx.command("toggle wifi"));
        }
        "bluetooth" => {
            let (b, c) = (button.clone(), ctx.clone());
            ctx.services.bluetooth.state.subscribe_for(&button, move |state| {
                let (glyph, tip) = match (state.powered, state.connected()) {
                    (false, _) => ("bluetooth_disabled", t("bluetooth desligado").to_owned()),
                    (true, Some(d)) => ("bluetooth_connected", d.name.clone()),
                    (true, None) => ("bluetooth", t("bluetooth").to_owned()),
                };
                b.set_label(glyph);
                c.tip(&b, &tip);
            });
            super::left(&button, ctx.command("toggle bluetooth"));
        }
        "volume" => {
            let (b, c) = (button.clone(), ctx.clone());
            ctx.services.audio.state.subscribe_for(&button, move |state| {
                let (volume, muted) = state.sink().map(|d| (d.volume, d.muted)).unwrap_or((0, true));
                b.set_label(icons::volume(volume, muted));
                c.tip(&b, &format!("{volume}%"));
            });
            super::left(&button, ctx.command("toggle audio"));
            let audio = ctx.services.audio.clone();
            super::right(&button, move || audio.toggle_mute(Kind::Sink));
            let audio = ctx.services.audio.clone();
            super::on_scroll(&button, move |up| audio.step(Kind::Sink, if up { 5 } else { -5 }));
        }
        "power" => {
            button.set_label("power_settings_new");
            button.add_css_class("bar-danger");
            ctx.tip(&button, t("energia"));
            super::left(&button, ctx.command("toggle power"));
        }
        _ => return None,
    }
    Some(button.upcast())
}
