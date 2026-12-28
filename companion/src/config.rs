//! octopus.toml: what can be changed without touching code, with defaults for everything missing.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::exec;

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Config {
    /// "auto" follows LANG; "pt" or "en".
    pub language: String,
    pub look: Look,
    pub bar: Bar,
    pub dash: Dash,
    pub weather: Weather,
    pub calendar: CalendarConfig,
    pub brightness: Brightness,
    pub notifications: Notifications,
    pub media: Media,
    pub lock: Lock,
    pub dock: Dock,
    pub desktop: Desktop,
    pub control_center: ControlCenter,
    pub reminders: RemindersConfig,
    pub wallpaper: Wallpaper,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            look: Look::default(),
            bar: Bar::default(),
            dash: Dash::default(),
            weather: Weather::default(),
            calendar: CalendarConfig::default(),
            brightness: Brightness::default(),
            notifications: Notifications::default(),
            media: Media::default(),
            lock: Lock::default(),
            dock: Dock::default(),
            desktop: Desktop::default(),
            control_center: ControlCenter::default(),
            reminders: RemindersConfig::default(),
            wallpaper: Wallpaper::default(),
        }
    }
}

impl Config {
    /// Whether going from `self` to `next` needs the daemon to start over:
    /// everything but the bar, the colors and the lyrics' timing is read once.
    pub fn restart_for(&self, next: &Config) -> bool {
        let mut a = self.clone();
        let mut b = next.clone();
        for c in [&mut a, &mut b] {
            c.bar = Bar::default();
            c.look = Look::default();
            c.media.lyrics_offset_ms = 0;
            c.dock.pinned.clear();
            c.dock.recent.clear();
            c.reminders = RemindersConfig::default();
            c.wallpaper = Wallpaper::default();
        }
        a != b
    }
}

/// How awww puts a wallpaper on, and whether octopus changes it by itself.
/// Every field is one of `awww img`'s options.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Wallpaper {
    /// Where the wallpapers are; empty uses Matuwall's folder.
    pub folder: String,
    /// simple, fade, left, right, top, bottom, wipe, wave, grow, center,
    /// any, outer, random or none.
    pub transition: String,
    /// Seconds; ignored by "simple".
    pub duration: f64,
    pub fps: u32,
    /// How much each frame moves towards the new image, 1 to 255.
    pub step: u32,
    /// Degrees, for wipe and wave.
    pub angle: u32,
    /// Where grow and outer start: "center", "top-left"… or "x,y".
    pub position: String,
    pub bezier: String,
    /// The waves' width and height, "20,20".
    pub wave: String,
    pub invert_y: bool,
    /// crop, fit, stretch or no.
    pub resize: String,
    /// The part kept when cropping: "center", "top", "bottom-right"…
    pub gravity: String,
    /// What fills around a picture that does not cover the screen, rrggbb.
    pub fill: String,
    /// Nearest, Bilinear, CatmullRom, Mitchell or Lanczos3.
    pub filter: String,
    /// Minutes between changes; 0 never changes by itself.
    pub rotate: u32,
    pub shuffle: bool,
    /// The palette follows each new wallpaper.
    pub recolor: bool,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Self {
            folder: String::new(),
            transition: "grow".into(),
            duration: 0.8,
            fps: 60,
            step: 90,
            angle: 45,
            position: "center".into(),
            bezier: ".54,0,.34,.99".into(),
            wave: "20,20".into(),
            invert_y: false,
            resize: "crop".into(),
            gravity: "center".into(),
            fill: "000000".into(),
            filter: "Lanczos3".into(),
            rotate: 0,
            shuffle: true,
            recolor: true,
        }
    }
}

