//! The bodies drawn into a screen (LOOK.md 5): the selector's (CLIENT.md 4.2) and the
//! equipment window's. Where the camera stands, how the body is turned to it, and what it
//! does until it is dragged: before the game it sways, in the equipment window it turns.

use std::hash::{Hash, Hasher};

use super::stand::{SWAY, Stand};
use super::*;
use crate::avatars::Moment;
use crate::render::{fov_y_deg, view_proj_zoomed};

/// The yaw of a doll at rest. Its camera stands on `+X` looking at `-X` and a model faces
/// `+X` (MODELS.md 2): this is the front, turned so that the weapon arm (`-Y`, the
/// screen's left) comes nearer. Until 2026-12-23 it was 180, the back.
const DOLL_YAW: f32 = 28.0;

/// The doll turns once in this many seconds until it is dragged: from the three quarters
/// through the full front, so that the face is what is seen first and longest.
const DOLL_TURN_S: f32 = 20.0;

/// The turn gathers its speed over this long.
const DOLL_EASE_S: f32 = 1.0;

/// The doll's lens: the game's field of view divided by this, 30 degrees up and down, so
/// that what is nearer the camera is not drawn wide.
const DOLL_ZOOM: f32 = 2.5;

/// How far its camera stands from the body's middle, and how high, looking level: 80 units
/// of height in view, for a colossus with a crest (69) and the floor under it.
const DOLL_DISTANCE: f32 = 150.0;
const DOLL_EYE: f32 = 31.0;

/// The same before the game, where a weapon is held up beside the head (`stand`): 90 units
/// of height in view, for a musket's muzzle over a colossus's shoulder (78). As much
/// higher as it is further off, so that the feet stand where they stood: on the scene's
/// own ground (`gm_stage`).
const STAGE_DISTANCE: f32 = 168.0;
const STAGE_EYE: f32 = DOLL_EYE * STAGE_DISTANCE / DOLL_DISTANCE;

/// Before the game the body sways once to and fro in this many seconds: whoever reads what
/// it is made of looks at its face for as long as that takes, and never at its back.
const SWAY_S: f32 = 14.0;

/// A rectangle narrower than this many units at that distance is looked at from further
/// back: the widest body with its arms at its sides, whichever way it is turned.
const DOLL_WIDTH: f32 = 52.0;

/// The same before the game: a great axe's head stands 28 units off the body's middle.
const STAGE_WIDTH: f32 = 60.0;

/// The paperdoll of a frame (LOOK.md 5): the panel's rectangle, its camera, its bodies.
pub(super) struct Doll {
    pub(super) rect: ui::Rect,
    pub(super) vp: Mat4,
    pub(super) draws: Vec<CharacterDraw>,
}

/// How the doll is turned from one frame to the next: slowly round by itself, or to and
/// fro, from the front, until the first drag; then it stays where it is left, until
/// another body is shown or the screen is opened again.
#[derive(Default)]
pub(super) struct DollSpin {
    /// What is shown, `None` while no screen shows a body.
    of: Option<u64>,
    /// Seconds it has been shown, and seconds it has turned by itself.
    shown: f32,
    time: f32,
    /// The toolkit's turn (it only ever grows by drags) when this began, and last frame.
    from: f32,
    last: f32,
    dragged: bool,
}

impl DollSpin {
    fn closed(&mut self) {
        self.of = None;
    }

    /// The body's yaw this frame, in degrees; `turn` is the drags' sum in turns. By itself
    /// it goes to and fro between the two yaws of `sway`, from the first; round without.
    fn yaw(&mut self, of: u64, turn: f32, dt: f32, sway: Option<(f32, f32)>) -> f32 {
        if self.of != Some(of) {
            *self = DollSpin {
                of: Some(of),
                from: turn,
                last: turn,
                ..Default::default()
            };
        }
        self.dragged |= turn != self.last;
        self.last = turn;
        self.shown += dt;
        if !self.dragged {
            self.time += dt;
        }
        let t = self.time;
        let by_itself = if let Some((from, to)) = sway {
            from + (to - from) * (0.5 - 0.5 * (t / SWAY_S * std::f32::consts::TAU).cos())
        } else {
            // The speed rises evenly over the ease: the distance is its square, then a line.
            let turned = if t < DOLL_EASE_S {
                t * t / (2.0 * DOLL_EASE_S)
            } else {
                t - DOLL_EASE_S * 0.5
            } / DOLL_TURN_S;
            DOLL_YAW - turned * 360.0
        };
        (by_itself + (turn - self.from) * 360.0).rem_euclid(360.0)
    }
}

