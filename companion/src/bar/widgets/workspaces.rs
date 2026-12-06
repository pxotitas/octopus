//! niri's workspaces on this output, from the shared event stream: dots,
//! pills, squares, bars or numbers; the active one stretched.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::config::Module;
use crate::services::niri::Workspace;

pub fn build(m: &Module, ctx: &Rc<Ctx>) -> gtk::Widget {
    let style = if m.variant.is_empty() { "dots".to_owned() } else { m.variant.clone() };
    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.add_css_class("bar-workspaces");
    root.add_css_class(&format!("ws-{style}"));
    root.set_halign(gtk::Align::Center);

    let shown: Rc<RefCell<Vec<(u64, bool, bool)>>> = Rc::default();
    let (r, c, s) = (root.clone(), ctx.clone(), shown.clone());
    let numbers = style == "numbers";
    ctx.niri.workspaces.subscribe_for(&root, move |all| {
        let mut mine: Vec<&Workspace> = all
            .iter()
            .filter(|w| c.output.is_empty() || w.output.is_empty() || w.output == c.output)
            .collect();
        mine.sort_by_key(|w| w.idx);
        let now: Vec<(u64, bool, bool)> = mine.iter().map(|w| (w.id, w.active, w.urgent)).collect();
        if *s.borrow() == now {
            return;
        }
        let same_set = s.borrow().iter().map(|w| w.0).eq(now.iter().map(|w| w.0));
        if same_set {
            let mut child = r.first_child();
            for (_, active, urgent) in &now {
                let Some(dot) = child else { break };
                super::set_class(&dot, &["active"], active.then_some("active"));
                super::set_class(&dot, &["urgent"], urgent.then_some("urgent"));
                child = dot.next_sibling();
            }
        } else {
            while let Some(child) = r.first_child() {
                r.remove(&child);
            }
            for w in &mine {
                r.append(&dot(w, numbers, &c));
            }
        }
        *s.borrow_mut() = now;
    });

    if ctx.bar.scroll_workspaces {
        let niri = ctx.niri.clone();
        super::on_scroll(&root, move |up| niri.step_workspace(!up));
    }
    root.upcast()
}

fn dot(w: &Workspace, numbers: bool, ctx: &Rc<Ctx>) -> gtk::Widget {
    let dot: gtk::Widget = if numbers {
        gtk::Label::new(Some(&w.idx.to_string())).upcast()
    } else {
        gtk::Box::new(gtk::Orientation::Vertical, 0).upcast()
    };
    dot.add_css_class("ws");
    dot.set_halign(gtk::Align::Center);
    if w.active {
        dot.add_css_class("active");
    }
    if w.urgent {
        dot.add_css_class("urgent");
    }
    let (niri, id) = (ctx.niri.clone(), w.id);
    super::left(&dot, move || niri.focus_workspace(id));
    dot
}
