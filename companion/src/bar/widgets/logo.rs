//! The logo: a distro glyph, a symbol, or the octopus as an SVG in the
//! palette's colors, drawn again only when the palette changes.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::bar::modules::{glyph, Glyph};
use crate::config::Module;

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.set_halign(gtk::Align::Fill);
    root.add_css_class("bar-logo");
    match glyph(&m.variant) {
        Glyph::Nerd(c) => {
            let label = gtk::Label::new(Some(c));
            label.add_css_class("bar-nerd");
            root.append(&label);
        }
        Glyph::Symbol(name) => {
            let label = super::icon(name);
            label.add_css_class("bar-symbol");
            root.append(&label);
        }
        Glyph::Art(file) => {
            let image = gtk::Image::from_file(crate::bar::art::picture(file));
            image.add_css_class("bar-art");
            let room = ctx.bar.width.saturating_sub(8) as f64;
            image.set_pixel_size((34.0_f64.min(room) * m.scale.clamp(0.7, 1.5)) as i32);
            let i = image.clone();
            crate::theme::on_pictures(&image, move || {
                i.set_from_file(Some(crate::bar::art::picture(file)));
            });
            root.append(&image);
        }
    }
    let command = match m.action.as_str() {
        "spotlight" => "toggle launcher",
        "dash" => "toggle dash",
        _ => "rofi",
    };
    super::left(&root, ctx.command(command));
    root.upcast()
}
