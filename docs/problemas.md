# quando algo quebra

**painéis não abrem / `octopus: … is the daemon running?`**
o daemon caiu. rodar `GSK_RENDERER=gl octopus &` num terminal mostra o erro.

**a barra sumiu ou ficou estranha**
a barra é parte do daemon: `octopus reload` lê as configurações dela de novo,
e `octopus restart` reinicia o daemon inteiro. se a waybar ainda abre pelo seu
config do niri, tira essa linha.

**falta um ícone na bandeja**
alguns apps se registram antes do ícone estar pronto; o octopus pergunta de
novo algumas vezes em três segundos. se um continuar com o ícone genérico, o
app não tem ícone no seu tema: rode ele num terminal pra ver o que ele pede.

**segurando a tecla de volume ou de brilho**
as teclas repetem no máximo dez vezes por segundo (`cooldown-ms` no
`niri.kdl`), por mais rápido que o teclado repita; mutar e tocar não repetem.

**o daemon usa mais memória com o tempo**
painéis fechados há 45 segundos devolvem a superfície deles, então abrir
vários não vai somando. a central de controle e o dash ficam prontos de
propósito.

**tela travada no bloqueio**
Ctrl+Alt+F2, entrar, e `pkill -x octopus`. o niri continua bloqueado até
um bloqueio novo destravar: `niri msg action spawn -- octopus` e depois
`octopus lock` de novo, ou sair da sessão.

**cores não mudam**
ver se o matuwall tem `on_apply = ["octopus-theme {path}"]` e se
`~/.local/bin/octopus-theme` existe.

**onde ficam os logs**
o daemon escreve em `~/.local/state/octopus/octopus.log`, não no terminal
de onde ele foi aberto: `tail -f ~/.local/state/octopus/octopus.log`.

**recompilar**
```
cd ~/.config/octopus && ./install.sh
octopus restart
```

**memória**
`grep RssAnon /proc/$(pgrep -x octopus)/status` mostra o que é do daemon
(sem as bibliotecas compartilhadas). fica em torno de 45 mb parado.
