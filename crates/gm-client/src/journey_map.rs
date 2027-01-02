//! The journey's map (CLIENT.md 4.5.2, START.md 7.3, mockup 14), on `J`: the stages of the
//! start as one way down, each a medallion with the face of whoever is met there; which
//! are done, where the character stands, what is shut and what opens it; and the picked one
//! in words, with the way to it. The stages are the pack's (`journey.toml`), where the
//! character stands is the zone's word (`Journey`), where a place is is the map's
//! (`gm_goal`): nothing here knows a stage by its number or a place by its coordinates.

use gm_core::build::{AfterDef, StageDef};
use gm_model::manifest::Manifest;
use gm_words::order::{self, Gone};
use gm_words::{Arg, W, find, say, w};
use winit::keyboard::KeyCode;

use crate::bag::Hands;
use crate::id;
use crate::keys::{self, Platform};
use crate::ui::{Canvas, Ground, Id, Ink, Key, Rect, Style, Ui, palette};

mod detail;
mod medal;
mod path;
#[cfg(test)]
mod tests;
mod walk;

use path::{Lines, Plan};
pub(crate) use walk::{State, Walk, stage_name};

/// The least of a frame the map is drawn in, in dots (`Ui::fit_window`).
pub const NEED: (f32, f32) = (620.0, 352.0);

/// How far the way to a stage is from the own body, and whether the stage's own place is in
/// this map (else it is the way out to the zone it is in).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub in_map: bool,
    /// In the engine's units; `None`: one stands there.
    pub far: Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lost {
    pub why: Gone,
    pub out: String,
}

/// What the map is shown each frame.
pub struct MapView<'a> {
    pub walk: Walk<'a>,
    pub name: &'a str,
    /// Whose keys the caps are.
    pub hands: Hands,
    /// The zone this is, by its key.
    pub zone: &'a str,
    /// The way to each stage, in the stages' order; `None`: this map has no mark for it.
    pub ways: &'a [Option<Way>],
    pub lost: &'a [Option<Lost>],
    /// The trial whose fight is won and that waits for the wash at the shrine: the way to
    /// its stage is then the way to the shrine.
    pub washing: Option<&'a str>,
    pub foot: &'a [(String, &'static str)],
    /// The bundle's pictures: faces, abilities.
    pub manifest: Option<&'a Manifest>,
}

