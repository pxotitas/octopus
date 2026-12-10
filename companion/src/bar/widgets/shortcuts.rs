//! One glyph that opens something: notifications, the spotlight, niri's
//! overview and screenshot, files, reminders, clipboard, emoji, wallpapers,
//! settings, lock, power.

use std::rc::Rc;

use gtk::prelude::*;

use super::Ctx;
use crate::i18n::t;

pub fn build(id: &str, ctx: &Rc<Ctx>) -> gtk::Widget {
    let (glyph, tip, command) = match id {
        "notifications" => ("notifications", t("notificações"), "toggle control-center"),
        "clipboard" => ("content_paste", t("área de transferência"), "toggle clipboard"),
        "emoji" => ("mood", t("emoji"), "toggle emoji"),
        "wallpapers" => ("wallpaper", t("wallpapers"), "open wallpapers"),
        "settings" => ("settings", t("configurações"), "settings"),
        "lock" => ("lock", t("bloquear"), "lock"),
        "spotlight" => ("search", t("spotlight"), "toggle launcher"),
        "overview" => ("overview_key", t("visão geral"), "niri toggle-overview"),
        "screenshot" => ("screenshot_region", t("captura"), "niri screenshot"),
        "files" => ("folder", t("arquivos"), "files"),
        "reminders" => ("alarm", t("lembretes"), "reminders"),
        _ => ("power_settings_new", t("energia"), "toggle power"),
    };
    let button = super::icon(glyph);
    button.add_css_class("bar-button");
    if id == "power" {
        button.add_css_class("bar-danger");
    }
    ctx.tip(&button, tip);
    super::left(&button, ctx.command(command));
    if id == "screenshot" {
        super::right(&button, ctx.command("niri screenshot-screen"));
    }
    if id == "notifications" {
        let b = button.clone();
        ctx.services.notifications.list.subscribe_for(&button, move |list| {
            b.set_label(if list.is_empty() { "notifications" } else { "notifications_unread" });
        });
        let notifications = ctx.services.notifications.clone();
        super::right(&button, move || {
            let on = !*notifications.dnd.get();
            notifications.dnd.set(on);
        });
    }
    button.upcast()
}
