//! Every module the bar can hold: what the settings say about it and what it
//! lets you change. The widgets themselves live in bar::widgets.

#[derive(Clone, Copy, PartialEq)]
pub enum Group {
    Essentials,
    System,
    Media,
    Shortcuts,
}

pub struct Info {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub about: &'static str,
    pub group: Group,
}

const fn info(id: &'static str, name: &'static str, icon: &'static str, about: &'static str, group: Group) -> Info {
    Info { id, name, icon, about, group }
}

pub const CATALOG: &[Info] = &[
    info("logo", "logo", "change_history", "abre o launcher, o spotlight ou o dash", Group::Essentials),
    info("workspaces", "workspaces", "more_vert", "os workspaces do niri, em pontos ou números", Group::Essentials),
    info("clock", "relógio", "schedule", "horas sobre minutos, e a data se quiser; abre o dash", Group::Essentials),
    info("tray", "bandeja", "keyboard_arrow_down", "os ícones dos apps em segundo plano", Group::Essentials),
    info("battery", "bateria", "battery_full", "uma pílula que enche de baixo pra cima", Group::Essentials),
    info("controls", "controles", "tune", "central de controle, wi-fi, bluetooth, som e energia", Group::Essentials),
    info("divider", "divisor", "horizontal_rule", "um tracinho pra separar grupos", Group::Essentials),
    info("cpu", "processador", "memory", "o uso da cpu", Group::System),
    info("memory", "memória", "memory_alt", "o uso da ram", Group::System),
    info("temperature", "temperatura", "thermostat", "a temperatura da cpu", Group::System),
    info("disk", "disco", "hard_drive", "quanto do disco já foi usado", Group::System),
    info("netspeed", "velocidade da rede", "swap_vert", "quanto está descendo agora", Group::System),
    info("uptime", "tempo ligado", "timer", "há quanto tempo o computador está ligado", Group::System),
    info("keyboard", "teclado", "keyboard", "o layout do teclado; clique pra trocar", Group::System),
    info("brightness", "brilho", "light_mode", "o brilho da tela; role pra mudar", Group::System),
    info("network", "wi-fi", "wifi", "a rede, solta; abre a lista de redes", Group::System),
    info("bluetooth", "bluetooth", "bluetooth", "o bluetooth, solto; abre os aparelhos", Group::System),
    info("idle", "manter acordado", "coffee", "impede a tela de apagar", Group::System),
    info("dnd", "não perturbe", "do_not_disturb_on", "silencia as notificações", Group::System),
    info("media", "música", "play_arrow", "tocar e pausar; role pra trocar de faixa", Group::Media),
    info("volume", "volume", "volume_up", "o volume, solto; role pra mudar", Group::Media),
    info("mic", "microfone", "mic", "mutar o microfone; role pra mudar", Group::Media),
    info("notifications", "notificações", "notifications", "abre a central; clique direito silencia", Group::Shortcuts),
    info("spotlight", "spotlight", "search", "a busca de apps, arquivos e contas", Group::Shortcuts),
    info("overview", "visão geral", "overview_key", "a visão geral do niri", Group::Shortcuts),
    info("screenshot", "captura", "screenshot_region", "um pedaço da tela; clique direito pega a tela toda", Group::Shortcuts),
    info("files", "arquivos", "folder", "o octopus files", Group::Shortcuts),
    info("reminders", "lembretes", "alarm", "lembretes e alarmes", Group::Shortcuts),
    info("clipboard", "área de transferência", "content_paste", "o histórico do que foi copiado", Group::Shortcuts),
    info("emoji", "emoji", "mood", "o seletor de emoji", Group::Shortcuts),
    info("wallpapers", "wallpapers", "wallpaper", "trocar o wallpaper", Group::Shortcuts),
    info("settings", "configurações", "settings", "abre as configurações do octopus", Group::Shortcuts),
    info("lock", "bloquear", "lock", "bloqueia a tela", Group::Shortcuts),
    info("power", "energia", "power_settings_new", "o menu de energia, solto", Group::Shortcuts),
];

pub fn find(id: &str) -> Option<&'static Info> {
    CATALOG.iter().find(|i| i.id == id)
}

/// A choice in the inspector: the value saved and its label.
pub type Choice = (&'static str, &'static str);

