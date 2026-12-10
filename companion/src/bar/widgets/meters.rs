//! CPU, memory, temperature, disk, the network's speed and the uptime: an
//! icon and, with `text`, the value under it. Read straight from /proc and
//! /sys, only while on screen.

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;

fn cpu_times() -> Option<(u64, u64)> {
    let stat = std::fs::read_to_string("/proc/stat").ok()?;
    let values: Vec<u64> = stat.lines().next()?.split_whitespace().skip(1).filter_map(|v| v.parse().ok()).collect();
    let idle = values.get(3)? + values.get(4).unwrap_or(&0);
    let total: u64 = values.iter().sum();
    Some((total - idle, total))
}

fn memory() -> Option<(f64, f64)> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let get = |key: &str| info.lines().find(|l| l.starts_with(key)).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok());
    let (total, available) = (get("MemTotal:")?, get("MemAvailable:")?);
    Some((total - available, total))
}

/// The hottest CPU sensor in hwmon (coretemp, k10temp…), in °C.
fn temperature() -> Option<f64> {
    let mut best: Option<f64> = None;
    for entry in std::fs::read_dir("/sys/class/hwmon").ok()?.flatten() {
        let dir = entry.path();
        let name = std::fs::read_to_string(dir.join("name")).unwrap_or_default();
        if !matches!(name.trim(), "coretemp" | "k10temp" | "zenpower" | "cpu_thermal" | "acpitz") {
            continue;
        }
        for file in std::fs::read_dir(&dir).ok()?.flatten() {
            let file_name = file.file_name().to_string_lossy().into_owned();
            if file_name.starts_with("temp") && file_name.ends_with("_input") {
                if let Some(v) = std::fs::read_to_string(file.path()).ok().and_then(|s| s.trim().parse::<f64>().ok()) {
                    best = Some(best.map_or(v, |b: f64| b.max(v)));
                }
            }
        }
        if best.is_some() && name.trim() != "acpitz" {
            break;
        }
    }
    best.map(|v| v / 1000.0)
}

/// Bytes received and sent so far, every interface but loopback.
fn traffic() -> Option<(u64, u64)> {
    let text = std::fs::read_to_string("/proc/net/dev").ok()?;
    let mut sum = (0, 0);
    for line in text.lines().skip(2) {
        let (name, rest) = line.split_once(':')?;
        if name.trim() == "lo" {
            continue;
        }
        let fields: Vec<u64> = rest.split_whitespace().filter_map(|v| v.parse().ok()).collect();
        sum.0 += fields.first().copied().unwrap_or(0);
        sum.1 += fields.get(8).copied().unwrap_or(0);
    }
    Some(sum)
}

/// 830 B/s as "830", 1.2 MB/s as "1.2M": short enough for the column.
fn rate(bytes: f64) -> String {
    let (value, unit) = match bytes {
        b if b >= 1e9 => (b / 1e9, "G"),
        b if b >= 1e6 => (b / 1e6, "M"),
        b if b >= 1e3 => (b / 1e3, "K"),
        b => (b, ""),
    };
    if value < 10.0 && !unit.is_empty() {
        format!("{value:.1}{unit}")
    } else {
        format!("{value:.0}{unit}")
    }
}

fn uptime() -> Option<u64> {
    let text = std::fs::read_to_string("/proc/uptime").ok()?;
    text.split_whitespace().next()?.parse::<f64>().ok().map(|s| s as u64)
}

extern "C" {
    fn statvfs(path: *const std::ffi::c_char, buf: *mut [u64; 16]) -> i32;
}

fn disk() -> Option<f64> {
    let mut buf = [0u64; 16];
    let path = std::ffi::CString::new("/").ok()?;
    if unsafe { statvfs(path.as_ptr(), &mut buf) } != 0 {
        return None;
    }
    let (blocks, available) = (buf[2] as f64, buf[4] as f64);
    (blocks > 0.0).then(|| 1.0 - available / blocks)
}

pub fn build(id: &str, m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let glyph = match id {
        "cpu" => "memory",
        "memory" => "memory_alt",
        "temperature" => "thermostat",
        "netspeed" => "swap_vert",
        "uptime" => "timer",
        _ => "hard_drive",
    };
    let (root, _, value) = super::stacked(glyph);
    root.add_css_class("bar-meter");
    value.set_visible(m.text);
    let last = Cell::new(cpu_times().unwrap_or((0, 0)));
    let sent = Cell::new((traffic().unwrap_or((0, 0)), std::time::Instant::now()));
    let (r, c, kind) = (root.clone(), ctx.clone(), id.to_owned());
    let seconds = match id {
        "netspeed" => 2,
        "cpu" => 4,
        "uptime" => 60,
        "disk" => 120,
        _ => 10,
    };
    super::every(&root, seconds, move || {
        let (shown, tip) = match kind.as_str() {
            "cpu" => {
                let Some((busy, total)) = cpu_times() else { return };
                let (b, t) = last.replace((busy, total));
                if total <= t {
                    return;
                }
                let p = (busy - b) as f64 * 100.0 / (total - t) as f64;
                (format!("{p:.0}"), format!("cpu {p:.0}%"))
            }
            "memory" => {
                let Some((used, total)) = memory() else { return };
                let gib = |kib: f64| kib / 1048576.0;
                (format!("{:.0}", used * 100.0 / total), format!("{:.1} / {:.1} GiB", gib(used), gib(total)))
            }
            "netspeed" => {
                let Some((down, up)) = traffic() else { return };
                let ((d0, u0), then) = sent.replace(((down, up), std::time::Instant::now()));
                let secs = then.elapsed().as_secs_f64().max(0.5);
                let (d, u) = (down.saturating_sub(d0) as f64 / secs, up.saturating_sub(u0) as f64 / secs);
                (rate(d), format!("{} {}B/s · {} {}B/s", crate::i18n::t("descendo"), rate(d), crate::i18n::t("subindo"), rate(u)))
            }
            "uptime" => {
                let Some(secs) = uptime() else { return };
                let (days, hours, minutes) = (secs / 86400, secs / 3600 % 24, secs / 60 % 60);
                let short = if days > 0 {
                    format!("{days}d")
                } else if hours > 0 {
                    format!("{hours}h")
                } else {
                    format!("{minutes}m")
                };
                (short, format!("{days}d {hours}h {minutes}min"))
            }
            "temperature" => {
                let Some(v) = temperature() else { return };
                super::set_class(&r, &["critical"], (v >= 85.0).then_some("critical"));
                (format!("{v:.0}"), format!("{v:.0}°C"))
            }
            _ => {
                let Some(v) = disk() else { return };
                (format!("{:.0}", v * 100.0), format!("{:.0}%", v * 100.0))
            }
        };
        value.set_label(&shown);
        c.tip(&r, &tip);
    });
    root.upcast()
}
