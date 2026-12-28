//! Ported from Velatura's dock (github.com/pxdritz1/velatura), itself from impasto
//! (github.com/andreumassanet/impasto), GPL-3.0.

mod apps;
mod downloads;
mod drops;
mod fan;
mod shelf;
mod trash;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::i18n::t;
use crate::services::niri::{Niri, Window};
use crate::widgets::anim::{self, Tween};
use crate::widgets::motion::{Motion, Origin};
use apps::Apps;
use shelf::Shelf;
use downloads::Downloads;
use trash::Trash;

/// How large the icon under the pointer grows.
const MAGNIFY: f64 = 1.55;
const HIDE_DELAY: Duration = Duration::from_millis(500);
/// How long an icon may hop while its app takes to open.
const BOUNCE_FOR: Duration = Duration::from_secs(8);
/// How many closed apps the dock remembers.
const REMEMBER: usize = 12;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Pinned,
    Running,
    Recent,
}

/// One app on the dock: pinned, running, or closed lately.
struct Item {
    key: String,
    id: Option<String>,
    name: String,
    icon: Option<gio::Icon>,
    kind: Kind,
    windows: Vec<Window>,
}

impl Item {
    fn active(&self) -> bool {
        self.windows.iter().any(|w| w.focused)
    }

    fn pinned(&self) -> bool {
        self.kind == Kind::Pinned
    }
}

/// What the dock keeps between sessions: the pinned apps and the recent ones.
pub type Save = Rc<dyn Fn(Vec<String>, Vec<String>)>;

/// The dock, after macOS': pinned apps first, in the order they were dragged
/// to; then whatever else runs; then the apps closed lately; then the trash.
/// One dot under a running app (or one per window), an icon that hops while
/// its app opens, icons dragged out to leave and .desktop files dropped in
/// to stay. "fixed" keeps its space; "autohide" waits on the screen's bottom
/// edge; "smart" steps aside only while a window would sit under it.
pub struct Dock {
    window: gtk::Window,
    motion: Motion,
    tween: Rc<Tween>,
    capsule: gtk::Box,
    shelf: Shelf,
    swell: Rc<Tween>,
    icon: i32,
    headroom: i32,
    niri: Rc<Niri>,
    apps: Apps,
    pinned: RefCell<Vec<String>>,
    recent: RefCell<Vec<String>>,
    recents: usize,
    indicator: String,
    bounce: bool,
    trash: Option<Rc<Trash>>,
    downloads: Option<Rc<Downloads>>,
    launching: RefCell<HashSet<String>>,
    running: RefCell<HashMap<String, Option<String>>>,
    mode: String,
    shown: Cell<bool>,
    hovered: Cell<bool>,
    menu_open: Cell<bool>,
    dragging: Cell<bool>,
    timer: Cell<Option<glib::SourceId>>,
    signature: RefCell<String>,
    save: Save,
}