pub enum Opt {
    /// A module made in the editor: name, icon, command, click.
    Custom,
    Background,
    /// The shape behind the module; the clock also offers its bun.
    Shape { bun: bool },
    Variant(&'static str, &'static [Choice]),
    Text,
    Action(&'static [Choice]),
    /// Which items, in which order.
    Items(&'static [Choice]),
    /// Whether the drawer slides; apart from the bar's own animations.
    Motion,
    /// The clock's date, in one of a few styles.
    Date(&'static [Choice]),
    /// Resting the pointer does what a click does.
    Hover,
    /// The glyph's color and the module's size; every module has them.
    Color,
    Scale,
}

pub const BACKGROUNDS: [Choice; 4] = [("none", "nenhum"), ("tonal", "tonal"), ("primary", "primário"), ("surface", "superfície")];
/// Rounded rectangles; the M3 shapes come from shape::Kind::NAMED.
pub const CORNERS: [Choice; 3] = [("round", "pílula"), ("soft", "arredondado"), ("square", "quadrado")];
pub const COLORS: [Choice; 7] = [
    ("", "padrão"),
    ("primary", "primária"),
    ("secondary", "secundária"),
    ("tertiary", "terciária"),
    ("error", "alerta"),
    ("on_surface", "texto"),
    ("on_surface_variant", "suave"),
];

/// How the logo's glyph is drawn.
pub enum Glyph {
    /// A Material Symbols name.
    Symbol(&'static str),
    /// A picture octopus writes in the theme's colors, in its art cache.
    Art(&'static str),
    /// The logo of the distro it runs on.
    Auto,
}

pub const GLYPHS: [(&str, &str, Glyph); 42] = [
    ("auto", "a sua distro", Glyph::Auto),
    ("octopus", "octopus", Glyph::Art("logo.svg")),
    ("octopus-line", "octopus, sem o cookie", Glyph::Art("octopus.svg")),
    ("arch", "arch", Glyph::Art("distro-archlinux.svg")),
    ("debian", "debian", Glyph::Art("distro-debian.svg")),
    ("fedora", "fedora", Glyph::Art("distro-fedora.svg")),
    ("nixos", "nixos", Glyph::Art("distro-nixos.svg")),
    ("ubuntu", "ubuntu", Glyph::Art("distro-ubuntu.svg")),
    ("cachyos", "cachyos", Glyph::Art("distro-cachyos.svg")),
    ("endeavouros", "endeavouros", Glyph::Art("distro-endeavouros.svg")),
    ("manjaro", "manjaro", Glyph::Art("distro-manjaro.svg")),
    ("garuda", "garuda", Glyph::Art("distro-garudalinux.svg")),
    ("artix", "artix", Glyph::Art("distro-artixlinux.svg")),
    ("void", "void", Glyph::Art("distro-voidlinux.svg")),
    ("gentoo", "gentoo", Glyph::Art("distro-gentoo.svg")),
    ("opensuse", "opensuse", Glyph::Art("distro-opensuse.svg")),
    ("mint", "mint", Glyph::Art("distro-linuxmint.svg")),
    ("pop", "pop!_os", Glyph::Art("distro-popos.svg")),
    ("elementary", "elementary", Glyph::Art("distro-elementary.svg")),
    ("zorin", "zorin", Glyph::Art("distro-zorin.svg")),
    ("alpine", "alpine", Glyph::Art("distro-alpinelinux.svg")),
    ("kali", "kali", Glyph::Art("distro-kalilinux.svg")),
    ("mx", "mx", Glyph::Art("distro-mxlinux.svg")),
    ("solus", "solus", Glyph::Art("distro-solus.svg")),
    ("slackware", "slackware", Glyph::Art("distro-slackware.svg")),
    ("redhat", "red hat", Glyph::Art("distro-redhat.svg")),
    ("centos", "centos", Glyph::Art("distro-centos.svg")),
    ("rocky", "rocky", Glyph::Art("distro-rockylinux.svg")),
    ("alma", "alma", Glyph::Art("distro-almalinux.svg")),
    ("asahi", "asahi", Glyph::Art("distro-asahilinux.svg")),
    ("freebsd", "freebsd", Glyph::Art("distro-freebsd.svg")),
    ("linux", "linux", Glyph::Art("distro-linux.svg")),
    ("apps", "apps", Glyph::Symbol("apps")),
    ("search", "lupa", Glyph::Symbol("search")),
    ("grid_view", "grade", Glyph::Symbol("grid_view")),
    ("change_history", "triângulo", Glyph::Symbol("change_history")),
    ("blur_on", "pontos", Glyph::Symbol("blur_on")),
    ("auto_awesome", "brilhos", Glyph::Symbol("auto_awesome")),
    ("pets", "patinha", Glyph::Symbol("pets")),
    ("spa", "flor", Glyph::Symbol("spa")),
    ("hexagon", "hexágono", Glyph::Symbol("hexagon")),
    ("menu", "menu", Glyph::Symbol("menu")),
];

/// The glyph for a variant; "auto" is already resolved to a distro.
pub fn glyph(variant: &str) -> &'static Glyph {
    let variant = if variant == "auto" { crate::bar::art::this_distro() } else { variant };
    GLYPHS.iter().find(|(v, _, _)| *v == variant).map(|(_, _, g)| g).unwrap_or(&GLYPHS[3].2)
}

/// The logo variant for an os-release ID (or one of its ID_LIKE).
pub fn distro_logo(id: &str) -> Option<&'static str> {
    let variant = match id {
        "arch" | "archarm" => "arch",
        "linuxmint" => "mint",
        "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" | "suse" | "sles" => "opensuse",
        "pop" => "pop",
        "rhel" => "redhat",
        "almalinux" => "alma",
        "fedora-asahi-remix" => "asahi",
        "garuda" => "garuda",
        "void" => "void",
        "alpine" => "alpine",
        "artix" => "artix",
        "kali" => "kali",
        "rocky" => "rocky",
        "mx" => "mx",
        other => other,
    };
    GLYPHS
        .iter()
        .find(|(v, _, g)| *v == variant && matches!(g, Glyph::Art(f) if f.starts_with("distro-")))
        .map(|(v, _, _)| *v)
}

const ACTIONS: [Choice; 3] = [("launcher", "launcher (rofi)"), ("spotlight", "spotlight"), ("dash", "dash")];
const HOURS: [Choice; 2] = [("24h", "24 horas"), ("12h", "12 horas")];
const DATES: [Choice; 4] = [("", "sem data"), ("day", "dia e mês"), ("weekday", "dia da semana"), ("full", "completa")];
pub const WORKSPACES: [Choice; 5] = [("dots", "pontos"), ("numbers", "números"), ("pills", "pílulas"), ("squares", "quadrados"), ("bars", "traços")];
const DRAWER: [Choice; 2] = [("drawer", "numa gaveta"), ("open", "sempre à mostra")];
const BATTERY: [Choice; 2] = [("pill", "pílula"), ("icon", "ícone")];
/// What the control group can hold, in the order a new one gets them.
pub const CONTROLS: [Choice; 12] = [
    ("control-center", "central de controle"),
    ("network", "wi-fi"),
    ("bluetooth", "bluetooth"),
    ("volume", "som"),
    ("mic", "microfone"),
    ("brightness", "brilho"),
    ("idle", "manter acordado"),
    ("dnd", "não perturbe"),
    ("wallpapers", "wallpapers"),
    ("settings", "configurações"),
    ("lock", "bloquear"),
    ("power", "energia"),
];

/// A whole look for one module, in a tap: (name, background, shape).
pub const LOOKS: [(&str, &str, &str); 8] = [
    ("limpo", "none", "soft"),
    ("tonal", "tonal", "soft"),
    ("pílula", "tonal", "round"),
    ("cookie", "primary", "cookie9"),
    ("flor", "tonal", "flower"),
    ("trevo", "surface", "clover4"),
    ("sol", "primary", "sunny"),
    ("explosão", "tonal", "softburst"),
];

/// What the inspector offers for a module.
pub fn options(id: &str) -> Vec<Opt> {
    let mut list = if id.starts_with("user-") {
        vec![Opt::Custom, Opt::Text, Opt::Background, Opt::Shape { bun: false }]
    } else {
        match id {
            "logo" => vec![Opt::Variant("ícone", &[]), Opt::Action(&ACTIONS), Opt::Background, Opt::Shape { bun: false }],
            "workspaces" => vec![Opt::Variant("estilo", &WORKSPACES)],
            "clock" => vec![Opt::Variant("formato", &HOURS), Opt::Date(&DATES), Opt::Background, Opt::Shape { bun: true }],
            "battery" => vec![Opt::Variant("desenho", &BATTERY), Opt::Text],
            "controls" => vec![Opt::Variant("botões", &DRAWER), Opt::Motion, Opt::Items(&CONTROLS)],
            "tray" | "divider" => vec![],
            "cpu" | "memory" | "temperature" | "disk" | "brightness" | "volume" | "mic" | "netspeed" | "uptime" | "keyboard" => {
                vec![Opt::Text, Opt::Background, Opt::Shape { bun: false }]
            }
            _ => vec![Opt::Background, Opt::Shape { bun: false }],
        }
    };
    list.push(Opt::Color);
    if id != "divider" {
        list.push(Opt::Scale);
        list.push(Opt::Hover);
    }
    list
}

/// Whether the look presets make sense for a module.
pub fn takes_looks(id: &str) -> bool {
    !matches!(id, "workspaces" | "battery" | "controls" | "tray" | "divider")
}
