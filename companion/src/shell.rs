use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk::prelude::*;

use crate::config;
use crate::exec;
use crate::icons;
use crate::launcher::Launcher;
use crate::lazy::Lazy;
use crate::panels::{
    self, clipboard::Clipboard, dash::Dash, osd::Osd, settings::Settings, toasts::Toasts,
    tray::TrayPanel,
};
use crate::popup::{self, Place, Popup};
use crate::services::audio::Kind;
use crate::services::Services;

/// A panel to warm up after boot, and what builds its content.
type Warm = (Rc<Popup>, Rc<dyn Fn()>);

pub struct Shell {
    app: gtk::Application,
    config: Rc<std::cell::RefCell<config::Config>>,
    settings: Rc<std::cell::RefCell<Option<Rc<Settings>>>>,
    reminders: std::cell::RefCell<Option<Rc<crate::panels::reminders::App>>>,
    services: Rc<Services>,
    popups: HashMap<&'static str, Rc<Popup>>,
    backdrop: gtk::Window,
    osd: Rc<Osd>,
    lock: Rc<crate::lock::Lock>,
    _toasts: Rc<Toasts>,
    /// Made right after the first frame: the bar comes first.
    _dock: Rc<std::cell::RefCell<Option<Rc<crate::dock::Dock>>>>,
    _desktop: Rc<std::cell::RefCell<Option<Rc<crate::desktop::Desktop>>>>,
    dash: Rc<Lazy<Dash>>,
    bar: Rc<crate::bar::Bar>,
}

