//! The bar's look from octopus.toml [bar], as CSS laid over the built-in
//! stylesheet: the column's color, corners, border, shadow and type, and
//! each module's color and size.

use crate::config::Bar;

/// Radius of the flush bar's inward corners.
pub const CONCAVE: u32 = 14;

const ROLES: [&str; 14] = [
    "surface",
    "surface_dim",
    "surface_bright",
    "surface_container_lowest",
    "surface_container_low",
    "surface_container",
    "surface_container_high",
    "surface_container_highest",
    "primary_container",
    "secondary_container",
    "tertiary_container",
    "primary",
    "outline",
    "outline_variant",
];

fn role(name: &str, fallback: &str) -> String {
    let name = if ROLES.contains(&name) || name == "transparent" { name } else { fallback };
    name.to_owned()
}

fn fill(bar: &Bar) -> String {
    let name = role(&bar.background, "surface_container");
    if name == "transparent" {
        return "transparent".into();
    }
    let opacity = if bar.opacity.is_finite() { bar.opacity.clamp(0.0, 1.0) } else { 1.0 };
    if opacity >= 0.999 {
        format!("@{name}")
    } else {
        format!("alpha(@{name}, {opacity:.2})")
    }
}

/// The flush bar: square against the screen's edge, with two inward corners
/// where it meets the top and the bottom, drawn with gradients.
fn flush(bar: &Bar, fill: &str) -> String {
    let (w, r) = (bar.width, CONCAVE);
    let (body, top, bottom, pad, top_at, bottom_at) = if bar.right() {
        ("right top", "0% 100%", "0% 0%", "padding-left", "0 0".to_owned(), "0 100%".to_owned())
    } else {
        ("left top", "100% 100%", "100% 0%", "padding-right", format!("{w}px 0"), format!("{w}px 100%"))
    };
    format!(
        "window.octopus-bar.flush .bar-root {{ {pad}: {r}px; background-color: transparent; \
background-image: linear-gradient({fill}, {fill}), \
radial-gradient(circle at {top}, transparent {inner}px, {fill} {r}px), \
radial-gradient(circle at {bottom}, transparent {inner}px, {fill} {r}px); \
background-size: {w}px 100%, {r}px {r}px, {r}px {r}px; \
background-position: {body}, {top_at}, {bottom_at}; background-repeat: no-repeat; }}\n\
window.octopus-bar.flush .bar-body {{ background: none; border-radius: 0; border: none; box-shadow: none; }}\n",
        inner = r as f64 - 0.5,
    )
}

/// Islands: each zone on its own card. One that hangs from the edge is
/// square there, and a concave corner above and below joins it to the edge.
fn islands(bar: &Bar, fill: &str, border: &str, shadow: &str) -> String {
    let r = CONCAVE;
    let (edge, top, bottom) = if bar.right() { ("right", "0% 0%", "0% 100%") } else { ("left", "100% 0%", "100% 100%") };
    format!(
        "window.octopus-bar.islands .bar-body {{ background: none; border: none; box-shadow: none; padding: 0; border-radius: 0; }}\n\
window.octopus-bar .bar-island {{ background: {fill}; border-radius: {radius}px; padding: {pad}px 0; {border} {shadow} }}\n\
window.octopus-bar .bar-island.attached {{ border-top-{edge}-radius: 0; border-bottom-{edge}-radius: 0; border-{edge}: none; box-shadow: none; }}\n\
window.octopus-bar .bar-concave.top {{ background-image: radial-gradient(circle at {top}, transparent {inner}px, {fill} {r}px); }}\n\
window.octopus-bar .bar-concave.bottom {{ background-image: radial-gradient(circle at {bottom}, transparent {inner}px, {fill} {r}px); }}\n",
        radius = bar.radius.min(40),
        pad = (bar.padding / 2).clamp(4, 16),
        inner = r as f64 - 0.5,
    )
}

pub fn css(bar: &Bar) -> String {
    let fill = fill(bar);
    let icon = bar.icon_size.clamp(10, 32);
    let font = bar.font_size.clamp(8, 20);
    let family: String = bar.font.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).collect();
    let family = if family.trim().is_empty() { "Rubik".to_owned() } else { family };
    let border = if bar.border > 0 {
        format!("border: {}px solid @{};", bar.border.min(6), role(&bar.border_color, "outline_variant"))
    } else {
        "border: none;".to_owned()
    };
    let shadow = if bar.shadow { "box-shadow: 0 2px 8px alpha(black, 0.35);" } else { "box-shadow: none;" };
    let mut css = format!(
        "window.octopus-bar .bar-body {{ background: {fill}; border-radius: {radius}px; padding: {pad}px 0; {border} {shadow} }}\n\
window.octopus-bar, window.octopus-bar label {{ font-family: \"{family}\", sans-serif; }}\n\
window.octopus-bar .bar-value, window.octopus-bar .clock-half {{ font-size: {font}px; }}\n\
window.octopus-bar label.bar-icon {{ font-family: \"Material Symbols Rounded\"; font-size: {icon}px; }}\n\
window.octopus-bar .bar-module {{ margin: 0 {side}px; }}\n\
window.octopus-bar .bar-module.shaped, window.octopus-bar .bm-workspaces, window.octopus-bar .bm-battery {{ margin: 0; }}\n\
window.octopus-bar .bar-button {{ margin: 0 {button}px; }}\n\
window.octopus-bar .clock-half {{ min-width: {clock}px; }}\n",
        radius = bar.radius.min(40),
        pad = bar.padding.min(32),
        // what the column has around a 32px module, like the old waybar layout
        side = ((bar.width as i32 - 32) / 2).clamp(2, 8),
        button = ((bar.width as i32 - 32) / 2).clamp(0, 6),
        clock = (bar.width as i32 - 8).clamp(24, 32),
    );
    if bar.style == "flush" {
        css.push_str(&flush(bar, &fill));
    }
    if bar.style == "islands" {
        css.push_str(&islands(bar, &fill, &border, shadow));
    }
    for id in bar.placed() {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            continue;
        }
        let m = bar.module(id);
        let scale = m.scale.clamp(0.7, 1.5);
        let selector = format!("window.octopus-bar .bm-{id}");
        if (scale - 1.0).abs() > 0.01 {
            css.push_str(&format!(
                "{selector} label.bar-icon {{ font-size: {:.0}px; }}\n{selector} .bar-value, {selector} .clock-half {{ font-size: {:.0}px; }}\n",
                icon as f64 * scale,
                font as f64 * scale,
            ));
        }
        let known = crate::bar::modules::COLORS.iter().any(|(c, _)| *c == m.color);
        if !m.color.is_empty() && known {
            css.push_str(&format!(
                "{selector} label, {selector} .bar-icon {{ color: @{}; }}\n{selector} .ws.active {{ background-color: @{}; }}\n",
                m.color, m.color
            ));
        }
    }
    css
}