impl Dock {
    pub fn new(app: &gtk::Application, config: &crate::config::Dock, save: Save) -> Rc<Self> {
        let mode = config.mode.as_str();
        let icon = config.size.clamp(24, 72) as i32;
        let magnify = if config.magnify { MAGNIFY } else { 1.0 };
        // Room around the capsule for the icons to swell into: they grow from
        // their bottom centre, by their whole height (icon, padding, dots).
        let item = icon as f64 + 16.0;
        let headroom = (item * (magnify - 1.0)).ceil() as i32 + 2 + if config.bounce { 14 } else { 0 };
        let sides = (item * (magnify - 1.0) / 2.0).ceil() as i32 + 2;
        // an id pinned under another name (a .desktop renamed, or pinned
        // by its window class) is found again through the window class
        let apps = Apps::load();
        let mut pinned: Vec<String> = Vec::new();
        for id in &config.pinned {
            let found = if apps.get(id).is_some() {
                Some(id.clone())
            } else {
                apps.id_for(id.trim_end_matches(".desktop")).map(str::to_owned)
            };
            let id = found.unwrap_or_else(|| id.clone());
            if !pinned.contains(&id) {
                pinned.push(id);
            }
        }
        let window = gtk::Window::builder().application(app).decorated(false).build();
        window.add_css_class("octopus-popup");
        window.init_layer_shell();
        window.set_namespace(Some("octopus-dock"));
        window.set_layer(Layer::Top);
        window.set_keyboard_mode(KeyboardMode::None);
        window.set_anchor(Edge::Bottom, true);
        let capsule = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        capsule.add_css_class("dock-capsule");
        capsule.set_margin_top(headroom);
        capsule.set_margin_start(sides);
        capsule.set_margin_end(sides);
        capsule.set_halign(gtk::Align::Center);
        let shelf = Shelf::new(4, magnify);
        capsule.append(&shelf);
        if magnify > 1.0 {
            capsule.add_css_class("magnify");
        }
        let motion = Motion::new(&capsule, Origin::BottomEdge);
        window.set_child(Some(&motion));

        let dock = Rc::new_cyclic(|weak: &std::rc::Weak<Dock>| {
            let trash = config.trash.then(|| {
                let weak = weak.clone();
                Trash::new(
                    icon,
                    Rc::new(move |id: &str| {
                        if let Some(d) = weak.upgrade() {
                            d.set_pinned(id, false);
                        }
                    }),
                )
            });
            Self {
                window,
                motion,
                tween: Tween::new(0.0),
                capsule,
                shelf: shelf.clone(),
                swell: Tween::new(0.0),
                icon,
                headroom,
                niri: Niri::shared(),
                apps,
                pinned: RefCell::new(pinned),
                recent: RefCell::new(config.recent.clone()),
                recents: config.recents.min(6) as usize,
                indicator: config.indicator.clone(),
                bounce: config.bounce,
                trash,
                downloads: config.downloads.then(|| {
                    let weak = weak.clone();
                    Downloads::new(
                        icon,
                        Rc::new(move |open: bool| {
                            if let Some(d) = weak.upgrade() {
                                d.menu_open.set(open);
                                d.settle(if open { Duration::ZERO } else { HIDE_DELAY });
                                d.refresh_input();
                            }
                        }),
                    )
                }),
                launching: RefCell::default(),
                running: RefCell::default(),
                mode: mode.to_owned(),
                shown: Cell::new(false),
                hovered: Cell::new(false),
                menu_open: Cell::new(false),
                dragging: Cell::new(false),
                timer: Cell::new(None),
                signature: RefCell::new(String::new()),
                save,
            }
        });

        let pointer = gtk::EventControllerMotion::new();
        let weak = Rc::downgrade(&dock);
        pointer.connect_enter(move |_, _, _| {
            if let Some(d) = weak.upgrade() {
                d.hovered.set(true);
                d.settle(Duration::ZERO);
                d.refresh_input();
            }
        });
        let weak = Rc::downgrade(&dock);
        pointer.connect_leave(move |_| {
            if let Some(d) = weak.upgrade() {
                d.hovered.set(false);
                d.settle(HIDE_DELAY);
                d.refresh_input();
            }
        });
        dock.window.add_controller(pointer);

        if dock.shelf.magnifies() {
            let swelling = gtk::EventControllerMotion::new();
            let weak = Rc::downgrade(&dock);
            swelling.connect_enter(move |_, x, _| {
                if let Some(d) = weak.upgrade() {
                    d.shelf.set_pointer(x);
                    d.set_swell(1.0);
                }
            });
            let weak = Rc::downgrade(&dock);
            swelling.connect_motion(move |_, x, _| {
                if let Some(d) = weak.upgrade() {
                    d.shelf.set_pointer(x);
                }
            });
            let weak = Rc::downgrade(&dock);
            swelling.connect_leave(move |_| {
                if let Some(d) = weak.upgrade() {
                    d.set_swell(0.0);
                }
            });
            dock.shelf.add_controller(swelling);
        }
        dock.accept_drops();

        let weak = Rc::downgrade(&dock);
        dock.niri.windows.subscribe(move |_| {
            if let Some(d) = weak.upgrade() {
                d.remember_closed();
                d.render();
                d.settle(HIDE_DELAY);
            }
        });
        let weak = Rc::downgrade(&dock);
        dock.niri.workspaces.subscribe(move |_| {
            if let Some(d) = weak.upgrade() {
                d.settle(Duration::ZERO);
            }
        });

        dock.motion.set_progress(0.0);
        // hidden, the dock may only take the pointer along the screen's edge;
        // without a region the whole invisible window would catch it
        let weak = Rc::downgrade(&dock);
        dock.window.connect_map(move |_| {
            let weak = weak.clone();
            glib::idle_add_local_once(move || {
                if let Some(d) = weak.upgrade() {
                    d.refresh_input();
                }
            });
        });
        dock.window.present();
        dock.settle(Duration::from_millis(300));
        dock
    }