impl Shell {
    pub fn new(app: &gtk::Application) -> Rc<Self> {
        crate::theme::install();
        let config = config::load();
        let shared = Rc::new(std::cell::RefCell::new(config.clone()));
        crate::i18n::init(&config.language);
        crate::services::lyrics::set_offset(config.media.lyrics_offset_ms);
        crate::services::wallpaper::set(&config.wallpaper);
        let services = Services::new(&config);

        Rc::new_cyclic(|weak: &std::rc::Weak<Shell>| {
            let open: Rc<dyn Fn(&str)> = {
                let weak = weak.clone();
                Rc::new(move |name: &str| {
                    if let Some(shell) = weak.upgrade() {
                        shell.handle(&format!("open {name}"));
                    }
                })
            };

            // every panel is built the first time it opens (or, for the two
            // opened most, a few seconds after the bar is up), not at boot
            let as_widget = |w: &gtk::Widget| w.clone();
            let cc = {
                let (s, cfg, open) = (services.clone(), config.control_center.clone(), open.clone());
                Lazy::new(move || Rc::new(panels::control_center::build(&s, &cfg, open.clone()).upcast::<gtk::Widget>()), as_widget)
            };
            let dash = {
                let (s, lyrics, page) = (services.clone(), config.media.lyrics, config.dash.page.clone());
                Lazy::new(
                    move || {
                        let dash = Dash::new(&s, lyrics);
                        dash.select(&page);
                        dash
                    },
                    |d: &Dash| d.root.clone().upcast(),
                )
            };
            let wifi = {
                let s = services.clone();
                Lazy::new(move || Rc::new(panels::wifi::build(&s.wifi).upcast::<gtk::Widget>()), as_widget)
            };
            let bluetooth = {
                let s = services.clone();
                Lazy::new(move || Rc::new(panels::bluetooth::build(&s.bluetooth).upcast::<gtk::Widget>()), as_widget)
            };
            let audio = {
                let s = services.clone();
                Lazy::new(move || Rc::new(panels::audio::build(&s.audio).upcast::<gtk::Widget>()), as_widget)
            };
            for lazy in [&cc, &wifi, &bluetooth, &audio] {
                lazy.holder.set_margin_bottom(0);
            }
            dash.holder.set_margin_bottom(0);

            let mut popups = HashMap::new();
            popups.insert("control-center", Popup::new(app, "control-center", Place::BarBottom, true, &cc.holder));
            popups.insert("dash", Popup::new(app, "dash", Place::BarMiddle, true, &dash.holder));
            popups.insert("wifi", Popup::new(app, "wifi", Place::BarBottom, true, &wifi.holder));
            popups.insert("bluetooth", Popup::new(app, "bluetooth", Place::BarBottom, true, &bluetooth.holder));
            popups.insert("audio", Popup::new(app, "audio", Place::BarBottom, true, &audio.holder));

            let close: Rc<dyn Fn()> = {
                let weak = weak.clone();
                Rc::new(move || {
                    if let Some(shell) = weak.upgrade() {
                        shell.close_all();
                    }
                })
            };
            let tray = {
                let (s, close) = (services.clone(), close.clone());
                Lazy::new(move || TrayPanel::new(&s.tray, close.clone()), |t: &TrayPanel| t.root.clone().upcast())
            };
            tray.holder.set_margin_bottom(0);
            popups.insert("tray", Popup::new(app, "tray", Place::BarBottom, true, &tray.holder));
            let emoji = Lazy::new(
                {
                    let close = close.clone();
                    move || panels::emoji::Emoji::new(close.clone())
                },
                |e| e.root.clone().upcast(),
            );
            popups.insert(
                "emoji",
                Popup::new(app, "emoji", Place::Center, true, &emoji.holder),
            );
            let clipboard = Lazy::new(
                {
                    let close = close.clone();
                    move || Clipboard::new(close.clone())
                },
                |c| c.root.clone().upcast(),
            );
            popups.insert(
                "clipboard",
                Popup::new(app, "clipboard", Place::Center, true, &clipboard.holder),
            );
            let run_power: Rc<dyn Fn(&str)> = {
                let weak = weak.clone();
                Rc::new(move |action: &str| {
                    if let Some(shell) = weak.upgrade() {
                        shell.power(action);
                    }
                })
            };
            let power = Lazy::new(
                {
                    let run = run_power.clone();
                    move || Rc::new(panels::power::build(run.clone()))
                },
                |b: &gtk::Box| b.clone().upcast(),
            );
            popups.insert(
                "power",
                Popup::new(app, "power", Place::Center, true, &power.holder),
            );
            let launcher = Lazy::new(
                {
                    let (close, run) = (close.clone(), run_power.clone());
                    let reminders = services.reminders.clone();
                    let remind: Rc<dyn Fn(&str, bool)> = Rc::new(move |text: &str, alarm: bool| {
                        reminders.quick(text, Some(alarm));
                    });
                    move || Launcher::new(close.clone(), run.clone(), remind.clone())
                },
                |l| l.root.clone().upcast(),
            );
            let spotlight = Popup::new(app, "launcher", Place::Top, true, &launcher.holder);
            spotlight.set_sticky(true);
            popups.insert("launcher", spotlight);
            for popup in popups.values() {
                popup.set_bar(&config.bar);
            }

            let run: Rc<dyn Fn(&str)> = {
                let weak = weak.clone();
                Rc::new(move |command: &str| {
                    if let Some(shell) = weak.upgrade() {
                        shell.handle(command);
                    }
                })
            };
            let bar = crate::bar::Bar::new(app, &services, &config.bar, run);

            let backdrop = popup::backdrop(app, {
                let weak = weak.clone();
                move || {
                    if let Some(shell) = weak.upgrade() {
                        for popup in shell.popups.values().filter(|p| !p.is_sticky()) {
                            popup.hide();
                        }
                    }
                }
            });

            for (name, popup) in &popups {
                let s = services.clone();
                let weak = weak.clone();
                let dash = dash.clone();
                let tray = tray.clone();
                let built: Option<Rc<Lazy<gtk::Widget>>> = match *name {
                    "control-center" => Some(cc.clone()),
                    "wifi" => Some(wifi.clone()),
                    "bluetooth" => Some(bluetooth.clone()),
                    "audio" => Some(audio.clone()),
                    _ => None,
                };
                let clipboard = clipboard.clone();
                let emoji = emoji.clone();
                let power = power.clone();
                let launcher = launcher.clone();
                let name = *name;
                popup.on_visibility(move |open| {
                    if let Some(lazy) = &built {
                        if open {
                            lazy.get();
                        } else if name != "control-center" {
                            lazy.release_later();
                        }
                    }
                    match name {
                        "control-center" => {
                            s.cava.watch(open);
                            s.media.watch(open);
                            if open {
                                let s = s.clone();
                                glib::timeout_add_local_once(
                                    Duration::from_millis(320),
                                    move || {
                                        s.wifi.refresh();
                                        s.bluetooth.refresh();
                                        s.screen.refresh();
                                        s.keyboard.refresh();
                                    },
                                );
                            }
                        }
                        "dash" => {
                            s.media.watch(open);
                            if open || dash.is_built() {
                                dash.get().set_open(open);
                            }
                        }
                        "wifi" if open => {
                            let s = s.clone();
                            glib::timeout_add_local_once(Duration::from_millis(320), move || {
                                s.wifi.refresh();
                                s.wifi.rescan();
                            });
                        }
                        "bluetooth" if open => s.bluetooth.refresh(),
                        "tray" if open => tray.get().reset(),
                        "tray" => tray.release_later(),
                        "clipboard" if open => clipboard.get().load(),
                        "clipboard" => {
                            clipboard.get().unload();
                            clipboard.release_later();
                        }
                        "emoji" if open => emoji.get().open(),
                        "emoji" => {
                            emoji.get().unload();
                            emoji.release_later();
                        }
                        "power" if open => {
                            power.get();
                        }
                        "power" => power.release_later(),
                        "launcher" if open => launcher.get().open(),
                        "launcher" => launcher.release_later(),
                        _ => {}
                    }
                    if !open {
                        crate::memory::release_soon();
                    }
                    if let Some(shell) = weak.upgrade() {
                        if name == "tray" {
                            shell.bar.tray_open.set(open);
                        }
                        shell.sync_backdrop();
                    }
                });
            }

            let osd = Osd::new(app);
            let toasts = Toasts::new(
                app,
                &services.notifications,
                config.notifications.timeout_ms,
                config.notifications.max_popups,
                &config.notifications.position,
            );

            {
                let warm: Vec<Warm> = [
                    ("control-center", {
                        let cc = cc.clone();
                        Rc::new(move || {
                            cc.get();
                        }) as Rc<dyn Fn()>
                    }),
                    ("dash", {
                        let dash = dash.clone();
                        Rc::new(move || {
                            dash.get();
                        }) as Rc<dyn Fn()>
                    }),
                ]
                .into_iter()
                .filter_map(|(name, build)| popups.get(name).map(|p| (p.clone(), build)))
                .collect();
                glib::timeout_add_local_once(Duration::from_millis(2500), move || {
                    for (popup, build) in warm {
                        build();
                        popup.warm();
                    }
                });
            }

            let lock = crate::lock::Lock::new(app, &services, config.lock.lyrics);

            let dock_slot: Rc<std::cell::RefCell<Option<Rc<crate::dock::Dock>>>> = Rc::default();
            let desktop_slot: Rc<std::cell::RefCell<Option<Rc<crate::desktop::Desktop>>>> = Rc::default();
            {
                let (app, services, config, shared) = (app.clone(), services.clone(), config.clone(), shared.clone());
                let (dock_slot, desktop_slot) = (dock_slot.clone(), desktop_slot.clone());
                glib::idle_add_local_once(move || {
                    let dock = config.dock.enabled.then(|| {
                        let shared = shared.clone();
                        crate::dock::Dock::new(
                            &app,
                            &config.dock,
                            Rc::new(move |pinned: Vec<String>, recent: Vec<String>| {
                                let mut config = shared.borrow_mut();
                                config.dock.pinned = pinned;
                                config.dock.recent = recent;
                                if let Err(err) = config::save(&config) {
                                    eprintln!("octopus: cannot save the dock: {err}");
                                }
                            }),
                        )
                    });
                    *dock_slot.borrow_mut() = dock;
                    let desktop = {
                        let shared = shared.clone();
                        crate::desktop::Desktop::new(
                            &app,
                            &services,
                            &config,
                            Rc::new(move |widgets: Vec<String>| {
                                let mut config = shared.borrow_mut();
                                config.desktop.widgets = widgets;
                                if let Err(err) = config::save(&config) {
                                    eprintln!("octopus: cannot save the desktop: {err}");
                                }
                            }),
                        )
                    };
                    *desktop_slot.borrow_mut() = desktop;
                });
            }

            Shell {
                app: app.clone(),
                config: shared.clone(),
                settings: Rc::default(),
                reminders: Default::default(),
                services,
                popups,
                backdrop,
                osd,
                lock,
                _toasts: toasts,
                _dock: dock_slot,
                _desktop: desktop_slot,
                dash: dash.clone(),
                bar,
            }
        })
    }

