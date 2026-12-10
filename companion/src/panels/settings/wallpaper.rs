//! área de trabalho › wallpaper: the picture on now, every option awww's
//! `img` has (the transition, how it fits the screen), and changing it by
//! itself every so often.

use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use super::rows::*;
use super::Ctx;
use crate::config::Wallpaper;
use crate::i18n::t;
use crate::services::wallpaper;

const TRANSITIONS: [(&str, &str); 14] = [
    ("grow", "crescer"),
    ("outer", "encolher"),
    ("center", "do centro"),
    ("any", "de um ponto qualquer"),
    ("wipe", "varrer"),
    ("wave", "onda"),
    ("fade", "esmaecer"),
    ("simple", "simples"),
    ("left", "da esquerda"),
    ("right", "da direita"),
    ("top", "de cima"),
    ("bottom", "de baixo"),
    ("random", "uma diferente a cada vez"),
    ("none", "nenhuma"),
];

const POSITIONS: [(&str, &str); 9] = [
    ("center", "centro"),
    ("top", "em cima"),
    ("bottom", "embaixo"),
    ("left", "esquerda"),
    ("right", "direita"),
    ("top-left", "canto de cima, à esquerda"),
    ("top-right", "canto de cima, à direita"),
    ("bottom-left", "canto de baixo, à esquerda"),
    ("bottom-right", "canto de baixo, à direita"),
];

const ROTATIONS: [(&str, &str); 7] = [
    ("0", "nunca"),
    ("5", "a cada 5 minutos"),
    ("15", "a cada 15 minutos"),
    ("30", "a cada 30 minutos"),
    ("60", "a cada hora"),
    ("180", "a cada 3 horas"),
    ("1440", "uma vez por dia"),
];

const CURVES: [(&str, &str); 4] = [
    (".54,0,.34,.99", "padrão do awww"),
    ("0.2,0,0,1", "m3 enfatizada"),
    ("0.4,0,0.2,1", "m3 padrão"),
    ("0,0,1,1", "linear"),
];

pub fn build(ctx: &Rc<Ctx>) -> gtk::Widget {
    let column = page(t("wallpaper"), t("a imagem embaixo de tudo, como ela entra e quando ela muda"));
    let w = ctx.get().wallpaper.clone();
    let edit = |set: fn(&mut Wallpaper, String)| {
        let c = ctx.clone();
        move |v: &str| {
            let v = v.to_owned();
            c.edit(|cfg| set(&mut cfg.wallpaper, v));
        }
    };

    column.append(&now_showing(ctx));

    // the transition
    let transition = dropdown(&TRANSITIONS, &w.transition, edit(|w, v| w.transition = v));
    let c = ctx.clone();
    let duration = slider(0.2, 5.0, 0.1, w.duration, |v| format!("{v:.1}s"), move |v| c.edit(|cfg| cfg.wallpaper.duration = v));
    let c = ctx.clone();
    let fps = choices(
        &[("30", "30"), ("60", "60"), ("120", "120"), ("144", "144")],
        &w.fps.to_string(),
        move |v| c.edit(|cfg| cfg.wallpaper.fps = v.parse().unwrap_or(60)),
    );
    let c = ctx.clone();
    let step = slider(1.0, 255.0, 1.0, w.step as f64, |v| format!("{v:.0}"), move |v| c.edit(|cfg| cfg.wallpaper.step = v as u32));
    let c = ctx.clone();
    let angle = slider(0.0, 359.0, 1.0, w.angle as f64, |v| format!("{v:.0}°"), move |v| c.edit(|cfg| cfg.wallpaper.angle = v as u32));
    let position = dropdown(&POSITIONS, &w.position, edit(|w, v| w.position = v));
    let curve = dropdown(&CURVES, &w.bezier, edit(|w, v| w.bezier = v));
    let wave = entry(&w.wave, "20,20", {
        let c = ctx.clone();
        move |text| c.edit(|cfg| cfg.wallpaper.wave = text)
    });
    let c = ctx.clone();
    let invert = switch(w.invert_y, move |on| c.edit(|cfg| cfg.wallpaper.invert_y = on));

    let angle_row = stacked("rotate_right", t("ângulo"), t("de onde vem a varrida e a onda: 0 é da direita, 90 de cima"), &angle);
    let position_row = stacked("my_location", t("de onde nasce"), t("o círculo de crescer e encolher"), &position);
    let wave_row = stacked("waves", t("tamanho das ondas"), t("largura e altura, separadas por vírgula"), &wave);
    let shown = {
        let (angle_row, position_row, wave_row) = (angle_row.downgrade(), position_row.downgrade(), wave_row.downgrade());
        let c = Rc::downgrade(ctx);
        move || {
            let Some(c) = c.upgrade() else { return };
            let kind = c.get().wallpaper.transition.clone();
            if let Some(r) = angle_row.upgrade() {
                r.set_visible(matches!(kind.as_str(), "wipe" | "wave" | "random"));
            }
            if let Some(r) = position_row.upgrade() {
                r.set_visible(matches!(kind.as_str(), "grow" | "outer" | "random"));
            }
            if let Some(r) = wave_row.upgrade() {
                r.set_visible(matches!(kind.as_str(), "wave" | "random"));
            }
        }
    };
    shown();
    ctx.listen(shown);

    column.append(&label(t("transição")));
    column.append(&group(&[
        &stacked("animation", t("tipo"), t("como a imagem nova entra"), &transition),
        &stacked("timer", t("duração"), t("não vale pra simples"), &duration),
        &angle_row,
        &position_row,
        &wave_row,
        &stacked("show_chart", t("curva"), t("o ritmo do esmaecer"), &curve),
        &stacked("speed", t("quadros por segundo"), t("não adianta passar do que a tela mostra"), &fps),
        &stacked("trending_flat", t("passo"), t("quanto cada quadro anda; 255 troca de uma vez"), &step),
        &inline("swap_vert", t("inverter o y"), t("a posição conta de cima em vez de baixo"), &invert),
    ]));

    // how it covers the screen
    let c = ctx.clone();
    let resize = choices(
        &[("crop", "cortar"), ("fit", "caber"), ("stretch", "esticar"), ("no", "tamanho real")],
        &w.resize,
        move |v| c.edit(|cfg| cfg.wallpaper.resize = v.into()),
    );
    let gravity = dropdown(&POSITIONS, &w.gravity, edit(|w, v| w.gravity = v));
    let c = ctx.clone();
    let filter = choices(
        &[("Lanczos3", "lanczos"), ("Mitchell", "mitchell"), ("CatmullRom", "catmull-rom"), ("Bilinear", "bilinear"), ("Nearest", "pixel art")],
        &w.filter,
        move |v| c.edit(|cfg| cfg.wallpaper.filter = v.into()),
    );
    let fill = entry(&w.fill, "000000", {
        let c = ctx.clone();
        move |text| c.edit(|cfg| cfg.wallpaper.fill = text)
    });
    column.append(&label(t("na tela")));
    column.append(&group(&[
        &stacked("crop", t("encaixe"), t("cortar cobre a tela toda; caber mostra a imagem inteira"), &resize),
        &stacked("filter_center_focus", t("o que fica ao cortar"), "", &gravity),
        &stacked("format_color_fill", t("cor em volta"), t("quando a imagem não cobre a tela, em hexadecimal"), &fill),
        &stacked("blur_linear", t("filtro"), t("como ela é redimensionada; pixel art só pra pixel art"), &filter),
    ]));

    // changing by itself
    let c = ctx.clone();
    let rotate = dropdown(&ROTATIONS, &w.rotate.to_string(), move |v| c.edit(|cfg| cfg.wallpaper.rotate = v.parse().unwrap_or(0)));
    let c = ctx.clone();
    let shuffle = switch(w.shuffle, move |on| c.edit(|cfg| cfg.wallpaper.shuffle = on));
    let c = ctx.clone();
    let recolor = switch(w.recolor, move |on| c.edit(|cfg| cfg.wallpaper.recolor = on));
    let folder = entry(&w.folder, t("a pasta do matuwall"), {
        let c = ctx.clone();
        move |text| c.edit(|cfg| cfg.wallpaper.folder = text)
    });
    column.append(&label(t("de onde e quando")));
    column.append(&group(&[
        &stacked("folder", t("pasta"), t("vazio usa a mesma do matuwall"), &folder),
        &stacked("autorenew", t("trocar sozinho"), "", &rotate),
        &inline("shuffle", t("em ordem aleatória"), t("desligado, vai na ordem dos nomes"), &shuffle),
        &inline("palette", t("cores do wallpaper"), t("o shell muda de cor junto com a imagem"), &recolor),
    ]));
    column.append(&hint(t("o matuwall (super + shift + w) segue a configuração dele mesmo")));
    scroll(&column).upcast()
}