    fn key_of(&self, w: &Window) -> (String, Option<String>) {
        let id = self.apps.id_for(&w.app_id).map(str::to_owned);
        let key = id.clone().unwrap_or_else(|| format!("class:{}", w.app_id.to_lowercase()));
        (key, id)
    }

    fn items(&self) -> Vec<Item> {
        let windows = self.niri.windows.get().clone();
        let mut items: Vec<Item> = self
            .pinned
            .borrow()
            .iter()
            .map(|id| self.describe(Some(id.clone()), id.clone(), Kind::Pinned))
            .collect();
        let mut sorted = windows;
        sorted.sort_by_key(|w| w.id);
        for w in sorted {
            let (key, id) = self.key_of(&w);
            match items.iter_mut().find(|i| i.key == key) {
                Some(item) => item.windows.push(w),
                None => {
                    let mut item = self.describe(id, key, Kind::Running);
                    if item.name.is_empty() {
                        item.name = w.app_id.clone();
                    }
                    item.windows.push(w);
                    items.push(item);
                }
            }
        }
        let shown: Vec<String> = self
            .recent
            .borrow()
            .iter()
            .filter(|id| !items.iter().any(|i| &i.key == *id) && self.apps.get(id).is_some())
            .take(self.recents)
            .cloned()
            .collect();
        for id in shown {
            items.push(self.describe(Some(id.clone()), id, Kind::Recent));
        }
        items
    }

    fn describe(&self, id: Option<String>, key: String, kind: Kind) -> Item {
        let app = id.as_deref().and_then(|id| self.apps.get(id));
        Item {
            name: app.map(|a| a.name().to_string()).unwrap_or_default(),
            icon: app.and_then(|a| a.icon()),
            key,
            id,
            kind,
            windows: Vec::new(),
        }
    }

    /// An app whose last window closed joins the recent ones, newest first.
    fn remember_closed(&self) {
        let now: HashMap<String, Option<String>> = self.niri.windows.get().iter().map(|w| self.key_of(w)).collect();
        let before = std::mem::replace(&mut *self.running.borrow_mut(), now.clone());
        let mut changed = false;
        for (key, id) in before {
            let Some(id) = id else { continue };
            if now.contains_key(&key) || self.pinned.borrow().contains(&id) {
                continue;
            }
            let mut recent = self.recent.borrow_mut();
            recent.retain(|r| r != &id);
            recent.insert(0, id);
            recent.truncate(REMEMBER);
            changed = true;
        }
        for key in now.keys() {
            self.launching.borrow_mut().remove(key);
        }
        if changed {
            self.persist();
        }
    }

    fn persist(&self) {
        (self.save)(self.pinned.borrow().clone(), self.recent.borrow().clone());
    }

