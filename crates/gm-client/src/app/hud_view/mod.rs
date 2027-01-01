//! The HUD (LOOK.md 3): what a player looks at every second. A frame of the toolkit of its
//! own, drawn under the screens: the facts are read from the zone's state in `facts.rs`
//! and drawn from there on by pieces that know nothing of the connection, so a test
//! lays the same HUD out on a recorder. Everything a player can read is on the record
//! (`hud.cell.<n>`, `hud.item.<key>`, `hud.hp`, `hud.tracker`, `hud.target` ...).

use super::*;
// The toolkit's own (a style here is a text's, not a control style: `gm_core::vocab::Mode`).
use crate::ui::{FaceId, Id, Ink, Rect, Style};

mod cells;
pub(crate) use cells::*;
mod layout;
pub(crate) use layout::*;
mod state;
pub(crate) use state::*;
mod doors;
pub(crate) use doors::{Keys, Won, out_of_here};
mod order;
pub(crate) use order::OrderState;
mod after;
mod facts;
pub(crate) use facts::*;
mod side;
pub(crate) use side::*;
mod clear;
mod smith;
use clear::*;
mod world;
pub(crate) use world::mark_tags;
use world::*;
mod own;
use own::*;
pub(crate) use own::{MateRow, mate_row_at};
mod bar;
use bar::*;
mod foe;
use foe::*;
mod tracker;
use tracker::*;
mod teacher;
pub(crate) use teacher::*;
mod fingers;
use fingers::*;
mod sight;
pub(crate) use sight::SightFacts;
use sight::{hud_sight, sight_on};
mod waits;
pub(crate) use waits::WaitFacts;
use waits::hud_waits;

/// What the HUD asks of its canvas beside what the toolkit's has: a disc or a part of
/// one (a finger's stick and its round buttons), and one layer for everything. A canvas
/// without them (a test's recorder) draws no disc and has no layers.
pub(crate) trait HudCanvas: ui::Canvas {
    /// A disc, or the part of one between two turns; `false` from a canvas that draws
    /// none.
    fn wedge(&mut self, centre: Vec2, radius: f32, from: f32, to: f32, color: [f32; 4]) -> bool {
        let _ = (centre, radius, from, to, color);
        false
    }

    /// Everything goes on the first layer, in call order, while this is on: the HUD lies
    /// under the screens, and a window's plate (the first layer, drawn after) covers
    /// every word of it, which words on the ink's layer would show through. (The same
    /// canvas type as the screens': the toolkit is compiled once.)
    fn one_layer(&mut self, on: bool) {
        let _ = on;
    }
}

#[cfg(test)]
impl HudCanvas for crate::ui::tests::Recorder {
    fn one_layer(&mut self, on: bool) {
        self.layer = ui::LAYER_PLATES;
        self.one_layer = on;
    }
}

impl HudCanvas for Hud {
    fn wedge(&mut self, centre: Vec2, radius: f32, from: f32, to: f32, color: [f32; 4]) -> bool {
        Hud::wedge(self, centre, radius, from, to, color);
        true
    }

    fn one_layer(&mut self, on: bool) {
        self.set_layer(ui::LAYER_PLATES);
        self.one_layer = on;
    }
}

