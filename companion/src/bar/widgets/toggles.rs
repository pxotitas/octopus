//! Modules that follow a service: brightness, volume, mic, media, wi-fi,
//! bluetooth, keep-awake and do-not-disturb. Nothing polls but bluetooth,
//! whose service only reads when asked.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;
use crate::i18n::t;
use crate::icons;
use crate::services::audio::Kind;

pub fn build(id: &str, m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let (root, glyph, value) = super::stacked("help");
    root.add_css_class(&format!("bar-{id}"));
    let s = &ctx.services;
    match id {
        "brightness" => {
            let (g, v, r, c) = (glyph.clone(), value.clone(), root.clone(), ctx.clone());
            let text = m.text;
            s.screen.percent.subscribe_for(&root, move |p| {
                let p = p.unwrap_or(0);
                g.set_label(match p {
                    0..=33 => "brightness_low",
                    34..=66 => "brightness_medium",
                    _ => "brightness_high",
                });
                v.set_label(&p.to_string());
                v.set_visible(text);
                c.tip(&r, &format!("{p}%"));
            });
            let screen = s.screen.clone();
            super::on_scroll(&root, move |up| screen.step(if up { 5 } else { -5 }));
        }
        "volume" | "mic" => {
            let kind = if id == "volume" { Kind::Sink } else { Kind::Source };
            let (g, v, r, c) = (glyph.clone(), value.clone(), root.clone(), ctx.clone());
            let text = m.text;
            let mic = id == "mic";
            s.audio.state.subscribe_for(&root, move |state| {
                let device = if mic { state.source() } else { state.sink() };
                let (volume, muted) = device.map(|d| (d.volume, d.muted)).unwrap_or((0, true));
                g.set_label(if mic {
                    if muted { "mic_off" } else { "mic" }
                } else {
                    icons::volume(volume, muted)
                });
                super::set_class(&r, &["muted"], muted.then_some("muted"));
                v.set_label(&volume.to_string());
                v.set_visible(text);
                let name = device.map(|d| d.description.clone()).unwrap_or_default();
                c.tip(&r, &format!("{volume}% · {name}"));
            });
            if mic {
                let audio = s.audio.clone();
                super::left(&root, move || audio.toggle_mute(kind));
            } else {
                super::left(&root, ctx.command("toggle audio"));
                let audio = s.audio.clone();
                super::right(&root, move || audio.toggle_mute(kind));
            }
            let audio = s.audio.clone();
            super::on_scroll(&root, move |up| audio.step(kind, if up { 5 } else { -5 }));
        }
        "media" => {
            let (g, r, c) = (glyph.clone(), root.clone(), ctx.clone());
            s.media.track.subscribe_for(&root, move |track| {
                r.set_visible(track.is_some());
                let Some(track) = track else { return };
                g.set_label(if track.playing { "pause" } else { "play_arrow" });
                let tip = if track.artist.is_empty() {
                    track.title.clone()
                } else {
                    format!("{} · {}", track.title, track.artist)
                };
                c.tip(&r, &tip);
            });
            let media = s.media.clone();
            super::left(&root, move || media.play_pause());
            let media = s.media.clone();
            super::right(&root, move || media.next());
            let media = s.media.clone();
            super::on_scroll(&root, move |up| if up { media.previous() } else { media.next() });
        }
        "network" => {
            let (g, r, c) = (glyph.clone(), root.clone(), ctx.clone());
            s.wifi.state.subscribe_for(&root, move |state| {
                let (name, tip) = match (state.enabled, state.active()) {
                    (false, _) => ("wifi_off", t("wi-fi desligado").to_owned()),
                    (true, Some(n)) => (icons::wifi(n.signal), format!("{} · {}%", n.ssid, n.signal)),
                    (true, None) => ("wifi_find", t("desconectado").to_owned()),
                };
                g.set_label(name);
                c.tip(&r, &tip);
            });
            super::left(&root, ctx.command("toggle wifi"));
        }
        "bluetooth" => {
            let (g, r, c) = (glyph.clone(), root.clone(), ctx.clone());
            s.bluetooth.state.subscribe_for(&root, move |state| {
                let (name, tip) = match (state.powered, state.connected()) {
                    (false, _) => ("bluetooth_disabled", t("bluetooth desligado").to_owned()),
                    (true, Some(d)) => ("bluetooth_connected", d.name.clone()),
                    (true, None) => ("bluetooth", t("bluetooth").to_owned()),
                };
                g.set_label(name);
                c.tip(&r, &tip);
            });
            let bt = s.bluetooth.clone();
            super::every(&root, 60, move || bt.refresh());
            super::left(&root, ctx.command("toggle bluetooth"));
        }
        "idle" => {
            let (g, r, c) = (glyph.clone(), root.clone(), ctx.clone());
            s.caffeine.on.subscribe_for(&root, move |on| {
                g.set_label(if *on { "coffee" } else { "bedtime" });
                super::set_class(&r, &["activated"], on.then_some("activated"));
                c.tip(&r, if *on { t("a tela não vai apagar") } else { t("a tela apaga quando ocioso") });
            });
            let caffeine = s.caffeine.clone();
            super::left(&root, move || caffeine.toggle());
        }
        _ => {
            let (g, r, c) = (glyph.clone(), root.clone(), ctx.clone());
            s.notifications.dnd.subscribe_for(&root, move |on| {
                g.set_label(if *on { "do_not_disturb_on" } else { "do_not_disturb_off" });
                super::set_class(&r, &["activated"], on.then_some("activated"));
                c.tip(&r, if *on { t("não perturbe ligado") } else { t("não perturbe desligado") });
            });
            let notifications = s.notifications.clone();
            super::left(&root, move || {
                let on = !*notifications.dnd.get();
                notifications.dnd.set(on);
            });
        }
    }
    root.upcast()
}
