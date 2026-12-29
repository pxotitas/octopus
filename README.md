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
</p>

a cozy m3 shell for niri: a minimal vertical bar and everything bigger
(control center, dash, menus, notifications), all in one companion written
in rust + gtk4.

<img src="https://raw.githubusercontent.com/pxotitas/octopus/eng/screenshots/clips/dash.webp" alt="the dash, with the music and its lyrics" width="100%">

this branch is the shell itself: the companion, the scripts and the niri
config. the docs, screenshots and clips live in branches of their own.

| branch | what |
|---|---|
| [`main`](https://github.com/pxotitas/octopus/tree/main) | the code |
| [`eng`](https://github.com/pxotitas/octopus/tree/eng) | readme, docs, screenshots and clips in english |
| [`pt-br`](https://github.com/pxotitas/octopus/tree/pt-br) | the same, in portuguese |
| [`website`](https://github.com/pxotitas/octopus/tree/website) | the [site](https://pxotitas.github.io/octopus/) |

## install

```sh
git clone https://github.com/pxotitas/octopus ~/.config/octopus
~/.config/octopus/install.sh
```

then, at the end of `~/.config/niri/config.kdl`:

```kdl
include "~/.config/octopus/niri.kdl"
```

### prebuilt AppImage

Download the latest rolling build from [releases](https://github.com/pxotitas/octopus/releases/tag/edge). It is built for x86_64 Linux and does not require Rust or Cargo on the target machine.

```sh
chmod +x octopus-x86_64.AppImage
./octopus-x86_64.AppImage
```

The AppImage bundles Octopus and its Nix runtime closure. It does not bundle the desktop session or every external integration: use Niri and install the runtime tools and services listed in the [docs](https://pxotitas.github.io/octopus/docs/). The bundled runtime also needs unprivileged user namespaces enabled by the kernel. OpenGL compatibility can vary outside NixOS, so the AppImage still needs testing on the target distro and graphics stack. On NixOS, enable AppImage support with `programs.appimage.enable = true;` and `programs.appimage.binfmt = true;`.

### NixOS flake

Add Octopus as an input to your system flake:

```nix
inputs.octopus.url = "github:pxotitas/octopus";
```

Then add its module to your NixOS configuration:

```nix
modules = [
  octopus.nixosModules.default
];
```

Update the input and rebuild:

```sh
nix flake lock --update-input octopus
sudo nixos-rebuild switch --flake .#hostname
```

The module installs the prebuilt Nix package; it does not compile the companion. Keep the repository cloned at `~/.config/octopus` for its editable configuration and scripts, then add the Niri include shown above. The flake package currently supports `x86_64-linux`.

the dependencies and everything else are in the [docs](https://pxotitas.github.io/octopus/docs/).

any big question which isnt on docs, contact me on discord (@pxotitas)

## license

gpl-3.0-or-later. some parts come from [impasto](https://github.com/andreumassanet/impasto)
and [velatura](https://github.com/pxdritz1/velatura); see [`notice.md`](NOTICE.md).
