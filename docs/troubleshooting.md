# when something breaks

**panels don't open / `octopus: … is the daemon running?`**
the daemon died. running `GSK_RENDERER=gl octopus &` in a terminal shows the error.

**the bar is gone or looks wrong**
the bar is part of the daemon: `octopus reload` reads its settings again, and
`octopus restart` starts the whole daemon over. if waybar still starts from
your own niri config, take that line out.

**a tray icon is missing**
some apps register before their icon is ready; octopus asks again a few
times over three seconds. if one still shows the generic icon, the app has
no icon in your theme: run it from a terminal to see what it asks for.

**holding the volume or brightness key**
the keys repeat at most ten times a second (`cooldown-ms` in `niri.kdl`),
however fast the keyboard repeats; mute and play don't repeat at all.

**the daemon uses more memory after a while**
panels closed for 45 seconds give their surface back, so opening many of them
doesn't add up. the control center and the dash stay ready on purpose.

**stuck on the lock screen**
Ctrl+Alt+F2, log in, and `pkill -x octopus`. niri stays locked until a new
lock unlocks it: `niri msg action spawn -- octopus` and then `octopus lock`
again, or log out.

**colors don't change**
check that matuwall has `on_apply = ["octopus-theme {path}"]` and that
`~/.local/bin/octopus-theme` exists.

**where the logs are**
the daemon writes to `~/.local/state/octopus/octopus.log`, not to the
terminal it was started from: `tail -f ~/.local/state/octopus/octopus.log`.

**recompile**
```
cd ~/.config/octopus && ./install.sh
octopus restart
```

**memory**
`grep RssAnon /proc/$(pgrep -x octopus)/status` shows what belongs to the
daemon (without the shared libraries). it sits around 45 mb when idle.
