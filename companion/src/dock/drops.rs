//! Where something dropped on the dock lands among the pinned apps.

use gtk::prelude::*;
use gtk::{gdk, glib};

/// An app being dragged out of the dock. Only octopus knows this type, so
/// no other app (nor the desktop, which takes text) can take it as a drop.
pub struct Dragged(pub String);

pub fn provider(id: &str) -> gdk::ContentProvider {
    let boxed = glib::BoxedAnyObject::new(Dragged(id.to_owned()));
    gdk::ContentProvider::for_value(&boxed.to_value())
}

/// The app id inside a drop, when it came from the dock.
pub fn dragged(value: &glib::Value) -> Option<String> {
    let boxed = value.get::<glib::BoxedAnyObject>().ok()?;
    let id = boxed.try_borrow::<Dragged>().ok()?.0.clone();
    Some(id)
}

pub fn types() -> [glib::Type; 2] {
    [glib::BoxedAnyObject::static_type(), gdk::FileList::static_type()]
}

/// The slot among the pinned icons nearest `x`, in the shelf's coordinates.
pub fn slot(shelf: &impl IsA<gtk::Widget>, x: f64) -> usize {
    let shelf = shelf.upcast_ref::<gtk::Widget>();
    let mut at = 0;
    let mut child = shelf.first_child();
    while let Some(c) = child {
        if c.has_css_class("pinned") {
            let middle = c
                .compute_point(shelf, &gtk::graphene::Point::new(c.width() as f32 / 2.0, 0.0))
                .map(|p| p.x() as f64);
            if middle.is_some_and(|m| x > m) {
                at += 1;
            }
        }
        child = c.next_sibling();
    }
    at
}

/// A desktop id from a dropped .desktop file.
pub fn desktop_id(file: &gtk::gio::File) -> Option<String> {
    let name = file.basename()?.to_string_lossy().into_owned();
    name.ends_with(".desktop").then_some(name)
}

/// Moves `id` to `at` in `list`, or puts it there.
pub fn place(list: &mut Vec<String>, id: &str, at: usize) {
    let mut at = at;
    if let Some(from) = list.iter().position(|p| p == id) {
        list.remove(from);
        if from < at {
            at -= 1;
        }
    }
    list.insert(at.min(list.len()), id.to_owned());
}
