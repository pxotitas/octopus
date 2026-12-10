# structure

the repo **is** `~/.config/octopus`. nothing lives in `~/Projects`.

the docs (this) live on the `eng` branch (and in portuguese on `pt-br`);
`main` has only the shell.

```
~/.config/octopus/
├── companion/        the daemon in rust + gtk4 (the `octopus` binary)
│   ├── src/
│   │   ├── main.rs       entry: daemon, socket client, `luma`
│   │   ├── shell.rs      ties it all together: makes the panels, answers commands
│   │   ├── popup.rs      layer windows that open and close animated
│   │   ├── lazy.rs       panels built only when they open and dropped later
│   │   ├── bar/          the bar: one file per module in widgets/, the catalog in modules.rs
│   │   ├── i18n.rs       portuguese → english
│   │   ├── panels/       one file per panel (control center, dash, menus…)
│   │   ├── launcher/     the spotlight (apps, calculator, files, reminders)
│   │   ├── files/        octopus files, the file manager (git.rs, columns.rs, share.rs…)
│   │   ├── dock/         the dock (optional), with the magnification in shelf.rs
│   │   ├── lock/         the lock screen (its own pam)
│   │   ├── services/     the system behind it all (audio, network, media, niri, reminders…)
│   │   └── widgets/      reused pieces (shapes, animation, sliders…)
│   └── style/octopus.css the css built into the binary
├── scripts/          theme, battery, weather, lyrics, emoji, rofi, matuwall, localsend
├── assets/           the logo, the distro logos (distros/, from simple-icons) and .desktop files
├── matugen/          color templates (companion, fuzzel, rofi, matuwall)
├── rofi/config.rasi  the rofi on Mod+D (its theme.rasi is generated)
├── niri.kdl          autostart and shortcuts, included from niri's config
├── octopus.toml      the settings (the settings window writes here)
├── LICENSE           gpl-3.0
└── NOTICE.md         what came from impasto and velatura
```

## outside the repo

| path | what |
|---|---|
| `~/.local/bin/octopus` | the installed binary |
| `~/.local/bin/octopus-theme` | link to `scripts/theme.sh` (matuwall calls it) |
| `~/.cache/octopus/target` | the rust build |
| `~/.cache/octopus/art/` | the logos in the palette's colors |
| `~/.cache/octopus/` | wallpaper thumbnails, covers, emojis |
| `~/.local/state/octopus/` | color mode, most-opened apps, cached lyrics |

generated files (don't edit, they're in `.gitignore`): `colors.css`,
`rofi/theme.rasi`.
