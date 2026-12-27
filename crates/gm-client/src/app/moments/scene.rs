//! A scene in the game (`crate::scene`, docs/SCENES.md 6): what stands still while the zone
//! plays one to this client, where its eye, its light and its words go, and how one leaves
//! the watching. Nothing here decides anything: the zone holds the bodies and gives what
//! the scene gives, whoever watches.

use super::*;
use crate::scene::{Picture, Playing, draw, own_light};
use gm_core::scene::{Ending, Start};
use gm_net::control::{BodyKind, FromClient};

const ANSWERED_WITHIN: f32 = 1.0;

/// The scene the zone plays to this client.
pub(in crate::app) struct Watched {
    playing: Playing,
    /// The watcher's own body, by the zone's id.
    own: u32,
    /// Where it stood and faced when the scene was called: it is drawn there through the
    /// lead (its predicted place is ahead of the shown world, and would jump under a dark
    /// that is only coming down).
    stood: (Vec3, f32),
    /// The scene's time this frame, and its picture.
    t: f32,
    now: Picture,
    /// He watches no more (he left, or the picture's time is up): the eye, the HUD and
    /// the windows are his again. His body keeps its mark until the zone says it is over.
    left: bool,
    /// The zone has said that it is over, in its own time: the keys are his, and the
    /// picture runs out by its own clock.
    freed: bool,
    waits: Option<f32>,
    /// Where the way out was drawn: a press there leaves the watching.
    hint: Option<ui::Rect>,
    /// The camera he had as the scene was called: the lead's.
    lead_view: Option<(Vec3, f32, f32)>,
    /// The black frame of the staging and the one of the end have been drawn.
    cut_in: bool,
    cut_out: bool,
    /// What the scene gives, told when it is given (the row's `gift`, or when he watches
    /// no more): a banner, and the hotbar's cell that lights up with it. The rite's.
    after: Option<(Banner, Option<u8>)>,
}

impl Watched {
    /// The picture is on the screen: the bars, the scene's eye, no HUD and no window.
    fn watching(&self) -> bool {
        !self.left
    }

    /// Leaving is offered: not before the row's `leave_from`, counted from the call.
    fn may_leave(&self) -> bool {
        self.watching() && self.t + self.playing.row.lead >= self.playing.row.leave_from
    }
}

impl Moments {
    /// A scene is watched: the HUD and the windows are away, the keys do nothing.
    pub(in crate::app) fn watching(&self) -> bool {
        self.scene.as_ref().is_some_and(Watched::watching)
    }

    /// A scene holds the own body (watched or not): an order given now is no order for
    /// after it. (The frames sent meanwhile are neutral by the prediction's own hold.)
    pub(in crate::app) fn staged(&self) -> bool {
        self.scene.as_ref().is_some_and(|w| !w.freed)
    }

    fn look_away(&mut self, now: f32) -> Option<u16> {
        let w = self.scene.as_mut().filter(|w| w.may_leave())?;
        w.left = true;
        w.waits = (!w.freed).then_some(now);
        Some(w.playing.start.id)
    }

    fn let_go(&mut self, id: u16, why: Ending) -> Option<bool> {
        let w = self.scene.as_mut().filter(|w| w.playing.start.id == id)?;
        log::info!("scene {id} is over: {why:?} at {:.2}", w.t);
        w.freed = true;
        w.waits = None;
        Some(why != Ending::Done || w.left)
    }

    fn still_held(&mut self, now: f32) -> bool {
        let waits = self.scene.as_mut().map(|w| &mut w.waits);
        waits.is_some_and(|at| at.take_if(|at| now - *at >= ANSWERED_WITHIN).is_some())
    }
}

