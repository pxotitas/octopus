# configuração

quase tudo dá pra mudar pela janela de configurações (Mod+Comma, ou
`octopus settings`). ela escreve em `~/.config/octopus/octopus.toml`, que
também pode ser editado à mão.

## a janela de configurações

uma árvore na esquerda: cinco categorias grandes, cada uma com seus galhos.

- **aparência**: cores (modo, estilo da paleta, contraste) e idioma
- **barra**: o editor, presets, forma e ancoragem
- **painéis**: dash, notificações, clima, música, calendário, central de controle e lembretes
- **área de trabalho**: o wallpaper (as opções do awww e a troca sozinha), widgets (com as opções de cada um) e a dock
- **sistema**: tela de bloqueio e sobre

`octopus settings bar/editor` (ou só `octopus settings bar`) abre direto numa
página. as mudanças esperam num rascunho até você apertar **aplicar**. a
engrenagem no pé do trilho do dash também abre ela.

## o editor da barra

a barra desenhada como ela vai ficar. toque num módulo pra mudar ele no
inspetor do lado (lugar, visual, comportamento); arraste pra outro lugar, ou
pra **solte aqui pra tirar** pra tirar ele.

o **+ adicionar** embaixo da barra abre um menu com duas coisas:

- **adicionar módulo**: o catálogo, no lugar do inspetor. busque, filtre por
  tipo (essenciais, sistema, áudio e mídia, atalhos, seus), escolha a parte
  da barra, e clique num card ou arraste ele pra barra.
- **criar módulo**: uma janela que monta um módulo seu, com ele desenhado
  numa barrinha enquanto você preenche.

| módulo | o que é | opções |
|---|---|---|
| `logo` | abre o launcher | o octopus, a sua distro ou um símbolo; o que o clique abre; fundo e forma |
| `workspaces` | os workspaces do niri | pontos, números, pílulas, quadrados ou traços |
| `clock` | horas sobre minutos, e a data se quiser; abre o dash | 24 ou 12 horas, a data (dia e mês, dia da semana ou os dois), fundo e forma (o bun também) |
| `tray` | apps em segundo plano | |
| `battery` | uma pílula que enche, com um raio carregando | mostrar a porcentagem |
| `controls` | central de controle, wi-fi, bluetooth, som, microfone, brilho, manter acordado, não perturbe, wallpapers, configurações, bloquear, energia | quais botões e em que ordem, numa gaveta ou sempre à mostra, e se a gaveta desliza (mesmo com as animações da barra desligadas) |
| `cpu`, `memory`, `temperature`, `disk` | uso e calor | mostrar o valor, fundo, cantos |
| `netspeed`, `uptime` | quanto está descendo; há quanto tempo está ligado | mostrar o valor, fundo, cantos |
| `keyboard` | o layout que o niri está usando; o clique troca | mostrar duas letras do nome |
| `brightness`, `volume` | role pra mudar | mostrar o valor, fundo, cantos |
| `idle` | mantém a tela acordada | fundo, cantos |
| `media` | tocar e pausar | fundo, cantos |
| `notifications`, `spotlight`, `overview`, `screenshot`, `files`, `reminders`, `power`… | atalhos | fundo, cantos |
| `divider` | um tracinho entre grupos | cor |

a **forma** atrás de um módulo é ou cantos arredondados (pílula, arredondado,
quadrado) ou qualquer shape m3: cookies, trevos, flor, sol, explosão…
desenhados nas cores do tema, e de novo quando o wallpaper muda. os **presets
do módulo** põem fundo e forma num toque.

um módulo seu tem um nome, um material symbol (busque, ou digite qualquer
nome), o que ele mostra (só o ícone, ou o ícone e um valor vindo de um
comando, com um botão **testar** e de quanto em quanto tempo roda), um
comando pro clique e um visual. **editar módulo** no inspetor abre a mesma
janela.

**presets** troca a barra inteira de uma vez: padrão, mínima, monitor, música
e foco. **forma** escolhe a largura, o espaçamento e o estilo: flutuante ou
encostada (na borda, com cantos côncavos). encostada com a altura **ilha**
fica pendurada no meio da lateral, como um notch. **ancoragem** escolhe o
lado, a camada (embaixo, em cima, ou por cima de tudo), se as janelas saem da
frente dela, a distância das bordas, e **painéis colados**: a central de
controle, o dash, wi-fi, bluetooth, som e a bandeja nascem da barra, unidos
a ela por cantos côncavos (os launchers, emoji, clipboard e energia ficam no
lugar de sempre). a barra muda ao aplicar, sem reiniciar.

