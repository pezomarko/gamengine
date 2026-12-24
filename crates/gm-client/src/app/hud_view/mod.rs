use super::*;

mod cells;
pub(crate) use cells::*;
mod layout;
pub(crate) use layout::*;
mod world;
use world::*;
mod own;
use own::*;
mod bar;
use bar::*;
mod target;
use target::*;
mod fingers;
use fingers::*;

pub(super) fn role_name(role: u8) -> &'static str {
    match role {
        0 => "heal",
        1 => "tank",
        2 => "scout",
        _ => "dps",
    }
}

pub(super) fn order_name(order: &Order) -> &'static str {
    match order {
        Order::Follow => "follow",
        Order::Hold => "hold",
        Order::MoveTo(_) => "move",
        Order::Attack(_) => "attack",
    }
}

/// The HUD of one frame (COMPANIONS.md 6): the own bars, the squad panel, the creature
/// being fought and the messages in every viewport.
/// What the HUD draws besides the own bars: the squad's health, the creature being
/// fought, and the scale it is all drawn at.
pub(crate) struct HudView<'a> {
    /// The names over the bodies in sight (LOOK.md 13).
    pub tags: &'a [Tag],
    /// The numbers floating over the bodies (LOOK.md 13.8).
    pub pops: &'a [crate::fx::Pop],
    /// The frame is seen from the own eyes: the own numbers have no head to float over
    /// and sit under the aim instead.
    pub first_person: bool,
    /// The own body was just hurt: 1 running down to 0, the frame's red edge.
    pub hurt: f32,
    pub squad: &'a [(Option<u16>, bool)],
    /// The other members of the party: name; `None` when no body of that name is here,
    /// else the health the wire carries for it, when it does.
    pub party: &'a [(String, Option<Option<u16>>)],
    pub target: Option<&'a (String, u16, u16)>,
    pub scale: f32,
    /// The bundle's manifest: where the icons' keys come from (LOOK.md 3).
    pub manifest: Option<&'a gm_model::manifest::Manifest>,
    /// Seconds since the client started: the hotbar's flashes run on it.
    pub time: f32,
    /// The own name, for the portrait frame.
    pub own_name: &'a str,
    /// The combo counter (MODES.md 4.6): hits in the chain, and seconds since the last.
    pub combo: (u32, f32),
    /// The gun mode (MODES.md 3.8): whether the body crouches (the cone's base), and the
    /// scope's zoom this frame (1 without).
    pub crouched: bool,
    pub zoom: f32,
    /// The scope is up: the cone the crosshair shows shrinks with it (MODES.md 10.2).
    pub scoped: bool,
    /// A finger's controls (MODES.md 5.6): the buttons and which are held, and the
    /// stick's centre and knob while one holds it.
    pub touch: TouchHud<'a>,
}

#[derive(Default)]
pub(crate) struct TouchHud<'a> {
    pub buttons: &'a [(TouchButton, ui::Rect)],
    pub held: Vec<TouchButton>,
    pub stick: Option<((f32, f32), (f32, f32))>,
}

/// A name over a body (LOOK.md 13): where its head is, what it is called, the colour of
/// its side, and its health as a part of the whole when the frame knows both.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tag {
    pub at: Vec3,
    pub name: String,
    pub ink: [f32; 4],
    pub health: Option<f32>,
}

/// One cell of the hotbar (LOOK.md 3.2), as `--report` and the gate read it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HotbarCell {
    /// The cap of the key that does it (`keys::cap`), as the cell shows it.
    pub key: &'static str,
    /// What the cell does: what its key is bound to, and what a finger on it holds.
    pub action: keys::Action,
    /// The ability's key (an item cell: its template): what the report and the icons are
    /// found by. Never drawn.
    pub ability: String,
    /// What the cell says: the ability's or the item's name (WORDS.md 5.6).
    pub name: String,
    /// `ready`, `cooling`, `unaffordable`, `silenced`, `active`.
    pub state: &'static str,
    /// Of the cooldown, 0 (just used) to 1 (ready).
    pub ready: f32,
    /// Seconds until ready, while cooling.
    pub left_secs: f32,
    /// The stage a chain's window has reached (MODES.md 4.3): 0 outside one, else 2, 3...
    pub stage: u8,
    /// An item cell (LOOK.md 3.2): how many of its stack are carried; `None` for an
    /// ability's cell.
    pub count: Option<u16>,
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

/// The HUD of one frame (COMPANIONS.md 6, LOOK.md 3): a finger's controls, the hurt
/// edge, the names and the numbers over the bodies, the aim and the combo; then, while
/// a zone is played, the gun's crosshair and magazine, the own portrait and bars, the
/// hotbar with the statuses over it, the squad and the party, the creature fought and
/// the messages. All on the first layer, in call order: a screen's plates (the same
/// layer, drawn after) cover it, as they covered the bars before there were layers.
pub(crate) fn build_hud(hud: &mut Hud, online: Option<&Online>, vp: glam::Mat4, view: HudView<'_>) {
    let HudView {
        tags,
        pops,
        first_person,
        hurt,
        squad: squad_view,
        party,
        target,
        scale: s,
        manifest,
        time,
        own_name,
        combo,
        crouched,
        zoom,
        scoped,
        touch,
    } = view;
    let (w, h) = hud.size;
    // The HUD's words: the text face of the bundle, the small one without it.
    let cap = hud.cap();
    let line = (cap + 5.0) * s;
    let skinned = hud.skinned;
    hud_touch(hud, &touch, s, cap);
    hud.set_layer(ui::LAYER_PLATES);
    hud_hurt(hud, hurt, w, h);
    hud_tags(hud, vp, tags, s);
    hud_pops(hud, vp, pops, s, first_person);
    hud_aim(hud, w, h, s, combo);
    let Some(o) = online else { return };
    let Some(c) = &o.client else { return };
    hud_gun(hud, c, s, line, crouched, scoped, zoom);
    let mut y = hud_own(hud, o, c, s, cap, line, skinned, manifest, own_name);
    if skinned {
        hud_hotbar(hud, o, c, s, cap, line, manifest);
    }
    let _ = time;
    y = hud_squad(hud, o, squad_view, s, line, y);
    hud_party(hud, party, s, line, skinned, y);
    hud_target_and_messages(hud, o, target, s, line, w);
}

/// What the ladder asks next (SKILLS.md 5), until the Essence wakes.
fn next_step(o: &Online) -> Option<String> {
    use gm_core::build::locked;
    let l = o.worn.locked;
    let (stage, zone) = if l & locked::SECOND != 0 {
        ("yard", "town")
    } else if l & locked::TRICK != 0 {
        ("gate", "dungeon")
    } else if l & locked::SPELL != 0 {
        ("hall", "dungeon")
    } else if o.worn.essence.is_none() {
        ("warden", "dungeon")
    } else {
        return None;
    };
    // The stage's own line, and where it is done when that is not here (WORDS.md 2.9).
    crate::words::objective(stage, zone, &o.zone_name)
}

/// As much of `text` as fits in `room` pixels.
fn fit(hud: &Hud, s: f32, text: &str, room: f32) -> String {
    fit_in(hud, hud.words(), s, text, room)
}

/// The same in a face.
fn fit_in(hud: &Hud, face: hud::FaceId, s: f32, text: &str, room: f32) -> String {
    let mut out = String::new();
    for c in text.chars() {
        out.push(c);
        if hud.width_in(face, s, &out) > room {
            out.pop();
            break;
        }
    }
    out
}

#[cfg(test)]
mod kit_tests;
