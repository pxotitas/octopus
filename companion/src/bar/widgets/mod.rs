//! The bar's modules, one file each. Every module reads what it shows from
//! a service it subscribes to, or from a timer that only runs while the
//! module is on screen.

mod arrow;
mod battery;
mod clock;
mod controls;
mod custom;
mod keyboard;
mod logo;
mod meters;
mod shortcuts;
mod toggles;
mod tray;
mod workspaces;

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib};

use crate::config::{Bar, Module};
use crate::services::niri::Niri;
use crate::services::Services;
use crate::store::Store;
use crate::widgets::shape::{Kind, Shape};

/// How long the pointer rests on a module before a hover counts as a click.
const DWELL: Duration = Duration::from_millis(180);

thread_local! {
    /// Set while a hover stands in for a click: panels then only open.
    static HOVERING: Cell<bool> = const { Cell::new(false) };
}

/// What every module may reach.
pub struct Ctx {
    pub services: Rc<Services>,
    pub niri: Rc<Niri>,
    /// Runs one of the shell's own commands ("toggle dash"…).
    pub run: Rc<dyn Fn(&str)>,
    pub tray_open: Rc<Store<bool>>,
    pub bar: Bar,
    /// The output this column is on, for its workspaces.
    pub output: String,
}

impl Ctx {
    pub fn tip(&self, widget: &impl IsA<gtk::Widget>, text: &str) {
        if self.bar.tooltips && !text.is_empty() {
            widget.set_tooltip_text(Some(text));
        } else {
            widget.set_tooltip_text(None);
        }
    }

    pub fn command(&self, text: &str) -> impl Fn() + 'static {
        let (run, text) = (self.run.clone(), text.to_owned());
        move || {
            let hovering = HOVERING.with(Cell::get);
            match text.strip_prefix("toggle ") {
                Some(panel) if hovering => run(&format!("open {panel}")),
                _ => run(&text),
            }
        }
    }
}

/// A module by its id, already on its background.
pub fn build(id: &str, ctx: &Rc<Ctx>) -> Option<gtk::Widget> {
    let m = ctx.bar.module(id);
    let inside: gtk::Widget = match id {
        "logo" => logo::build(&m, ctx),
        "workspaces" => workspaces::build(&m, ctx),
        "clock" => clock::build(&m, ctx),
        "tray" => tray::build(ctx),
        "battery" => battery::build(&m, ctx)?,
        "controls" => controls::build(&m, ctx),
        "cpu" | "memory" | "temperature" | "disk" | "netspeed" | "uptime" => meters::build(id, &m, ctx),
        "keyboard" => keyboard::build(&m, ctx),
        "divider" => {
            let line = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            line.add_css_class("bar-divider");
            line.set_halign(gtk::Align::Center);
            line.set_valign(gtk::Align::Center);
            line.upcast()
        }
        "brightness" | "volume" | "mic" | "media" | "network" | "bluetooth" | "idle" | "dnd" => {
            toggles::build(id, &m, ctx)
        }
        "notifications" | "clipboard" | "emoji" | "wallpapers" | "settings" | "lock" | "power" | "spotlight"
        | "overview" | "screenshot" | "files" | "reminders" => {
            shortcuts::build(id, ctx)
        }
        _ if id.starts_with("user-") => custom::build(id, &m, ctx)?,
        _ => return None,
    };
    let framed = frame(id, &m, &inside, ctx.bar.width as i32);
    inside.bind_property("visible", &framed, "visible").sync_create().build();
    if ctx.bar.hover {
        // the hand that says "this clicks", instead of a darker square
        framed.set_cursor_from_name(Some("pointer"));
    }
    framed.add_css_class("bar-module");
    framed.add_css_class(&format!("bm-{id}"));
    if id.starts_with("user-") {
        framed.add_css_class("bm-user");
    }
    if m.hover {
        framed.add_css_class("hover-click");
    }
    Some(framed)
}

/// The module's insides on its background: an M3 shape, or a rounded box.
fn frame(id: &str, m: &Module, inside: &gtk::Widget, width: i32) -> gtk::Widget {
    let tinted = if m.background == "none" { "tonal" } else { m.background.as_str() };
    if let Some(kind) = Kind::from_name(&m.shape) {
        if matches!(id, "workspaces" | "controls" | "tray" | "battery" | "divider") {
            return holder(inside, m, id);
        }
        let base = if id == "clock" { 46.0 } else { 36.0 };
        let size = ((base * m.scale.clamp(0.7, 1.5)).round() as i32).min(width - 4);
        let shape = Shape::new(kind, size, true, Some(inside));
        // a clock with its date is taller than the shape: it stretches
        shape.set_hug(true);
        // the clock's digits and the values reach into the dips of a sunny
        // or a burst: clipped, they came out cut
        shape.set_overflow(true);
        shape.add_css_class("bar-shape");
        shape.add_css_class(&format!("bg-{tinted}"));
        let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
        outer.set_halign(gtk::Align::Center);
        outer.set_valign(gtk::Align::Center);
        outer.add_css_class("shaped");
        outer.append(&shape);
        return outer.upcast();
    }
    holder(inside, m, id)
}

