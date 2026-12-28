//! The fan the downloads folder opens, as macOS': the newest files rise from
//! the dock along an arc, one after the other.

use std::cell::Cell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib, graphene, gsk};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::i18n::t;
use crate::widgets::anim::{Tween, LINEAR};

const LABEL: i32 = 180;
const ICON: i32 = 52;
const GAP: i32 = 10;
const STEP: f64 = 62.0;
const BEND: f64 = 78.0;
const STAGGER: f64 = 0.09;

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

/// Where the folder sits: its middle from the dock's centre, its top from the screen's bottom.
struct Anchor {
    offset: f64,
    rise: f64,
}

fn anchor(button: &gtk::Button) -> Anchor {
    let Some(dock) = button.root().and_downcast::<gtk::Window>() else {
        return Anchor { offset: 0.0, rise: 80.0 };
    };
    let middle = graphene::Point::new(button.width() as f32 / 2.0, 0.0);
    let at = button.compute_point(&dock, &middle).unwrap_or(middle);
    Anchor {
        offset: at.x() as f64 - dock.width() as f64 / 2.0,
        rise: dock.height() as f64 - at.y() as f64,
    }
}

fn place(fixed: &gtk::Fixed, items: &[gtk::Button], at: &Anchor, progress: f64) {
    let count = items.len();
    let span = 1.0 + STAGGER * count.saturating_sub(1) as f64;
    let left = fixed.width() as f64 / 2.0 + at.offset - (LABEL + GAP + ICON / 2) as f64;
    let floor = fixed.height() as f64 - at.rise - ICON as f64;
    for (i, item) in items.iter().enumerate() {
        let local = (progress * span - STAGGER * i as f64).clamp(0.0, 1.0);
        let eased = back(local);
        let along = (i + 1) as f64 / count as f64;
        let x = left + BEND * along * along * eased;
        let y = floor - STEP * (i as f64 * eased);
        // whole pixels and no rotation, so the labels stay sharp
        let transform = gsk::Transform::new().translate(&graphene::Point::new(x.round() as f32, y.round() as f32));
        fixed.set_child_transform(item, Some(&transform));
        item.set_opacity((local * 2.0).min(1.0));
    }
}

pub struct Fan {
    window: gtk::Window,
    fixed: gtk::Fixed,
    items: Vec<gtk::Button>,
    at: Anchor,
    tween: Rc<Tween>,
    closing: Cell<bool>,
    on_closed: Box<dyn Fn()>,
}

impl Fan {
    pub fn open(
        parent: &gtk::Button,
        folder: &str,
        files: Vec<(gio::File, gio::FileInfo)>,
        on_closed: impl Fn() + 'static,
    ) -> Rc<Self> {
        let window = gtk::Window::builder().decorated(false).build();
        window.set_application(parent.root().and_downcast::<gtk::Window>().and_then(|w| w.application()).as_ref());
        window.add_css_class("dock-fan");
        window.init_layer_shell();
        window.set_namespace(Some("octopus-dock-fan"));
        window.set_layer(Layer::Overlay);
        window.set_keyboard_mode(KeyboardMode::Exclusive);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            window.set_anchor(edge, true);
        }
        let fixed = gtk::Fixed::new();
        window.set_child(Some(&fixed));

        let fan = Rc::new_cyclic(|weak: &std::rc::Weak<Fan>| {
            let close = {
                let weak = weak.clone();
                move || {
                    if let Some(fan) = weak.upgrade() {
                        fan.close();
                    }
                }
            };
            let mut items = Vec::new();
            for (file, info) in files {
                let image = super::downloads::picture(&file, &info, ICON);
                image.add_css_class("fan-icon");
                let item = row(&info.display_name(), &image);
                let done = close.clone();
                item.connect_clicked(move |_| {
                    let context = gdk::Display::default().map(|d| d.app_launch_context());
                    if let Err(err) = gio::AppInfo::launch_default_for_uri(&file.uri(), context.as_ref()) {
                        eprintln!("octopus: cannot open {}: {err}", file.uri());
                    }
                    done();
                });
                items.push(item);
            }

            let arrow = crate::icons::icon("open_in_new");
            arrow.add_css_class("fan-more");
            let title = if items.is_empty() { t("nada novo · abrir a pasta") } else { t("abrir a pasta") };
            let more = row(title, &arrow);
            let (folder, done) = (folder.to_owned(), close.clone());
            more.connect_clicked(move |_| {
                crate::exec::spawn("octopus", &["files", &folder]);
                done();
            });
            items.push(more);

            for item in &items {
                item.set_opacity(0.0);
                fixed.put(item, 0.0, 0.0);
            }

            let outside = gtk::GestureClick::new();
            outside.set_button(0);
            let done = close.clone();
            outside.connect_released(move |_, _, _, _| done());
            fixed.add_controller(outside);

            let keys = gtk::EventControllerKey::new();
            keys.set_propagation_phase(gtk::PropagationPhase::Capture);
            keys.connect_key_pressed(move |_, key, _, _| {
                if key == gdk::Key::Escape {
                    close();
                    return glib::Propagation::Stop;
                }
                glib::Propagation::Proceed
            });
            window.add_controller(keys);

            Self {
                at: anchor(parent),
                window: window.clone(),
                fixed: fixed.clone(),
                items,
                tween: Tween::new(0.0),
                closing: Cell::new(false),
                on_closed: Box::new(on_closed),
            }
        });

        window.present();
        fan.slide(1.0, || {});
        fan
    }

    fn duration(&self) -> u32 {
        260 + 30 * self.items.len() as u32
    }

    fn slide(self: &Rc<Self>, to: f64, done: impl FnOnce() + 'static) {
        let fan = self.clone();
        self.tween.animate(
            &self.fixed,
            to,
            self.duration(),
            LINEAR,
            move |p| place(&fan.fixed, &fan.items, &fan.at, p),
            done,
        );
    }

    pub fn close(self: &Rc<Self>) {
        if self.closing.replace(true) {
            return;
        }
        let fan = self.clone();
        self.slide(0.0, move || {
            fan.window.destroy();
            (fan.on_closed)();
        });
    }
}
