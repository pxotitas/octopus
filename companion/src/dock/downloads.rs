//! The downloads stack at the dock's end: the newest files piled on one icon,
//! a click fans them out in a popover.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::i18n::t;

const SHOWN: usize = 12;

pub struct Downloads {
    pub button: gtk::Button,
    pile: gtk::Overlay,
    size: i32,
    folder: PathBuf,
    hold: Rc<dyn Fn(bool)>,
    open: RefCell<Option<gtk::Popover>>,
    _monitor: Option<gio::FileMonitor>,
}

fn newest(folder: &PathBuf) -> Vec<(gio::File, gio::FileInfo)> {
    let dir = gio::File::for_path(folder);
    let Ok(list) = dir.enumerate_children(
        "standard::name,standard::display-name,standard::icon,standard::content-type,standard::is-hidden,time::modified",
        gio::FileQueryInfoFlags::NONE,
        gio::Cancellable::NONE,
    ) else {
        return Vec::new();
    };
    let mut files: Vec<(gio::File, gio::FileInfo)> = list
        .flatten()
        .filter(|info| {
            let name = info.name().to_string_lossy().into_owned();
            !info.is_hidden() && !name.ends_with(".part") && !name.ends_with(".crdownload")
        })
        .map(|info| (dir.child(info.name()), info))
        .collect();
    files.sort_by_key(|(_, info)| std::cmp::Reverse(info.modification_date_time().map(|d| d.to_unix()).unwrap_or(0)));
    files.truncate(SHOWN);
    files
}

fn picture(file: &gio::File, info: &gio::FileInfo, size: i32) -> gtk::Image {
    let image = gtk::Image::new();
    image.set_pixel_size(size);
    let picture = info.content_type().is_some_and(|c| c.starts_with("image/"));
    if picture {
        image.set_from_gicon(&gio::FileIcon::new(file));
    } else if let Some(icon) = info.icon() {
        image.set_from_gicon(&icon);
    }
    image
}

impl Downloads {
    pub fn new(size: i32, hold: Rc<dyn Fn(bool)>) -> Rc<Self> {
        let folder = glib::user_special_dir(glib::UserDirectory::Downloads)
            .unwrap_or_else(|| glib::home_dir().join("Downloads"));
        let button = gtk::Button::new();
        button.add_css_class("dock-item");
        button.set_tooltip_text(Some("downloads"));
        let column = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let pile = gtk::Overlay::new();
        pile.set_size_request(size, size);
        column.append(&pile);
        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.add_css_class("dock-dots");
        column.append(&spacer);
        button.set_child(Some(&column));

        let monitor = gio::File::for_path(&folder)
            .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
            .ok();
        let this = Rc::new(Self { button, pile, size, folder, hold, open: RefCell::default(), _monitor: monitor });
        if let Some(monitor) = &this._monitor {
            let weak = Rc::downgrade(&this);
            monitor.connect_changed(move |_, _, _, _| {
                if let Some(d) = weak.upgrade() {
                    d.refresh();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        this.button.connect_clicked(move |_| {
            if let Some(d) = weak.upgrade() {
                d.fan();
            }
        });
        this.refresh();
        this
    }

    fn refresh(&self) {
        while let Some(child) = self.pile.first_child() {
            self.pile.remove_overlay(&child);
        }
        let files = newest(&self.folder);
        let count = files.len().min(3) as i32;
        if count == 0 {
            let folder = gtk::Image::from_icon_name("folder-download");
            folder.set_pixel_size(self.size);
            self.pile.add_overlay(&folder);
            return;
        }
        for (depth, (file, info)) in files.iter().take(3).enumerate().rev() {
            let image = picture(file, info, self.size - 4 * (count - 1));
            image.set_halign(gtk::Align::Center);
            image.set_valign(gtk::Align::End);
            image.set_margin_bottom(4 * depth as i32);
            self.pile.add_overlay(&image);
        }
    }

    fn fan(self: &Rc<Self>) {
        if let Some(popover) = self.open.borrow_mut().take() {
            popover.popdown();
            return;
        }
        let popover = gtk::Popover::new();
        popover.add_css_class("dock-menu");
        popover.set_has_arrow(false);
        popover.set_position(gtk::PositionType::Top);
        let column = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let grid = gtk::FlowBox::new();
        grid.set_selection_mode(gtk::SelectionMode::None);
        grid.set_min_children_per_line(4);
        grid.set_max_children_per_line(4);
        for (file, info) in newest(&self.folder) {
            let item = gtk::Button::new();
            item.add_css_class("menu-row");
            let content = gtk::Box::new(gtk::Orientation::Vertical, 4);
            content.append(&picture(&file, &info, 48));
            let name = gtk::Label::new(Some(&info.display_name()));
            name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            name.set_width_chars(10);
            name.set_max_width_chars(10);
            content.append(&name);
            item.set_child(Some(&content));
            item.set_tooltip_text(Some(&info.display_name()));
            let pop = popover.clone();
            item.connect_clicked(move |_| {
                let context = gdk::Display::default().map(|d| d.app_launch_context());
                if let Err(err) = gio::AppInfo::launch_default_for_uri(&file.uri(), context.as_ref()) {
                    eprintln!("octopus: cannot open {}: {err}", file.uri());
                }
                pop.popdown();
            });
            grid.insert(&item, -1);
        }
        column.append(&grid);
        let folder = gtk::Button::with_label(t("abrir a pasta"));
        folder.add_css_class("menu-row");
        let (path, pop) = (self.folder.to_string_lossy().into_owned(), popover.clone());
        folder.connect_clicked(move |_| {
            crate::exec::spawn("octopus", &["files", &path]);
            pop.popdown();
        });
        column.append(&folder);
        popover.set_child(Some(&column));
        popover.set_parent(&self.button);
        (self.hold)(true);
        let weak = Rc::downgrade(self);
        popover.connect_closed(move |pop| {
            let pop = pop.clone();
            glib::idle_add_local_once(move || pop.unparent());
            if let Some(d) = weak.upgrade() {
                d.open.borrow_mut().take();
                (d.hold)(false);
            }
        });
        popover.popup();
        *self.open.borrow_mut() = Some(popover);
    }
}
