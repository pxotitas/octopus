//! The trash at the dock's end, as on macOS: empty or full, it opens in
//! octopus files; files dropped on it go to it, and a pinned app dropped on
//! it leaves the dock.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::i18n::t;

pub struct Trash {
    pub button: gtk::Button,
    picture: gtk::Picture,
    size: i32,
    _monitor: Option<gio::FileMonitor>,
}

impl Trash {
    pub fn new(size: i32, unpin: Rc<dyn Fn(&str)>) -> Rc<Self> {
        let button = gtk::Button::new();
        button.add_css_class("dock-item");
        button.add_css_class("dock-trash");
        button.set_tooltip_text(Some(t("lixeira")));
        let column = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let picture = gtk::Picture::new();
        picture.set_can_shrink(true);
        picture.set_content_fit(gtk::ContentFit::Contain);
        picture.set_size_request(size, size);
        column.append(&picture);
        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.add_css_class("dock-dots");
        column.append(&spacer);
        button.set_child(Some(&column));
        button.connect_clicked(|_| crate::exec::spawn("octopus", &["files", "trash:///"]));

        let monitor = gio::File::for_uri("trash:///")
            .monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)
            .ok();
        let trash = Rc::new(Self { button, picture, size, _monitor: monitor });

        if let Some(monitor) = &trash._monitor {
            let weak = Rc::downgrade(&trash);
            monitor.connect_changed(move |_, _, _, _| {
                if let Some(t) = weak.upgrade() {
                    t.refresh();
                }
            });
        }
        trash.refresh();

        let menu = gtk::GestureClick::new();
        menu.set_button(gdk::BUTTON_SECONDARY);
        let weak = Rc::downgrade(&trash);
        menu.connect_pressed(move |gesture, _, _, _| {
            gesture.set_state(gtk::EventSequenceState::Claimed);
            if let Some(t) = weak.upgrade() {
                t.menu();
            }
        });
        trash.button.add_controller(menu);

        let drop = gtk::DropTarget::new(glib::Type::INVALID, gdk::DragAction::MOVE | gdk::DragAction::COPY);
        drop.set_types(&super::drops::types());
        let b = trash.button.clone();
        drop.connect_enter(move |_, _, _| {
            b.add_css_class("receiving");
            gdk::DragAction::MOVE
        });
        let b = trash.button.clone();
        drop.connect_leave(move |_| b.remove_css_class("receiving"));
        let b = trash.button.clone();
        drop.connect_drop(move |_, value, _, _| {
            b.remove_css_class("receiving");
            if let Ok(files) = value.get::<gdk::FileList>() {
                for file in files.files() {
                    if let Err(err) = file.trash(gio::Cancellable::NONE) {
                        eprintln!("octopus: cannot trash {}: {err}", file.uri());
                    }
                }
                return true;
            }
            if let Some(id) = super::drops::dragged(value) {
                unpin(&id);
                return true;
            }
            false
        });
        trash.button.add_controller(drop);
        trash
    }

    /// Full or empty, from gvfs' item count.
    pub fn refresh(self: &Rc<Self>) {
        let weak = Rc::downgrade(self);
        glib::spawn_future_local(async move {
            let file = gio::File::for_uri("trash:///");
            let count = file
                .query_info_future("trash::item-count", gio::FileQueryInfoFlags::NONE, glib::Priority::LOW)
                .await
                .map(|info| info.attribute_uint32("trash::item-count"))
                .unwrap_or(0);
            let Some(trash) = weak.upgrade() else { return };
            let name = if count > 0 { "user-trash-full" } else { "user-trash" };
            let theme = gtk::IconTheme::for_display(&WidgetExt::display(&trash.button));
            let paintable = theme.lookup_icon(
                name,
                &["user-trash", "edit-delete"],
                (trash.size as f64 * 1.6) as i32,
                trash.button.scale_factor(),
                gtk::TextDirection::None,
                gtk::IconLookupFlags::empty(),
            );
            trash.picture.set_paintable(Some(&paintable));
            trash.button.set_tooltip_text(Some(&if count > 0 {
                crate::i18n::tf("lixeira · {} itens", count)
            } else {
                t("lixeira vazia").to_owned()
            }));
        });
    }

    fn menu(self: &Rc<Self>) {
        let popover = gtk::Popover::new();
        popover.add_css_class("dock-menu");
        popover.set_has_arrow(false);
        popover.set_position(gtk::PositionType::Top);
        let column = gtk::Box::new(gtk::Orientation::Vertical, 2);
        for (icon, label, empty) in [("folder_open", t("abrir"), false), ("delete_forever", t("esvaziar lixeira"), true)] {
            let row = gtk::Button::new();
            row.add_css_class("menu-row");
            let content = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            content.append(&crate::icons::icon(icon));
            content.append(&gtk::Label::new(Some(label)));
            row.set_child(Some(&content));
            let pop = popover.clone();
            row.connect_clicked(move |_| {
                pop.popdown();
                if empty {
                    crate::exec::spawn("gio", &["trash", "--empty"]);
                } else {
                    crate::exec::spawn("octopus", &["files", "trash:///"]);
                }
            });
            column.append(&row);
        }
        popover.set_child(Some(&column));
        popover.set_parent(&self.button);
        popover.connect_closed(|pop| {
            let pop = pop.clone();
            glib::idle_add_local_once(move || pop.unparent());
        });
        popover.popup();
    }
}