impl App {
    /// `FromZone::Scene`: the zone has called a scene with the own body in its cast. The
    /// keys are let go, every window is shut, and the dark comes down. A row this
    /// client's pack does not have is not played: the body is held all the same, and is
    /// let go by the zone's word.
    pub(in crate::app) fn scene_begins(&mut self, start: Start) {
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let Some(c) = o.client.as_ref() else { return };
        let row = o
            .pack
            .as_ref()
            .and_then(|p| p.scenes.get(start.row as usize));
        let Some(row) = row else {
            log::warn!("scene {}: row {} is not in the pack", start.id, start.row);
            return;
        };
        let flames: Vec<Vec3> = self.bsp.flames().iter().map(|f| f.origin).collect();
        let mut playing = {
            // (A named point of the fixture it is about: in that fixture's own frame.)
            let about = start.fixture.map(usize::from);
            let kind = about
                .and_then(|i| c.fixtures().placed().get(i))
                .and_then(|p| o.pack.as_ref()?.fixtures.get(p.kind));
            let point = |name: &str| Some(crate::fixtures::point(kind?, name)?.to_array());
            Playing::new(row, start, &point, &flames)
        };
        // Its models are on their way before the first is in the air.
        if let Some(a) = &mut self.active {
            let models = playing.models();
            a.renderer.scenery.want(&a.gpu, models);
        }
        let hz = o.rate.hz();
        let t = playing.time(c.wanted_tick(0.0), hz);
        let own = c.my_id;
        let others = scene_others(o, &playing, c.wanted_tick(0.0));
        // (Its eye is found in the map as it is built: a shut door it is about would stand in
        // the way of its own lock.)
        playing.choose(t, solid!(self).base, &others);
        log::info!(
            "scene {} ({}) begins at {t:.2}: {} in the cast, stand {:?}",
            playing.start.id,
            playing.row.key,
            playing.start.cast.len(),
            playing.stand_of(0),
        );
        let stood = (c.mover.mv.origin, c.mover.yaw);
        // (The prediction holds from the zone's word on: the snapshot says it a moment later.)
        if let Some(c) = self.online.as_mut().and_then(|o| o.client.as_mut()) {
            c.hold(true);
        }
        self.release_keys();
        self.close_windows();
        if self.screens.chat.open {
            self.screens.chat.drop_line();
        }
        self.screens.moments.scene = Some(Watched {
            now: playing.picture(t),
            playing,
            own,
            stood,
            t,
            left: false,
            freed: false,
            waits: None,
            hint: None,
            lead_view: None,
            cut_in: false,
            cut_out: false,
            after: None,
        });
    }

    /// `banner` (and the cell that lights up with it) is told when the scene that is
    /// watched has given: at its `gift`, or as soon as it is watched no more; now, when
    /// none is watched (the zone showed none: the word came late, or he had left).
    pub(super) fn after_the_scene(&mut self, banner: Banner, cell: Option<u8>) {
        match &mut self.screens.moments.scene {
            Some(w) if w.watching() => w.after = Some((banner, cell)),
            _ => self.screens.notices.unlock("rite", banner),
        }
    }

    /// What waited for the scene is told.
    fn scene_tells(&mut self, w: &mut Watched) {
        let Some((banner, cell)) = w.after.take() else {
            return;
        };
        self.screens.notices.unlock("rite", banner);
        // Lit as the word came, behind the scene: for its seconds from here on.
        if let Some(cell) = cell {
            self.hud_unlocked(cell);
        }
    }

    /// `FromZone::SceneEnd`: the zone has let the bodies go. Over in its own time, the
    /// picture runs out by its own clock (the word is a tenth of a second ahead of what
    /// is shown, and would cut the closing dark in half); ended by anything else, the
    /// picture ends with it.
    pub(in crate::app) fn scene_over(&mut self, id: u16, why: Ending) {
        let Some(ends) = self.screens.moments.let_go(id, why) else {
            return;
        };
        if let Some(c) = self.online.as_mut().and_then(|o| o.client.as_mut()) {
            c.hold(false);
        }
        if ends {
            self.scene_ends();
        }
    }

    /// The scene is gone from this client: the style's camera starts anew from the way
    /// the body faces, behind the dark where there was one.
    pub(in crate::app) fn scene_ends(&mut self) {
        let Some(mut w) = self.screens.moments.scene.take() else {
            return;
        };
        self.scene_tells(&mut w);
        if w.watching() {
            self.scene_eye_back(&w);
        }
    }

