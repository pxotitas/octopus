{
  description = "Octopus shell for Niri";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      lib = pkgs.lib;
      version = if self ? shortRev then self.shortRev else "dirty";

      octopus = pkgs.rustPlatform.buildRustPackage {
        pname = "octopus";
        inherit version;

        src = self.outPath + "/companion";
        cargoLock.lockFile = ./companion/Cargo.lock;

        nativeBuildInputs = with pkgs; [
          pkg-config
          wrapGAppsHook4
        ];

        buildInputs = with pkgs; [
          gtk4
          gtk4-layer-shell
          pam
        ] ++ (with pkgs.gst_all_1; [
          gstreamer
          gst-plugins-base
          gst-plugins-good
          gst-plugins-bad
          gst-libav
        ]);

        preFixup = ''
          gappsWrapperArgs+=(--suffix PATH : ${lib.makeBinPath [ pkgs.poppler-utils pkgs.libarchive ]})
        '';

        preBuild = ''
          export OCTOPUS_DATA_DIR="$out/share/octopus"
        '';

        postInstall = ''
          data="$out/share/octopus"
          install -d "$data"

          cp -r ${self}/scripts "$data/"
          cp -r ${self}/matugen "$data/"
          cp -r ${self}/assets "$data/"
          install -Dm644 ${self}/rofi/config.rasi "$data/rofi/config.rasi"
          install -Dm644 ${self}/cava.conf "$data/cava.conf"
          install -Dm644 ${self}/octopus.toml "$data/octopus.toml"
          install -Dm644 ${self}/niri.kdl "$data/niri.kdl"
          install -Dm644 ${self}/LICENSE "$out/share/licenses/octopus/LICENSE"
          install -Dm644 ${self}/NOTICE.md "$out/share/licenses/octopus/NOTICE.md"

          printf '%s\n' '${version}' > "$data/VERSION"

          install -Dm644 ${self}/assets/octopus-reminders.desktop \
            "$out/share/applications/octopus-reminders.desktop"
          install -Dm644 ${self}/assets/octopus-files.desktop \
            "$out/share/applications/octopus-files.desktop"

          cat > "$out/bin/octopus-theme" <<'EOF'
          #!/bin/sh
          exec "''${XDG_CONFIG_HOME:-$HOME/.config}/octopus/scripts/theme.sh" "$@"
          EOF
          chmod 755 "$out/bin/octopus-theme"
        '';

        meta = {
          description = "A cozy Material 3 shell for Niri";
          homepage = "https://github.com/pxotitas/octopus";
          license = lib.licenses.gpl3Plus;
          platforms = [ "x86_64-linux" ];
          mainProgram = "octopus";
        };
      };
    in
    {
      packages.${system} = {
        default = octopus;
        octopus = octopus;
      };

      nixosModules.default = { pkgs, ... }: {
        environment.systemPackages = [
          self.packages.${pkgs.stdenv.hostPlatform.system}.default
        ];
      };
    };
}