/// The doll's camera, for a rectangle of this shape: the one before the game, or the
/// equipment window's.
pub(super) fn doll_view(aspect: f32, stage: bool) -> Mat4 {
    let high = 2.0 * (fov_y_deg() / DOLL_ZOOM * 0.5).to_radians().tan();
    let (distance, eye, width) = if stage {
        (STAGE_DISTANCE, STAGE_EYE, STAGE_WIDTH)
    } else {
        (DOLL_DISTANCE, DOLL_EYE, DOLL_WIDTH)
    };
    let back = distance.max(width / (high * aspect.max(0.1)));
    view_proj_zoomed(Vec3::new(back, 0.0, eye), 180.0, 0.0, aspect, DOLL_ZOOM)
}

/// What the selector shows, as one number: the screen, the body and what it wears. (Not
/// the build: points placed on the next screen do not turn the body back to the front.)
fn shown_key(front: &Front) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    front.screen.name().hash(&mut h);
    if let Some((build, model, worn)) = front.shown() {
        (build.body, gm_model::rig::frame_index(build.frame)).hash(&mut h);
        model.hash(&mut h);
        worn.hash(&mut h);
    }
    h.finish()
}

/// How the body the selector shows stands with what it holds.
fn stand_of(content: &Content, front: &Front) -> Option<Stand> {
    let worn = front.shown()?.2?;
    let model = |place: usize| template_model(content, Some(worn[place].as_str()));
    Stand::with(model(0).as_deref(), model(1).as_deref())
}

impl App {
    /// The paperdoll (LOOK.md 5): the own body as the equip panel shows it, idle, facing
    /// its camera and turning until it is dragged, with what it holds, drawn into the
    /// panel's rectangle; on the selector (CLIENT.md 4.2) the character or the body
    /// shown, swaying, in the stance its weapon asks for. Nothing without a panel this frame.
    pub(super) fn doll_frame(&mut self, frame_dt: f32) -> Option<Doll> {
        let Some((rect, turn)) = self.screens.ui.paperdolls.first().map(|d| (d.rect, d.turn))
        else {
            self.doll.closed();
            return None;
        };
        let stage = self.screens.front_up;
        let front = self.screens.front.as_ref().filter(|_| stage);
        let stand = front.and_then(|f| stand_of(&self.content, f));
        let sway = stage.then(|| stand.map_or(SWAY, |s| s.sway));
        let of = front.map_or(0, shown_key);
        let yaw = self.doll.yaw(of, turn, frame_dt.max(0.0), sway);
        let shown = rect.w > 1.0 && rect.h > 1.0;
        let draws = if !shown {
            Vec::new()
        } else if stage {
            let stand = stand.map(|s| (s.clip, s.at(self.doll.shown)));
            self.doll_on_selector(frame_dt, yaw, stand)
        } else {
            self.doll_of_own(frame_dt, yaw)
        };
        let vp = doll_view(rect.w / rect.h.max(1.0), stage);
        Some(Doll { rect, vp, draws })
    }