/// The colors matugen makes from the wallpaper.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Look {
    /// matugen's scheme, without the "scheme-": "tonal-spot", "expressive",
    /// "vibrant", "fidelity", "content", "neutral", "monochrome",
    /// "rainbow", "fruit-salad".
    pub scheme: String,
    /// -1 (softer) to 1 (stronger).
    pub contrast: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            scheme: "tonal-spot".into(),
            contrast: 0.0,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Bar {
    /// The screen edge it sits on: "left" or "right".
    pub position: String,
    pub width: u32,
    /// Pixels between modules.
    pub spacing: u32,
    /// The layer it sits on: "top", "overlay" (over fullscreen windows too)
    /// or "bottom" (under floating windows).
    pub layer: String,
    /// Whether windows keep out of its way.
    pub exclusive: bool,
    /// Gaps to the screen's edges when floating, in pixels.
    pub margin_top: u32,
    pub margin_bottom: u32,
    pub margin_edge: u32,
    pub top: Vec<String>,
    pub center: Vec<String>,
    pub bottom: Vec<String>,
    /// "floating" (a rounded column with gaps) or "flush" (against the
    /// screen's edge, with concave corners).
    pub style: String,
    /// Panels open joined to the bar, with concave corners where they
    /// meet it.
    pub attached_panels: bool,
    /// How each module looks and acts, by module name.
    pub modules: BTreeMap<String, Module>,
    /// Modules made in the editor; placed by their id ("user-1"…).
    pub custom: Vec<Custom>,
    /// "full" takes the whole height; "fit" is an island as tall as its modules.
    pub length: String,
    /// Corner radius of the floating column.
    pub radius: u32,
    /// Room above the first module and under the last.
    pub padding: u32,
    /// A matugen color name for the column, or "transparent".
    pub background: String,
    /// 0 (see-through) to 1.
    pub opacity: f64,
    pub border: u32,
    pub border_color: String,
    pub shadow: bool,
    pub icon_size: u32,
    pub font_size: u32,
    pub font: String,
    /// Slides away until the pointer touches the screen's edge.
    pub autohide: bool,
    /// The pointer turns into the clicking hand over the modules.
    pub hover: bool,
    pub tooltips: bool,
    pub animations: bool,
    /// The wheel over the workspaces moves between them.
    pub scroll_workspaces: bool,
}

/// A module made in the editor: an icon, and optionally a command whose
/// output shows under it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Custom {
    pub id: String,
    pub name: String,
    /// A Material Symbols name.
    pub icon: String,
    /// Runs every `interval` seconds; its output is the value. Empty shows
    /// only the icon.
    pub exec: String,
    pub interval: u32,
    /// Runs on a click.
    pub click: String,
    pub right_click: String,
    pub scroll_up: String,
    pub scroll_down: String,
}

impl Default for Custom {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: "meu módulo".into(),
            icon: "star".into(),
            exec: String::new(),
            interval: 30,
            click: String::new(),
            right_click: String::new(),
            scroll_up: String::new(),
            scroll_down: String::new(),
        }
    }
}

impl Default for Bar {
    fn default() -> Self {
        Self {
            position: "left".into(),
            width: 52,
            spacing: 4,
            layer: "top".into(),
            exclusive: true,
            margin_top: 8,
            margin_bottom: 8,
            margin_edge: 8,
            top: vec!["logo".into(), "workspaces".into()],
            center: vec!["clock".into()],
            bottom: vec!["tray".into(), "battery".into(), "controls".into()],
            style: "floating".into(),
            attached_panels: false,
            modules: BTreeMap::new(),
            custom: Vec::new(),
            length: "full".into(),
            radius: 18,
            padding: 8,
            background: "surface_container".into(),
            opacity: 1.0,
            border: 0,
            border_color: "outline_variant".into(),
            shadow: false,
            icon_size: 16,
            font_size: 11,
            font: "Rubik".into(),
            autohide: false,
            hover: true,
            tooltips: true,
            animations: true,
            scroll_workspaces: true,
        }
    }
}

impl Bar {
    pub fn right(&self) -> bool {
        self.position == "right"
    }

    /// The options of a module, or its defaults.
    pub fn module(&self, id: &str) -> Module {
        self.modules.get(id).cloned().unwrap_or_else(|| Module::default_for(id))
    }

    pub fn placed(&self) -> impl Iterator<Item = &String> {
        self.top.iter().chain(&self.center).chain(&self.bottom)
    }

    pub fn custom(&self, id: &str) -> Option<&Custom> {
        self.custom.iter().find(|c| c.id == id)
    }

    /// A fresh id for a module made in the editor.
    pub fn next_custom_id(&self) -> String {
        let n = (1..).find(|n| self.custom(&format!("user-{n}")).is_none()).unwrap_or(1);
        format!("user-{n}")
    }
}

/// One module's options; each module reads the ones that make sense for it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Module {
    /// "none", "tonal", "primary" or "surface".
    pub background: String,
    /// "round", "soft" or "square", an M3 shape ("cookie9", "flower"…),
    /// and for the clock also "bun".
    pub shape: String,
    /// Module-specific: the logo's glyph, the clock's "24h"/"12h", the
    /// workspaces' "dots"/"numbers", the controls' "drawer"/"open".
    pub variant: String,
    /// Shows the value under the icon (battery, cpu, memory…).
    pub text: bool,
    /// What a click does, for the logo: "launcher", "spotlight" or "dash".
    pub action: String,
    /// The controls' buttons, in order.
    pub items: Vec<String>,
    /// The glyph's color: "" keeps the module's own, or "primary",
    /// "secondary", "tertiary", "error", "on_surface", "on_surface_variant".
    pub color: String,
    /// How big the module is drawn, 0.7 to 1.5.
    pub scale: f64,
    /// The control group's drawer slides, whatever the bar's animations say.
    pub motion: bool,
    /// The clock's date: "" (none), "day", "weekday" or "full".
    pub date: String,
    /// Resting the pointer on the module does what a click does.
    pub hover: bool,
}