todo módulo também tem **abrir no hover**: parar o ponteiro em cima faz o
mesmo que clicar, e um painel que o clique alternaria só abre. um módulo num
shape m3 estica o shape quando o que ele mostra é mais alto, como o relógio
com a data.

## octopus.toml

```toml
language = "auto"          # auto segue o LANG; "pt" ou "en"

[look]
scheme = "tonal-spot"      # a paleta do matugen: expressive, vibrant, fidelity, content,
                           # neutral, monochrome, rainbow, fruit-salad
contrast = 0.0             # de -1 a 1

[bar]
position = "left"          # ou "right"
width = 52
spacing = 4                # entre os módulos
layer = "top"              # "bottom", "top" ou "overlay"
exclusive = true           # as janelas não passam por baixo
margin_top = 8             # distância das bordas, flutuando
margin_bottom = 8
margin_edge = 8
style = "floating"         # ou "flush": encostada na borda, cantos côncavos
attached_panels = false    # os painéis da barra nascem dela
top = ["logo", "workspaces"]
center = ["clock"]
bottom = ["tray", "battery", "controls"]

[bar.modules.clock]        # uma tabela por módulo que você mudou
background = "primary"     # none, tonal, primary, surface
shape = "bun"              # bun (só o relógio), round, soft, square, ou um shape m3:
                           # cookie4…12, clover4, clover8, flower, sunny, burst…
variant = "24h"            # a escolha do módulo: 12h; pro logo "auto" (a sua distro),
                           # "octopus", "arch", "nixos", "fedora", "cachyos", "pets"…;
                           # pros workspaces dots, numbers, pills, squares, bars
text = false               # o valor embaixo do ícone
date = ""                  # a data do relógio: "day", "weekday" ou "full"
hover = false              # parar o ponteiro em cima faz o mesmo que clicar
action = ""                # o logo: launcher, spotlight ou dash
items = []                 # os botões dos controles, na ordem
motion = true              # a gaveta dos controles desliza, botão por botão

[[bar.custom]]             # um módulo seu; ponha "user-1" em top/center/bottom
id = "user-1"
name = "uptime"
icon = "timer"             # um material symbol
exec = "uptime -p"         # a saída vira o valor (ligue o text)
interval = 60
click = ""

[wallpaper]                # como o awww coloca: todas as opções do `awww img`
folder = ""                # vazio: a pasta do matuwall
transition = "grow"        # simple, fade, left, right, top, bottom, wipe, wave, grow,
                           # center, any, outer, random, none
duration = 0.8             # segundos
fps = 60
step = 90                  # de 1 a 255
angle = 45                 # wipe e wave
position = "center"        # de onde grow e outer começam
bezier = ".54,0,.34,.99"
wave = "20,20"
invert_y = false
resize = "crop"            # crop, fit, stretch, no
gravity = "center"         # o que fica ao cortar
fill = "000000"            # em volta de uma imagem que não cobre a tela
filter = "Lanczos3"        # Nearest, Bilinear, CatmullRom, Mitchell, Lanczos3
rotate = 0                 # minutos entre uma troca e outra; 0 nunca
shuffle = true
recolor = true             # a paleta acompanha a imagem

[dash]
page = "overview"          # ou media, weather, wallpapers

[calendar]
urls = []                  # endereços ical: o secreto do google, do outlook, do nextcloud…

[weather]
place = ""                 # uma cidade, ou "lat,lon"; vazio usa o ip
unit = "celsius"           # ou "fahrenheit"

[notifications]
timeout_ms = 5000
max_popups = 3
position = "top-right"     # top-left, bottom-right, bottom-left

[media]
lyrics = true              # no dash
lyrics_offset_ms = 0

[lock]
lyrics = true

[control_center]
sections = ["header", "tiles", "sliders", "media", "notifications"]  # ordem e quais
tiles = ["wifi", "bluetooth", "mic", "theme"]   # também caffeine, dnd
sliders = ["volume", "mic", "brightness", "keyboard"]
date = true                # no cabeçalho
weather = true
settings = true            # a engrenagem do lado do power
power = true
visualizer = true          # as barrinhas atrás do player

[reminders]
enabled = true             # o daemon; desligado, nada toca
snooze = 10                # minutos

[dock]
enabled = false
mode = "smart"             # "fixed", "autohide" ou "smart"
pinned = ["firefox.desktop"]  # clique direito num ícone pra fixar
size = 44
magnify = true

[desktop]
enabled = true
widgets = ["weather", "contributions"]  # também clock, media, calendar, agenda,
                                        # system, battery, note, photo
github = ""                # um usuário do github, pro calendário de contribuições
contributions_colors = "github"  # ou "theme", a cor do wallpaper
card = "surface"           # a cor dos cards: surface, tonal, primary, none
corners = 32               # de 0 a 48
snap = 0                   # uma grade pra encaixar ao organizar, em px; 0 é solto
hide_under_windows = true  # o widget sai da frente (e para de atualizar) embaixo de uma janela

[desktop.clock]
face = "analog"            # ou "digital", horas sobre minutos
seconds = true             # a onda em volta, no analógico
hours = 24                 # ou 12, no digital

[desktop.weather]
days = 4                   # os próximos dias embaixo, de 0 a 6
details = true             # o lugar e a sensação térmica

[desktop.agenda]
count = 6

[desktop.system]
meters = ["cpu", "memory", "disk"]

[desktop.battery]
time = true                # quanto falta pra encher ou acabar

[desktop.note]
size = 15                  # o texto, em px

[desktop.photo]
fit = "cover"              # ou "contain", a foto inteira
shuffle = 0                # minutos entre fotos da mesma pasta; 0 fica numa só
```

