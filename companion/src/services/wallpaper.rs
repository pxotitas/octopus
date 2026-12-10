//! The wallpaper: put on with awww as octopus.toml [wallpaper] says, the
//! palette made again from it, and changed by itself every so often when
//! asked to.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use gtk::glib;

use crate::config;
use crate::exec;

const KINDS: [&str; 6] = ["jpg", "jpeg", "png", "webp", "gif", "bmp"];

thread_local! {
    static CONFIG: RefCell<config::Wallpaper> = RefCell::new(config::Wallpaper::default());
    static ROTATION: RefCell<Option<glib::SourceId>> = const { RefCell::new(None) };
}

/// New settings: kept for the next change, and the rotation set again.
pub fn set(next: &config::Wallpaper) {
    let changed_rotation = CONFIG.with(|c| {
        let old = c.replace(next.clone());
        old.rotate != next.rotate || old.folder != next.folder
    });
    if changed_rotation || ROTATION.with(|r| r.borrow().is_none()) {
        rotate_every(next.rotate);
    }
}

fn rotate_every(minutes: u32) {
    ROTATION.with(|r| {
        if let Some(id) = r.borrow_mut().take() {
            id.remove();
        }
        if minutes == 0 {
            return;
        }
        let id = glib::timeout_add_seconds_local(minutes.saturating_mul(60), || {
            next();
            glib::ControlFlow::Continue
        });
        *r.borrow_mut() = Some(id);
    });
}

/// The folder the wallpapers are in: the settings', Matuwall's, or the
/// usual places.
pub fn folder() -> PathBuf {
    let home = glib::home_dir();
    let expand = |dir: &str| match dir.strip_prefix("~/") {
        Some(rest) => home.join(rest),
        None => PathBuf::from(dir),
    };
    let own = CONFIG.with(|c| c.borrow().folder.clone());
    if !own.trim().is_empty() {
        return expand(own.trim());
    }
    let matuwall = std::fs::read_to_string(home.join(".config/matuwall/config.toml"))
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once('=')?;
                (key.trim() == "directory").then(|| value.trim().trim_matches('"').to_owned())
            })
        });
    if let Some(dir) = matuwall {
        return expand(&dir);
    }
    ["Imagens/wallpapers", "Pictures/wallpapers", "Pictures", "Imagens"]
        .iter()
        .map(|p| home.join(p))
        .find(|p| p.is_dir())
        .unwrap_or(home)
}

/// Every picture in the folder, sorted.
pub fn list() -> Vec<String> {
    let mut files: Vec<String> = std::fs::read_dir(folder())
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| is_picture(p))
                .map(|p| p.to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

fn is_picture(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| KINDS.contains(&e.to_lowercase().as_str()))
}

/// What awww shows now, on the first output.
pub fn current() -> String {
    std::process::Command::new("awww")
        .arg("query")
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .find_map(|l| l.split("image: ").nth(1).map(|p| p.trim().to_owned()))
        })
        .unwrap_or_default()
}

/// `awww img`'s options for these settings.
pub fn args(c: &config::Wallpaper) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut put = |k: &str, v: String| {
        a.push(k.to_owned());
        a.push(v);
    };
    put("--transition-type", c.transition.clone());
    put("--transition-duration", format!("{:.2}", c.duration.clamp(0.1, 10.0)));
    put("--transition-fps", c.fps.clamp(1, 255).to_string());
    // simple counts on awww's own small step; none sets its own
    if !matches!(c.transition.as_str(), "simple" | "none") {
        put("--transition-step", c.step.clamp(1, 255).to_string());
    }
    put("--transition-angle", (c.angle % 360).to_string());
    if !c.position.trim().is_empty() {
        put("--transition-pos", c.position.trim().to_owned());
    }
    if !c.bezier.trim().is_empty() {
        put("--transition-bezier", c.bezier.trim().to_owned());
    }
    if !c.wave.trim().is_empty() {
        put("--transition-wave", c.wave.trim().to_owned());
    }
    put("--resize", c.resize.clone());
    if c.resize == "crop" {
        put("--crop-gravity", c.gravity.clone());
    }
    let fill: String = c.fill.trim_start_matches('#').chars().filter(char::is_ascii_hexdigit).collect();
    if fill.len() == 6 || fill.len() == 8 {
        put("--fill-color", fill);
    }
    put("--filter", c.filter.clone());
    if c.invert_y {
        a.push("--invert-y".into());
    }
    a
}

/// Puts `path` on with the saved settings.
pub fn apply(path: &str) {
    let c = CONFIG.with(|c| c.borrow().clone());
    apply_with(&c, path);
}

/// Puts `path` on with these settings, and colors the shell after it.
pub fn apply_with(c: &config::Wallpaper, path: &str) {
    // the path goes last, after "--", so a name starting with a dash is
    // still a file
    let script = if c.recolor {
        "for p; do :; done; awww img \"$@\" && exec \"$HOME/.config/octopus/scripts/theme.sh\" \"$p\""
    } else {
        "exec awww img \"$@\""
    };
    let mut argv: Vec<String> = vec!["-c".into(), script.into(), "sh".into()];
    argv.extend(args(c));
    argv.push("--".into());
    argv.push(path.to_owned());
    let refs: Vec<&str> = argv.iter().map(String::as_str).collect();
    exec::spawn("sh", &refs);
}

/// The next wallpaper in the folder: a random other one, or the one after.
pub fn next() {
    let files = list();
    if files.is_empty() {
        return;
    }
    let now = current();
    let shuffle = CONFIG.with(|c| c.borrow().shuffle);
    let here = files.iter().position(|f| *f == now);
    let pick = if shuffle && files.len() > 1 {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize ^ d.as_secs() as usize)
            .unwrap_or(0);
        let mut i = seed % files.len();
        if Some(i) == here {
            i = (i + 1) % files.len();
        }
        i
    } else {
        here.map_or(0, |h| (h + 1) % files.len())
    };
    apply(&files[pick]);
}
