//! The logo: the octopus, a distro (the one it runs on, by default) or a
//! symbol, in the palette's colors. Under the pointer it turns a little,
//! like the octopus in the site's navbar.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::bar::modules::{glyph, Glyph};
use crate::config::Module;

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.set_halign(gtk::Align::Fill);
    root.add_css_class("bar-logo");
    let file = match glyph(&m.variant) {
        Glyph::Symbol(name) => {
            let label = super::icon(name);
            label.add_css_class("bar-symbol");
            label.add_css_class("bar-turn");
            root.append(&label);
            None
        }
        Glyph::Art(file) => Some(*file),
        Glyph::Auto => Some("distro-linux.svg"),
    };
    if let Some(file) = file {
        let image = gtk::Image::from_file(crate::bar::art::picture(file));
        image.add_css_class("bar-art");
        image.add_css_class("bar-turn");
        let room = ctx.bar.width.saturating_sub(8) as f64;
        // distro logos fill their square; the octopus has air around it
        let base: f64 = if file.starts_with("distro-") { 24.0 } else { 34.0 };
        image.set_pixel_size((base.min(room) * m.scale.clamp(0.7, 1.5)) as i32);
        let i = image.clone();
        crate::theme::on_pictures(&image, move || {
            i.set_from_file(Some(crate::bar::art::picture(file)));
        });
        root.append(&image);
    }
    let command = match m.action.as_str() {
        "spotlight" => "toggle launcher",
        "dash" => "toggle dash",
        _ => "rofi",
    };
    super::left(&root, ctx.command(command));
    root.upcast()
}
