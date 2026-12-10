//! The bar: one layer-shell window per monitor on the left or the right, drawn by
//! octopus itself from octopus.toml [bar]. Its modules follow the services
//! the panels already run, so it adds no processes of its own.

pub mod art;
mod layout;
mod look;
pub use look::CONCAVE;
pub mod modules;
pub mod presets;
mod widgets;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::config;
use crate::services::niri::Niri;
use crate::services::Services;
use crate::store::Store;
use crate::widgets::anim::{self, Tween};
use crate::widgets::motion::{Motion, Origin};

const HIDE_DELAY: Duration = Duration::from_millis(600);

pub struct Bar {
    app: gtk::Application,
    services: Rc<Services>,
    niri: Rc<Niri>,
    run: Rc<dyn Fn(&str)>,
    pub tray_open: Rc<Store<bool>>,
    config: RefCell<config::Bar>,
    columns: RefCell<Vec<Rc<Column>>>,
    provider: gtk::CssProvider,
}

struct Column {
    window: gtk::Window,
    motion: Motion,
    tween: Rc<Tween>,
    autohide: bool,
    right: bool,
    animations: bool,
    shown: Cell<bool>,
    timer: Cell<Option<glib::SourceId>>,
}

impl Bar {
    pub fn new(
        app: &gtk::Application,
        services: &Rc<Services>,
        config: &config::Bar,
        run: Rc<dyn Fn(&str)>,
    ) -> Rc<Self> {
        let provider = gtk::CssProvider::new();
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &provider, gtk::STYLE_PROVIDER_PRIORITY_USER + 1);
        }
        let bar = Rc::new(Self {
            app: app.clone(),
            services: services.clone(),
            niri: Niri::shared(),
            run,
            tray_open: Store::new(false),
            config: RefCell::new(config.clone()),
            columns: RefCell::default(),
            provider,
        });
        bar.provider.load_from_string(&look::css(config));
        bar.rebuild();
        if let Some(display) = gdk::Display::default() {
            let weak = Rc::downgrade(&bar);
            display.monitors().connect_items_changed(move |_, _, _, _| {
                let weak = weak.clone();
                glib::timeout_add_local_once(Duration::from_millis(400), move || {
                    if let Some(bar) = weak.upgrade() {
                        bar.rebuild();
                    }
                });
            });
        }
        bar
    }

    /// New settings: the look at once, the windows again when what they hold changed.
    pub fn apply(&self, next: &config::Bar) {
        if *self.config.borrow() == *next {
            return;
        }
        *self.config.borrow_mut() = next.clone();
        self.provider.load_from_string(&look::css(next));
        self.rebuild();
    }

    fn rebuild(&self) {
        for column in self.columns.borrow_mut().drain(..) {
            column.window.destroy();
        }
        let Some(display) = gdk::Display::default() else { return };
        let monitors = display.monitors();
        let mut columns = Vec::new();
        for i in 0..monitors.n_items() {
            let Some(monitor) = monitors.item(i).and_downcast::<gdk::Monitor>() else { continue };
            columns.push(self.column(&monitor));
        }
        *self.columns.borrow_mut() = columns;
        crate::memory::release_soon();
    }

    fn column(&self, monitor: &gdk::Monitor) -> Rc<Column> {
        let cfg = self.config.borrow().clone();
        let output = monitor.connector().map(|c| c.to_string()).unwrap_or_default();
        let ctx = Rc::new(widgets::Ctx {
            services: self.services.clone(),
            niri: self.niri.clone(),
            run: self.run.clone(),
            tray_open: self.tray_open.clone(),
            bar: cfg.clone(),
            output,
        });

        let window = gtk::Window::builder().application(&self.app).decorated(false).build();
        window.add_css_class("octopus-bar");
        let flush = cfg.style == "flush";
        let full = cfg.length != "fit";
        // a short bar against the edge hangs from it, like a notch
        let solo = flush && !full;
        window.add_css_class(if flush && full {
            "flush"
        } else if solo {
            "hanging"
        } else {
            "floating"
        });
        window.add_css_class(&cfg.position);
        if !cfg.hover {
            window.add_css_class("no-hover");
        }
        if !cfg.animations {
            window.add_css_class("no-anim");
        }
        window.init_layer_shell();
        window.set_namespace(Some("octopus-bar"));
        window.set_monitor(Some(monitor));
        window.set_layer(match cfg.layer.as_str() {
            "overlay" => Layer::Overlay,
            "bottom" => Layer::Bottom,
            _ => Layer::Top,
        });
        window.set_keyboard_mode(KeyboardMode::None);
        let side = if cfg.right() { Edge::Right } else { Edge::Left };
        window.set_anchor(side, true);
        window.set_anchor(Edge::Top, full);
        window.set_anchor(Edge::Bottom, full);
        let (top_gap, bottom_gap, edge) = if flush && full { (0, 0, 0) } else { (cfg.margin_top, cfg.margin_bottom, cfg.margin_edge) };
        window.set_margin(Edge::Top, top_gap as i32);
        window.set_margin(Edge::Bottom, bottom_gap as i32);
        // hiding, the window must touch the screen's edge so the pointer
        // finds it there; the gap moves inside it. one hanging from the
        // edge touches it anyway
        let edge_inside = cfg.autohide || solo;
        window.set_margin(side, if edge_inside { 0 } else { edge as i32 });
        if cfg.exclusive && !cfg.autohide {
            window.auto_exclusive_zone_enable();
        } else {
            window.set_exclusive_zone(0);
        }

        let zones = [&cfg.top, &cfg.center, &cfg.bottom].map(|list| {
            let zone = gtk::Box::new(gtk::Orientation::Vertical, cfg.spacing as i32);
            zone.add_css_class("bar-zone");
            for id in list {
                if let Some(module) = widgets::build(id, &ctx) {
                    zone.append(&module);
                }
            }
            zone.set_visible(zone.first_child().is_some());
            zone
        });
        let [start, center, end] = zones;

        let body: gtk::Widget = {
            let parts = [start.upcast::<gtk::Widget>(), center.upcast(), end.upcast()];
            let inner: gtk::Widget = if full {
                layout::spread(parts).upcast()
            } else {
                layout::grouped(parts, cfg.spacing as i32 * 2).upcast()
            };
            let body = gtk::Box::new(gtk::Orientation::Vertical, 0);
            body.add_css_class("bar-body");
            body.set_size_request(cfg.width as i32, -1);
            inner.set_vexpand(full);
            body.append(&inner);
            if solo {
                layout::hanging(&body, &cfg)
            } else {
                body.upcast()
            }
        };

        let root = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        root.add_css_class("bar-root");
        let ends_strip = (flush && full).then(|| layout::flush_ends(&cfg));
        if cfg.right() {
            if let Some(strip) = &ends_strip {
                root.append(strip);
            }
            root.append(&body);
        } else {
            root.append(&body);
            if let Some(strip) = &ends_strip {
                root.append(strip);
            }
        }
        body.set_vexpand(full);
        if cfg.autohide && !solo {
            let gap = edge as i32;
            if cfg.right() {
                body.set_margin_end(gap);
            } else {
                body.set_margin_start(gap);
            }
        }

        let motion = Motion::new(&root, if cfg.right() { Origin::Right } else { Origin::Left });
        motion.set_progress(if cfg.autohide { 0.0 } else { 1.0 });
        window.set_child(Some(&motion));

        let column = Rc::new(Column {
            window,
            motion,
            tween: Tween::new(if cfg.autohide { 0.0 } else { 1.0 }),
            autohide: cfg.autohide,
            right: cfg.right(),
            animations: cfg.animations,
            shown: Cell::new(!cfg.autohide),
            timer: Cell::new(None),
        });
        if cfg.autohide {
            column.watch_pointer();
        }
        column.window.present();
        if cfg.autohide {
            let weak = Rc::downgrade(&column);
            column.window.connect_map(move |_| {
                if let Some(c) = weak.upgrade() {
                    glib::idle_add_local_once(move || c.refresh_input());
                }
            });
        }
        column
    }
}