    fn render(self: &Rc<Self>) {
        let items = self.items();
        let launching = self.launching.borrow().iter().cloned().collect::<Vec<_>>().join(",");
        let signature: String = items
            .iter()
            .map(|i| format!("{}:{}:{}:{};", i.key, i.windows.len(), i.active(), i.kind as u8))
            .collect::<String>()
            + &launching;
        if *self.signature.borrow() == signature {
            return;
        }
        *self.signature.borrow_mut() = signature;
        if let Some(trash) = &self.trash {
            if trash.button.parent().is_some() {
                trash.button.unparent();
            }
        }
        if let Some(downloads) = &self.downloads {
            if downloads.button.parent().is_some() {
                downloads.button.unparent();
            }
        }
        self.shelf.clear();
        let mut last: Option<Kind> = None;
        for item in items {
            if last.is_some_and(|k| k != item.kind) {
                self.shelf.append(&divider());
            }
            last = Some(item.kind);
            self.shelf.append(&self.button(item));
        }
        if last.is_some() && (self.trash.is_some() || self.downloads.is_some()) {
            self.shelf.append(&divider());
        }
        if let Some(downloads) = &self.downloads {
            self.shelf.append(&downloads.button);
        }
        if let Some(trash) = &self.trash {
            self.shelf.append(&trash.button);
        }
        self.window.set_visible(self.shelf.first_child().is_some());
        crate::popup::fit(&self.capsule);
        if self.mode == "fixed" {
            let (_, height, _, _) = self.capsule.measure(gtk::Orientation::Vertical, -1);
            self.window.set_exclusive_zone(height - self.headroom + self.capsule.margin_bottom());
        }
        // the window's size changes with its icons, and the region with it
        let weak = Rc::downgrade(self);
        glib::idle_add_local_once(move || {
            if let Some(d) = weak.upgrade() {
                d.refresh_input();
            }
        });
    }

    fn button(self: &Rc<Self>, item: Item) -> gtk::Button {
        let button = gtk::Button::new();
        button.add_css_class("dock-item");
        if item.active() {
            button.add_css_class("active");
        }
        match item.kind {
            Kind::Pinned => button.add_css_class("pinned"),
            Kind::Recent => button.add_css_class("recent"),
            Kind::Running => {}
        }
        if self.launching.borrow().contains(&item.key) && item.windows.is_empty() {
            button.add_css_class("bouncing");
        }
        button.set_tooltip_text(Some(&item.name));
        let column = gtk::Box::new(gtk::Orientation::Vertical, 4);
        column.append(&self.icon_of(&item));
        let dots = gtk::Box::new(gtk::Orientation::Horizontal, 3);
        dots.set_halign(gtk::Align::Center);
        dots.add_css_class("dock-dots");
        let count = if self.indicator == "dots" { item.windows.len().min(3) } else { item.windows.len().min(1) };
        for _ in 0..count {
            let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            dot.add_css_class("dock-dot");
            dots.append(&dot);
        }
        column.append(&dots);
        button.set_child(Some(&column));

        let item = Rc::new(item);
        // The button keeps the left click for itself, so that one goes
        // through `clicked`; the gesture only takes the middle and right.
        let weak = Rc::downgrade(self);
        let target = item.clone();
        button.connect_clicked(move |_| {
            if let Some(dock) = weak.upgrade() {
                dock.activate(&target);
            }
        });
        let click = gtk::GestureClick::new();
        click.set_button(0);
        let weak = Rc::downgrade(self);
        let target = item.clone();
        click.connect_pressed(move |gesture, _, _, _| {
            let Some(dock) = weak.upgrade() else { return };
            let Some(button) = gesture.widget().and_downcast::<gtk::Button>() else {
                return;
            };
            match gesture.current_button() {
                gdk::BUTTON_SECONDARY => {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    dock.menu(&button, &target);
                }
                gdk::BUTTON_MIDDLE => {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    dock.launch(&target);
                }
                _ => {}
            }
        });
        button.add_controller(click);
        if let Some(id) = &item.id {
            self.draggable(&button, id, item.pinned());
        }
        button
    }

