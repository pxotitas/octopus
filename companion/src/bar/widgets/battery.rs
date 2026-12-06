//! The battery: a pill that fills from the bottom (tertiary while charging,
//! the error color when low), or a plain glyph; the percentage under it.
//! Read from sysfs every half minute while on screen; no battery, no module.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;
use crate::i18n::t;

/// The pill's width and height.
const PILL: (i32, i32) = (14, 30);

struct Reading {
    percent: u32,
    status: String,
}

fn source() -> Option<std::path::PathBuf> {
    std::fs::read_dir("/sys/class/power_supply")
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("BAT")))
}

fn read(dir: &std::path::Path) -> Option<Reading> {
    let percent = std::fs::read_to_string(dir.join("capacity")).ok()?.trim().parse::<u32>().ok()?;
    let status = std::fs::read_to_string(dir.join("status")).unwrap_or_default().trim().to_owned();
    Some(Reading { percent: percent.min(100), status })
}

fn glyph(percent: u32, charging: bool) -> &'static str {
    if charging {
        return "battery_charging_full";
    }
    match percent {
        0..=10 => "battery_alert",
        11..=30 => "battery_2_bar",
        31..=50 => "battery_3_bar",
        51..=70 => "battery_4_bar",
        71..=90 => "battery_5_bar",
        _ => "battery_full",
    }
}

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> Option<gtk::Widget> {
    let dir = source()?;
    let root = gtk::Box::new(gtk::Orientation::Vertical, 3);
    root.add_css_class("bar-battery");
    root.set_halign(gtk::Align::Center);

    // a trough and a fill that grows from its bottom, both plain boxes:
    // sized by hand, so no theme can make the pill any bigger
    let pill = gtk::Overlay::new();
    pill.add_css_class("bar-battery-pill");
    pill.set_halign(gtk::Align::Center);
    let trough = gtk::Box::new(gtk::Orientation::Vertical, 0);
    trough.add_css_class("bar-battery-trough");
    trough.set_size_request(PILL.0, PILL.1);
    pill.set_child(Some(&trough));
    let fill = gtk::Box::new(gtk::Orientation::Vertical, 0);
    fill.add_css_class("bar-battery-fill");
    fill.set_valign(gtk::Align::End);
    fill.set_halign(gtk::Align::Fill);
    pill.add_overlay(&fill);
    let bolt = super::icon("bolt");
    bolt.add_css_class("bar-battery-bolt");
    bolt.set_halign(gtk::Align::Center);
    bolt.set_valign(gtk::Align::Center);
    pill.add_overlay(&bolt);

    let plain = super::icon("battery_full");
    let icon_style = m.variant == "icon";
    pill.set_visible(!icon_style);
    plain.set_visible(icon_style);
    root.append(&pill);
    root.append(&plain);
    let percent = super::value("");
    percent.set_visible(m.text);
    root.append(&percent);

    let (r, c) = (root.clone(), ctx.clone());
    super::every(&root, 30, move || {
        let Some(now) = read(&dir) else { return };
        let charging = matches!(now.status.as_str(), "Charging" | "Full" | "Not charging");
        let low = now.percent <= 15 && !charging;
        fill.set_size_request(PILL.0, ((PILL.1 as u32 * now.percent) / 100).max(2) as i32);
        bolt.set_visible(now.status == "Charging");
        plain.set_label(glyph(now.percent, now.status == "Charging"));
        percent.set_label(&now.percent.to_string());
        super::set_class(&r, &["charging", "low"], if low { Some("low") } else if charging { Some("charging") } else { None });
        let state = match now.status.as_str() {
            "Charging" => t("carregando"),
            "Full" => t("carregada"),
            "Not charging" => t("na tomada"),
            _ => t("na bateria"),
        };
        c.tip(&r, &format!("{}% · {state}", now.percent));
    });
    Some(root.upcast())
}