impl Column {
    fn watch_pointer(self: &Rc<Self>) {
        let pointer = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(self);
        pointer.connect_enter(move |_, _, _| {
            if let Some(c) = weak.upgrade() {
                c.settle(true, Duration::ZERO);
            }
        });
        let weak = Rc::downgrade(self);
        pointer.connect_leave(move |_| {
            if let Some(c) = weak.upgrade() {
                c.settle(false, HIDE_DELAY);
            }
        });
        self.window.add_controller(pointer);
    }

    fn settle(self: &Rc<Self>, on: bool, delay: Duration) {
        if let Some(id) = self.timer.take() {
            id.remove();
        }
        if delay.is_zero() {
            self.show(on);
            return;
        }
        let weak = Rc::downgrade(self);
        self.timer.set(Some(glib::timeout_add_local_once(delay, move || {
            if let Some(c) = weak.upgrade() {
                c.timer.set(None);
                c.show(on);
            }
        })));
    }

    fn show(&self, on: bool) {
        if !self.autohide || self.shown.replace(on) == on {
            return;
        }
        let motion = self.motion.clone();
        let ms = if self.animations { if on { 280 } else { 200 } } else { 1 };
        self.tween.animate(
            &self.motion,
            if on { 1.0 } else { 0.0 },
            ms,
            if on { anim::EMPHASIZED_DECELERATE } else { anim::EMPHASIZED_ACCELERATE },
            move |p| motion.set_progress(p),
            || {},
        );
        self.refresh_input();
    }

    /// Hidden, only a sliver along the screen's edge takes the pointer.
    fn refresh_input(&self) {
        let Some(surface) = self.window.surface() else { return };
        let (w, h) = (self.window.width().max(1), self.window.height().max(1));
        let rect = if self.shown.get() {
            gtk::cairo::RectangleInt::new(0, 0, w, h)
        } else {
            let x = if self.right { (w - 3).max(0) } else { 0 };
            gtk::cairo::RectangleInt::new(x, 0, 3, h)
        };
        surface.set_input_region(Some(&gtk::cairo::Region::create_rectangle(&rect)));
    }
}