    fn sync_backdrop(&self) {
        let any = self.popups.values().any(|p| p.is_open());
        self.backdrop.set_visible(any);
    }

    fn close_all(&self) {
        for popup in self.popups.values() {
            popup.hide();
        }
    }

    fn toggle(&self, name: &str) -> String {
        let Some(popup) = self.popups.get(name) else {
            return format!("unknown panel: {name}");
        };
        let opening = !popup.is_open();
        self.close_all();
        if opening {
            // Same layer as the panels: whichever maps last is on top, so
            // the backdrop goes first.
            self.backdrop.set_visible(true);
            popup.show();
        }
        String::new()
    }

    pub fn handle(&self, command: &str) -> String {
        let words: Vec<&str> = command.split_whitespace().collect();
        let audio = &self.services.audio;
        match words.as_slice() {
            ["toggle", name] => self.toggle(alias(name)),
            ["settings", page @ ..] => {
                self.close_all();
                self.open_settings(page.first().copied());
                String::new()
            }
            ["desktop", "arrange"] => {
                self.close_all();
                if let Some(desktop) = self._desktop.borrow().as_ref() {
                    desktop.set_editing(true);
                }
                String::new()
            }
            ["rofi"] => {
                self.close_all();
                exec::spawn(&exec::script("rofi.sh"), &[]);
                String::new()
            }
            ["open", "weather", rest @ ..] => {
                self.dash.get().ask_weather(&rest.join(" "));
                if !self.popups.get("dash").is_some_and(|p| p.is_open()) {
                    self.toggle("dash");
                }
                String::new()
            }
            ["open", "wallpapers"] => {
                self.dash.get().select("wallpapers");
                if !self.popups.get("dash").is_some_and(|p| p.is_open()) {
                    self.toggle("dash");
                }
                String::new()
            }
            ["open", name] => {
                let name = alias(name);
                if self.popups.get(name).is_some_and(|p| p.is_open()) {
                    return String::new();
                }
                self.toggle(name)
            }
            ["bar-refresh"] => {
                crate::bar::art::logos();
                String::new()
            }
            ["lock"] => {
                self.close_all();
                self.lock.start();
                String::new()
            }
            ["niri", action @ ("toggle-overview" | "screenshot" | "screenshot-screen")] => {
                self.close_all();
                exec::spawn("niri", &["msg", "action", action]);
                String::new()
            }
            ["niri", "switch-layout", which @ ("next" | "prev")] => {
                exec::spawn("niri", &["msg", "action", "switch-layout", which]);
                String::new()
            }
            ["close"] => {
                self.close_all();
                String::new()
            }
            ["wallpaper", "next"] => {
                crate::services::wallpaper::next();
                String::new()
            }
            ["files"] => {
                self.close_all();
                exec::spawn("octopus", &["files"]);
                String::new()
            }
            ["volume", dir @ ("up" | "down")] => {
                audio.step(Kind::Sink, if *dir == "up" { 5 } else { -5 });
                self.show_volume();
                String::new()
            }
            ["volume", "mute"] => {
                audio.toggle_mute(Kind::Sink);
                let (volume, muted) = audio
                    .state
                    .get()
                    .sink()
                    .map(|d| (d.volume, !d.muted))
                    .unwrap_or((0, true));
                self.osd.show(icons::volume(volume, muted), if muted { 0 } else { volume });
                String::new()
            }
            ["mic", "mute"] => {
                audio.toggle_mute(Kind::Source);
                let (volume, muted) = audio
                    .state
                    .get()
                    .source()
                    .map(|d| (d.volume, !d.muted))
                    .unwrap_or((0, true));
                self.osd.show(
                    if muted { "mic_off" } else { "mic" },
                    if muted { 0 } else { volume },
                );
                String::new()
            }
            [which @ ("brightness" | "kbd"), dir @ ("up" | "down")] => {
                let (light, icon) = if *which == "brightness" {
                    (&self.services.screen, "brightness_6")
                } else {
                    (&self.services.keyboard, "keyboard")
                };
                light.step(if *dir == "up" { 5 } else { -5 });
                if let Some(p) = *light.percent.get() {
                    self.osd.show(icon, p);
                }
                String::new()
            }
            ["reminders"] => {
                self.close_all();
                if self.reminders.borrow().is_none() {
                    let shared = self.config.clone();
                    let persist: Rc<dyn Fn(bool, u32)> = Rc::new(move |enabled: bool, snooze: u32| {
                        let mut next = shared.borrow().clone();
                        next.reminders.enabled = enabled;
                        next.reminders.snooze = snooze;
                        if let Err(err) = config::save(&next) {
                            eprintln!("octopus: cannot save reminders: {err}");
                        }
                        *shared.borrow_mut() = next;
                    });
                    let snooze = self.config.borrow().reminders.snooze;
                    let app = crate::panels::reminders::App::new(&self.app, &self.services.reminders, snooze, persist);
                    *self.reminders.borrow_mut() = Some(app);
                }
                if let Some(app) = self.reminders.borrow().as_ref() {
                    app.present();
                }
                String::new()
            }
            ["remind", rest @ ..] => match self.services.reminders.quick(&rest.join(" "), None) {
                Some(r) => format!("{} · {}", r.label(), crate::services::reminders::when(&r.at)),
                None => "?".to_owned(),
            },
            ["caffeine", rest @ ..] => {
                let caffeine = &self.services.caffeine;
                match rest {
                    ["on"] => caffeine.set(true),
                    ["off"] => caffeine.set(false),
                    [] => caffeine.toggle(),
                    _ => {}
                }
                if *caffeine.on.get() { "on" } else { "off" }.to_owned()
            }
            ["dnd"] => {
                let on = !*self.services.notifications.dnd.get();
                self.services.notifications.dnd.set(on);
                if on { "on" } else { "off" }.to_owned()
            }
            ["rofi-list"] => crate::launcher::rofi::list(),
            ["rofi-launch", line] => {
                if let Ok(line) = line.parse() {
                    crate::launcher::rofi::launch(line);
                }
                String::new()
            }
            ["restart"] => {
                crate::restart(&self.app);
                String::new()
            }
            ["reload"] => {
                let next = config::load();
                self.bar.apply(&next.bar);
                for popup in self.popups.values() {
                    popup.set_bar(&next.bar);
                }
                self.config.borrow_mut().bar = next.bar;
                String::new()
            }
            _ => format!("unknown command: {command}"),
        }
    }