## quando vale

- **barra e tempo das letras**: na hora
- **cores (modo)**: na hora; estilo da paleta e contraste repintam tudo ao aplicar
- **todo o resto**: o octopus reinicia sozinho ao aplicar

## calendário

o calendário do dash e o da área de trabalho mostram os seus eventos: dias
com algo ganham uma cor, e um clique no dia lista eles. ele lê endereços
ical, então um google agenda não precisa de login nem de nada no cloud
console:

1. abra o google agenda na web, **configurações**
2. na esquerda, em **configurações das minhas agendas**, escolha a agenda
3. **integrar agenda**, copie o **endereço secreto no formato ical**
4. cole em **painéis → calendário** (ou em `[calendar] urls`)

qualquer outro ical funciona igual (outlook, nextcloud, fastmail, um feed de
feriados). atualiza a cada 15 minutos e guarda uma cópia em
`~/.cache/octopus/calendar`, então aparece offline também. o endereço secreto
deixa qualquer um ler a agenda: não compartilhe. eventos que se repetem
precisam do `python-dateutil`.

## central de controle

Mod+C. as seções (cabeçalho, botões, sliders, música, notificações) podem ser
desligadas e postas em qualquer ordem em **painéis → central de controle**, e
os botões e os sliders também. a engrenagem do lado do power abre as
configurações.

o botão de **cafeína** (ou `octopus caffeine`, `octopus caffeine on|off`)
mantém a tela acordada: sem escurecer, bloquear nem suspender até você
desligar. o **não perturbe** deixa os avisos quietos; eles ainda vão pra lista.

## lembretes

um daemon dentro do octopus (dá pra desligar em **painéis → lembretes**). ele
toca na hora com um aviso que adia ou dispensa; um **alarme** repete um som
até você responder.

- pelo spotlight: `!` e depois quando e o quê. `!10 min chá`, `!18h pão`,
  `!amanhã às 9 dentista`, `!sexta 18h ligar pra mãe`, `!alarme 6:45`
- pelo terminal: `octopus remind 10 min chá`
- o appzinho (`octopus reminders`, ou lembretes no menu de apps) lista,
  liga e desliga, edita e faz repetir

eles ficam em `~/.local/state/octopus/reminders.json`.

## arquivos

`octopus files [pasta]` abre o **octopus files**, um gerenciador de arquivos
no mesmo visual m3, inspirado no finder do macos:

- **visualizações**: ícones (com zoom), lista e colunas (<kbd>ctrl</kbd>
  <kbd>1</kbd>/<kbd>2</kbd>/<kbd>3</kbd>). nas colunas, um clique numa pasta
  abre ela do lado, <kbd>→</kbd>/<kbd>←</kbd> entram e saem, e um arquivo
  ganha uma prévia no fim
