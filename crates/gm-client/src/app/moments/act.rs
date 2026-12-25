//! The rite itself in the game (`crate::act`): what stands still while it is played, where
//! its eye and its light go, and the banner that waits for its end.

use super::*;
use crate::act::{self, Place};

/// The act that is being played.
pub(in crate::app) struct Act {
    began: f32,
    place: Place,
    /// The altar's fires.
    fires: Vec<Vec3>,
    /// `None`: there is no room for an eye beside him, and it is seen from his own.
    shot: Option<act::Shot>,
    /// His first element's colour, or a pale one for a build without.
    ink: [f32; 3],
    /// What is named: the Signature, or that he is bound.
    name: String,
    rung: bool,
    /// What is told as it ends: the banner, and the cell that lights up.
    after: Option<Banner>,
    cell: Option<u8>,
}

/// Of a build that holds no element: candle light.
const PLAIN: [f32; 3] = [1.0, 0.86, 0.62];

impl Moments {
    /// The rite is being played: the HUD and the windows are away, the keys do nothing.
    pub(in crate::app) fn acting(&self) -> bool {
        self.act.is_some()
    }
}

impl App {
    /// The build is bound: the act begins, and `name` is said in it. Nothing of it where the
    /// word came late: he has gone from the altar, fights, is down, or has a window open.
    pub(super) fn act_begins(&mut self, name: &str) {
        let point = self
            .altars
            .iter()
            .copied()
            .find(|at| self.in_reach(std::iter::once(*at)));
        let calm = matches!(self.around(), Now::Calm);
        let (Some(point), true, false) = (point, calm, self.capturing()) else {
            return;
        };
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return;
        };
        let man = c.mover.mv.origin;
        let bodies = c.others_at(c.render_tick(0.0));
        let near: Vec<Vec3> = bodies.iter().filter(|e| e.alive()).map(|e| e.pos).collect();
        let first = c.sheet.build.aspects.iter().next();
        let ink = first.map_or(PLAIN, |e| crate::avatars::ASPECT_COLOURS[e as usize]);
        let props = self.bsp.props();
        let stones = props.iter().filter(|p| p.model.starts_with("altar"));
        let place = Place::of(man, point, stones.map(|p| p.origin));
        let shot = act::shot(solid!(self), &place, &near);
        log::info!(
            "the rite is played: {name:?} at {:?}, {shot:?}",
            place.stone
        );
        self.release_keys();
        self.screens.moments.act = Some(Act {
            began: self.seconds(),
            place,
            fires: place.fires(self.bsp.flames().iter().map(|f| f.origin)),
            shot,
            ink,
            name: name.to_string(),
            rung: false,
            after: None,
            cell: None,
        });
    }

    /// `banner` is told as the act ends; now, when none is played.
    pub(super) fn after_the_act(&mut self, banner: Banner, cell: Option<u8>) {
        match &mut self.screens.moments.act {
            Some(act) => (act.after, act.cell) = (Some(banner), cell),
            None => self.screens.notices.unlock("rite", banner),
        }
    }

    /// The act is over: its time is up, somebody struck him, or he wants no more of it.
    pub(in crate::app) fn act_ends(&mut self) {
        let Some(act) = self.screens.moments.act.take() else {
            return;
        };
        self.view.rig.forget();
        if let Some(banner) = act.after {
            self.screens.notices.unlock("rite", banner);
        }
        // Lit as the word came, behind the act: for its seconds from here on.
        if let Some(cell) = act.cell {
            self.hud_unlocked(cell);
        }
    }

    /// Before the frame is made: the act whose time is up, or whose man is down, is over.
    pub(in crate::app) fn act_step(&mut self) {
        let Some(act) = &self.screens.moments.act else {
            return;
        };
        let client = self.online.as_ref().and_then(|o| o.client.as_ref());
        let alive = client.is_some_and(|c| c.own_alive);
        if !alive || self.seconds() - act.began >= act::LASTS {
            self.act_ends();
        }
    }

    /// The act this frame: he looks at the altar whatever the mouse does, and is seen from
    /// the eye that stands beside him. `own` is the camera the frame has without it.
    pub(in crate::app) fn act_view(&mut self, own: (Vec3, f32, f32)) -> (Vec3, f32, f32) {
        let now = self.seconds();
        let Some(act) = &mut self.screens.moments.act else {
            return own;
        };
        let t = now - act.began;
        if act::named(t) && !std::mem::replace(&mut act.rung, true) {
            self.sound.play(crate::sound::synth::Cue::Chime);
        }
        (self.sim.yaw, self.sim.pitch) = (act.place.yaw(), 0.0);
        let Some(shot) = act.shot else {
            return own;
        };
        self.view.zoom = shot.zoom(t);
        shot.eye(t)
    }

    /// Where the frame is seen from while the act is played, whatever the style's camera:
    /// what turns to the eye turns to this one. The own body is drawn whole before it.
    pub(in crate::app) fn act_eye(&mut self) -> Option<Vec3> {
        let now = self.seconds();
        let act = self.screens.moments.act.as_ref()?;
        let (eye, _, _) = act.shot?.eye(now - act.began);
        self.view.own_drawn = 1.0;
        Some(eye)
    }

    /// The altar's light, among the fires of the map.
    pub(in crate::app) fn act_light(&mut self, eye: Vec3) {
        let now = self.seconds();
        #[cfg(feature = "scene-probe")]
        {
            use crate::scene_probe as sp;
            let scenes = sp::decode(self.opts.assets.as_bytes());
            let anchor = sp::Anchor { at: eye, yaw: now * 10.0, scale: 1.0 };
            let cast = [eye, eye + Vec3::X * now];
            for scene in &scenes {
                let world = solid!(self);
                let f = sp::frame(world, scene, &anchor, &cast, now % scene.lasts.max(0.1), &mut self.scene.fx);
                let m = sp::marks(scene, &anchor, 5, &[3, 1]);
                if let Some((e, yaw, pitch, lens)) = f.eye {
                    self.view.zoom = lens + yaw * 0.0 + pitch * 0.0 + e.x * 0.0;
                }
                for (_, mat) in &f.parts {
                    let a = mat.transform_point3(Vec3::ZERO);
                    self.scene.fx.line(a, a + mat.transform_vector3(Vec3::X) * 8.0, 1.0, [1.0, 1.0, 1.0, f.veil + f.bars]);
                }
                for (at, yaw) in m {
                    self.scene.fx.glint(at, yaw, eye, [1.0; 4]);
                }
                for (cue, at) in &f.cues {
                    log::info!("cue {cue} {at:?} {:?} {:?} {:?} {}", f.words, f.state, f.poses.first(), scene.key);
                }
            }
        }
        let Some(act) = &self.screens.moments.act else {
            return;
        };
        let at = (now - act.began, eye);
        act::light(&mut self.scene.fx, &act.place, &act.fires, act.ink, at);
    }

    /// What the body does while the act is played, whatever is pressed: the way it faces and
    /// the time, for `act::presses`. `None`: the player's keys are his.
    pub(in crate::app) fn act_holds(&self) -> Option<(f32, f32)> {
        let act = self.screens.moments.act.as_ref()?;
        Some((act.place.yaw(), self.seconds() - act.began))
    }

    /// The act seen from outside: a First Person body is drawn too.
    pub(in crate::app) fn act_seen(&self) -> bool {
        let act = self.screens.moments.act.as_ref();
        act.is_some_and(|act| act.shot.is_some())
    }

    /// The bars and the name, instead of the lanes and the windows. `false`: none is played.
    pub(in crate::app) fn act_drawn<C: ui::Canvas>(&self, ui: &mut Ui<'_, C>) -> bool {
        let Some(act) = &self.screens.moments.act else {
            return false;
        };
        act::draw(ui, self.seconds() - act.began, &act.name);
        true
    }
}
