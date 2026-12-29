<p align="center">
  <img src="assets/logo.svg" width="128" alt="octopus logo">
</p>

<h1 align="center">octopus</h1>

<p align="center">
  <a href="https://pxotitas.github.io/octopus/">site</a> ·
  <a href="https://pxotitas.github.io/octopus/docs/">docs</a> ·
  <a href="https://pxotitas.github.io/octopus/media/">screenshots and videos</a> ·
  <a href="https://pxotitas.github.io/octopus/changelog/">changelog</a>
</p>

<p align="center">
  <a href="https://github.com/pxotitas/octopus"><img src="https://img.shields.io/badge/github-pxotitas%2Foctopus-blue?logo=github" alt="github repo"></a>
  <a href="https://github.com/pxotitas/octopus/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-gpl--3.0--or--later-blue" alt="license"></a>
  <a href="https://github.com/pxotitas/octopus"><img src="https://img.shields.io/badge/made%20with-rust-orange?logo=rust" alt="rust"></a>
  <a href="https://github.com/pxotitas/octopus/stargazers"><img src="https://img.shields.io/github/stars/pxotitas/octopus?label=stars&logo=github&color=yellow&style=flat" alt="github stars"></a>
</p>

a cozy m3 shell for niri: a minimal vertical bar and everything bigger
(control center, dash, menus, notifications), all in one companion written
in rust + gtk4.

opaque, tonal surfaces, no blur (only the lock screen blurs). portuguese or
english. the colors come from the wallpaper through matugen.