/// What a frame hands the HUD beside the zone's state (`HudFacts`): what is over the
/// bodies, the camera's side of things, and a finger's controls.
pub(crate) struct HudView<'a> {
    /// The names over the bodies in sight (LOOK.md 13), and the world's signs.
    pub tags: &'a [Tag],
    /// The body whose plate stands at the top (`TargetSeen::id`).
    pub picked: Option<u32>,
    /// Where the own body stands (the eye where there is none).
    pub stand: Vec3,
    /// The numbers floating over the bodies (LOOK.md 13.8).
    pub pops: &'a [crate::fx::Pop],
    /// The frame is seen from the own eyes: the own numbers have no head to float over
    /// and sit under the aim instead.
    pub first_person: bool,
    /// The own body was just hurt: 1 running down to 0, the frame's red edge.
    pub hurt: f32,
    /// The scale somebody chose (0: by the frame's size), as the screens are told it.
    pub chosen: u8,
    /// The combo counter (MODES.md 4.6): hits in the chain, and seconds since the last.
    pub combo: (u32, f32),
    /// The frame's zoom: a scope's, or a closer look's (1 without).
    pub zoom: f32,
    /// A finger's controls (MODES.md 5.6): the buttons and which are held, and the
    /// stick's centre and knob while one holds it.
    pub touch: TouchHud<'a>,
    /// A finger was seen (WEB.md 3.5): no key caps, small print in the text face.
    pub fingers: bool,
    /// What the screens drew over the HUD in the frame before and may still be there: the
    /// plates of what the game says, the chat's.
    pub over: &'a [Rect],
    /// The windows that were up in the frame before.
    pub windows: &'a [Rect],
}

#[derive(Default)]
pub(crate) struct TouchHud<'a> {
    pub buttons: &'a [(TouchButton, ui::Rect)],
    pub held: Vec<TouchButton>,
    pub stick: Option<((f32, f32), (f32, f32))>,
}

/// What a tag is of: a body, by whose side it is on (`side_of`), or a thing of the map.
/// The plate's line and the mark before the name say it, not a colour alone (START.md 7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TagSide {
    Body(BodySide),
    /// A stall and who keeps it.
    Seller,
    /// A board of the world (`Bsp::signs`): a place's name.
    Sign,
}

/// A name over a body or a board (LOOK.md 13): where it is, what it says, whose side it
/// is on, how far from the eye, the element's icon before the name where the body has
/// one, and its health as a part of the whole when the frame knows both.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tag {
    /// The body's entity; `None` for a thing of the map.
    pub of: Option<u32>,
    pub at: Vec3,
    pub name: String,
    pub side: TagSide,
    pub dist: f32,
    pub element: Option<gm_core::matrix::Element>,
    pub health: Option<f32>,
    /// A sign's arm: the way it points in the world.
    pub points: Option<Vec3>,
}

/// Say of something the HUD drew what a widget says of itself (`Ui::saw`): its id, its
/// words and where it is, for the scripts, the tests and the words' net.
pub(super) fn saw<C: ui::Canvas>(ui: &mut Ui<'_, C>, id: Id, text: &str, rect: Rect) {
    ui.saw(ui::Seen {
        id: Some(id),
        text: text.to_string(),
        rect,
        style: Style::Small,
        ..ui::Seen::default()
    });
}

/// Where a world point is on a screen of `size` pixels; `None` behind the camera.
pub(crate) fn project(view_proj: glam::Mat4, size: (f32, f32), point: Vec3) -> Option<(f32, f32)> {
    let clip = view_proj * point.extend(1.0);
    if clip.w <= 1.0 {
        return None;
    }
    let (x, y) = (clip.x / clip.w, clip.y / clip.w);
    Some(((x + 1.0) * 0.5 * size.0, (1.0 - y) * 0.5 * size.1))
}

/// The HUD of one frame (LOOK.md 3): a frame of the toolkit on one layer of `canvas`,
/// with `state` its memory (the screens have their own). Returns where everything stands,
/// for the lanes of what the game says (`notice.rs`) and for a finger's controls.
pub(crate) fn build_hud<C: HudCanvas>(
    canvas: &mut C,
    state: &mut ui::UiState,
    input: &ui::UiInput,
    facts: &HudFacts,
    vp: glam::Mat4,
    view: HudView<'_>,
) -> HudPlaces {
    canvas.one_layer(true);
    let mut ui = Ui::begin_at(canvas, state, input, "hud", PANEL_UNITS, view.chosen);
    ui.touch = view.fingers;
    let layout = draw_hud(&mut ui, facts, vp, &view);
    ui.canvas.one_layer(false);
    ui.end();
    canvas.one_layer(false);
    layout
}

