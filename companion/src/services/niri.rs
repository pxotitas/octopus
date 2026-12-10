use std::rc::Rc;

use serde_json::Value;

use crate::exec;
use crate::store::Store;

/// A toplevel as niri reports it. `tile` is its rectangle in the
/// workspace's view (x, y, width, height); niri only gives it for floating
/// windows, so a tiled one keeps its column and its size instead.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u64,
    pub title: String,
    pub app_id: String,
    pub workspace: Option<u64>,
    pub focused: bool,
    pub floating: bool,
    pub tile: Option<[f64; 4]>,
    pub column: Option<u64>,
    pub size: Option<[f64; 2]>,
}

/// Room niri leaves between columns, near enough to guess where they are.
const GAP: f64 = 16.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Workspace {
    pub id: u64,
    pub idx: u64,
    pub output: String,
    pub active: bool,
    pub urgent: bool,
}

/// niri's windows and workspaces, kept current from its event stream. Only
/// started by what needs it (the dock).
pub struct Niri {
    pub windows: Rc<Store<Vec<Window>>>,
    pub workspaces: Rc<Store<Vec<Workspace>>>,
    /// The keyboard layouts' names and which one is on.
    pub layouts: Rc<Store<(Vec<String>, usize)>>,
    _events: Option<exec::Stream>,
}

fn tile(layout: &Value) -> Option<[f64; 4]> {
    let pos = layout["tile_pos_in_workspace_view"].as_array()?;
    let size = layout["tile_size"].as_array()?;
    Some([
        pos.first()?.as_f64()?,
        pos.get(1)?.as_f64()?,
        size.first()?.as_f64()?,
        size.get(1)?.as_f64()?,
    ])
}

fn place(w: &mut Window, layout: &Value) {
    w.tile = tile(layout);
    w.column = layout["pos_in_scrolling_layout"].as_array().and_then(|p| p.first()?.as_u64());
    w.size = layout["tile_size"]
        .as_array()
        .and_then(|s| Some([s.first()?.as_f64()?, s.get(1)?.as_f64()?]));
}

fn window(v: &Value) -> Option<Window> {
    let mut w = Window {
        id: v["id"].as_u64()?,
        title: v["title"].as_str().unwrap_or("").to_owned(),
        app_id: v["app_id"].as_str().unwrap_or("").to_owned(),
        workspace: v["workspace_id"].as_u64(),
        focused: v["is_focused"].as_bool().unwrap_or(false),
        floating: v["is_floating"].as_bool().unwrap_or(false),
        tile: None,
        column: None,
        size: None,
    };
    place(&mut w, &v["layout"]);
    Some(w)
}

fn workspace(v: &Value) -> Option<Workspace> {
    Some(Workspace {
        id: v["id"].as_u64()?,
        idx: v["idx"].as_u64().unwrap_or(0),
        output: v["output"].as_str().unwrap_or("").to_owned(),
        active: v["is_active"].as_bool().unwrap_or(false),
        urgent: v["is_urgent"].as_bool().unwrap_or(false),
    })
}

fn apply(windows: &Store<Vec<Window>>, workspaces: &Store<Vec<Workspace>>, layouts: &Store<(Vec<String>, usize)>, line: &str) {
    let Ok(event) = serde_json::from_str::<Value>(line) else {
        return;
    };
    let Some((name, body)) = event.as_object().and_then(|o| o.iter().next()) else {
        return;
    };
    match name.as_str() {
        "WindowsChanged" => {
            let list = body["windows"]
                .as_array()
                .map(|l| l.iter().filter_map(window).collect());
            windows.set(list.unwrap_or_default());
        }
        "WindowOpenedOrChanged" => {
            let Some(w) = window(&body["window"]) else {
                return;
            };
            windows.update(|list| {
                if w.focused {
                    for other in list.iter_mut() {
                        other.focused = false;
                    }
                }
                match list.iter_mut().find(|o| o.id == w.id) {
                    Some(slot) => *slot = w,
                    None => list.push(w),
                }
            });
        }
        "WindowClosed" => {
            let id = body["id"].as_u64();
            windows.update(|list| list.retain(|w| Some(w.id) != id));
        }
        "WindowFocusChanged" => {
            let id = body["id"].as_u64();
            windows.update(|list| {
                for w in list.iter_mut() {
                    w.focused = Some(w.id) == id;
                }
            });
        }
        "WindowLayoutsChanged" => {
            let Some(changes) = body["changes"].as_array() else {
                return;
            };
            windows.update(|list| {
                for change in changes {
                    let (Some(id), Some(layout)) = (change[0].as_u64(), change.get(1)) else {
                        continue;
                    };
                    if let Some(w) = list.iter_mut().find(|w| w.id == id) {
                        place(w, layout);
                    }
                }
            });
        }
        "WorkspacesChanged" => {
            let list = body["workspaces"]
                .as_array()
                .map(|l| l.iter().filter_map(workspace).collect());
            workspaces.set(list.unwrap_or_default());
        }
        "WorkspaceUrgencyChanged" => {
            let (Some(id), urgent) = (body["id"].as_u64(), body["urgent"].as_bool().unwrap_or(false)) else {
                return;
            };
            workspaces.update(|list| {
                if let Some(w) = list.iter_mut().find(|w| w.id == id) {
                    w.urgent = urgent;
                }
            });
        }
        "KeyboardLayoutsChanged" => {
            let info = &body["keyboard_layouts"];
            let names = info["names"]
                .as_array()
                .map(|l| l.iter().filter_map(|n| n.as_str().map(str::to_owned)).collect())
                .unwrap_or_default();
            layouts.set((names, info["current_idx"].as_u64().unwrap_or(0) as usize));
        }
        "KeyboardLayoutSwitched" => {
            let idx = body["idx"].as_u64().unwrap_or(0) as usize;
            if layouts.get().1 != idx {
                layouts.update(|l| l.1 = idx);
            }
        }
        "WorkspaceActivated" => {
            let Some(id) = body["id"].as_u64() else {
                return;
            };
            workspaces.update(|list| {
                let output = list.iter().find(|w| w.id == id).map(|w| w.output.clone());
                for w in list.iter_mut() {
                    if Some(&w.output) == output.as_ref() {
                        w.active = w.id == id;
                    }
                }
            });
        }
        _ => {}
    }
}

