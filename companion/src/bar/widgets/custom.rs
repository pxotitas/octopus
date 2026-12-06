//! A module made in the editor: an icon, the first line its command writes
//! under it, and commands for a click, a right click and the wheel.

use std::cell::Cell;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;

fn shell(command: &str) -> impl Fn() + 'static {
    let command = command.to_owned();
    move || crate::exec::spawn("sh", &["-c", &command])
}

pub fn build(id: &str, m: &Module, ctx: &Rc<Ctx>) -> Option<gtk::Widget> {
    let custom = ctx.bar.custom(id)?.clone();
    let (root, _, value) = super::stacked(&custom.icon);
    ctx.tip(&root, &custom.name);
    let exec = custom.exec.trim().to_owned();
    if !exec.is_empty() {
        let shows = m.text;
        value.set_visible(shows);
        // one run at a time: a slow command never piles up
        let busy = Rc::new(Cell::new(false));
        let v = value.clone();
        super::every(&root, custom.interval.max(1) as u64, move || {
            if busy.replace(true) {
                return;
            }
            let (v, busy, exec) = (v.clone(), busy.clone(), exec.clone());
            glib::spawn_future_local(async move {
                if let Some(out) = crate::exec::output("sh", &["-c", &exec]).await {
                    v.set_label(out.lines().next().unwrap_or_default().trim());
                }
                busy.set(false);
            });
        });
    }
    if !custom.click.trim().is_empty() {
        super::left(&root, shell(&custom.click));
    }
    if !custom.right_click.trim().is_empty() {
        super::right(&root, shell(&custom.right_click));
    }
    if !custom.scroll_up.trim().is_empty() || !custom.scroll_down.trim().is_empty() {
        let (up, down) = (custom.scroll_up.clone(), custom.scroll_down.clone());
        super::on_scroll(&root, move |going_up| {
            let command = if going_up { &up } else { &down };
            if !command.trim().is_empty() {
                crate::exec::spawn("sh", &["-c", command]);
            }
        });
    }
    Some(root.upcast())
}
