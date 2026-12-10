//! The octopus logo in the theme's colors, written once per palette as an
//! SVG: a picture that never changes between palettes costs nothing to draw.

use std::collections::HashMap;
use std::path::PathBuf;

/// The logo as drawn: a cookie, and the octopus on it.
const LOGO_CONTAINER: &str = "#e9e78f";
const LOGO_INK: &str = "#1d1d00";

fn dir() -> PathBuf {
    crate::exec::cache_dir().join("art")
}

/// `@define-color name #hex;` lines from octopus' colors.css.
pub fn colors() -> HashMap<String, String> {
    let path = crate::exec::config_dir().join("colors.css");
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("@define-color ")?;
            let (name, value) = rest.split_once(' ')?;
            Some((name.to_owned(), value.trim().trim_end_matches(';').to_owned()))
        })
        .collect()
}

fn write(name: &str, text: &str) -> bool {
    let dir = dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(name);
    if std::fs::read_to_string(&path).ok().as_deref() == Some(text) {
        return false;
    }
    std::fs::write(path, text).is_ok()
}

/// logo.svg (the whole logo) and octopus.svg (only the octopus, in the
/// primary color), from the repo's logo. True when either changed.
pub fn logos() -> bool {
    let source = crate::exec::config_dir().join("assets/logo.svg");
    let Ok(svg) = std::fs::read_to_string(source) else { return false };
    let c = colors();
    let get = |name: &str, fallback: &str| c.get(name).cloned().unwrap_or_else(|| fallback.to_owned());
    let whole = svg
        .replace(LOGO_CONTAINER, &get("primary_container", LOGO_CONTAINER))
        .replace(LOGO_INK, &get("on_primary_container", LOGO_INK));
    let alone: String = svg
        .lines()
        .filter(|l| !(l.contains("<path fill=\"") && l.contains(LOGO_CONTAINER)))
        .collect::<Vec<_>>()
        .join("\n")
        .replace(LOGO_INK, &get("primary", LOGO_INK))
        .replace(LOGO_CONTAINER, &get("surface_container", LOGO_CONTAINER));
    let a = write("logo.svg", &whole);
    let b = write("octopus.svg", &alone);
    let c = distros(&get("primary", LOGO_INK));
    a || b || c
}

/// The distro logos (simple-icons, one path each) in the primary color,
/// as distro-<name>.svg.
fn distros(ink: &str) -> bool {
    let source = crate::exec::config_dir().join("assets/distros");
    let Ok(entries) = std::fs::read_dir(source) else { return false };
    let mut changed = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".svg") {
            continue;
        }
        let Ok(svg) = std::fs::read_to_string(entry.path()) else { continue };
        changed |= write(&format!("distro-{name}"), &svg.replace(LOGO_INK, ink));
    }
    changed
}

/// The distro this runs on, from os-release: its ID, or the first of
/// ID_LIKE we have a logo for.
pub fn this_distro() -> &'static str {
    static DISTRO: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();
    DISTRO.get_or_init(read_distro)
}

fn read_distro() -> &'static str {
    let text = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim_matches('"').to_lowercase())
            .unwrap_or_default()
    };
    let id = field("ID");
    let like = field("ID_LIKE");
    std::iter::once(id.as_str())
        .chain(like.split_whitespace())
        .find_map(crate::bar::modules::distro_logo)
        .unwrap_or("linux")
}

/// A picture from `art/`, falling back to the repo's logo.
pub fn picture(file: &str) -> PathBuf {
    let path = dir().join(file);
    if path.exists() {
        return path;
    }
    let assets = crate::exec::config_dir().join("assets");
    match file.strip_prefix("distro-") {
        Some(name) => assets.join("distros").join(name),
        None => assets.join("logo.svg"),
    }
}