/// Everything of the HUD, in the order it lies: the hurt edge, the names and the numbers
/// over the bodies, the way to the goal, the aim, a finger's controls; then the plates:
/// the own body, the squad, the one fought, the tracker, the statuses and the bar.
pub(crate) fn draw_hud<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    facts: &HudFacts,
    vp: glam::Mat4,
    view: &HudView<'_>,
) -> HudPlaces {
    let mut layout = HudPlaces::of(ui, facts.cells.iter().map(|c| c.count.is_some()));
    hud_hurt(ui, view.hurt);
    // What follows the world keeps clear of the plates that stand still: the way first (one
    // more plate where it is off the frame), then the names, of it too.
    let mut still = plates(ui, facts, &layout, view);
    let way = facts
        .goal
        .as_ref()
        .and_then(|goal| way_of(ui, vp, goal, &still.all));
    let mut marks = match &way {
        Some(Way::There { mark, words, .. }) => vec![*mark, *words],
        Some(Way::Edge { plate, .. }) => {
            still.all.push(*plate);
            Vec::new()
        }
        None => Vec::new(),
    };
    // What the Yard's teacher says stands over his head, and the names keep off it. Not while a
    // window is up: under it, it ran down across the bar (TB-221 review, F3).
    let speech = facts.speech.as_ref().filter(|_| view.windows.is_empty());
    let said = speech.and_then(|speech| hud_speech(ui, vp, speech, &marks, &still.all));
    marks.extend(said);
    // A giver of questions with one not heard here: a mark where his words would stand.
    if let (Some(at), None, true) = (facts.asks, speech, view.windows.is_empty()) {
        let (s, size) = (ui.scale, ui.size());
        if let Some((x, y)) = project(vp, size, at) {
            let side = 20.0 * s;
            let r = Rect::new(
                (x - side * 0.5).round(),
                (y - side - 28.0 * s).round(),
                side,
                side,
            );
            ui.canvas.image(r.x, r.y, r.w, r.h, "mark_new", [1.0; 4]);
            saw(ui, Id::lit("hud.asks"), "", r);
            marks.push(r);
        }
    }
    hud_tags(
        ui,
        vp,
        (view.tags, view.picked, view.stand),
        &marks,
        &still.all,
    );
    // The Classic style aims with the pointer: no sight, and no way's mark that fades under it.
    let aims = facts.style != gm_core::vocab::Mode::Rpg;
    let sight = facts.sight.as_ref().filter(|_| aims);
    if let (Some(goal), Some(way)) = (&facts.goal, way) {
        hud_goal(ui, goal, way, sight.is_some());
    }
    hud_pops(ui, vp, view.pops, view.first_person);
    hud_aim(ui, view.combo);
    if let Some(sight) = sight {
        hud_sight(ui, sight, view.zoom);
    }
    hud_touch(ui, &view.touch, facts);
    if let Some(gun) = &facts.gun {
        hud_gun(ui, gun, view.zoom, &layout);
    }
    let Some(own) = &facts.own else {
        return layout;
    };
    hud_own(ui, own, &layout);
    hud_squad(ui, &facts.squad, &layout);
    if let Some(plate) = squad_plate(&facts.squad, &layout) {
        layout.squad = plate;
    }
    if let Some(target) = &facts.target {
        hud_target(ui, target, &layout, still.target);
        layout.target = still.target;
    }
    if let Some(tracker) = &facts.tracker {
        // Under a window's edge it would show half of a line: it steps back while one lies
        // over it, and keeps its place (what stands under it does not jump).
        let paper = still.tracker;
        let bottom = if view.windows.iter().any(|w| w.meet(paper).is_some()) {
            paper.y + paper.h
        } else {
            hud_tracker(ui, tracker, (facts.style, facts.platform), paper)
        };
        layout.under_tracker(bottom);
    }
    if facts.commanding {
        hud_command(ui, &mut layout);
    }
    if let Some(waits) = &facts.waits {
        hud_waits(ui, waits, &mut layout);
    }
    hud_statuses(ui, &facts.statuses, &layout);
    hud_hotbar(ui, facts, &layout);
    layout
}

#[cfg(test)]
mod kit_tests;
#[cfg(test)]
mod tests;