pub fn on_foot(foot: &[(String, &'static str)], zone: &str) -> Option<&'static str> {
    foot.iter().find(|(to, _)| to == zone).map(|(_, the)| *the)
}

/// What the map asked for in a frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum MapAction {
    #[default]
    None,
    Close,
    /// Lead the waypoint to this stage (its key), and show the world.
    ShowWay(String),
    /// Open the ways out with this zone picked: this map has no mark for the way there.
    Travel(String),
}

/// The map's own memory: the place picked (a stage's number; the number after the last is
/// what the world offers after them). `None`: where the character stands.
#[derive(Default)]
pub struct JourneyMap {
    picked: Option<usize>,
    /// The stage it was opened on, by its key, until the pack has been looked at.
    want: Option<String>,
}

impl JourneyMap {
    /// The map opened on a stage (its key), or on the one the character stands at.
    pub fn on(stage: Option<&str>) -> JourneyMap {
        JourneyMap {
            picked: None,
            want: stage.map(str::to_string),
        }
    }

    /// The name a UI script waits for (CLIENT.md 9).
    pub fn name(&self) -> &'static str {
        "journey"
    }

    /// What is picked: the player's pick; as it opens the stage it was asked for, else the
    /// one the character stands at, else, all being done, what comes after them.
    fn pick(&mut self, walk: &Walk<'_>) -> usize {
        let stages = walk.stages();
        if let Some(want) = self.want.take() {
            self.picked = stages.iter().position(|s| s.key == want);
        }
        self.picked
            .or(walk.now())
            .unwrap_or(stages.len())
            .min(stages.len())
    }

    /// One frame. `ui` was fitted to `NEED` by whoever began it.
    pub fn frame<C: Canvas>(&mut self, ui: &mut Ui<'_, C>, v: &MapView<'_>) -> MapAction {
        let s = ui.scale;
        let n = v.walk.stages().len();
        let lines = Lines {
            name: ui.line_of(Style::Title) - 2.0 * s,
            small: ui.line_of(Style::Small) - s,
        };
        let plan = Plan::of(ui.size(), s, n, lines);
        let mut picked = self.pick(&v.walk);
        // The arrows walk the way, whatever has the keyboard: no widget here takes them.
        for arrow in [Key::Left, Key::Right, Key::Up, Key::Down] {
            while ui.key(arrow) {
                picked = plan.step(picked, arrow);
                self.picked = Some(picked);
            }
        }
        ui.dim();
        ui.paper(plan.paper);
        if plan.wide {
            borders(ui, &plan, v);
        }
        let names: Vec<Rect> = (v.walk.stages().iter().enumerate())
            .map(|stage| medal::name_at(ui, &plan, lines, stage))
            .collect();
        medal::path(ui, &plan, &v.walk, &names);
        let mut pressed = None;
        for (i, stage) in v.walk.stages().iter().enumerate() {
            if medal::stage(ui, &plan, lines, v, (i, stage), picked == i) {
                pressed = Some(i);
            }
        }
        if after_box(ui, &plan, lines, v, picked == n) {
            pressed = Some(n);
        }
        let closed = self.head(ui, plan.head, plan.wide, v);
        if pressed.is_some() {
            self.picked = pressed;
        }
        let picked = pressed.unwrap_or(picked);
        let asked = detail::draw(ui, &plan, v, picked, pressed.is_some());
        if closed || ui.key(Key::Escape) {
            return MapAction::Close;
        }
        asked
    }

    /// The card's head: what this is, whose journey and how much of it is done, and the
    /// way out. Whether it was closed.
    fn head<C: Canvas>(&self, ui: &mut Ui<'_, C>, at: Rect, wide: bool, v: &MapView<'_>) -> bool {
        let s = ui.scale;
        let mut row = at;
        let caps = v.hands.platform != Platform::Touch;
        let words = w(W::UiMeClose);
        let cap = keys::cap_of(keys::Input::Key(KeyCode::Escape));
        let mut close_w = ui.measure(Style::Text, words) + 22.0 * s;
        if caps {
            close_w += ui.measure(Style::Small, cap) + 13.0 * s;
        }
        let close = row.cut_right(close_w);
        let close = close.centre_in(close.w, 24.0 * s);
        let id = id!("journey.close");
        let closed = match caps {
            true => ui.button_key(&id, close, words, cap, None),
            false => ui.button_or(id, close, words, None),
        };
        let title = if wide { Style::Display } else { Style::Title };
        let said = w(W::UiMapTitle);
        let y = mid(ui, title, row);
        let tw = ui.text(title, Ink::Bone, row.x, y, said);
        // Who, and how far: the name alone goes first where the bar is narrow.
        let done = say(
            W::UiMeJourneyDone,
            &[
                ("n", Arg::Int(v.walk.done() as i64)),
                ("max", Arg::Int(v.walk.stages().len() as i64)),
            ],
        );
        let body = v.walk.build.body_def(v.walk.pack).map_or("", |b| {
            find("body", &b.key, "name").unwrap_or(b.name.as_str())
        });
        let binding = w(match v.walk.bound() {
            true => W::BindingBound,
            false => W::BindingUnbound,
        });
        let join = w(W::RulesJoin);
        let whole: Vec<&str> = [v.name, body, binding, done.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        let room = row.w - tw - 24.0 * s;
        let line = (0..whole.len())
            .map(|skip| whole[skip..].join(join))
            .find(|line| ui.measure(Style::Text, line) <= room);
        if let Some(line) = line {
            let x = row.x + row.w - 12.0 * s - ui.measure(Style::Text, &line);
            let y = mid(ui, Style::Text, row);
            ui.text(Style::Text, Ink::Dim, x.round(), y, &line);
        }
        closed
    }
}

/// The top of a line of `style` whose capitals stand in the middle of `r`'s height.
fn mid<C: Canvas>(ui: &Ui<'_, C>, style: Style, r: Rect) -> f32 {
    (r.y + (r.h - (ui.line_of(style) - 6.0 * ui.scale)) * 0.5).round()
}

/// A line round `r`, `wide` pixels.
fn outline<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, wide: f32, color: [f32; 4]) {
    for side in [
        Rect::new(r.x, r.y, r.w, wide),
        Rect::new(r.x, r.y + r.h - wide, r.w, wide),
        Rect::new(r.x, r.y, wide, r.h),
        Rect::new(r.x + r.w - wide, r.y, wide, r.h),
    ] {
        ui.canvas.rect(side.x, side.y, side.w, side.h, color);
    }
}

/// Where the way goes from one place of the world into another: a dotted line down to the
/// way, and the two places' names at its sides.
fn borders<C: Canvas>(ui: &mut Ui<'_, C>, plan: &Plan, v: &MapView<'_>) {
    let s = ui.scale;
    let stages = v.walk.stages();
    for (i, pair) in stages.windows(2).enumerate() {
        if pair[0].zone == pair[1].zone {
            continue;
        }
        let (a, b) = (plan.at[i], plan.at[i + 1]);
        let x = ((a.0 + b.0) * 0.5).round();
        let foot = (a.1 + b.1) * 0.5 - 6.0 * s;
        let top = plan.body.y;
        ui.dots((x, top), (x, foot), 5.0 * s, palette::PAPER_EDGE);
        let (from, to) = (
            crate::words::place(&pair[0].zone).0,
            crate::words::place(&pair[1].zone).0,
        );
        let fw = ui.measure(Style::Small, from);
        let y = top + s;
        ui.text(Style::Small, Ink::Dim, x - 7.0 * s - fw, y, from);
        ui.text(Style::Small, Ink::Dim, x + 7.0 * s, y, to);
    }
}

/// What the world offers after the last stage: a box at the way's end, lit once the
/// character is bound. Whether it was pressed.
fn after_box<C: Canvas>(
    ui: &mut Ui<'_, C>,
    plan: &Plan,
    lines: Lines,
    v: &MapView<'_>,
    picked: bool,
) -> bool {
    let s = ui.scale;
    let bound = v.walk.bound();
    let title = w(W::UiMapAfter);
    let spot = ui.spot(&id!("journey.after"), plan.after, title, picked);
    let was = ui.set_ground(Ground::Paper);
    ui.inset(plan.after);
    let line = match (picked || spot.focused, bound) {
        (true, _) => Some(palette::INK),
        (false, true) => Some(palette::INK_GREEN),
        _ if spot.hot => Some(palette::INK_DIM),
        _ => None,
    };
    if let Some(line) = line {
        outline(ui, plan.after, s, line);
    }
    let inner = plan.after.inset(6.0 * s);
    let (ink, small) = match bound {
        true => (Ink::Bone, Ink::Bone),
        false => (Ink::Off, Ink::Off),
    };
    ui.text(Style::Title, ink, inner.x, inner.y - s, title);
    let mut y = inner.y + lines.name + s;
    for thing in &v.walk.pack.after {
        let said = after_line(thing);
        let x = inner.x + 11.0 * s;
        // (A small frame's box has no room for every line of a longer list: the
        // description under the map says them all.)
        if y + lines.small > plan.after.y + plan.after.h - 2.0 * s
            || ui.measure(Style::Small, said) > inner.x + inner.w - x + 2.0 * s
        {
            continue;
        }
        let tint = match bound {
            true => palette::INK_GREEN,
            false => palette::INK_OFF,
        };
        ui.canvas
            .image(inner.x, y + s, 7.0 * s, 7.0 * s, "mark_here", tint);
        ui.text(Style::Small, small, x, y, said);
        y += lines.small;
    }
    ui.set_ground(was);
    spot.pressed
}

/// What the world offers after the last stage, a line of the table by its key.
fn after_line(thing: &AfterDef) -> &str {
    find("stage", "after", &thing.key).unwrap_or(&thing.text)
}

/// The id of a stage's place on the map.
fn stage_id(stage: &StageDef) -> Id {
    Id::of("journey.stage", &stage.key)
}
