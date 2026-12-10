# tema

1. o matuwall (ou a aba de wallpapers do dash) aplica a imagem com o `awww`.
2. depois roda `octopus-theme <imagem>` (= `scripts/theme.sh`).
3. o `theme.sh` lê o modo em `~/.local/state/octopus/mode`
   (`light`, `dark` ou `auto`; no auto pergunta pro `octopus luma`).
4. o matugen gera as cores com `matugen/config.toml`:
   companion, fuzzel, rofi e matuwall.
5. depois roda o teu `~/.config/matugen/config.toml`, pro resto do sistema.

o companion percebe o `colors.css` novo e recarrega sozinho, e a barra e os
logos junto.

pra trocar o modo: tile de tema no control center, ou configurações → aparência.