impl Default for Module {
    fn default() -> Self {
        Self {
            background: "none".into(),
            shape: "soft".into(),
            variant: String::new(),
            text: false,
            action: String::new(),
            items: Vec::new(),
            color: String::new(),
            scale: 1.0,
            motion: true,
            date: String::new(),
            hover: false,
        }
    }
}

impl Module {
    pub fn default_for(id: &str) -> Self {
        let base = Self::default();
        match id {
            "logo" => Self { variant: "auto".into(), action: "launcher".into(), ..base },
            "workspaces" => Self { variant: "dots".into(), ..base },
            "clock" => Self { background: "primary".into(), shape: "bun".into(), variant: "24h".into(), ..base },
            "battery" => Self { text: true, ..base },
            "controls" => Self {
                variant: "drawer".into(),
                items: ["control-center", "network", "bluetooth", "volume", "power"].map(String::from).to_vec(),
                ..base
            },
            "cpu" | "memory" | "temperature" | "netspeed" | "uptime" | "keyboard" => Self { text: true, ..base },
            _ => base,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Dash {
    /// The tab it opens on: "overview", "media", "weather" or "wallpapers".
    pub page: String,
}

impl Default for Dash {
    fn default() -> Self {
        Self { page: "overview".into() }
    }
}

/// Alarms and reminders, run by the shell; off, nothing rings.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct RemindersConfig {
    pub enabled: bool,
    /// Minutes a snooze waits.
    pub snooze: u32,
}

impl Default for RemindersConfig {
    fn default() -> Self {
        Self { enabled: true, snooze: 10 }
    }
}

/// What the control center shows, and in what order.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct ControlCenter {
    /// "header", "tiles", "sliders", "media", "notifications".
    pub sections: Vec<String>,
    /// "wifi", "bluetooth", "mic", "theme", "caffeine", "dnd".
    pub tiles: Vec<String>,
    /// "volume", "mic", "brightness", "keyboard".
    pub sliders: Vec<String>,
    pub date: bool,
    pub weather: bool,
    /// The gear that opens the settings, beside power.
    pub settings: bool,
    pub power: bool,
    /// The bars dancing behind the player.
    pub visualizer: bool,
}

impl Default for ControlCenter {
    fn default() -> Self {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect();
        Self {
            sections: list(&["header", "tiles", "sliders", "media", "notifications"]),
            tiles: list(&["wifi", "bluetooth", "mic", "theme"]),
            sliders: list(&["volume", "mic", "brightness", "keyboard"]),
            date: true,
            weather: true,
            settings: true,
            power: true,
            visualizer: true,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Lock {
    /// The line being sung, under the clock.
    pub lyrics: bool,
}

impl Default for Lock {
    fn default() -> Self {
        Self { lyrics: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Dock {
    pub enabled: bool,
    /// "fixed" keeps its space, "autohide" shows on the screen's bottom edge,
    /// "smart" hides only while a window would sit under it.
    pub mode: String,
    /// Desktop ids, in order.
    pub pinned: Vec<String>,
    /// Icon size in pixels.
    pub size: u32,
    /// Icons swell under the pointer, after Velatura's dock.
    pub magnify: bool,
    /// "dot" is one dot under a running app; "dots" is one per window.
    pub indicator: String,
    /// An icon hops while its app opens.
    pub bounce: bool,
    /// The trash at the end of the dock; files dropped on it go to it.
    pub trash: bool,
    /// A stack with the newest downloads, before the trash.
    pub downloads: bool,
    /// The last apps closed that aren't pinned, after a divider; 0 hides them.
    pub recents: u32,
    /// Apps closed lately, newest first; kept by the dock.
    pub recent: Vec<String>,
}

impl Default for Dock {
    fn default() -> Self {
        Self {
            enabled: false,
            mode: "smart".into(),
            pinned: Vec::new(),
            size: 44,
            magnify: true,
            indicator: "dot".into(),
            bounce: true,
            trash: true,
            downloads: true,
            recents: 3,
            recent: Vec::new(),
        }
    }
}

/// Widgets on the desktop, under the windows.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Desktop {
    pub enabled: bool,
    /// "weather", "contributions", "clock", "media", "calendar". Placed and
    /// put away from the desktop's "arrange widgets"; where they sit is kept
    /// in ~/.local/state/octopus.
    pub widgets: Vec<String>,
    /// The github user whose contributions to show; empty hides that widget.
    pub github: String,
    /// "github" for the profile's greens, "theme" for the wallpaper's color.
    pub contributions_colors: String,
    /// The cards' color: "surface", "tonal", "primary" or "none".
    pub card: String,
    pub corners: u32,
    /// A grid the widgets snap to while arranging, in pixels; 0 is free.
    pub snap: u32,
    /// Each widget steps aside while a window is over it.
    pub hide_under_windows: bool,
    pub clock: DeskClock,
    pub weather: DeskWeather,
    pub agenda: DeskAgenda,
    pub system: DeskSystem,
    pub battery: DeskBattery,
    pub note: DeskNote,
    pub photo: DeskPhoto,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            enabled: true,
            widgets: vec!["weather".into(), "contributions".into()],
            github: String::new(),
            contributions_colors: "github".into(),
            card: "surface".into(),
            corners: 32,
            snap: 0,
            hide_under_windows: true,
            clock: DeskClock::default(),
            weather: DeskWeather::default(),
            agenda: DeskAgenda::default(),
            system: DeskSystem::default(),
            battery: DeskBattery::default(),
            note: DeskNote::default(),
            photo: DeskPhoto::default(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskClock {
    /// "analog" or "digital".
    pub face: String,
    pub seconds: bool,
    /// 12 or 24, for the digital face.
    pub hours: u32,
}

impl Default for DeskClock {
    fn default() -> Self {
        Self { face: "analog".into(), seconds: true, hours: 24 }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskWeather {
    /// The next days under now, 0 to 6.
    pub days: u32,
    /// Feels like and the place, beside the cookie.
    pub details: bool,
}

impl Default for DeskWeather {
    fn default() -> Self {
        Self { days: 4, details: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskAgenda {
    pub count: u32,
}

impl Default for DeskAgenda {
    fn default() -> Self {
        Self { count: 6 }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskSystem {
    /// "cpu", "memory", "disk".
    pub meters: Vec<String>,
}

impl Default for DeskSystem {
    fn default() -> Self {
        Self { meters: vec!["cpu".into(), "memory".into(), "disk".into()] }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskBattery {
    /// How long until full or empty.
    pub time: bool,
}

impl Default for DeskBattery {
    fn default() -> Self {
        Self { time: true }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskNote {
    pub size: u32,
}

impl Default for DeskNote {
    fn default() -> Self {
        Self { size: 15 }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct DeskPhoto {
    /// "cover" crops to fill the card, "contain" shows it whole.
    pub fit: String,
    /// Minutes between pictures from the same folder; 0 keeps one.
    pub shuffle: u32,
}

impl Default for DeskPhoto {
    fn default() -> Self {
        Self { fit: "cover".into(), shuffle: 0 }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Weather {
    /// Empty locates by IP.
    pub place: String,
    /// "celsius" or "fahrenheit".
    pub unit: String,
}

impl Default for Weather {
    fn default() -> Self {
        Self {
            place: String::new(),
            unit: "celsius".into(),
        }
    }
}

/// Calendars to show, by their iCal address: Google Calendar's "secret
/// address in iCal format" (Settings → the calendar → Integrate calendar),
/// or any other .ics link.
#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
#[serde(default)]
pub struct CalendarConfig {
    pub urls: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default, PartialEq)]
#[serde(default)]
pub struct Brightness {
    /// Empty picks the first backlight / the first `*kbd_backlight` LED.
    pub screen: String,
    pub keyboard: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Notifications {
    pub timeout_ms: u32,
    pub max_popups: usize,
    /// "top-right", "top-left", "bottom-right" or "bottom-left".
    pub position: String,
}

impl Default for Notifications {
    fn default() -> Self {
        Self {
            timeout_ms: 5000,
            max_popups: 3,
            position: "top-right".into(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Media {
    /// Lyrics in the dash.
    pub lyrics: bool,
    /// Moves the lyrics earlier (positive) or later (negative).
    pub lyrics_offset_ms: i64,
}

impl Default for Media {
    fn default() -> Self {
        Self {
            lyrics: true,
            lyrics_offset_ms: 0,
        }
    }
}

fn path() -> std::path::PathBuf {
    exec::config_dir().join("octopus.toml")
}

pub fn load() -> Config {
    match std::fs::read_to_string(path()) {
        Ok(text) => toml::from_str(&text).unwrap_or_else(|err| {
            eprintln!("octopus: {}: {err}", path().display());
            Config::default()
        }),
        Err(_) => Config::default(),
    }
}

pub fn save(config: &Config) -> std::io::Result<()> {
    let text = toml::to_string_pretty(config).map_err(std::io::Error::other)?;
    std::fs::write(
        path(),
        format!("# Octopus settings; `octopus settings` edits this file.\n\n{text}"),
    )
}

/// What theme.sh reads for matugen: the scheme and the contrast.
pub fn write_look(look: &Look) {
    let dir = std::env::var_os("XDG_STATE_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| gtk::glib::home_dir().join(".local/state"))
        .join("octopus");
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("scheme"), &look.scheme);
    let _ = std::fs::write(dir.join("contrast"), format!("{:.2}", look.contrast));
}