> this is the branch for the docs in english. the code lives on
> [`main`](https://github.com/pxotitas/octopus/tree/main); in portuguese, on
> [`pt-br`](https://github.com/pxotitas/octopus/tree/pt-br).

## showcase

the full video, with sound, is on the [site](https://pxotitas.github.io/octopus/media/). here it's cut into short clips; click one to open it.

<details>
<summary><b>dash</b>: overview, music and the synced lyrics</summary>
<br>

<img src="screenshots/clips/dash.webp" alt="dash" width="100%">

</details>

<details>
<summary><b>weather and wallpapers</b>: the forecast, then the wallpaper picker</summary>
<br>

<img src="screenshots/clips/weather.webp" alt="weather and wallpapers" width="100%">

</details>

<details>
<summary><b>control center</b>: quick toggles, sliders and the player</summary>
<br>

<img src="screenshots/clips/control-center.webp" alt="control center" width="100%">

</details>

<details>
<summary><b>lock screen</b>: shapes that change at every key, with the lyric being sung</summary>
<br>

<img src="screenshots/clips/lock.webp" alt="lock screen" width="100%">

</details>

<details>
<summary><b>launchers</b>: rofi and the spotlight</summary>
<br>

<img src="screenshots/clips/launchers.webp" alt="launchers" width="100%">

</details>

<details>
<summary><b>emoji</b>: the picker, with search</summary>
<br>

<img src="screenshots/clips/emoji.webp" alt="emoji" width="100%">

</details>

<details>
<summary><b>settings</b>: colors, language, bar, widgets and dock</summary>
<br>

<img src="screenshots/clips/settings.webp" alt="settings" width="100%">

</details>

<details>
<summary><b>spotlight math</b>: typing a sum with <code>=</code></summary>
<br>

<img src="screenshots/clips/calculator.webp" alt="spotlight math" width="100%">

</details>

<details>
<summary><b>palette from the wallpaper</b>: a new wallpaper repaints the whole shell</summary>
<br>

<img src="screenshots/clips/palette.webp" alt="palette from the wallpaper" width="100%">

</details>

## screenshots

all of them are in [`screenshots/`](screenshots). click a group to open it.

<details>
<summary><b>desktop</b>: the bar, the desktop widgets, notifications and the osd</summary>
<br>

the vertical bar on the left, and the desktop widgets on the right: the weather and the github contributions, movable and resizable.

<img src="screenshots/desktop.png" alt="desktop with the bar and the dock" width="100%">

a notification, with the app's icon.

<img src="screenshots/notification.png" alt="a notification" width="100%">

the osd, for volume and brightness.

<img src="screenshots/osd.png" alt="volume osd" width="100%">

</details>

<details>
<summary><b>control center</b>: quick toggles, sliders, player and notifications</summary>
<br>

<img src="screenshots/control-center.png" alt="control center" width="100%">

</details>

<details>
<summary><b>dash</b>: rail, clocks, calendar, player, notifications, weather and wallpapers</summary>
<br>

the overview, opened from the clock on the bar: a navigation rail, an analog clock on a cookie, and the notifications over a small weather card.

<img src="screenshots/dash.png" alt="dash overview" width="100%">

the wallpapers tab; picking one also makes the palette.

<img src="screenshots/wallpapers.png" alt="wallpaper picker in the dash" width="100%">

</details>

<details>
<summary><b>weather</b>: m3 shapes, and questions after a <code>&gt;</code></summary>
<br>

right now: metrics in m3 shapes, the sun's arc and the moon, the next 24 hours and the days.

<img src="screenshots/weather.png" alt="the weather tab" width="100%">

<code>&gt; tomorrow</code>: one day, and how it compares to today.

<img src="screenshots/weather-tomorrow.png" alt="tomorrow's weather" width="100%">

<code>&gt; yesterday</code>: a week back is there too.

<img src="screenshots/weather-yesterday.png" alt="yesterday's weather" width="100%">

<code>&gt; week</code> and <code>&gt; weekend</code>: days in shapes, with the warmest, the coolest and the rainiest.

<img src="screenshots/weather-week.png" alt="the week's weather" width="100%">

<img src="screenshots/weather-weekend.png" alt="the weekend's weather" width="100%">

</details>

<details>
<summary><b>menus</b>: wi-fi, bluetooth, sound, tray and power</summary>
<br>

wi-fi

<img src="screenshots/wifi.png" alt="wi-fi menu" width="100%">

bluetooth

<img src="screenshots/bluetooth.png" alt="bluetooth menu" width="100%">

sound, with output, microphone and devices

<img src="screenshots/audio.png" alt="sound menu" width="100%">

tray

<img src="screenshots/tray.webp" alt="tray menu" width="100%">

power

<img src="screenshots/power.png" alt="power menu" width="100%">

</details>

<details>
<summary><b>launchers</b>: the spotlight and rofi</summary>
<br>

the spotlight (mod+space): apps, `=` for math, `/` for files and `>` for power.

<img src="screenshots/launcher.png" alt="spotlight" width="100%">

rofi (mod+d), with the apps ranked by use.

<img src="screenshots/rofi.png" alt="rofi" width="100%">

</details>

<details>
<summary><b>tools</b>: clipboard and emoji</summary>
<br>

clipboard (mod+shift+v)

<img src="screenshots/clipboard.png" alt="clipboard history" width="100%">

emoji (mod+.)

<img src="screenshots/emoji.png" alt="emoji picker" width="100%">

</details>

<details>
<summary><b>settings</b>: colors, language, bar, widgets and dock</summary>
<br>

<img src="screenshots/settings.png" alt="settings window" width="100%">

</details>

## pieces

| part | what |
|---|---|
| `companion/` | `octopus`, the daemon: the vertical bar (logo, workspaces, clock, tray, battery, the control group with its drawer, and a module maker), control center, dash (with a wallpaper picker), spotlight, menus (wi-fi, bluetooth, sound, tray, clipboard, emoji, power), dock, settings, notifications, osd and the lock screen |
| `scripts/` | theme, battery, weather, lyrics, emoji, rofi and matuwall |
| `matugen/` | color templates for the companion, fuzzel, rofi and matuwall |
| `niri.kdl` | autostart, shortcuts and layer rules, included from niri's config |

more in [`docs/`](docs/README.md).

## install

### AppImage

Download `octopus-x86_64.AppImage` from the [rolling edge release](https://github.com/pxotitas/octopus/releases/tag/edge), make it executable and run it:

```sh
chmod +x octopus-x86_64.AppImage
./octopus-x86_64.AppImage
```

This is a prebuilt x86_64 Linux build; Rust and Cargo are not needed on the target machine. It bundles Octopus and its Nix runtime closure, but not Niri, the desktop session, system services or every external integration tool. Install the runtime dependencies below. Graphics drivers and host desktop integration remain provided by the distro.

### NixOS flake

Add the flake input:

```nix
inputs.octopus.url = "github:pxotitas/octopus";
```

Import the module in your NixOS configuration:

```nix
modules = [
  octopus.nixosModules.default
];
```

Then run:

```sh
nix flake lock --update-input octopus
sudo nixos-rebuild switch --flake .#hostname
```

This installs the prebuilt Nix package without compiling it. Keep the repository at `~/.config/octopus` for its configuration and scripts, and include `~/.config/octopus/niri.kdl` in your Niri config as shown below. The flake package currently targets `x86_64-linux`.

needs: `niri gtk4 gtk4-layer-shell pam dbus lua curl python python-dateutil
iso-codes matugen awww cliphist wl-clipboard wtype playerctl cava brightnessctl
pipewire libpulse networkmanager bluez-utils fd rofi ttf-material-symbols-variable
unicode-emoji unicode-cldr-annotations`, plus `cargo` only if building from source. matuwall and
fuzzel are optional.

the repo lives in `~/.config/octopus` itself:

```sh
git clone https://github.com/pxotitas/octopus ~/.config/octopus
~/.config/octopus/install.sh
```

the build goes to `~/.cache/octopus/target`.

then, at the end of `~/.config/niri/config.kdl`:

```kdl
include "~/.config/octopus/niri.kdl"
```

## commands

```
octopus                      # the daemon
octopus toggle <control-center|dash|wifi|bluetooth|audio|tray|clipboard|emoji|power|launcher>
octopus open wallpapers      # the dash on its wallpapers tab
octopus settings
octopus close
octopus lock
octopus volume <up|down|mute>
octopus mic mute
octopus brightness <up|down>
octopus kbd <up|down>
octopus dnd
octopus reload               # reads the bar's settings again
octopus wallpaper next       # the next wallpaper in the folder
octopus restart
octopus luma <image>         # dark or light, used by the automatic mode
```

## settings

`octopus.toml` (or `octopus settings`): language, bar, dock, weather,
notifications and lyrics. to override styles without touching the built-in
css, make a `~/.config/octopus/style.css`; it reloads on its own.

## license

gpl-3.0-or-later. some parts come from [impasto](https://github.com/andreumassanet/impasto)
and [velatura](https://github.com/pxdritz1/velatura); see
[`notice.md`](https://github.com/pxotitas/octopus/blob/main/NOTICE.md) on main.