    /// Any app can be dragged within the dock to pin it there; a pinned one
    /// dragged out and let go anywhere else leaves the dock.
    fn draggable(self: &Rc<Self>, button: &gtk::Button, id: &str, pinned: bool) {
        let source = gtk::DragSource::new();
        source.set_actions(gdk::DragAction::MOVE);
        let payload = id.to_owned();
        source.connect_prepare(move |_, _, _| Some(drops::provider(&payload)));
        let (weak, b) = (Rc::downgrade(self), button.clone());
        source.connect_drag_begin(move |source, _| {
            source.set_icon(Some(&gtk::WidgetPaintable::new(Some(&b))), 24, 24);
            b.add_css_class("dragging");
            if let Some(d) = weak.upgrade() {
                d.dragging.set(true);
            }
        });
        let (weak, b) = (Rc::downgrade(self), button.clone());
        source.connect_drag_end(move |_, _, _| {
            b.remove_css_class("dragging");
            if let Some(d) = weak.upgrade() {
                d.dragging.set(false);
                d.settle(HIDE_DELAY);
            }
        });
        let (weak, id) = (Rc::downgrade(self), id.to_owned());
        // let go anywhere but the dock: it leaves; Escape only stops the drag
        source.connect_drag_cancel(move |_, _, reason| {
            if pinned && reason != gdk::DragCancelReason::UserCancelled {
                if let Some(d) = weak.upgrade() {
                    d.set_pinned(&id, false);
                }
            }
            false
        });
        button.add_controller(source);
    }

    /// The shelf takes dock icons (to reorder or pin) and .desktop files (to pin).
    fn accept_drops(self: &Rc<Self>) {
        let drop = gtk::DropTarget::new(glib::Type::INVALID, gdk::DragAction::MOVE | gdk::DragAction::COPY);
        drop.set_types(&drops::types());
        let capsule = self.capsule.clone();
        drop.connect_enter(move |_, _, _| {
            capsule.add_css_class("receiving");
            gdk::DragAction::MOVE
        });
        let capsule = self.capsule.clone();
        drop.connect_leave(move |_| capsule.remove_css_class("receiving"));
        let weak = Rc::downgrade(self);
        drop.connect_drop(move |_, value, x, _| {
            let Some(d) = weak.upgrade() else { return false };
            d.capsule.remove_css_class("receiving");
            let at = drops::slot(&d.shelf, x);
            let ids: Vec<String> = if let Some(id) = drops::dragged(value) {
                vec![id]
            } else if let Ok(files) = value.get::<gdk::FileList>() {
                files.files().iter().filter_map(drops::desktop_id).filter(|id| d.apps.get(id).is_some()).collect()
            } else {
                Vec::new()
            };
            if ids.is_empty() {
                return false;
            }
            {
                let mut pinned = d.pinned.borrow_mut();
                for (n, id) in ids.iter().enumerate() {
                    drops::place(&mut pinned, id, at + n);
                }
            }
            d.recent.borrow_mut().retain(|r| !ids.contains(r));
            d.persist();
            d.signature.borrow_mut().clear();
            d.render();
            true
        });
        self.shelf.add_controller(drop);
    }

