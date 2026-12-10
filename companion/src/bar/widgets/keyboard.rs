//! The keyboard layout niri has on, from its event stream: a keyboard and,
//! with `text`, two letters of the layout's name. A click goes to the next
//! one; gone while there is only one.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;

/// "English (US, intl., with dead keys)" as "en", "Portuguese (Brazil)" as "pt".
fn short(name: &str) -> String {
    name.chars().filter(|c| c.is_alphabetic()).take(2).collect::<String>().to_lowercase()
}

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let (root, _, value) = super::stacked("keyboard");
    root.add_css_class("bar-keyboard");
    let (r, v, c, text) = (root.clone(), value.clone(), ctx.clone(), m.text);
    ctx.niri.layouts.subscribe_for(&root, move |(names, current)| {
        r.set_visible(names.len() > 1);
        let name = names.get(*current).cloned().unwrap_or_default();
        v.set_label(&short(&name));
        v.set_visible(text);
        c.tip(&r, &name);
    });
    super::left(&root, ctx.command("niri switch-layout next"));
    super::right(&root, ctx.command("niri switch-layout prev"));
    root.upcast()
}