fn holder(inside: &gtk::Widget, m: &Module, id: &str) -> gtk::Widget {
    let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    outer.set_halign(gtk::Align::Fill);
    if m.background != "none" {
        outer.add_css_class(&format!("bg-{}", m.background));
    }
    outer.add_css_class(&format!("shape-{}", m.shape));
    if id == "clock" && m.shape == "bun" {
        outer.add_css_class("bun");
    }
    outer.append(inside);
    outer.upcast()
}

/// A glyph in the symbols font.
pub fn icon(name: &str) -> gtk::Label {
    let label = crate::icons::icon(name);
    label.add_css_class("bar-icon");
    label
}

/// A small number under an icon.
pub fn value(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.add_css_class("bar-value");
    label
}

/// An icon with an optional value under it, centered in the column.
pub fn stacked(glyph: &str) -> (gtk::Box, gtk::Label, gtk::Label) {
    let column = gtk::Box::new(gtk::Orientation::Vertical, 1);
    column.set_halign(gtk::Align::Center);
    column.set_valign(gtk::Align::Center);
    let i = icon(glyph);
    let v = value("");
    v.set_visible(false);
    column.append(&i);
    column.append(&v);
    (column, i, v)
}

/// A click with `button`, released over the widget.
pub fn on_click(widget: &impl IsA<gtk::Widget>, button: u32, action: impl Fn() + 'static) {
    let click = gtk::GestureClick::new();
    click.set_button(button);
    click.connect_pressed(|gesture, _, _, _| {
        if let Some(w) = gesture.widget() {
            w.add_css_class("pressed");
        }
    });
    click.connect_stopped(|gesture| {
        if let Some(w) = gesture.widget() {
            w.remove_css_class("pressed");
        }
    });
    click.connect_released(move |gesture, _, x, y| {
        let Some(w) = gesture.widget() else { return };
        w.remove_css_class("pressed");
        if w.contains(x, y) {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            action();
        }
    });
    widget.add_controller(click);
}

pub fn left(widget: &impl IsA<gtk::Widget>, action: impl Fn() + 'static) {
    widget.add_css_class("clickable");
    let action = Rc::new(action);
    let click = action.clone();
    on_click(widget, gdk::BUTTON_PRIMARY, move || click());
    dwell(widget, action);
}

/// In a module set to open on hover, resting the pointer on something that
/// clicks does what the click does, once each time the pointer comes in.
fn dwell(widget: &impl IsA<gtk::Widget>, action: Rc<impl Fn() + 'static>) {
    let motion = gtk::EventControllerMotion::new();
    let timer: Rc<Cell<Option<glib::SourceId>>> = Rc::default();
    let slot = timer.clone();
    motion.connect_enter(move |m, _, _| {
        let Some(w) = m.widget() else { return };
        if !std::iter::successors(Some(w), |w| w.parent()).any(|w| w.has_css_class("hover-click")) {
            return;
        }
        let (action, done) = (action.clone(), slot.clone());
        let id = glib::timeout_add_local_once(DWELL, move || {
            done.set(None);
            HOVERING.with(|h| h.set(true));
            action();
            HOVERING.with(|h| h.set(false));
        });
        if let Some(old) = slot.replace(Some(id)) {
            old.remove();
        }
    });
    motion.connect_leave(move |_| {
        if let Some(id) = timer.take() {
            id.remove();
        }
    });
    widget.add_controller(motion);
}

pub fn right(widget: &impl IsA<gtk::Widget>, action: impl Fn() + 'static) {
    on_click(widget, gdk::BUTTON_SECONDARY, action);
}

/// The wheel in steps: a touchpad's small deltas add up to one.
pub fn on_scroll(widget: &impl IsA<gtk::Widget>, step: impl Fn(bool) + 'static) {
    let scroll = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    let sum = Cell::new(0.0);
    scroll.connect_scroll(move |_, _, dy| {
        let total = sum.get() + dy;
        if total.abs() >= 1.0 {
            step(total < 0.0);
            sum.set(0.0);
        } else {
            sum.set(total);
        }
        glib::Propagation::Stop
    });
    widget.add_controller(scroll);
}

/// Calls `tick` now and every `seconds` while `widget` is on screen.
pub fn every(widget: &impl IsA<gtk::Widget>, seconds: u64, tick: impl Fn() + 'static) {
    let tick = Rc::new(tick);
    let timer: Rc<Cell<Option<glib::SourceId>>> = Rc::default();
    {
        let (tick, timer) = (tick.clone(), timer.clone());
        widget.connect_map(move |_| {
            tick();
            let t = tick.clone();
            let id = glib::timeout_add_local(Duration::from_secs(seconds.max(1)), move || {
                t();
                glib::ControlFlow::Continue
            });
            if let Some(old) = timer.replace(Some(id)) {
                old.remove();
            }
        });
    }
    widget.connect_unmap(move |_| {
        if let Some(id) = timer.take() {
            id.remove();
        }
    });
}

/// Swaps one CSS class for another of a set.
pub fn set_class(widget: &impl IsA<gtk::Widget>, set: &[&str], on: Option<&str>) {
    for class in set {
        widget.remove_css_class(class);
    }
    if let Some(class) = on {
        widget.add_css_class(class);
    }
}