    /// The icon loaded at its magnified size and drawn smaller at rest, so
    /// it stays sharp when it swells.
    fn icon_of(&self, item: &Item) -> gtk::Widget {
        let picture = gtk::Picture::new();
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk::ContentFit::Contain);
        picture.set_size_request(self.icon, self.icon);
        let large = (self.icon as f64 * MAGNIFY).ceil() as i32;
        let theme = gtk::IconTheme::for_display(&WidgetExt::display(&self.window));
        let scale = self.window.scale_factor();
        let paintable = match &item.icon {
            Some(icon) => theme.lookup_by_gicon(icon, large, scale, gtk::TextDirection::None, gtk::IconLookupFlags::empty()),
            None => theme.lookup_icon(
                item.key.trim_start_matches("class:"),
                &["application-x-executable"],
                large,
                scale,
                gtk::TextDirection::None,
                gtk::IconLookupFlags::empty(),
            ),
        };
        picture.set_paintable(Some(&paintable));
        picture.upcast()
    }

    /// Opens it if nothing runs, focuses it if it is not focused, otherwise
    /// cycles through its windows.
    fn activate(self: &Rc<Self>, item: &Item) {
        if item.windows.is_empty() {
            self.launch(item);
            return;
        }
        let at = item.windows.iter().position(|w| w.focused);
        let next = match at {
            None => 0,
            Some(i) => (i + 1) % item.windows.len(),
        };
        if at != Some(next) {
            self.niri.focus(item.windows[next].id);
        }
    }

    fn launch(self: &Rc<Self>, item: &Item) {
        let Some(id) = &item.id else { return };
        self.apps.launch(id);
        if !self.bounce || !item.windows.is_empty() {
            return;
        }
        self.launching.borrow_mut().insert(item.key.clone());
        self.render();
        let (weak, key) = (Rc::downgrade(self), item.key.clone());
        glib::timeout_add_local_once(BOUNCE_FOR, move || {
            if let Some(d) = weak.upgrade() {
                if d.launching.borrow_mut().remove(&key) {
                    d.render();
                }
            }
        });
    }

    fn set_pinned(self: &Rc<Self>, id: &str, pin: bool) {
        {
            let mut pinned = self.pinned.borrow_mut();
            pinned.retain(|p| p != id);
            if pin {
                pinned.push(id.to_owned());
                self.recent.borrow_mut().retain(|r| r != id);
            }
        }
        self.persist();
        self.signature.borrow_mut().clear();
        self.render();
    }

    fn forget(self: &Rc<Self>, id: &str) {
        self.recent.borrow_mut().retain(|r| r != id);
        self.persist();
        self.signature.borrow_mut().clear();
        self.render();
    }

    fn menu(self: &Rc<Self>, button: &gtk::Button, item: &Rc<Item>) {
        let popover = gtk::Popover::new();
        popover.add_css_class("dock-menu");
        popover.set_has_arrow(false);
        popover.set_position(gtk::PositionType::Top);
        let column = gtk::Box::new(gtk::Orientation::Vertical, 2);

        let row = |icon: &str, text: &str| {
            let button = gtk::Button::new();
            button.add_css_class("menu-row");
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            content.append(&crate::icons::icon(icon));
            let label = gtk::Label::new(Some(text));
            label.set_xalign(0.0);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            label.set_max_width_chars(28);
            content.append(&label);
            button.set_child(Some(&content));
            button
        };

        for w in &item.windows {
            let entry = row(if w.focused { "radio_button_checked" } else { "web_asset" }, &w.title);
            let (niri, id, pop) = (self.niri.clone(), w.id, popover.clone());
            entry.connect_clicked(move |_| {
                niri.focus(id);
                pop.popdown();
            });
            column.append(&entry);
        }
        if !item.windows.is_empty() {
            let line = gtk::Separator::new(gtk::Orientation::Horizontal);
            line.add_css_class("tray-separator");
            column.append(&line);
        }
        if item.id.is_some() {
            let open = row("add", if item.windows.is_empty() { t("abrir") } else { t("nova janela") });
            let (weak, target, pop) = (Rc::downgrade(self), item.clone(), popover.clone());
            open.connect_clicked(move |_| {
                if let Some(d) = weak.upgrade() {
                    d.launch(&target);
                }
                pop.popdown();
            });
            column.append(&open);
            let pin = row(
                if item.pinned() { "keep_off" } else { "keep" },
                if item.pinned() { t("tirar do dock") } else { t("manter no dock") },
            );
            let (weak, id, pinned, pop) = (Rc::downgrade(self), item.id.clone().unwrap_or_default(), item.pinned(), popover.clone());
            pin.connect_clicked(move |_| {
                pop.popdown();
                if let Some(d) = weak.upgrade() {
                    d.set_pinned(&id, !pinned);
                }
            });
            column.append(&pin);
            if item.kind == Kind::Recent {
                let forget = row("history_toggle_off", t("tirar dos recentes"));
                let (weak, id, pop) = (Rc::downgrade(self), item.id.clone().unwrap_or_default(), popover.clone());
                forget.connect_clicked(move |_| {
                    pop.popdown();
                    if let Some(d) = weak.upgrade() {
                        d.forget(&id);
                    }
                });
                column.append(&forget);
            }
        }
        if !item.windows.is_empty() {
            let close = row("close", if item.windows.len() > 1 { t("sair de todas") } else { t("sair") });
            let (niri, ids, pop) = (self.niri.clone(), item.windows.iter().map(|w| w.id).collect::<Vec<_>>(), popover.clone());
            close.connect_clicked(move |_| {
                for id in &ids {
                    niri.close(*id);
                }
                pop.popdown();
            });
            column.append(&close);
        }

        popover.set_child(Some(&column));
        popover.set_parent(button);
        self.menu_open.set(true);
        let weak = Rc::downgrade(self);
        popover.connect_closed(move |pop| {
            let pop = pop.clone();
            glib::idle_add_local_once(move || pop.unparent());
            if let Some(d) = weak.upgrade() {
                d.menu_open.set(false);
                d.settle(HIDE_DELAY);
            }
        });
        popover.popup();
    }

    /// Whether a window on this screen's workspace sits where the dock is.
    fn covered(&self) -> bool {
        let Some(surface) = self.window.surface() else {
            return false;
        };
        let Some(monitor) = WidgetExt::display(&self.window).monitor_at_surface(&surface) else {
            return false;
        };
        let geometry = monitor.geometry();
        let (sw, sh) = (geometry.width() as f64, geometry.height() as f64);
        let Some(bounds) = self.capsule.compute_bounds(&self.window) else {
            return false;
        };
        let (w, h) = (bounds.width() as f64, bounds.height() as f64);
        let below = self.window.height() as f64 - (bounds.y() as f64 + h);
        let dock = [(sw - w) / 2.0, sh - h - below, w, h];
        let connector = monitor.connector().map(|c| c.to_string()).unwrap_or_default();
        self.niri.covers(&connector, dock)
    }

    fn wanted(&self) -> bool {
        if self.hovered.get() || self.menu_open.get() || self.dragging.get() {
            return true;
        }
        match self.mode.as_str() {
            "autohide" => false,
            "smart" => !self.covered(),
            _ => true,
        }
    }

    /// Shows or hides it after `delay`, judged again when the time comes.
    fn settle(self: &Rc<Self>, delay: Duration) {
        if let Some(id) = self.timer.take() {
            id.remove();
        }
        if delay.is_zero() {
            self.show(self.wanted());
            return;
        }
        let weak = Rc::downgrade(self);
        self.timer.set(Some(glib::timeout_add_local_once(delay, move || {
            if let Some(d) = weak.upgrade() {
                d.timer.set(None);
                d.show(d.wanted());
            }
        })));
    }

    fn show(&self, on: bool) {
        if self.shown.replace(on) == on {
            return;
        }
        let motion = self.motion.clone();
        self.tween.animate(
            &self.motion,
            if on { 1.0 } else { 0.0 },
            if on { 320 } else { 220 },
            if on { anim::EMPHASIZED_DECELERATE } else { anim::EMPHASIZED_ACCELERATE },
            move |p| motion.set_progress(p),
            || {},
        );
        self.refresh_input();
    }

    fn set_swell(&self, to: f64) {
        let shelf = self.shelf.clone();
        self.swell.animate(&self.shelf, to, if to > 0.5 { 180 } else { 240 }, anim::STANDARD, move |v| shelf.set_swell(v), || {});
    }

    /// Hidden, only a sliver along the screen's edge takes the pointer, so
    /// what is under the dock stays clickable. Shown, the capsule does; under
    /// the pointer, the room above it too, where the magnified icons grow.
    fn refresh_input(&self) {
        let Some(surface) = self.window.surface() else {
            return;
        };
        let (w, h) = (self.window.width().max(1), self.window.height().max(1));
        let rect = if !self.shown.get() {
            gtk::cairo::RectangleInt::new(0, (h - 3).max(0), w, 3)
        } else if self.hovered.get() || self.menu_open.get() {
            gtk::cairo::RectangleInt::new(0, 0, w, h)
        } else {
            match self.capsule.compute_bounds(&self.window) {
                Some(b) => gtk::cairo::RectangleInt::new(b.x() as i32, b.y() as i32, b.width().ceil() as i32, h - b.y() as i32),
                None => gtk::cairo::RectangleInt::new(0, 0, w, h),
            }
        };
        surface.set_input_region(Some(&gtk::cairo::Region::create_rectangle(&rect)));
    }
}

fn divider() -> gtk::Separator {
    let divider = gtk::Separator::new(gtk::Orientation::Vertical);
    divider.add_css_class("dock-divider");
    divider
}
