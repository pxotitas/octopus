//! The bar's look from octopus.toml [bar], as CSS laid over the built-in
//! stylesheet: the bar's color, corners, border, shadow and type, and each
//! module's color and size.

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

/// The corners on the bar's edge side, in css' names.
fn edge_corners(bar: &Bar) -> [&'static str; 2] {
    match bar.position.as_str() {
        "right" => ["top-right", "bottom-right"],
        _ => ["top-left", "bottom-left"],
    }
}

/// The flush bar is square against the edge; the concave corners at its
/// ends (or beside it, when it hangs from the edge) are fillets painted in
/// the bar's color.
fn flush(fill: &str) -> String {
    format!(
        "window.octopus-bar.flush .bar-body {{ border-radius: 0; border: none; box-shadow: none; }}\n\
window.octopus-bar fillet {{ color: {fill}; }}\n"
    )
}

/// A short flush bar hangs from the edge: square there, round elsewhere.
fn hanging(bar: &Bar) -> String {
    let [a, b] = edge_corners(bar);
    let edge = bar.position.as_str();
    format!(
        "window.octopus-bar.hanging .bar-body {{ border-{a}-radius: 0; border-{b}-radius: 0; border-{edge}: none; box-shadow: none; }}\n"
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
    let side = ((bar.width as i32 - 32) / 2).clamp(2, 8);
    let button = ((bar.width as i32 - 32) / 2).clamp(0, 6);
    let pad = bar.padding.min(32);
    let (body_pad, module_margin, button_margin) = (format!("{pad}px 0"), format!("0 {side}px"), format!("0 {button}px"));
    let mut css = format!(
        "window.octopus-bar .bar-body {{ background: {fill}; border-radius: {radius}px; padding: {body_pad}; {border} {shadow} }}\n\
window.octopus-bar, window.octopus-bar label {{ font-family: \"{family}\", sans-serif; }}\n\
window.octopus-bar .bar-value, window.octopus-bar .clock-half, window.octopus-bar .clock-date {{ font-size: {font}px; }}\n\
window.octopus-bar label.bar-icon {{ font-family: \"Material Symbols Rounded\"; font-size: {icon}px; }}\n\
window.octopus-bar .bar-module {{ margin: {module_margin}; }}\n\
window.octopus-bar .bar-module.shaped, window.octopus-bar .bm-workspaces, window.octopus-bar .bm-battery {{ margin: 0; }}\n\
window.octopus-bar .bar-button {{ margin: {button_margin}; }}\n",
        radius = bar.radius.min(40),
    );
    css.push_str(&format!(
        "window.octopus-bar .clock-half {{ min-width: {}px; }}\n",
        (bar.width as i32 - 8).clamp(24, 32)
    ));
    if bar.style == "flush" {
        css.push_str(&flush(&fill));
        if bar.length == "fit" {
            css.push_str(&hanging(bar));
        }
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
                "{selector} label.bar-icon {{ font-size: {:.0}px; }}\n{selector} .bar-value, {selector} .clock-half, {selector} .clock-date {{ font-size: {:.0}px; }}\n",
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
