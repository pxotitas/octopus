//! The fan the downloads folder opens, as macOS': the newest files rise from
//! the dock along an arc, one after the other.

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib, graphene, gsk};

use crate::i18n::t;
use crate::widgets::anim::{Tween, LINEAR};

const LABEL: i32 = 180;
const ICON: i32 = 52;
const GAP: i32 = 10;
const STEP: f64 = 62.0;
const BEND: f64 = 78.0;
const WIDTH: i32 = 2 * (LABEL + GAP + ICON);
const STAGGER: f64 = 0.09;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Opening,
    Open,
    Closing,
    Closed,
}

fn back(t: f64) -> f64 {
    let c = 1.4;
    1.0 + (c + 1.0) * (t - 1.0).powi(3) + c * (t - 1.0).powi(2)
}

fn row(text: &str, icon: &impl IsA<gtk::Widget>) -> gtk::Button {
    let button = gtk::Button::new();
    button.add_css_class("fan-item");
    button.set_size_request(LABEL + GAP + ICON, ICON);
    let content = gtk::Box::new(gtk::Orientation::Horizontal, GAP);
    content.set_halign(gtk::Align::End);
    let label = gtk::Label::new(Some(text));
    label.add_css_class("fan-label");
    label.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    label.set_max_width_chars(20);
    label.set_valign(gtk::Align::Center);
    content.append(&label);
    icon.set_size_request(ICON, ICON);
    content.append(icon);
    button.set_child(Some(&content));
    button
}

fn place(fixed: &gtk::Fixed, items: &[gtk::Button], progress: f64) {
    let count = items.len();
    let height = count as f64 * STEP;
    let span = 1.0 + STAGGER * count.saturating_sub(1) as f64;
    for (i, item) in items.iter().enumerate() {
        let local = (progress * span - STAGGER * i as f64).clamp(0.0, 1.0);
        let eased = back(local);
        let along = (i + 1) as f64 / count as f64;
        let x = (WIDTH / 2 - LABEL - GAP - ICON / 2) as f64 + BEND * along * along * eased;
        let y = height - STEP * ((i + 1) as f64 * eased);
        let transform = gsk::Transform::new().translate(&graphene::Point::new(x.round() as f32, y.round() as f32));
        fixed.set_child_transform(item, Some(&transform));
        item.set_opacity((local * 2.0).min(1.0));
    }
}

pub struct Fan {
    popover: gtk::Popover,
    fixed: gtk::Fixed,
    items: Rc<Vec<gtk::Button>>,
    tween: Rc<Tween>,
    state: Cell<State>,
}

impl Fan {
    pub fn open(
        parent: &gtk::Button,
        folder: &str,
        files: Vec<(gio::File, gio::FileInfo)>,
        on_closed: Rc<dyn Fn()>,
    ) -> Rc<Self> {
        let popover = gtk::Popover::new();
        popover.add_css_class("dock-fan");
        popover.set_has_arrow(false);
        popover.set_position(gtk::PositionType::Top);
        let fixed = gtk::Fixed::new();
        let tween = Tween::new(0.0);

        let fan = Rc::new_cyclic(|weak: &std::rc::Weak<Fan>| {
            let mut items = Vec::new();

            for (file, info) in files {
                let image = super::downloads::picture(&file, &info, ICON);
                image.add_css_class("fan-icon");
                let item = row(&info.display_name(), &image);
                let weak = weak.clone();
                item.connect_clicked(move |_| {
                    let context = gdk::Display::default().map(|d| d.app_launch_context());
                    if let Err(err) = gio::AppInfo::launch_default_for_uri(&file.uri(), context.as_ref()) {
                        eprintln!("octopus: cannot open {}: {err}", file.uri());
                    }
                    if let Some(fan) = weak.upgrade() {
                        fan.close();
                    }
                });
                items.push(item);
            }

            let arrow = crate::icons::icon("open_in_new");
            arrow.add_css_class("fan-more");
            let title = if items.is_empty() { t("nada novo · abrir a pasta") } else { t("abrir a pasta") };
            let more = row(title, &arrow);
            let folder = folder.to_owned();
            let more_weak = weak.clone();
            more.connect_clicked(move |_| {
                crate::exec::spawn("octopus", &["files", &folder]);
                if let Some(fan) = more_weak.upgrade() {
                    fan.close();
                }
            });
            items.push(more);

            for item in &items {
                fixed.put(item, 0.0, 0.0);
            }
            fixed.set_size_request(WIDTH, (items.len() as f64 * STEP) as i32 + 8);
            let items = Rc::new(items);
            place(&fixed, &items, 0.0);

            let fan = Self {
                popover: popover.clone(),
                fixed: fixed.clone(),
                items,
                tween: tween.clone(),
                state: Cell::new(State::Opening),
            };

            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            let keys_weak = weak.clone();
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    if let Some(fan) = keys_weak.upgrade() {
                        fan.close();
                    }
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            popover.add_controller(keys);

            let weak = weak.clone();
            let pop = popover.clone();
            popover.connect_closed(move |_| {
                let Some(fan) = weak.upgrade() else { return };
                if fan.state.get() != State::Closing && fan.state.get() != State::Closed {
                    pop.popup();
                    fan.close();
                    return;
                }
                if fan.state.replace(State::Closed) != State::Closed {
                    let pop = pop.clone();
                    glib::idle_add_local_once(move || pop.unparent());
                    on_closed();
                }
            });

            fan
        });

        fan.popover.set_child(Some(&fan.fixed));
        fan.popover.set_parent(parent);
        fan.popover.popup();

        let weak = Rc::downgrade(&fan);
        let fixed = fan.fixed.clone();
        let items = fan.items.clone();
        fan.tween.animate(
            &fan.fixed,
            1.0,
            260 + 30 * fan.items.len() as u32,
            LINEAR,
            move |p| place(&fixed, &items, p),
            move || {
                if let Some(fan) = weak.upgrade() {
                    if fan.state.get() == State::Opening {
                        fan.state.set(State::Open);
                    }
                }
            },
        );
        fan
    }

    pub fn close(&self) {
        if matches!(self.state.get(), State::Closing | State::Closed) {
            return;
        }
        self.state.set(State::Closing);
        self.popover.set_autohide(false);
        let progress = self.tween.get();
        let duration = ((260 + 30 * self.items.len() as u32) as f64 * progress).round() as u32;
        let fixed = self.fixed.clone();
        let items = self.items.clone();
        let popover = self.popover.clone();
        self.tween.animate(
            &self.fixed,
            0.0,
            duration,
            LINEAR,
            move |p| place(&fixed, &items, p),
            move || popover.popdown(),
        );
    }
}
