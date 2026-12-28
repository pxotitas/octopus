//! The downloads folder at the dock's end; a click fans out what is new.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};


const SHOWN: usize = 7;
const NEW_FOR: i64 = 7 * 24 * 60 * 60;

pub struct Downloads {
    pub button: gtk::Button,
    icon: gtk::Picture,
    size: i32,
    latest: Cell<i64>,
    folder: PathBuf,
    hold: Rc<dyn Fn(bool)>,
    open: RefCell<Option<Rc<super::fan::Fan>>>,
    _monitor: Option<gio::FileMonitor>,
}

fn newest(folder: &PathBuf) -> Vec<(gio::File, gio::FileInfo)> {
    let dir = gio::File::for_path(folder);
    let Ok(list) = dir.enumerate_children(
        "standard::name,standard::display-name,standard::icon,standard::content-type,standard::is-hidden,time::modified,time::changed",
        gio::FileQueryInfoFlags::NONE,
        gio::Cancellable::NONE,
    ) else {
        return Vec::new();
    };
    let since = glib::DateTime::now_utc().map(|d| d.to_unix()).unwrap_or(0) - NEW_FOR;
    let mut files: Vec<(gio::File, gio::FileInfo)> = list
        .flatten()
        .filter(|info| {
            let name = info.name().to_string_lossy().into_owned();
            !info.is_hidden() && !name.ends_with(".part") && !name.ends_with(".crdownload") && arrived(info) >= since
        })
        .map(|info| (dir.child(info.name()), info))
        .collect();
    files.sort_by_key(|(_, info)| std::cmp::Reverse(arrived(info)));
    files.truncate(SHOWN);
    files
}

fn arrived(info: &gio::FileInfo) -> i64 {
    let modified = info.modification_date_time().map(|d| d.to_unix()).unwrap_or(0);
    modified.max(info.attribute_uint64("time::changed") as i64)
}

pub fn picture(file: &gio::File, info: &gio::FileInfo, size: i32) -> gtk::Image {
    let image = gtk::Image::new();
    image.set_pixel_size(size);
    if info.content_type().is_some_and(|c| c.starts_with("image/")) {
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
        let icon = gtk::Picture::new();
        icon.set_can_shrink(true);
        icon.set_content_fit(gtk::ContentFit::Contain);
        icon.set_size_request(size, size);
        column.append(&icon);
        let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        spacer.add_css_class("dock-dots");
        column.append(&spacer);
        button.set_child(Some(&column));

        let monitor = gio::File::for_path(&folder)
            .monitor_directory(gio::FileMonitorFlags::WATCH_MOVES, gio::Cancellable::NONE)
            .ok();
        let this = Rc::new(Self { button, icon, size, latest: Cell::new(0), folder, hold, open: RefCell::default(), _monitor: monitor });
        if let Some(monitor) = &this._monitor {
            let weak = Rc::downgrade(&this);
            monitor.connect_changed(move |_, _, _, _| {
                if let Some(d) = weak.upgrade() {
                    d.notice();
                }
            });
        }
        let weak = Rc::downgrade(&this);
        this.button.connect_realize(move |_| {
            if let Some(d) = weak.upgrade() {
                d.draw();
            }
        });
        let weak = Rc::downgrade(&this);
        this.button.connect_clicked(move |_| {
            if let Some(d) = weak.upgrade() {
                d.fan();
            }
        });
        this.latest.set(newest(&this.folder).first().map(|f| arrived(&f.1)).unwrap_or(0));
        this
    }

    /// Looked up at the magnified size, as the apps' icons are.
    fn draw(&self) {
        let large = (self.size as f64 * super::MAGNIFY).ceil() as i32;
        let theme = gtk::IconTheme::for_display(&self.button.display());
        let paintable = theme.lookup_icon(
            "folder-download",
            &["folder"],
            large,
            self.button.scale_factor(),
            gtk::TextDirection::None,
            gtk::IconLookupFlags::empty(),
        );
        self.icon.set_paintable(Some(&paintable));
    }

    fn notice(&self) {
        let latest = newest(&self.folder).first().map(|f| arrived(&f.1)).unwrap_or(0);
        if latest <= self.latest.replace(latest) {
            return;
        }
        self.button.add_css_class("bouncing");
        let button = self.button.clone();
        glib::timeout_add_local_once(Duration::from_millis(900), move || button.remove_css_class("bouncing"));
    }

    fn fan(self: &Rc<Self>) {
        let open = self.open.borrow().clone();
        if let Some(fan) = open {
            fan.close();
            return;
        }
        (self.hold)(true);
        let weak = Rc::downgrade(self);
        let fan = super::fan::Fan::open(&self.button, &self.folder.to_string_lossy(), newest(&self.folder), move || {
            if let Some(d) = weak.upgrade() {
                d.open.borrow_mut().take();
                (d.hold)(false);
            }
        });
        *self.open.borrow_mut() = Some(fan);
    }
}