    /// The eye is the watcher's own again: it starts behind his body as the scene left
    /// it, in every style.
    fn scene_eye_back(&mut self, w: &Watched) {
        self.view.rig.forget();
        let Some((_, _, yaw)) = w.playing.posed(w.own, w.t.max(0.0)) else {
            return;
        };
        let mode = self.online.as_ref().and_then(|o| o.client.as_ref());
        let Some(mode) = mode.map(|c| c.sheet.kit.mode) else {
            return;
        };
        (self.sim.yaw, self.sim.pitch) = first_look(mode, yaw, self.sim.pitch);
        self.view
            .facings
            .insert(OWN, crate::app::facing::Facing::placed(yaw));
    }

    /// He wants no more of it (Escape, the button, a lost pointer lock): his eye, his HUD
    /// and his windows are his at once, and the zone is told. His body keeps its mark
    /// until the scene ends. Nothing before the row's `leave_from`: the finger that
    /// pressed `E` at the chest does not throw the scene away.
    pub(in crate::app) fn scene_leave(&mut self) {
        let now = self.seconds();
        let Some(id) = self.screens.moments.look_away(now) else {
            return;
        };
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::SceneLeave { id });
        }
        log::info!("scene {id}: left the watching");
        if !self.screens.moments.staged() {
            return self.scene_ends();
        }
        let mut w = self.screens.moments.scene.take().expect("the scene");
        self.scene_eye_back(&w);
        self.scene_tells(&mut w);
        self.screens.moments.scene = Some(w);
    }

    /// The frame's world is shown at server tick `shown`: the scene's time, its eyes
    /// chosen and its picture made; one whose time is up is watched no more.
    pub(in crate::app) fn scene_now(&mut self, shown: f64) {
        // Why he does not walk yet: his body keeps its mark until the scene is over.
        let now = self.seconds();
        if self.screens.moments.still_held(now) {
            self.toast_here("scene.held", Tone::Plain, gm_words::w(W::SceneHeld));
        }
        let Some(mut w) = self.screens.moments.scene.take() else {
            return;
        };
        let alive = self.online.as_ref().is_some_and(|o| {
            let hz = o.rate.hz();
            w.t = w.playing.time(shown, hz);
            if w.watching() {
                let others = scene_others(o, &w.playing, shown);
                w.playing.choose(w.t, solid!(self).base, &others);
            }
            o.client.as_ref().is_some_and(|c| c.own_alive)
        });
        w.now = w.playing.picture(w.t);
        // The two cuts are made in a whole dark however the frames fall: the first frame
        // from the staging on (the cast on its marks, the scene's eye) and the first past
        // the end (after it: the watcher's own eye) are black. (A row's dark is whole at
        // those two moments alone, and a frame seldom falls on a moment.)
        let over = w.playing.over(w.t);
        if w.watching() && w.t >= 0.0 && !std::mem::replace(&mut w.cut_in, true) {
            w.now.dark = 1.0;
        }
        let last = over && !std::mem::replace(&mut w.cut_out, true);
        if w.watching() && last {
            w.now.dark = 1.0;
        } else if w.watching() && (over || !alive) {
            w.left = true;
            self.scene_eye_back(&w);
        }
        // What it gives is told at its gift, and to one who watches no more.
        if !w.watching() || w.playing.given(w.t) {
            self.scene_tells(&mut w);
        }
        let id = w.playing.start.id;
        log::debug!("scene {id}: t {:.3}, dark {:.2}", w.t, w.now.dark);
        // (A lost word of its end: nobody is held by a scene longer than a row may last.)
        let lost = w.t > w.playing.row.lasts + 2.0;
        if !(w.left && (w.freed || lost)) {
            self.screens.moments.scene = Some(w);
        }
    }

    /// Where the frame is seen from while a scene is watched, whatever the style's
    /// camera; `None`: from the watcher's own (no scene, or a shot no stand could see).
    /// The own body is drawn whole before it.
    pub(in crate::app) fn scene_eye(&mut self) -> Option<Vec3> {
        let w = self
            .screens
            .moments
            .scene
            .as_ref()
            .filter(|w| w.watching())?;
        let view = w.now.view?;
        self.view.own_drawn = 1.0;
        Some(view.eye)
    }

    /// The scene seen from outside: a First Person body is drawn too.
    pub(in crate::app) fn scene_seen(&self) -> bool {
        let w = self.screens.moments.scene.as_ref();
        w.is_some_and(|w| w.watching() && w.now.view.is_some())
    }

    /// The frame's bodies as a scene shows them, its cues, its light and its eye. `own`
    /// is the camera the frame has without it; `others` are the bodies it drew.
    pub(in crate::app) fn scene_view(
        &mut self,
        own: (Vec3, f32, f32),
        others: &[gm_net::client::RenderEntity],
    ) -> (Vec3, f32, f32) {
        let Some(mut w) = self.screens.moments.scene.take() else {
            return own;
        };
        let view = self.scene_shown(&mut w, own, others);
        self.screens.moments.scene = Some(w);
        view
    }

    fn scene_shown(
        &mut self,
        w: &mut Watched,
        own: (Vec3, f32, f32),
        others: &[gm_net::client::RenderEntity],
    ) -> (Vec3, f32, f32) {
        // The own body: where it stood through the lead, then on its mark, in the row's
        // stance, for as long as the zone holds it.
        if !w.freed {
            let posed = match w.playing.posed(w.own, w.t) {
                Some(posed) if w.t >= 0.0 => Some(posed),
                Some(_) => Some((gm_core::sim::anim::IDLE, w.stood.0, w.stood.1)),
                None => None,
            };
            let body = self.scene.bodies.iter_mut().find(|b| b.key == OWN);
            if let (Some(body), Some((stance, at, yaw))) = (body, posed) {
                (body.origin, body.yaw, body.pitch, body.anim) = (at, yaw, 0.0, stance);
            }
        }
        if !w.watching() {
            return own;
        }
        // The lead: the dark comes down over the view he had at the call. (The zone's put
        // reaches the prediction a moment before the shown world: the style's camera
        // would go with it, and be seen to under a dark that is still coming.)
        if w.t < 0.0 {
            return *w.lead_view.get_or_insert(own);
        }
        // Who is not in the cast is not drawn while one watches (the row says who is).
        let kinds = self.online.as_ref().map(|o| &o.kinds);
        let shown = |key: u32| {
            let Some(e) = others.iter().find(|e| e.id == key) else {
                return true;
            };
            let creature =
                kinds.is_some_and(|k| matches!(k.get(&key), Some(BodyKind::Creature { .. })));
            w.playing.shows(key, e.alive(), creature)
        };
        self.scene.bodies.retain(|b| b.key == OWN || shown(b.key));
        for (cue, _) in w.playing.cues(w.t) {
            // (The mixer has no call for a place: at the listener, as the rite's chime.)
            match crate::sound::synth::Cue::named(&cue) {
                Some(cue) => self.sound.play(cue),
                None => log::warn!("scene {}: no cue {cue:?}", w.playing.row.key),
            }
        }
        // Nobody gives way to this eye: it is not the camera that follows the own body.
        self.view.thinned.clear();
        let Some(view) = w.now.view else {
            return own;
        };
        self.view.zoom = view.zoom;
        (view.eye, view.yaw, view.pitch)
    }

    /// The scene's light and its things in the air, among the fires of the map.
    pub(in crate::app) fn scene_light(&mut self, eye: Vec3) {
        let Some(w) = self.screens.moments.scene.as_ref().filter(|w| w.watching()) else {
            return;
        };
        w.playing.light(&mut self.scene.fx, w.t, eye);
        for thing in &w.now.things {
            // (While a model is on its way a point of light stands in its place.)
            let at = Vec3::from(thing.at.translation);
            if let Some(a) = &mut self.active {
                let light = own_light(crate::avatars::light_at(&self.bsp, at));
                let scenery = &mut a.renderer.scenery;
                if scenery.thing(&a.gpu, &thing.model, thing.at, light) {
                    continue;
                }
            }
            self.scene
                .fx
                .glint(at, 6.0 * thing.size, eye, [1.0, 0.92, 0.62, 0.95]);
            self.scene
                .fx
                .glint(at, 14.0 * thing.size, eye, [1.0, 0.82, 0.4, 0.35]);
        }
    }

    /// The bars, the dark, the words and the way out, instead of the lanes and the
    /// windows. `false`: no scene is watched, and the HUD is drawn.
    pub(in crate::app) fn scene_drawn<C: ui::Canvas>(&mut self, ui: &mut Ui<'_, C>) -> bool {
        let hands = self.hands();
        let keys = (hands.style, hands.platform);
        let Some(scene) = &mut self.screens.moments.scene else {
            return false;
        };
        if !scene.watching() {
            return false;
        }
        draw::draw(ui, scene.now.bars, scene.now.dark, &scene.now.words);
        let words = (w(W::SceneLeaveKey), w(W::SceneLeave));
        scene.hint = scene.may_leave().then(|| draw::hint(ui, words, keys));
        true
    }

    /// The pointer or a finger pressed at `at` while a scene is watched: on the way out,
    /// it leaves; anywhere else it does nothing.
    pub(in crate::app) fn scene_press(&mut self, at: (f32, f32)) {
        let hint = self.screens.moments.scene.as_ref().and_then(|w| w.hint);
        if hint.is_some_and(|r| r.contains(at)) {
            self.scene_leave();
        }
    }

    /// Where the way out is for a finger, while a scene is watched: the menu's button
    /// (a phone's Escape) moved into the lower bar.
    pub(in crate::app) fn scene_button(&self) -> Option<ui::Rect> {
        let w = self.screens.moments.scene.as_ref()?;
        w.hint.filter(|_| w.may_leave())
    }
}