    /// The selector's body (CLIENT.md 4.2): the character or the archetype shown, in the
    /// open, with what it wears (the hub's list names the templates), as the zone draws
    /// it; a new character's body stands bare, as it enters. The selector shows the
    /// weapon in the hand: a showcase, not a body in the world; it stands as `stand` says.
    fn doll_on_selector(
        &mut self,
        frame_dt: f32,
        yaw: f32,
        stand: Option<Moment>,
    ) -> Vec<CharacterDraw> {
        let Some(a) = self.active.as_mut() else {
            return Vec::new();
        };
        let Some((build, model, worn)) = self.screens.front.as_ref().and_then(|f| f.shown()) else {
            return Vec::new();
        };
        let frame = gm_model::rig::frame_index(build.frame);
        let place = |i: usize| worn.map(|w| w[i].as_str());
        let prop = template_prop(&mut self.content, Some(a), place(0));
        let off = template_prop(&mut self.content, Some(a), place(1));
        let key = body_key(
            self.screens.front.as_ref().and_then(|f| f.pack()),
            build.body,
        );
        // Nobody for the moment in which only another's model is here (a browser fetches them).
        if model.is_none() && self.content.look_to_come(key, frame) {
            return Vec::new();
        }
        let (overlay, hide, patches) =
            template_overlay(&mut self.content, Some(a), worn, key, frame);
        let body = Body {
            key: DOLL,
            origin: Vec3::new(0.0, 0.0, 24.0),
            yaw,
            pitch: 0.0,
            anim: gm_core::sim::anim::IDLE,
            crouched: false,
            frame,
            aspects: build.aspects.0,
            body: build.body,
            named: None,
            status: 0,
            model,
            distance: 0.0,
            lit: 0.0,
            prop,
            off,
            worn: overlay,
            hide,
            patches,
            sheathed: false,
        };
        a.avatars
            .doll(&body, stand, frame_dt, &self.bsp, &a.renderer.characters)
    }

