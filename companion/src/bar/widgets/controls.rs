//! The control group: the control center's chip, and whatever else it was
//! given (wi-fi, bluetooth, sound, power…), in the order it was given. In a
//! drawer they slide out while the pointer is over the group, one after
//! the other; open, they are always there.

use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;
use crate::i18n::t;
use crate::icons;
use crate::services::audio::Kind;

/// How long the pointer may be away before the drawer closes, so passing
/// between its buttons does not shut it.
const CLOSE_DELAY: Duration = Duration::from_millis(220);

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let root = gtk::Box::new(gtk::Orientation::Vertical, ctx.bar.spacing as i32);
    root.add_css_class("bar-controls");
    let drawer = gtk::Box::new(gtk::Orientation::Vertical, ctx.bar.spacing as i32);
    drawer.add_css_class("bar-drawer");
    let open = m.variant == "open";
    let revealer = gtk::Revealer::builder()
        .transition_type(gtk::RevealerTransitionType::SlideUp)
        .transition_duration(if m.motion { 300 } else { 0 })
        .reveal_child(open)
        .child(&drawer)
        .build();
    if m.motion {
        root.add_css_class("drawer-motion");
    }

    let mut chip: Option<gtk::Widget> = None;
    for item in &m.items {
        let Some(button) = control(item, ctx) else { continue };
        if item == "control-center" && !open && chip.is_none() {
            chip = Some(button);
        } else {
            button.add_css_class("drawer-item");
            drawer.append(&button);
        }
    }
    // the last ones in come out first, nearest the handle
    let count = drawer.observe_children().n_items();
    let mut child = drawer.first_child();
    let mut i = 0;
    while let Some(c) = child {
        c.add_css_class(&format!("stagger-{}", (count - 1 - i).min(7)));
        child = c.next_sibling();
        i += 1;
    }

    if open {
        root.add_css_class("open");
        if let Some(c) = &chip {
            root.append(c);
        }
        root.append(&revealer);
        return root.upcast();
    }
    root.append(&revealer);
    match &chip {
        Some(c) => root.append(c),
        None => {
            let handle = super::icon("tune");
            handle.add_css_class("bar-button");
            root.append(&handle);
        }
    }
    let timer: Rc<std::cell::Cell<Option<glib::SourceId>>> = Rc::default();
    let hover = gtk::EventControllerMotion::new();
    // weak: the controller lives on the group itself
    let (g, t) = (root.downgrade(), timer.clone());
    let reveal = move |g: &gtk::Box, on: bool| {
        if on {
            g.add_css_class("open");
        } else {
            g.remove_css_class("open");
        }
        if let Some(r) = g.first_child().and_downcast::<gtk::Revealer>() {
            r.set_reveal_child(on);
        }
    };
    hover.connect_enter(move |_, _, _| {
        if let Some(id) = t.take() {
            id.remove();
        }
        if let Some(g) = g.upgrade() {
            reveal(&g, true);
        }
    });
    let (g, t) = (root.downgrade(), timer.clone());
    hover.connect_leave(move |_| {
        let (g, slot) = (g.clone(), t.clone());
        let id = glib::timeout_add_local_once(CLOSE_DELAY, move || {
            slot.set(None);
            if let Some(g) = g.upgrade() {
                reveal(&g, false);
            }
        });
        if let Some(old) = t.replace(Some(id)) {
            old.remove();
        }
    });
    root.add_controller(hover);
    root.upcast()
}

fn control(item: &str, ctx: &Rc<Ctx>) -> Option<gtk::Widget> {
    let button = super::icon("tune");
    button.add_css_class("bar-button");
    let s = &ctx.services;
    match item {
        "control-center" => {
            button.add_css_class("bar-chip");
            ctx.tip(&button, t("central de controle"));
            super::left(&button, ctx.command("toggle control-center"));
        }
        "network" => {
            let (b, c) = (button.clone(), ctx.clone());
            s.wifi.state.subscribe_for(&button, move |state| {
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
            s.bluetooth.state.subscribe_for(&button, move |state| {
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
        "volume" | "mic" => {
            let mic = item == "mic";
            let kind = if mic { Kind::Source } else { Kind::Sink };
            let (b, c) = (button.clone(), ctx.clone());
            s.audio.state.subscribe_for(&button, move |state| {
                let device = if mic { state.source() } else { state.sink() };
                let (volume, muted) = device.map(|d| (d.volume, d.muted)).unwrap_or((0, true));
                b.set_label(if mic {
                    if muted { "mic_off" } else { "mic" }
                } else {
                    icons::volume(volume, muted)
                });
                c.tip(&b, &format!("{volume}%"));
            });
            if mic {
                let audio = s.audio.clone();
                super::left(&button, move || audio.toggle_mute(kind));
            } else {
                super::left(&button, ctx.command("toggle audio"));
                let audio = s.audio.clone();
                super::right(&button, move || audio.toggle_mute(kind));
            }
            let audio = s.audio.clone();
            super::on_scroll(&button, move |up| audio.step(kind, if up { 5 } else { -5 }));
        }
        "brightness" => {
            let (b, c) = (button.clone(), ctx.clone());
            s.screen.percent.subscribe_for(&button, move |p| {
                let p = p.unwrap_or(0);
                b.set_label(match p {
                    0..=33 => "brightness_low",
                    34..=66 => "brightness_medium",
                    _ => "brightness_high",
                });
                c.tip(&b, &format!("{p}%"));
            });
            let screen = s.screen.clone();
            super::on_scroll(&button, move |up| screen.step(if up { 5 } else { -5 }));
            super::left(&button, ctx.command("toggle control-center"));
        }
        "idle" => {
            let (b, c) = (button.clone(), ctx.clone());
            s.caffeine.on.subscribe_for(&button, move |on| {
                b.set_label(if *on { "coffee" } else { "bedtime" });
                super::set_class(&b, &["activated"], on.then_some("activated"));
                c.tip(&b, if *on { t("a tela não vai apagar") } else { t("a tela apaga quando ocioso") });
            });
            let caffeine = s.caffeine.clone();
            super::left(&button, move || caffeine.toggle());
        }
        "dnd" => {
            let (b, c) = (button.clone(), ctx.clone());
            s.notifications.dnd.subscribe_for(&button, move |on| {
                b.set_label(if *on { "do_not_disturb_on" } else { "do_not_disturb_off" });
                super::set_class(&b, &["activated"], on.then_some("activated"));
                c.tip(&b, if *on { t("não perturbe ligado") } else { t("não perturbe desligado") });
            });
            let notifications = s.notifications.clone();
            super::left(&button, move || {
                let on = !*notifications.dnd.get();
                notifications.dnd.set(on);
            });
        }
        "wallpapers" | "settings" | "lock" | "power" => {
            let (glyph, tip, command) = match item {
                "wallpapers" => ("wallpaper", t("wallpapers"), "open wallpapers"),
                "settings" => ("settings", t("configurações"), "settings"),
                "lock" => ("lock", t("bloquear"), "lock"),
                _ => ("power_settings_new", t("energia"), "toggle power"),
            };
            button.set_label(glyph);
            if item == "power" {
                button.add_css_class("bar-danger");
            }
            ctx.tip(&button, tip);
            super::left(&button, ctx.command(command));
        }
        _ => return None,
    }
    Some(button.upcast())
}