    fn power(&self, action: &str) {
        self.close_all();
        match action {
            "lock" => self.lock.start(),
            "suspend" => exec::spawn("systemctl", &["suspend"]),
            "logout" => exec::spawn("niri", &["msg", "action", "quit", "--skip-confirmation"]),
            "reboot" => exec::spawn("systemctl", &["reboot"]),
            "poweroff" => exec::spawn("systemctl", &["poweroff"]),
            _ => {}
        }
    }

    fn open_settings(&self, page: Option<&str>) {
        let existing = self.settings.borrow().clone();
        let settings = match existing {
            Some(s) => s,
            None => {
                let popups: Vec<Rc<Popup>> = self.popups.values().cloned().collect();
                let current = self.config.clone();
                let app = self.app.clone();
                let bar = self.bar.clone();
                let opened = self.config.borrow().desktop.widgets.clone();
                let apply: Rc<dyn Fn(config::Config)> = Rc::new(move |mut next: config::Config| {
                    // the desktop places and puts away its widgets by itself;
                    // keep what it did unless the settings changed the list
                    if next.desktop.widgets == opened {
                        next.desktop.widgets = current.borrow().desktop.widgets.clone();
                    }
                    // the settings never change these; the dock keeps them
                    // current while the window is open
                    next.dock.pinned = current.borrow().dock.pinned.clone();
                    next.dock.recent = current.borrow().dock.recent.clone();
                    if let Err(err) = config::save(&next) {
                        eprintln!("octopus: cannot save settings: {err}");
                    }
                    if current.borrow().restart_for(&next) {
                        *current.borrow_mut() = next;
                        crate::restart(&app);
                        return;
                    }
                    crate::services::lyrics::set_offset(next.media.lyrics_offset_ms);
                    crate::services::wallpaper::set(&next.wallpaper);
                    bar.apply(&next.bar);
                    for popup in &popups {
                        popup.set_bar(&next.bar);
                    }
                    *current.borrow_mut() = next;
                });
                let s = Settings::new(
                    &self.app,
                    &self.services,
                    self.config.borrow().clone(),
                    apply,
                );
                *self.settings.borrow_mut() = Some(s.clone());
                let slot = self.settings.clone();
                s.window.connect_close_request(move |_| {
                    slot.borrow_mut().take();
                    crate::memory::release_soon();
                    glib::Propagation::Proceed
                });
                s
            }
        };
        if let Some(page) = page {
            settings.show_page(page);
        }
        settings.present();
    }

