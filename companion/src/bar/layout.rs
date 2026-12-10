//! How the bar's three zones are laid out down the side: floating, flush
//! with concave ends, or (flush and short) hanging from the edge like a
//! notch.

use gtk::prelude::*;

use super::look::CONCAVE;
use crate::config;
use crate::widgets::fillet::Fillet;

/// Pushes a widget against the bar's edge.
fn hug_edge(widget: &impl IsA<gtk::Widget>, cfg: &config::Bar) {
    widget.set_halign(if cfg.right() { gtk::Align::End } else { gtk::Align::Start });
}

/// A fillet against the edge, its solid corner touching the edge and the
/// thing above it, or below it with `below`.
fn edge_fillet(cfg: &config::Bar, below: bool) -> Fillet {
    let fillet = Fillet::new(CONCAVE as i32, !cfg.right(), !below);
    hug_edge(&fillet, cfg);
    fillet
}

/// A short flush bar: hanging from the edge with a concave corner on each
/// end, like a notch.
pub fn hanging(body: &impl IsA<gtk::Widget>, cfg: &config::Bar) -> gtk::Widget {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 0);
    card.add_css_class("bar-hanging");
    hug_edge(&card, cfg);
    card.append(body);
    let column = gtk::Box::new(gtk::Orientation::Vertical, 0);
    hug_edge(&column, cfg);
    column.append(&edge_fillet(cfg, true));
    column.append(&card);
    column.append(&edge_fillet(cfg, false));
    column.upcast()
}

/// The strip beside a flush bar: a concave corner at each of its ends,
/// where the bar meets the screen's top and bottom.
pub fn flush_ends(cfg: &config::Bar) -> gtk::Box {
    let strip = gtk::Box::new(gtk::Orientation::Vertical, 0);
    strip.add_css_class("bar-ends");
    let size = CONCAVE as i32;
    let spacer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    spacer.set_vexpand(true);
    strip.append(&Fillet::new(size, !cfg.right(), true));
    strip.append(&spacer);
    strip.append(&Fillet::new(size, !cfg.right(), false));
    strip
}

/// Lays the three zones out on a body as tall as the screen.
pub fn spread([start, center, end]: [gtk::Widget; 3]) -> gtk::CenterBox {
    let body = gtk::CenterBox::new();
    body.set_orientation(gtk::Orientation::Vertical);
    body.set_start_widget(Some(&start));
    body.set_center_widget(Some(&center));
    body.set_end_widget(Some(&end));
    body
}

/// The zones one after the other, as tall as they are, in the middle.
pub fn grouped(zones: [gtk::Widget; 3], gap: i32) -> gtk::Box {
    let column = gtk::Box::new(gtk::Orientation::Vertical, gap);
    for zone in zones {
        if zone.is_visible() {
            column.append(&zone);
        }
    }
    column.set_valign(gtk::Align::Center);
    column
}