    /// The own body on the equip panel, with what it holds and wears in the zone.
    fn doll_of_own(&mut self, frame_dt: f32, yaw: f32) -> Vec<CharacterDraw> {
        let Some(a) = self.active.as_mut() else {
            return Vec::new();
        };
        let Some(o) = self.online.as_ref() else {
            return Vec::new();
        };
        let Some(c) = o.client.as_ref() else {
            return Vec::new();
        };
        let build = &c.sheet.build;
        let look = o.looks.get(&c.my_id).copied().unwrap_or_default();
        let frame = gm_model::rig::frame_index(build.frame);
        let worn = worn_overlay(
            &mut self.content,
            Some(a),
            &o.props,
            look,
            body_key(o.pack.as_ref(), build.body),
            frame,
        );
        let body = Body {
            key: DOLL,
            origin: Vec3::new(0.0, 0.0, 24.0),
            yaw,
            pitch: 0.0,
            anim: gm_core::sim::anim::IDLE,
            crouched: false,
            frame,
            aspects: build.aspects.0,
            body: build.body,
            named: None,
            status: 0,
            model: o.names.get(&c.my_id).and_then(|n| n.2),
            distance: 0.0,
            lit: 0.0,
            prop: held_prop(&mut self.content, Some(a), &o.props, look),
            off: off_prop(&mut self.content, Some(a), &o.props, look),
            worn: worn.0,
            hide: worn.1,
            patches: worn.2,
            sheathed: look.sheathed,
        };
        a.avatars
            .doll(&body, None, frame_dt, &self.bsp, &a.renderer.characters)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a point of the body stands on the screen (x to the right, y up, -1 to 1) and
    /// how far from the camera, for a body turned by `yaw`.
    fn seen(point: Vec3, yaw: f32, aspect: f32, stage: bool) -> (f32, f32, f32) {
        let at = Mat4::from_rotation_z(yaw.to_radians()).transform_point3(point);
        let clip = doll_view(aspect, stage) * at.extend(1.0);
        (clip.x / clip.w, clip.y / clip.w, clip.w)
    }

    /// How much of the body's forward points at its camera, which stands on `+X`.
    fn faces(yaw: f32) -> f32 {
        yaw.to_radians().cos()
    }

    #[test]
    fn at_rest_the_body_faces_its_camera_with_the_weapon_arm_forward() {
        for sway in [None, Some(SWAY)] {
            let yaw = DollSpin::default().yaw(1, 0.0, 0.0, sway);
            let to_camera = faces(yaw);
            assert!(to_camera > 0.8, "{to_camera}");
            assert!(
                to_camera < 0.95,
                "three quarters, not a passport: {to_camera}"
            );
            let right = seen(Vec3::new(0.0, -20.0, 30.0), yaw, 1.0, sway.is_some());
            let left = seen(Vec3::new(0.0, 20.0, 30.0), yaw, 1.0, sway.is_some());
            assert!(right.0 < 0.0 && left.0 > 0.0, "{right:?} {left:?}");
            assert!(right.2 < left.2, "the weapon arm is the nearer one");
        }
    }

    #[test]
    fn the_feet_stand_on_the_scenes_ground_from_either_camera() {
        let feet = |stage| seen(Vec3::ZERO, 0.0, 1.0, stage).1;
        assert!((feet(true) - feet(false)).abs() < 1e-3);
    }

    /// PLAY-A A-37: whoever took his time over the texts looked at a cloak.
    #[test]
    fn before_the_game_it_sways_and_never_turns_its_back_until_a_drag() {
        let mut spin = DollSpin::default();
        let mut last = spin.yaw(1, 0.0, 0.0, Some(SWAY));
        assert_eq!(last, SWAY.0);
        let (mut least, mut most) = (f32::MAX, f32::MIN);
        for _ in 0..60 * 60 {
            let yaw = spin.yaw(1, 0.0, 1.0 / 60.0, Some(SWAY));
            assert!(faces(yaw) > 0.85, "{yaw}");
            let step = (yaw - last + 180.0).rem_euclid(360.0) - 180.0;
            assert!(step.abs() < 0.25, "no jump: {last} to {yaw}");
            let turned = (yaw + 180.0).rem_euclid(360.0) - 180.0;
            (least, most, last) = (least.min(turned), most.max(turned), yaw);
        }
        assert!((least - SWAY.1).abs() < 0.1 && (most - SWAY.0).abs() < 0.1);
        // A drag of half a turn shows the back, and there it stays.
        let back = spin.yaw(1, 0.5, 0.1, Some(SWAY));
        assert!((back - (last + 180.0).rem_euclid(360.0)).abs() < 0.5);
        assert_eq!(spin.yaw(1, 0.5, 9.0, Some(SWAY)), back);
    }

    #[test]
    fn the_whole_body_is_in_view_whatever_the_rectangle_and_the_turn() {
        for aspect in [0.45, 0.7, 1.0, 1.1, 2.0] {
            for step in 0..24 {
                let yaw = step as f32 * 15.0;
                // The feet, the hands and the shoulders, and the tallest crest.
                for (y, z) in [(24.0, 0.0), (24.0, 30.0), (24.0, 56.0), (6.0, 69.0)] {
                    for y in [-y, y] {
                        for stage in [false, true] {
                            let (sx, sy, _) = seen(Vec3::new(0.0, y, z), yaw, aspect, stage);
                            assert!(
                                sx.abs() < 1.0 && sy.abs() < 1.0,
                                "aspect {aspect}, yaw {yaw}, {y} {z}: {sx} {sy}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn it_turns_once_in_twenty_seconds_until_a_drag_and_begins_again_for_another() {
        let mut spin = DollSpin::default();
        let first = spin.yaw(1, 0.0, 0.0, None);
        assert_eq!(first, DOLL_YAW);
        // Eased in: half a second lost to the first one.
        for _ in 0..205 {
            spin.yaw(1, 0.0, 0.1, None);
        }
        let round = spin.yaw(1, 0.0, 0.0, None);
        assert!((round - DOLL_YAW).abs() < 0.5, "{round}");
        // A drag of an eighth takes over at once, and the body stays there.
        let held = spin.yaw(1, 0.125, 0.1, None);
        assert!((held - round - 45.0).abs() < 0.5, "{held}");
        assert_eq!(spin.yaw(1, 0.125, 5.0, None), held);
        // Another body: the front again, turning.
        assert_eq!(spin.yaw(2, 0.125, 0.0, None), DOLL_YAW);
        let on = spin.yaw(2, 0.125, 2.0, None);
        assert!((on - (DOLL_YAW - 27.0)).abs() < 0.5, "by the front: {on}");
        // The screen closed and opened again.
        spin.yaw(2, 0.3, 0.1, None);
        spin.closed();
        assert_eq!(spin.yaw(2, 0.3, 0.0, None), DOLL_YAW);
    }
}