thread_local! {
    static SHARED: std::cell::RefCell<std::rc::Weak<Niri>> = std::cell::RefCell::new(std::rc::Weak::new());
}

impl Niri {
    /// One event stream for everything that watches the windows; it ends
    /// when the last of them lets go.
    pub fn shared() -> Rc<Self> {
        SHARED.with(|cell| {
            if let Some(niri) = cell.borrow().upgrade() {
                return niri;
            }
            let niri = Self::new();
            *cell.borrow_mut() = Rc::downgrade(&niri);
            niri
        })
    }

    /// Whether a window on the active workspace of `output` (any output when
    /// empty) overlaps `rect`, in logical pixels of that output.
    pub fn covers(&self, output: &str, rect: [f64; 4]) -> bool {
        let active: Vec<u64> = self
            .workspaces
            .get()
            .iter()
            .filter(|ws| ws.active && (output.is_empty() || ws.output == output))
            .map(|ws| ws.id)
            .collect();
        let overlaps = |t: [f64; 4]| {
            t[0] < rect[0] + rect[2] && t[0] + t[2] > rect[0] && t[1] < rect[1] + rect[3] && t[1] + t[3] > rect[1]
        };
        // tiled windows come without a position: their columns are laid out
        // from the left, each as wide as its widest window and as tall as
        // its windows stacked, which is where niri puts them unscrolled
        let mut columns: std::collections::BTreeMap<(u64, u64), (f64, f64)> = Default::default();
        for win in self.windows.get().iter() {
            let Some(ws) = win.workspace.filter(|id| active.contains(id)) else { continue };
            if let Some(t) = win.tile {
                if overlaps(t) {
                    return true;
                }
                continue;
            }
            if win.floating {
                continue;
            }
            if let (Some(column), Some([w, h])) = (win.column, win.size) {
                let slot = columns.entry((ws, column)).or_insert((0.0, GAP));
                slot.0 = slot.0.max(w);
                slot.1 += h + GAP;
            }
        }
        let mut x = GAP;
        let mut last_ws = None;
        for ((ws, _), (w, h)) in columns {
            if last_ws != Some(ws) {
                x = GAP;
                last_ws = Some(ws);
            }
            if overlaps([x, 0.0, w, h]) {
                return true;
            }
            x += w + GAP;
        }
        false
    }

    fn new() -> Rc<Self> {
        let windows: Rc<Store<Vec<Window>>> = Store::new(Vec::new());
        let workspaces: Rc<Store<Vec<Workspace>>> = Store::new(Vec::new());
        let layouts: Rc<Store<(Vec<String>, usize)>> = Store::new((Vec::new(), 0));
        let events = exec::stream("niri", &["msg", "--json", "event-stream"], {
            let (windows, workspaces, layouts) = (windows.clone(), workspaces.clone(), layouts.clone());
            move |line| apply(&windows, &workspaces, &layouts, &line)
        });
        Rc::new(Self {
            windows,
            workspaces,
            layouts,
            _events: events,
        })
    }

    pub fn focus(&self, id: u64) {
        exec::spawn(
            "niri",
            &["msg", "action", "focus-window", "--id", &id.to_string()],
        );
    }

    /// The workspace with this id, on whatever output it is.
    pub fn focus_workspace(&self, id: u64) {
        let Some((idx, output)) = self.workspaces.get().iter().find(|w| w.id == id).map(|w| (w.idx, w.output.clone())) else {
            return;
        };
        // an index means a workspace on the focused output, so that output first
        let script = "[ -n \"$2\" ] && niri msg action focus-monitor \"$2\"; exec niri msg action focus-workspace \"$1\"";
        exec::spawn("sh", &["-c", script, "sh", &idx.to_string(), &output]);
    }

    pub fn step_workspace(&self, down: bool) {
        exec::spawn(
            "niri",
            &["msg", "action", if down { "focus-workspace-down" } else { "focus-workspace-up" }],
        );
    }

    pub fn close(&self, id: u64) {
        exec::spawn(
            "niri",
            &["msg", "action", "close-window", "--id", &id.to_string()],
        );
    }
}
