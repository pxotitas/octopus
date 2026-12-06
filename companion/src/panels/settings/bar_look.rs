//! barra › aparência: the column's color, see-through, corners, border and
//! shadow; the type; and how it behaves under the pointer.

use std::rc::Rc;

use gtk::prelude::*;

use super::bar_preview::Preview;
use super::rows::*;
use super::Ctx;
use crate::i18n::t;

const BACKGROUNDS: [(&str, &str); 6] = [
    ("surface_container", "padrão"),
    ("surface_container_low", "mais escura"),
    ("surface_container_highest", "mais clara"),
    ("secondary_container", "tonal"),
    ("primary_container", "primária"),
    ("transparent", "sem fundo"),
];

const BORDERS: [(&str, &str); 4] = [
    ("outline_variant", "suave"),
    ("outline", "forte"),
    ("primary", "primária"),
    ("secondary_container", "tonal"),
];

pub fn build(ctx: &Rc<Ctx>) -> gtk::Widget {
    let column = page(t("aparência"), t("cor, transparência, cantos, letra e comportamento da barra"));
    let preview = Preview::new(ctx, None);
    let bar = ctx.get().bar.clone();

    let c = ctx.clone();
    let background = choices(&BACKGROUNDS, &bar.background, move |v| c.edit(|cfg| cfg.bar.background = v.into()));
    let c = ctx.clone();
    let opacity = slider(0.2, 1.0, 0.05, bar.opacity, |v| format!("{:.0}%", v * 100.0), move |v| c.edit(|cfg| cfg.bar.opacity = v));
    let c = ctx.clone();
    let radius = slider(0.0, 32.0, 1.0, bar.radius as f64, |v| format!("{v:.0}px"), move |v| c.edit(|cfg| cfg.bar.radius = v as u32));
    let c = ctx.clone();
    let padding = slider(0.0, 24.0, 1.0, bar.padding as f64, |v| format!("{v:.0}px"), move |v| c.edit(|cfg| cfg.bar.padding = v as u32));
    let c = ctx.clone();
    let border = slider(0.0, 4.0, 1.0, bar.border as f64, |v| format!("{v:.0}px"), move |v| c.edit(|cfg| cfg.bar.border = v as u32));
    let c = ctx.clone();
    let border_color = choices(&BORDERS, &bar.border_color, move |v| c.edit(|cfg| cfg.bar.border_color = v.into()));
    let c = ctx.clone();
    let shadow = switch(bar.shadow, move |on| c.edit(|cfg| cfg.bar.shadow = on));

    let c = ctx.clone();
    let icon = slider(12.0, 26.0, 1.0, bar.icon_size as f64, |v| format!("{v:.0}px"), move |v| c.edit(|cfg| cfg.bar.icon_size = v as u32));
    let c = ctx.clone();
    let font_size = slider(8.0, 16.0, 1.0, bar.font_size as f64, |v| format!("{v:.0}px"), move |v| c.edit(|cfg| cfg.bar.font_size = v as u32));
    let c = ctx.clone();
    let font = entry(&bar.font, "Rubik", move |text| c.edit(|cfg| cfg.bar.font = text));

    let c = ctx.clone();
    let length = choices(&[("full", "a tela toda"), ("fit", "ilha")], &bar.length, move |v| c.edit(|cfg| cfg.bar.length = v.into()));
    let c = ctx.clone();
    let autohide = switch(bar.autohide, move |on| c.edit(|cfg| cfg.bar.autohide = on));
    let c = ctx.clone();
    let hover = switch(bar.hover, move |on| c.edit(|cfg| cfg.bar.hover = on));
    let c = ctx.clone();
    let tooltips = switch(bar.tooltips, move |on| c.edit(|cfg| cfg.bar.tooltips = on));
    let c = ctx.clone();
    let animations = switch(bar.animations, move |on| c.edit(|cfg| cfg.bar.animations = on));
    let c = ctx.clone();
    let scroll = switch(bar.scroll_workspaces, move |on| c.edit(|cfg| cfg.bar.scroll_workspaces = on));

    let controls = gtk::Box::new(gtk::Orientation::Vertical, 6);
    controls.set_hexpand(true);
    controls.append(&label(t("a coluna")));
    controls.append(&group(&[
        &stacked("format_color_fill", t("fundo"), t("a cor da coluna, das cores do wallpaper"), &background),
        &stacked("opacity", t("opacidade"), t("menos deixa o wallpaper aparecer"), &opacity),
        &stacked("rounded_corner", t("cantos"), t("só na flutuante"), &radius),
        &stacked("height", t("respiro"), t("antes do primeiro módulo e depois do último"), &padding),
        &stacked("border_style", t("borda"), t("0 tira a borda"), &border),
        &stacked("border_color", t("cor da borda"), "", &border_color),
        &inline("shadow", t("sombra"), t("uma sombra suave em volta"), &shadow),
    ]));
    controls.append(&label(t("letra e ícones")));
    controls.append(&group(&[
        &stacked("format_size", t("ícones"), t("o tamanho dos símbolos"), &icon),
        &stacked("text_fields", t("números"), t("relógio, bateria e valores"), &font_size),
        &stacked("font_download", t("fonte"), t("o nome de uma fonte instalada"), &font),
    ]));
    controls.append(&label(t("comportamento")));
    controls.append(&group(&[
        &stacked("height", t("altura"), t("ilha fica do tamanho dos módulos, no meio da lateral"), &length),
        &inline("visibility_off", t("esconder sozinha"), t("some e volta quando o ponteiro encosta na borda"), &autohide),
        &inline("ads_click", t("mãozinha no hover"), t("o cursor vira a mão de clicar em cima dos módulos"), &hover),
        &inline("chat_bubble", t("dicas"), t("o texto que aparece ao parar o ponteiro"), &tooltips),
        &inline("animation", t("animações"), t("desligar deixa tudo instantâneo"), &animations),
        &inline("swap_vert", t("rolar nos workspaces"), t("a rodinha troca de workspace"), &scroll),
    ]));

    let split = gtk::Box::new(gtk::Orientation::Horizontal, 24);
    split.append(&preview.root);
    split.append(&controls);
    column.append(&split);
    column.append(&hint(t("a barra muda ao aplicar, sem reiniciar")));
    let keep = preview.clone();
    column.connect_destroy(move |_| {
        let _ = &keep;
    });
    scroll_page(&column)
}

fn scroll_page(column: &gtk::Box) -> gtk::Widget {
    super::rows::scroll(column).upcast()
}