/// The living bodies that are drawn beside the cast, where they are shown now: none of
/// them may stand in the eye's line.
fn scene_others(o: &Online, playing: &Playing, shown: f64) -> Vec<Vec3> {
    let Some(c) = o.client.as_ref() else {
        return Vec::new();
    };
    let creature = |id: u32| matches!(o.kinds.get(&id), Some(BodyKind::Creature { .. }));
    c.others_at(shown)
        .iter()
        .filter(|e| e.kind == gm_net::snapshot::EntityKind::Player && e.alive())
        .filter(|e| playing.seat(e.id).is_none() && playing.shows(e.id, true, creature(e.id)))
        .map(|e| e.pos)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::scene::SceneDef;

    fn watched() -> Moments {
        let row = SceneDef {
            lead: 0.5,
            leave_from: 0.6,
            lasts: 6.0,
            ..SceneDef::default()
        };
        let start = Start {
            id: 7,
            ..Start::default()
        };
        let playing = Playing::new(&row, start, &|_| None, &[]);
        let scene = Watched {
            now: playing.picture(1.0),
            playing,
            own: 1,
            stood: (Vec3::ZERO, 0.0),
            t: 1.0,
            left: false,
            freed: false,
            waits: None,
            hint: None,
            lead_view: None,
            cut_in: true,
            cut_out: false,
            after: None,
        };
        Moments {
            scene: Some(scene),
            ..Moments::default()
        }
    }

    fn lines(m: &mut Moments, from: f32, ends: Option<(f32, Ending)>) -> Vec<f32> {
        let mut said = Vec::new();
        for frame in 0..300 {
            let now = from + frame as f32 / 60.0;
            if let Some((at, why)) = ends
                && now >= at
                && m.let_go(7, why) == Some(true)
            {
                m.scene = None;
            }
            if m.still_held(now) {
                said.push(now - from);
            }
        }
        said
    }

    #[test]
    fn looking_away_tells_of_the_others_only_while_they_hold_the_body() {
        for (ends, case) in [
            (Some((20.05, Ending::AllLeft)), "alone"),
            (Some((20.8, Ending::AllLeft)), "the other one leaves too"),
            (Some((20.8, Ending::Done)), "it is over by itself"),
        ] {
            let mut m = watched();
            assert_eq!(m.look_away(20.0), Some(7));
            assert!(m.staged(), "{case}: held until the zone says");
            assert!(lines(&mut m, 20.0, ends).is_empty(), "{case}");
        }
        for ends in [None, Some((23.0, Ending::AllLeft))] {
            let mut m = watched();
            assert_eq!(m.look_away(20.0), Some(7));
            let said = lines(&mut m, 20.0, ends);
            assert!(matches!(said[..], [at] if (1.0..1.1).contains(&at)));
        }
        let mut m = watched();
        assert!(lines(&mut m, 20.0, None).is_empty(), "still watching");
        let mut m = watched();
        assert_eq!(m.let_go(7, Ending::Done), Some(false));
        assert_eq!(m.look_away(20.0), Some(7));
        assert!(lines(&mut m, 20.0, None).is_empty(), "free already");
    }
}
