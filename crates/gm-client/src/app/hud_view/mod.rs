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
mod facts;
pub(crate) use facts::*;
mod world;
pub(crate) use world::mark_tags;
use world::*;
mod own;
use own::*;
mod bar;
use bar::*;
mod foe;
use foe::*;
mod tracker;
use tracker::*;
mod fingers;
use fingers::*;

/// What the HUD draws beside what the toolkit's canvas has: a disc or a part of one (a
/// finger's stick and its round buttons). A canvas without it (a test's recorder) draws
/// none.
pub(crate) trait HudCanvas: ui::Canvas {
    /// A disc, or the part of one between two turns; `false` from a canvas that draws
    /// none.
    fn wedge(&mut self, centre: Vec2, radius: f32, from: f32, to: f32, color: [f32; 4]) -> bool {
        let _ = (centre, radius, from, to, color);
        false
    }
}

#[cfg(test)]
impl HudCanvas for crate::ui::tests::Recorder {}

impl HudCanvas for Hud {
    fn wedge(&mut self, centre: Vec2, radius: f32, from: f32, to: f32, color: [f32; 4]) -> bool {
        Hud::wedge(self, centre, radius, from, to, color);
        true
    }
}

/// The HUD's canvas: the frame's own, on one layer. The HUD lies under the screens: a
/// window's plate (the first layer, drawn after) covers every word of it, which words on
/// the ink's layer would show through.
pub(crate) struct Flat<'c, C>(pub &'c mut C);

impl<C: ui::Canvas> ui::Canvas for Flat<'_, C> {
    fn size(&self) -> (f32, f32) {
        self.0.size()
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        self.0.rect(x, y, w, h, color);
    }
    fn text(&mut self, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        ui::Canvas::text(self.0, x, y, scale, color, text);
    }
    fn text_in(&mut self, face: FaceId, x: f32, y: f32, scale: f32, color: [f32; 4], text: &str) {
        ui::Canvas::text_in(self.0, face, x, y, scale, color, text);
    }
    fn width_in(&self, face: FaceId, scale: f32, text: &str) -> f32 {
        ui::Canvas::width_in(self.0, face, scale, text)
    }
    fn metrics(&self, face: FaceId) -> (f32, f32) {
        ui::Canvas::metrics(self.0, face)
    }
    fn has_face(&self, face: FaceId) -> bool {
        ui::Canvas::has_face(self.0, face)
    }
    fn image(&mut self, x: f32, y: f32, w: f32, h: f32, piece: &str, color: [f32; 4]) -> bool {
        ui::Canvas::image(self.0, x, y, w, h, piece, color)
    }
    fn frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        piece: &str,
        scale: f32,
        color: [f32; 4],
    ) -> bool {
        ui::Canvas::frame(self.0, x, y, w, h, piece, scale, color)
    }
    fn icon(&mut self, x: f32, y: f32, side: f32, key: &str, color: [f32; 4]) -> bool {
        ui::Canvas::icon(self.0, x, y, side, key, color)
    }
    // One layer: `layer` is nothing here.
}

impl<C: HudCanvas> HudCanvas for Flat<'_, C> {
    fn wedge(&mut self, centre: Vec2, radius: f32, from: f32, to: f32, color: [f32; 4]) -> bool {
        self.0.wedge(centre, radius, from, to, color)
    }
}

/// What a frame hands the HUD beside the zone's state (`HudFacts`): what is over the
/// bodies, the camera's side of things, and a finger's controls.
pub(crate) struct HudView<'a> {
    /// The names over the bodies in sight (LOOK.md 13), and the world's signs.
    pub tags: &'a [Tag],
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
    /// The scope's zoom this frame (1 without).
    pub zoom: f32,
    /// A finger's controls (MODES.md 5.6): the buttons and which are held, and the
    /// stick's centre and knob while one holds it.
    pub touch: TouchHud<'a>,
    /// A finger was seen (WEB.md 3.5): no key caps, small print in the text face.
    pub fingers: bool,
}

#[derive(Default)]
pub(crate) struct TouchHud<'a> {
    pub buttons: &'a [(TouchButton, ui::Rect)],
    pub held: Vec<TouchButton>,
    pub stick: Option<((f32, f32), (f32, f32))>,
}

/// Whose side a tag's body is on: the plate's line and the mark before the name say it,
/// not a colour alone (START.md 7.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TagSide {
    /// The own squad, the own party, the own team.
    Friend,
    /// A creature that fights, another team's body.
    Foe,
    /// Anybody else: a stranger in the town, somebody of the town.
    Other,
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
    let mut flat = Flat(canvas);
    let mut ui = Ui::begin_at(&mut flat, state, input, "hud", PANEL_UNITS, view.chosen);
    ui.touch = view.fingers;
    let layout = draw_hud(&mut ui, facts, vp, &view);
    ui.end();
    layout
}

/// Everything of the HUD, in the order it lies: a finger's controls, the hurt edge, the
/// names and the numbers over the bodies, the way to the goal, the aim; then the plates:
/// the own body, the squad, the one fought, the tracker, the statuses and the bar.
pub(crate) fn draw_hud<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    facts: &HudFacts,
    vp: glam::Mat4,
    view: &HudView<'_>,
) -> HudPlaces {
    let mut layout = HudPlaces::of(ui, facts.cells.iter().map(|c| c.count.is_some()));
    hud_touch(ui, &view.touch, facts);
    hud_hurt(ui, view.hurt);
    // The way's mark and its words are where they are: the names keep clear of them.
    let way: Vec<Rect> = facts
        .goal
        .as_ref()
        .and_then(|goal| goal_in_frame(ui, vp, goal))
        .map_or_else(Vec::new, |(mark, plate, _)| vec![mark, plate]);
    hud_tags(ui, vp, view.tags, &way);
    if let Some(goal) = &facts.goal {
        hud_goal(ui, vp, goal, &layout);
    }
    hud_pops(ui, vp, view.pops, view.first_person);
    hud_aim(ui, view.combo);
    if let Some(gun) = &facts.gun {
        hud_gun(ui, gun, view.zoom, &layout);
    }
    let Some(own) = &facts.own else {
        return layout;
    };
    let under = hud_own(ui, own, &layout);
    hud_squad(ui, &facts.squad, &layout, under);
    if let Some(target) = &facts.target {
        hud_target(ui, target, &layout);
    }
    if let Some(tracker) = &facts.tracker {
        let bottom = hud_tracker(ui, tracker, (facts.style, facts.platform), &layout);
        layout.under_tracker(bottom);
    }
    if facts.commanding {
        hud_command(ui, &mut layout);
    }
    hud_statuses(ui, &facts.statuses, &layout);
    hud_hotbar(ui, facts, &layout);
    layout
}

#[cfg(test)]
mod kit_tests;
#[cfg(test)]
mod tests;