    fn show_volume(&self) {
        if let Some(d) = self.services.audio.state.get().sink() {
            self.osd.show(icons::volume(d.volume, d.muted), d.volume);
        }
    }
}

fn alias(name: &str) -> &str {
    match name {
        "cc" | "control-center" | "controlcenter" => "control-center",
        "sound" | "volume" => "audio",
        "bt" => "bluetooth",
        "network" => "wifi",
        other => other,
    }
}

/// Calls `f` now and at the start of every minute.
pub fn every_minute(f: impl Fn(chrono::DateTime<chrono::Local>) + 'static) {
    let f = Rc::new(f);
    f(chrono::Local::now());
    let seconds = chrono::Timelike::second(&chrono::Local::now());
    glib::timeout_add_local_once(Duration::from_secs(60 - seconds as u64), move || {
        f(chrono::Local::now());
        glib::timeout_add_local(Duration::from_secs(60), move || {
            f(chrono::Local::now());
            glib::ControlFlow::Continue
        });
    });
}

/// Like `every_minute`, but stops once `owner` is gone.
pub fn every_minute_for(
    owner: &impl IsA<gtk::Widget>,
    f: impl Fn(chrono::DateTime<chrono::Local>) + 'static,
) {
    let owner = crate::store::Owner::new(owner);
    f(chrono::Local::now());
    let seconds = chrono::Timelike::second(&chrono::Local::now());
    glib::timeout_add_local_once(Duration::from_secs(60 - seconds as u64), move || {
        if owner.gone() {
            return;
        }
        f(chrono::Local::now());
        glib::timeout_add_local(Duration::from_secs(60), move || {
            if owner.gone() {
                return glib::ControlFlow::Break;
            }
            f(chrono::Local::now());
            glib::ControlFlow::Continue
        });
    });
}