/// The picture on now, small, with buttons to try the transition and to
/// go to the next one.
fn now_showing(ctx: &Rc<Ctx>) -> gtk::Widget {
    let card = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    card.add_css_class("wallpaper-now");
    let frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    frame.add_css_class("wallpaper-now-frame");
    frame.set_overflow(gtk::Overflow::Hidden);
    let picture = gtk::Picture::new();
    picture.set_content_fit(gtk::ContentFit::Cover);
    picture.set_size_request(224, 126);
    frame.append(&picture);
    card.append(&frame);

    let side = gtk::Box::new(gtk::Orientation::Vertical, 10);
    side.set_valign(gtk::Align::Center);
    side.set_hexpand(true);
    let name = gtk::Label::new(None);
    name.add_css_class("settings-item-title");
    name.set_xalign(0.0);
    name.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
    side.append(&name);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let c = ctx.clone();
    buttons.append(&action("play_circle", t("testar a transição"), move || {
        let now = wallpaper::current();
        if !now.is_empty() {
            wallpaper::apply_with(&c.get().wallpaper, &now);
        }
    }));
    buttons.append(&action("skip_next", t("próximo"), wallpaper::next));
    buttons.append(&action("photo_library", t("escolher"), || {
        crate::exec::spawn("octopus", &["open", "wallpapers"]);
    }));
    side.append(&buttons);
    card.append(&side);

    let load = {
        let (picture, name) = (picture.downgrade(), name.downgrade());
        move || {
            let (picture, name) = (picture.clone(), name.clone());
            glib::spawn_future_local(async move {
                let found = gio::spawn_blocking(|| {
                    let now = wallpaper::current();
                    let thumb = crate::panels::wallpapers::thumbnail(std::path::Path::new(&now));
                    (now, thumb)
                })
                .await;
                let Ok((now, thumb)) = found else { return };
                if let Some(name) = name.upgrade() {
                    let file = std::path::Path::new(&now).file_name().map(|n| n.to_string_lossy().into_owned());
                    name.set_label(file.as_deref().unwrap_or(t("nenhum wallpaper")));
                }
                if let (Some(picture), Some(thumb)) = (picture.upgrade(), thumb) {
                    if let Ok(texture) = gdk::Texture::from_filename(&thumb) {
                        picture.set_paintable(Some(&texture));
                    }
                }
            });
        }
    };
    load();
    // the palette is written after every change: a good moment to look again
    crate::theme::on_pictures(&card, load);
    card.upcast()
}