- **barra lateral**: favoritos, marcadores (<kbd>ctrl</kbd><kbd>shift</kbd><kbd>d</kbd>,
  remove no × ou no clique direito), discos com o quanto estão cheios, a
  lixeira, a rede e etiquetas coloridas
- **olhada rápida** com <kbd>espaço</kbd>, **informações** com
  <kbd>ctrl</kbd><kbd>i</kbd>, abas, desfazer, compactar e extrair, abrir com,
  um terminal aqui
- **busca**: digitar filtra a pasta; <kbd>enter</kbd> procura em todas as
  pastas dentro dela com o `fd`, pulando `.git`, `node_modules` e `target`
- **git**: dentro de um repositório aparece uma barra com a branch (clique pra
  trocar ou criar), o que mudou, o que só está local, e puxar, enviar e
  **commit** (marque os arquivos, escreva a mensagem, e envie junto se
  quiser). **clonar repositório…** (o botão +, o menu ⋮ ou o clique direito)
  aceita um endereço ou a lista dos seus repositórios do github; **conectar
  ao github** loga o `gh` pelo navegador
- **localsend**: clique direito → **enviar por localsend…** acha celulares e
  computadores com o localsend aberto na mesma rede
- **na rede**: computadores que anunciam sftp ou smb, e aparelhos com
  localsend. **conectar a servidor** aceita `sftp://`, `smb://`, `ftp://`…
- **google drive**: pelo `rclone`, logando no navegador; monta em
  `~/Google Drive`

o instalador pergunta se você quer ele e se quer como gerenciador padrão, o
que também atende o "mostrar na pasta" dos apps.

## css pessoal

um `~/.config/octopus/style.css` é somado por cima do css embutido e
recarrega sozinho. bom pra ajustes sem recompilar.

## dock

- **fixa**: ocupa o espaço dela, as janelas não passam por baixo
- **esconde sozinha**: some e volta quando o ponteiro encosta na borda de baixo
- **inteligente**: só sai da frente quando uma janela do workspace fica embaixo dela

clique: abre, foca ou alterna entre as janelas do app. meio: janela nova.
direito: menu com as janelas, fixar e fechar.

## widgets de desktop

uma camada embaixo das janelas, então eles aparecem onde nenhuma janela cobre:

- **weather**: o clima agora num cookie grande, e os próximos quatro dias. um clique abre a aba de clima.
- **contributions**: o calendário do perfil de `github`, os quadradinhos verdes, com o total do
  ano e a sequência atual. passe o mouse num quadrado pra ver o dia. mostra quantas semanas
  couberem na largura e atualiza a cada meia hora (sem token).
- **clock**: analógico ou digital, num cookie.
- **media**: o que está tocando, com os controles.
- **calendar**: o mês inteiro, com os seus eventos.
- **agenda**: o que vem por aí nas suas agendas.
- **system**: processador, memória e disco, em barras.
- **battery**: uma pílula grande com o raio, e quanto falta pra encher ou acabar.
- **note**: uma nota que se salva enquanto você digita.
- **photo**: uma foto sua, preenchendo o card ou inteira; o botão ao passar o mouse
  troca ela, e ela pode passar sozinha pelas fotos da pasta.

em **área de trabalho → widgets**, a cor, os cantos e a grade dos cards ficam
no topo; o ⚙ de cada widget abre as opções dele embaixo.

eles ficam parados até você organizar: clique direito na área de trabalho e
escolha **organizar widgets** (ou `octopus desktop arrange`). a área de
trabalho sobe por cima das janelas; arraste um widget pra mover, o canto pra
mudar o tamanho, e use a maleta embaixo pra pôr os outros (arraste um pra fora,
ou clique) ou guardar um (solte na maleta, ou no ×). **pronto** ou <kbd>esc</kbd>
termina.

onde eles ficam é guardado em `~/.local/state/octopus/desktop.json`; apague
esse arquivo pra voltar pro canto.

com **sair da frente das janelas** ligado (`hide_under_windows`), um widget
embaixo de uma janela some e para de atualizar até ela sair; com todos
cobertos a camada inteira vai embora, então um workspace cheio não custa nada.
