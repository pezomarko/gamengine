use super::facing::Facing;
use super::*;

/// The view model to draw this frame (LOOK.md 6.4), decided by the online frame and
/// pushed once the avatars' frame has begun.
#[derive(Clone, Copy)]
pub(super) struct ViewModel {
    /// The own body with what it holds in `prop`, as the third person would draw it: its
    /// arms are what holds the weapon in the view.
    pub(super) body: Body,
    pub(super) eye: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) stride: f32,
    pub(super) kick: f32,
    /// −1 drawn back in a windup, +1 across at the end of a cut, 0 at rest.
    pub(super) swing: f32,
    /// How far along the reload in hand is, 0 when none (MODES.md 3.2).
    pub(super) reload: f32,
    pub(super) light: [f32; 3],
}

/// What the screens, the menu and the chat line asked for in a frame (`App::screens_frame`).
pub(super) struct Actions {
    pub(super) front: [Action; 2],
    pub(super) menu: MenuAction,
    pub(super) said: Option<Said>,
    pub(super) bag: BagAction,
    pub(super) smithy: SmithyAction,
    pub(super) forge: ForgeAction,
    pub(super) rack: crate::rack::RackAction,
    pub(super) people: PeopleAction,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) gm: GmAction,
    pub(super) character: SheetOut,
    pub(super) journey: MapAction,
}

impl Default for Actions {
    fn default() -> Self {
        Actions {
            front: [Action::None, Action::None],
            menu: MenuAction::None,
            said: None,
            bag: BagAction::None,
            smithy: SmithyAction::None,
            forge: ForgeAction::None,
            rack: crate::rack::RackAction::None,
            people: PeopleAction::None,
            #[cfg(not(target_arch = "wasm32"))]
            gm: GmAction::None,
            character: SheetOut::default(),
            journey: MapAction::None,
        }
    }
}

/// How long a picture waits for the models of the frame it shows (CLIENT.md 9): after
/// that it is taken as the frame is.
#[cfg(not(target_arch = "wasm32"))]
const SHOT_PATIENCE_SECS: f32 = 20.0;
/// The look goes to another control style's own height at this pace (a time constant).
const TILT_SECS: f32 = 0.15;
/// How fast a held arrow turns the view when the keyboard is alone (MODES.md 13.1): a full
/// turn in a little under two and a half seconds.
const ARROWS_DEG_PER_S: f32 = 150.0;

impl App {
    /// A frame of a replay (ANTICHEAT.md 3.4): its keys, its time, its scene, and the camera
    /// in the followed body's eyes, behind it, or above it.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn playback_frame(&mut self, frame_dt: f32) -> (Vec3, f32, f32) {
        let Some(p) = &mut self.playback else {
            return (self.sim.eye(), self.sim.yaw, self.sim.pitch);
        };
        let pressed = |k: KeyCode, input: &mut Input| input.just_pressed.remove(&k);
        if pressed(KeyCode::BracketLeft, &mut self.input) {
            p.cycle(-1);
        }
        if pressed(KeyCode::BracketRight, &mut self.input) {
            p.cycle(1);
        }
        if pressed(KeyCode::Space, &mut self.input) {
            p.paused = !p.paused;
        }
        if p.paused {
            if pressed(KeyCode::Comma, &mut self.input) {
                p.step(-1);
            }
            if pressed(KeyCode::Period, &mut self.input) {
                p.step(1);
            }
        }
        if pressed(KeyCode::ArrowLeft, &mut self.input) {
            p.seek(p.time - 5.0);
        }
        if pressed(KeyCode::ArrowRight, &mut self.input) {
            p.seek(p.time + 5.0);
        }
        for (key, speed) in [
            (KeyCode::Digit1, 0.25),
            (KeyCode::Digit2, 0.5),
            (KeyCode::Digit3, 1.0),
            (KeyCode::Digit4, 2.0),
        ] {
            if pressed(key, &mut self.input) {
                p.speed = speed;
            }
        }
        self.input.just_pressed.clear();
        p.advance(frame_dt);
        self.scene.entities.clear();
        self.scene.bodies.clear();
        let outside = self.view.viewport == Viewport::Third;
        let (eye, yaw, pitch) = p.scene(outside, &mut self.scene.bodies, &mut self.scene.entities);
        if outside {
            let camera = self.outside(&seat_of_eye(eye, yaw, pitch, self.lens()), frame_dt);
            (camera, yaw, pitch)
        } else {
            (eye, yaw, pitch)
        }
    }

    /// One frame (CLIENT.md 2.1), as named steps: what arrived since the last, the
    /// pointer and the look, the scene of the zone, the replay or the local walk, then
    /// the draw: the world, the bodies, the HUD, the screens, the paperdoll, the present.
    pub(super) fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let Some((now, frame_dt)) = self.frame_begin(event_loop) else {
            return;
        };
        // What the script read of the last frame is made again by this one.
        #[cfg(not(target_arch = "wasm32"))]
        self.scene.script_seen.new_frame();
        // A bench is a flag of the command line: a browser build holds none of it (WEB.md 9).
        let bench = cfg!(not(target_arch = "wasm32")) && self.opts.bench_frames.is_some();
        let returns = self.returns_to_screens();
        let up = self.pointer_frame();
        self.look_frame(frame_dt, up, bench);
        #[cfg(not(target_arch = "wasm32"))]
        let watching = self.playback.is_some();
        #[cfg(target_arch = "wasm32")]
        let watching = false;
        let Some((camera, cam_yaw, cam_pitch)) =
            self.scene_frame(frame_dt, event_loop, watching, bench)
        else {
            return;
        };
        // The UI's scale this frame: read before the renderer is borrowed for the frame.
        let chosen = self.ui_scale_choice();
        self.touch_frame(watching, bench);
        let Some(frame) = self.acquire(camera, event_loop) else {
            return;
        };
        let vp = self.stage_scene(frame_dt, camera, cam_yaw, cam_pitch);
        self.hud_frame(vp, camera, chosen, watching, bench);
        let actions = if bench {
            Actions::default()
        } else {
            self.screens_frame(chosen, returns)
        };
        // One record of the frame (CLIENT.md 9): the HUD's, then the screens' over it.
        let hud = self.hud_kept.ui.seen.iter().cloned();
        self.screens.ui.seen.splice(0..0, hud);
        let doll = self.doll_frame(frame_dt);
        if !self.present(frame, vp, doll, bench) {
            return;
        }
        self.clock_frame(now, bench);
        self.title_frame();
        self.run_end(event_loop);
        self.take_actions(actions, event_loop);
    }

    /// What arrived since the last frame: the browser's GPU device, a map to switch to,
    /// a paste, the script's events, the page's form, the goodbyes said; and the hub
    /// told now and then that the session is in use (HUB.md 3.1). Returns the frame's
    /// start and its length in seconds; `None` when the frame ends here (the script
    /// failed, the renderer could not be made).
    fn frame_begin(&mut self, event_loop: &ActiveEventLoop) -> Option<(Instant, f32)> {
        self.poll_bar();
        #[cfg(target_arch = "wasm32")]
        if self.active.is_none() {
            let made = self.web.pending_gpu.borrow_mut().take();
            match (made, self.window.clone()) {
                (Some(Ok((surface, gpu))), Some(window)) => {
                    if let Err(e) = self.activate(window, surface, gpu) {
                        self.fail(event_loop, &format!("renderer setup failed: {e}"));
                        return None;
                    }
                }
                (Some(Err(e)), _) => {
                    self.fail(event_loop, &format!("renderer setup failed: {e}"));
                    return None;
                }
                _ => {}
            }
        }
        #[cfg(target_arch = "wasm32")]
        self.title_arrived();
        if let Some((bsp, hash)) = self.world.pending_map.take() {
            self.switch_map(bsp, hash);
        }
        if let Some(land) = self.world.pending_land.take() {
            self.switch_land(land);
        }
        let now = Instant::now();
        let frame_dt = (now - self.clock.last_frame).as_secs_f32();
        self.clock.last_frame = now;
        // The frame's number and time, for the sound's trace (CLIENT.md 9.1).
        #[cfg(not(target_arch = "wasm32"))]
        self.sound.frame_begins(
            self.clock.presented,
            (now - self.clock.started).as_secs_f64(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        self.pasted();
        if !self.run_script(event_loop) {
            return None;
        }
        #[cfg(target_arch = "wasm32")]
        self.page_frame();
        self.session
            .leaving
            .retain(|(net, since)| !net.gone() && since.elapsed().as_secs_f32() < 1.0);
        // A session lives while it is used, and a zone is played without a word to the hub:
        // now and then the client says one (HUB.md 3.1).
        if self.online.is_some()
            && self.session.hub_touched.elapsed().as_secs() >= SESSION_TOUCH_SECS
            && let (Some(hub), Some(account)) = (&self.session.hub, &self.session.account)
        {
            self.session.hub_touched = Instant::now();
            let session = account.session;
            // Nobody waits for the answer.
            let _ = hub.call(PlayerRequest::ListZones { session });
        }
        Some((now, frame_dt))
    }

    /// The pointer follows the screens: free while one is up, the game's again after.
    /// Not for a finger (WEB.md 3.5): a phone's browser gives the pointer lock to the tap
    /// that put the screen down and takes it back at the next touch, and losing it is
    /// Escape, so every tap in the game opened the menu. Then the fingers' events.
    /// Returns whether a screen is up.
    fn pointer_frame(&mut self) -> bool {
        let up = self.screen_up();
        if up != self.screens.was_up {
            self.screens.was_up = up;
            if up {
                self.release_keys();
                self.set_grab(false);
            } else if self.wants_pointer() && self.focused() && !self.pointer.fingers.seen {
                #[cfg(target_arch = "wasm32")]
                let free = std::mem::take(&mut self.web.asks_to_save);
                #[cfg(not(target_arch = "wasm32"))]
                let free = false;
                if !free {
                    self.set_grab(true);
                }
            }
        }
        if self.capturing() {
            // Whatever was held is not held for the game while the toolkit has the keys.
            self.release_keys();
        }
        self.fingers_frame(up);
        up
    }

    /// Mouse look is applied per frame for responsiveness; movement uses it at tick
    /// time. A bench turns by itself; a taunt (MATRIX.md 8) holds the view on the
    /// taunter with the body, and the mouse moves nothing until the taunt is out.
    fn look_frame(&mut self, frame_dt: f32, up: bool, bench: bool) {
        if bench && self.opts.crowd > 0 {
            let t = self.clock.started.elapsed().as_secs_f32();
            self.sim.yaw = self.view.bench_yaw0 + BENCH_CROWD_SWING_DEG * (t * 0.7).sin();
        } else if bench {
            self.sim.yaw += BENCH_YAW_DEG_PER_S * frame_dt;
        } else if self.lock_frame(frame_dt) {
            // Locked on (MODES.md 16): the view is held on the enemy, not turned by hand.
        } else if (self.pointer.grabbed || self.pointer.fingers.turning() || self.pointer.dragged)
            && !up
        {
            let turn = self.settings.sensitivity / self.view.zoom.max(1.0);
            let tilt = if self.settings.invert { -turn } else { turn };
            self.sim.yaw -= self.input.mouse_dx * turn;
            let (low, high) = if self.rpg_mode() {
                (crate::rpg::PITCH_MIN, crate::rpg::PITCH_MAX)
            } else {
                (-89.0, 89.0)
            };
            self.sim.pitch = (self.sim.pitch + self.input.mouse_dy * tilt).clamp(low, high);
            let by_hand = self.input.mouse_dx.abs() + self.input.mouse_dy.abs();
            self.screens.lessons.turned(by_hand * turn.abs());
            if self.input.mouse_dy != 0.0 {
                self.view.tilt_to = None;
            }
        }
        // The keyboard alone (`Settings::keyboard_only`, MODES.md 13.1): the table is told
        // each frame, and the arrows turn the view at a rate of their own, since a held key
        // has no speed of the hand's.
        crate::keys::set_keyboard_only(self.settings.keyboard_only);
        let (right, down) = self.input.arrows();
        let held = self.view.lock.on.is_some();
        if self.settings.keyboard_only && !up && !bench && !held && (right, down) != (0.0, 0.0) {
            let turn = ARROWS_DEG_PER_S * frame_dt / self.view.zoom.max(1.0);
            let tilt = if self.settings.invert { -turn } else { turn };
            self.sim.yaw -= right * turn;
            let (low, high) = if self.rpg_mode() {
                (crate::rpg::PITCH_MIN, crate::rpg::PITCH_MAX)
            } else {
                (-89.0, 89.0)
            };
            self.sim.pitch = (self.sim.pitch + down * tilt).clamp(low, high);
            self.screens
                .lessons
                .turned((right.abs() + down.abs()) * turn);
            if down != 0.0 {
                self.view.tilt_to = None;
            }
        }
        // To another style's own height (`App::style_taken`).
        if let Some(to) = self.view.tilt_to {
            self.sim.pitch += (to - self.sim.pitch) * (1.0 - (-frame_dt / TILT_SECS).exp());
            if (to - self.sim.pitch).abs() < 0.1 {
                self.sim.pitch = to;
                self.view.tilt_to = None;
            }
        }
        if let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref())
            && c.mover.statuses.has(gm_core::vocab::Status::Taunt)
            && c.mover.lock_yaw.is_some()
        {
            self.sim.yaw = c.mover.yaw;
        }
        self.sim.yaw = self.sim.yaw.rem_euclid(360.0);
        self.input.mouse_dx = 0.0;
        self.input.mouse_dy = 0.0;
        self.pointer.dragged = false;
    }

    /// The scene of this frame and the camera `(position, yaw, pitch)`: a replay being
    /// watched, the zone being played, the title scene behind a screen with no
    /// zone (`backdrop.rs`), or the local walk. `None` when the frame ends here.
    fn scene_frame(
        &mut self,
        frame_dt: f32,
        event_loop: &ActiveEventLoop,
        watching: bool,
        bench: bool,
    ) -> Option<(Vec3, f32, f32)> {
        // The front screens' piece while they stand (MUSIC.md 11).
        self.sound.music.title(self.screens.front_up);
        if watching {
            #[cfg(not(target_arch = "wasm32"))]
            {
                return Some(self.playback_frame(frame_dt));
            }
            #[cfg(target_arch = "wasm32")]
            unreachable!()
        }
        if self.online.is_some() {
            let camera = self.online_frame(frame_dt, event_loop)?;
            if self.in_zone() {
                crate::marks::mark("in_zone");
            } else {
                // A join's frames are the sound's too (`hear` has not run): the welcome's
                // piece begins behind the screens, and a browser's conductor runs on (review
                // RA4's M1). The air has no ear until the body is in (review RV3's F4).
                self.sound.end_frame_out(frame_dt);
            }
            // The body stands in the zone: the screens step aside.
            if self.screens.front_up && self.in_zone() {
                self.screens.front_up = false;
                self.screens.chat.clear();
            }
            // Its connection ended and a person is here: back to the characters.
            if let Some(why) = self.session.zone_ended.take() {
                self.leave_zone(&why);
            }
            // On the way in, and back out, the screens are up and so is what they stand in
            // front of.
            if self.screens.front_up {
                return Some(self.backdrop_frame());
            }
            return Some(camera);
        }
        if self.screens.front_up || self.screens.title.is_some() {
            // The screens' frames are the sound's too: the title's piece plays (MUSIC.md 11),
            // a dump's clock runs, and a browser makes its graph after the gesture.
            self.sound.end_frame_out(frame_dt);
            return Some(self.backdrop_frame());
        }
        self.view.zoom = 1.0;
        Some(self.offline_frame(frame_dt, bench))
    }

    /// The local walk (no zone): the own body against the map, its steps heard, the own
    /// body or the view model to look at (the fitting rooms of CONTENT.md 9).
    fn offline_frame(&mut self, frame_dt: f32, bench: bool) -> (Vec3, f32, f32) {
        let walk = self.opts.script.as_deref() == Some("walk");
        // `run`: forward from the first second to the end, the way the body faces (a page's
        // walk over a land, WORLD.md 8, "The land in a browser": what it fetches and holds).
        let run = self.opts.script.as_deref() == Some("run");
        let input = if bench {
            MoveInput {
                yaw: self.sim.yaw,
                ..Default::default()
            }
        } else if walk {
            // A second standing, five seconds forward, standing again (SOUND.md 7):
            // what the sound gate renders to a file. By the file's own clock where there is
            // one: a slow first frame put the steps where the gate reads silence.
            let t = self
                .sound
                .rendered_secs()
                .unwrap_or_else(|| self.clock.started.elapsed().as_secs_f32());
            MoveInput {
                yaw: self.sim.yaw,
                forward: if (1.0..6.0).contains(&t) { 1.0 } else { 0.0 },
                ..Default::default()
            }
        } else if run {
            let t = self.clock.started.elapsed().as_secs_f32();
            MoveInput {
                yaw: self.sim.yaw,
                forward: if t >= 1.0 { 1.0 } else { 0.0 },
                ..Default::default()
            }
        } else if let Some(&[x, y]) = self.opts.route.first() {
            // A route: at a run to its next place, which is let go within 64 units.
            let at = self.sim.curr.origin;
            let (dx, dy) = (x - at.x, y - at.y);
            if dx.hypot(dy) < 64.0 {
                self.opts.route.remove(0);
            }
            self.sim.yaw = dy.atan2(dx).to_degrees();
            MoveInput {
                yaw: self.sim.yaw,
                forward: 1.0,
                ..Default::default()
            }
        } else {
            self.input.move_input(self.sim.yaw)
        };
        self.input.just_pressed.clear();
        let steps = match &self.land {
            Some(land) => self.sim.advance(&land.world, &input, frame_dt),
            None => self.sim.advance(&self.bsp, &input, frame_dt),
        };
        // The steps that read the keys: a script's key is let go only after one did; and
        // where the walk has the body, for a script's `towards`.
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.scene.script_seen.reads += steps as u64;
            self.scene.script_seen.at = Some(self.sim.curr.origin);
            self.scene.script_seen.pitch = self.sim.pitch;
        }
        #[cfg(target_arch = "wasm32")]
        let _ = steps;
        self.offline_sound(frame_dt);
        self.scene.entities.clear();
        self.scene.bodies.clear();
        // Offline the map's fires burn too: a map is looked at this way before a zone has it.
        self.fires(self.sim.eye());
        match self.view.viewport {
            #[cfg(not(target_arch = "wasm32"))]
            Viewport::First => self.offline_view_model(frame_dt),
            #[cfg(target_arch = "wasm32")]
            Viewport::First => (self.sim.eye(), self.sim.yaw, self.sim.pitch),
            _ => self.offline_body(frame_dt),
        }
    }

    /// Heard offline: the own body's steps and landings (its animation is the local
    /// mover's; nobody else is here).
    fn offline_sound(&mut self, frame_dt: f32) {
        let v = self.sim.curr.velocity;
        let anim = if !self.sim.curr.on_ground {
            gm_core::sim::anim::AIR
        } else if v.truncate().length() > 20.0 {
            gm_core::sim::anim::RUN
        } else {
            gm_core::sim::anim::IDLE
        };
        let here = self.sim.origin();
        let travel = match (self.sim.curr.on_ground, self.offline.sound_from) {
            (true, Some(from)) => (here - from).truncate().length(),
            _ => 0.0,
        };
        self.offline.sound_from = Some(here);
        let me = crate::sound::cues::OwnNow {
            id: 0,
            pos: self.sim.origin(),
            on_ground: self.sim.curr.on_ground,
            travel,
            health: 0,
            alive: true,
        };
        let now = self.clock.started.elapsed().as_secs_f32();
        // (No zone here: the word's tick is the frame clock at 64 Hz.)
        self.sound.own(now, me, &[((now * 64.0) as u32, anim)], &[]);
        let listener = crate::sound::Listener {
            pos: self.sim.eye(),
            yaw: self.sim.yaw.to_radians(),
        };
        self.sound.end_frame(frame_dt, listener);
    }

    /// The fitting room of the view model (`--prop KEY`, LOOK.md 6.4): the prop in the
    /// view with its stride's bob; R held works a reload over and over, to see it.
    #[cfg(not(target_arch = "wasm32"))]
    fn offline_view_model(&mut self, frame_dt: f32) -> (Vec3, f32, f32) {
        let eye = self.sim.eye();
        self.view.stride += self.sim.curr.velocity.truncate().length() * frame_dt / 64.0;
        let t = self.clock.started.elapsed().as_secs_f32();
        let reload = if self.input.holds(Style::Fps, keys::Action::Reload) {
            (t / 2.4).fract()
        } else {
            0.0
        };
        let body = self.offline_wear(self.offline_stance(gm_core::sim::anim::IDLE, self.sim.yaw));
        self.view.model = body.prop.map(|_| ViewModel {
            body,
            eye,
            yaw: self.sim.yaw,
            pitch: self.sim.pitch,
            stride: if self.sim.curr.on_ground {
                self.view.stride
            } else {
                0.0
            },
            kick: 0.0,
            swing: 0.0,
            reload,
            light: match &self.land {
                Some(land) => land.body_light_at(self.sim.origin()),
                None => crate::avatars::light_at(&self.bsp, eye),
            },
        });
        (eye, self.sim.yaw, self.sim.pitch)
    }

    /// The own body offline, in the third person; natively with what the command line gave
    /// it to hold and wear (`offline_wear`).
    fn offline_body(&mut self, frame_dt: f32) -> (Vec3, f32, f32) {
        let v = self.sim.curr.velocity;
        let anim = if !self.sim.curr.on_ground {
            gm_core::sim::anim::AIR
        } else if v.truncate().length() > 20.0 {
            gm_core::sim::anim::RUN
        } else {
            gm_core::sim::anim::IDLE
        };
        // It turns, and keeps its feet over a bump, as one online does (LOOK.md 13.9).
        let look = self.sim.yaw;
        crate::trace::frame(frame_dt, 0.0);
        crate::trace::told(OWN, || "own".into(), look, v);
        let facing = self
            .view
            .facings
            .entry(OWN)
            .or_insert_with(|| Facing::first(look, v, anim, false));
        let anim = facing.stance(anim, v, frame_dt);
        let yaw = facing.turn(look, v, anim, false, frame_dt);
        let body = self.offline_stance(anim, yaw);
        #[cfg(not(target_arch = "wasm32"))]
        let body = self.offline_wear(body);
        self.scene.bodies.push(body);
        let (yaw, pitch) = (self.sim.yaw, self.sim.pitch);
        let seat = seat_of_eye(self.sim.eye(), yaw, pitch, self.lens());
        (self.outside(&seat, frame_dt), yaw, pitch)
    }

    /// The own body offline in a stance, with nothing in its hands or on it.
    fn offline_stance(&self, anim: u8, yaw: f32) -> Body {
        Body {
            key: OWN,
            origin: self.sim.origin(),
            yaw,
            pitch: self.sim.pitch,
            anim,
            // Offline there is no mover: the keys draw the squat, on the ground or off it.
            crouched: self.input.holds(Style::Fps, keys::Action::Crouch),
            frame: 1,
            aspects: 0,
            body: None,
            named: None,
            status: 0,
            model: None,
            distance: 0.0,
            lit: 0.0,
            tint: [1.0; 3],
            prop: None,
            off: None,
            worn: [None; BODY_PLACES],
            hide: 0,
            patches: [None; BODY_PLACES],
            sheathed: false,
        }
    }

    /// The fitting room of a body (CONTENT.md 9): what the command line gave the own body to
    /// hold and wear (`--prop FILE`, `--off`, `--worn`, `--sheathed`).
    #[cfg(not(target_arch = "wasm32"))]
    fn offline_wear(&self, mut body: Body) -> Body {
        body.prop = self.offline.prop;
        body.off = self.offline.off;
        (body.worn, body.hide) = crate::avatars::places(&self.offline.worn);
        for (o, id) in body.patches.iter_mut().zip(&self.offline.patches) {
            *o = Some(*id);
        }
        body.sheathed = self.offline.sheathed;
        body
    }

    /// Half the near plane of this window's frame (`camera::Seat::lens`).
    pub(super) fn lens(&self) -> glam::Vec2 {
        let aspect = self.active.as_ref().map_or(16.0 / 9.0, |a| {
            a.config.width.max(1) as f32 / a.config.height.max(1) as f32
        });
        crate::render::near_half(aspect)
    }

    /// The third person's eye for this frame (MODES.md 14).
    pub(super) fn outside(&mut self, seat: &Seat, frame_dt: f32) -> Vec3 {
        let shot = self.view.rig.frame(&solid!(self), seat, frame_dt);
        self.view.own_drawn = shot.body;
        self.view.pitch = shot.pitch;
        shot.eye
    }

    /// The controls a finger may land on this frame (MODES.md 5.6), which the HUD draws
    /// where they are hit.
    fn touch_frame(&mut self, watching: bool, bench: bool) {
        self.pointer.touch_buttons = if self.pointer.fingers.seen
            && !watching
            && !bench
            && !self.screen_up()
            && !self.screens.moments.watching()
        {
            let size = self.active.as_ref().map_or((1.0, 1.0), |a| {
                (a.config.width.max(1) as f32, a.config.height.max(1) as f32)
            });
            let use_in_reach = self.use_prompt().is_some();
            touch_controls(
                size,
                self.ui_scale(),
                self.hud_kept.layout.as_ref(),
                self.rpg_mode(),
                use_in_reach,
            )
        } else {
            // While a scene is watched: the way out of it, in the lower bar.
            let skip = self.scene_button().filter(|_| self.pointer.fingers.seen);
            skip.map(|r| (crate::touch::Button::Menu, r))
                .into_iter()
                .collect()
        };
    }

    /// The world is drawn from the camera's leaf; then the frame's texture from the
    /// surface. `None` when there is no renderer yet, or the surface has no frame to
    /// give this time (reconfigured, occluded, or lost).
    fn acquire(
        &mut self,
        camera: Vec3,
        event_loop: &ActiveEventLoop,
    ) -> Option<wgpu::SurfaceTexture> {
        let Some(a) = &mut self.active else {
            return None;
        };
        let leaves = vec![self.bsp.leaf_for_point(camera)];
        if a.drawn_from != leaves {
            if leaves.is_empty() || leaves.contains(&0) {
                a.renderer.set_visible_faces(&a.gpu, None);
            } else {
                a.renderer
                    .set_visible_faces(&a.gpu, Some(&visible_from(&self.bsp, &leaves)));
            }
            a.drawn_from = leaves;
        }
        match a.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) => Some(f),
            wgpu::CurrentSurfaceTexture::Suboptimal(f) => {
                log::debug!("surface suboptimal; reconfiguring");
                a.gpu.queue.present(f);
                self.configure_surface();
                None
            }
            wgpu::CurrentSurfaceTexture::Timeout => {
                self.clock.acquire_timeouts += 1;
                if self.clock.acquire_timeouts == 3 {
                    log::warn!(
                        "the display is not releasing frames (Fifo on a compositor, or a sleeping monitor); try --present mailbox"
                    );
                }
                None
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                log::debug!("surface occluded");
                None
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                log::debug!("surface outdated or lost; reconfiguring");
                self.configure_surface();
                None
            }
            wgpu::CurrentSurfaceTexture::Validation => {
                log::error!("surface validation error");
                event_loop.exit();
                None
            }
        }
    }

    /// The scene staged for the renderer: the models revoked, the own avatar pinned, the
    /// props and the official avatars that arrived, the view model, the bodies with the
    /// rings of their aspects, the effects, the crowd. Returns the view-projection.
    fn stage_scene(&mut self, frame_dt: f32, camera: Vec3, cam_yaw: f32, cam_pitch: f32) -> Mat4 {
        // Online the land is held about the body once the zone has placed it.
        let placed = self.online.is_none() || self.in_zone();
        // The air is the room's the eye is in (LOOK.md 14.7).
        if let Some(a) = &mut self.active {
            a.renderer.air_at(camera, frame_dt);
        }
        let Some(a) = &mut self.active else {
            return Mat4::IDENTITY;
        };
        let aspect = a.config.width as f32 / a.config.height.max(1) as f32;
        for id in self.scene.revoked.drain(..) {
            a.avatars.revoke(&id, &mut a.renderer.characters);
        }
        // The own avatar is the last thing the disk cache lets go of (MODELS.md 8).
        if let Some(o) = &self.online
            && let Some(c) = &o.client
            && let Some(id) = o.names.get(&c.my_id).and_then(|n| n.2)
        {
            a.avatars.pin(&id);
        }
        // Props that arrived from the site since last frame go on the GPU, one a frame
        // (CONTENT.md 6; natively a prop is read when first asked for).
        #[cfg(target_arch = "wasm32")]
        {
            self.content
                .poll(&a.gpu, &mut a.renderer.characters, &mut a.avatars);
            // And the world's tiles that came (WEB.md 4.1).
            a.renderer.pump_art(&a.gpu);
        }
        // The official avatars of the bundle (CONTENT.md 3.2) stand in for the mannequins
        // of their frame: natively a file is read the first time it is asked for, in a
        // browser it is fetched like a prop and lands through `poll`.
        // A body's look (BODIES.md 3.1) goes under the body's index in the pack the zone
        // or the hub sent; one the client has no pack for yet waits for the next frame,
        // unless it is also what stands in for its frame (CONTENT.md 3.2): that one needs
        // no pack, and an offline crowd has none.
        {
            let packs = [
                self.online.as_ref().and_then(|o| o.pack.as_ref()),
                self.screens.front.as_ref().and_then(|f| f.pack()),
            ];
            let index_of = |key: &str| -> Option<u16> {
                packs
                    .into_iter()
                    .flatten()
                    .find_map(|p| p.bodies.iter().position(|b| b.key == key))
                    .map(|i| i as u16)
            };
            let (gpu, characters, avatars) = (&a.gpu, &mut a.renderer.characters, &mut a.avatars);
            for (frame, key, body, stands_in) in self.content.avatar_entries() {
                let index = body.as_deref().and_then(index_of);
                if index.is_none() && !stands_in {
                    continue;
                }
                let slot = self.content.avatar_by_key(&key, gpu, characters, avatars);
                if let Some(index) = index {
                    avatars.set_body_official(index, slot);
                }
                if stands_in {
                    avatars.set_official(frame, slot);
                }
            }
        }
        // The clips of the shared animation set (MODELS.md 9.1), when the bundle's arrive.
        if !self.opts.no_clips
            && let Some(set) = self.content.take_clips()
        {
            a.avatars.clips = Some(set);
        }
        a.avatars.begin_frame();
        // On land a body is lit where it stands: within a piece by the piece's own light.
        // (One light a frame, the own body's place: the local walk's, or in a zone where
        // the prediction has it.)
        if let Some(land) = &mut self.land {
            let own = match self.online.as_ref().filter(|o| o.client.is_some()) {
                Some(o) => o.curr_origin,
                None => self.sim.origin(),
            };
            // The land about the body comes and goes (WORLD.md 8, the land held by the eye).
            if let Some(drawn) = a.renderer.land.as_mut().filter(|_| placed) {
                let mut shown = crate::land::OnGpu { drawn, gpu: &a.gpu };
                land.tend(&mut shown, own, frame_dt);
            }
            // In a browser a piece comes behind the first frame: drawn from now on, its
            // props in its own light.
            #[cfg(target_arch = "wasm32")]
            for piece in land.take_pieces() {
                let (place, mesh) = crate::land::piece_mesh(&piece, &self.world.palette);
                a.renderer.add_piece(&a.gpu, place, &mesh);
                a.renderer.scenery.light_from(&piece);
            }
            a.avatars.land_light = Some(land.body_light_at(own));
        }
        if self.view.viewport == Viewport::Third {
            // What a near eye sees through (MODES.md 14.3).
            let near = crate::camera::DISSOLVE;
            let veil = |drawn: f32| crate::characters::Veil { drawn, near };
            a.avatars.veils = (
                veil(self.view.own_drawn * self.scene.effects.own_drawn()),
                veil(1.0),
            );
            a.avatars.thinned.clone_from(&self.view.thinned);
        }
        if let Some(v) = self.view.model.take() {
            let characters = &a.renderer.characters;
            let motion = crate::avatars::ViewMotion {
                stride: v.stride,
                kick: v.kick,
                swing: v.swing,
                reload: v.reload,
            };
            a.avatars.view_model(
                &v.body,
                characters,
                (v.eye, v.yaw, v.pitch),
                motion,
                v.light,
            );
        }
        let acting = self.screens.moments.watching();
        for body in &self.scene.bodies {
            a.avatars.push(
                body,
                frame_dt,
                &self.bsp,
                &a.renderer.characters,
                &mut self.scene.entities,
            );
            // Whose it is, by the shape of a ring at its feet (LOOK.md 13): the own body,
            // the squad's, the one fought or chosen.
            let ring = if body.key == OWN {
                Some(crate::fx::Ring::Own)
            } else if self
                .online
                .as_ref()
                .is_some_and(|o| o.squad.iter().any(|m| m.id == body.key))
            {
                Some(crate::fx::Ring::Ally)
            } else {
                self.scene
                    .target_view
                    .filter(|t| t.id == body.key)
                    .map(|t| match t.side {
                        BodySide::Foe => crate::fx::Ring::Foe,
                        BodySide::Friend => crate::fx::Ring::Ally,
                        BodySide::Neutral => crate::fx::Ring::Chosen,
                    })
            };
            // (No ring while the rite is played: a ring is the HUD's.)
            let standing = body.anim != gm_core::sim::anim::DEAD && !acting;
            if let Some(ring) = ring.filter(|_| standing) {
                crate::fx::side_ring(
                    &mut self.scene.fx,
                    body.origin + Vec3::Z * Hull::Player.mins().z,
                    ring,
                );
            }
            // The ring of its aspects at its feet (MODELS.md 9, LOOK.md 13).
            if standing && body.aspects != 0 {
                crate::fx::aspect_ring(
                    &mut self.scene.fx,
                    body.origin + Vec3::Z * Hull::Player.mins().z,
                    body.yaw,
                    body.aspects,
                );
            }
        }
        // What a beat draws on a body's pose (LOOK.md 13.14: a glow at a staff's head, at a
        // palm), now that the bodies are posed; at rest for a body that was not.
        self.scene.effects.weapon_in_view(a.avatars.view_tip.take());
        let posing = self.scene.effects.posing();
        let in_view = a.avatars.in_view.take();
        if !posing.is_empty() {
            let defs = self.scene.effects.points();
            for key in posing {
                let points = a.avatars.points(key, &a.renderer.characters, &defs);
                let fx = &mut self.scene.fx;
                if let Some(held) = in_view.filter(|_| key == OWN) {
                    self.scene.effects.in_view(key, held, camera, fx);
                }
                self.scene.effects.posed(key, points.as_deref(), camera, fx);
            }
        }
        // The frame's effects go to the renderer, which draws them after the bodies.
        a.renderer.fx.verts.append(&mut self.scene.fx.verts);
        // (A frame's number is the frames counted: a bench's do not move while its crowd's
        // models load.)
        let counted = self.clock.stats.frames() as u64;
        #[cfg(not(target_arch = "wasm32"))]
        a.avatars.push_crowd(
            self.clock.started.elapsed().as_secs_f32(),
            counted,
            frame_dt,
            camera,
            &self.bsp,
            &a.renderer.characters,
            &mut self.scene.entities,
        );
        // The bodies' shadows on the ground, under everything else the effects draw
        // (LOOK.md 14).
        let mut shadows = crate::fx::FxMesh::default();
        crate::fx::blobs(&solid!(self), &a.avatars.shadows, camera, &mut shadows);
        a.renderer.fx.verts.splice(0..0, shadows.verts);
        // The offline crowd's fight over them, and what the frame's effects come to
        // (LOOK.md 13.6).
        a.avatars.effects_made(counted, &mut a.renderer.fx);
        let vp =
            crate::render::view_proj_zoomed(camera, cam_yaw, cam_pitch, aspect, self.view.zoom);
        self.view.last_vp = Some((
            vp,
            (a.config.width.max(1) as f32, a.config.height.max(1) as f32),
        ));
        vp
    }

    /// One scale for the HUD and the screens: what the window gives, or what was chosen;
    /// and the atlas made for that scale (LOOK.md 2.2), from the frame it is here. Then
    /// the HUD of the game (COMPANIONS.md 6), unless a screen or a bench hides it.
    fn hud_frame(&mut self, vp: Mat4, camera: Vec3, chosen: u8, watching: bool, bench: bool) {
        let Some(a) = &mut self.active else {
            return;
        };
        let scale = ui::scale_for(
            (a.config.width.max(1) as f32, a.config.height.max(1) as f32),
            PANEL_UNITS,
            chosen,
        );
        self.content.want_atlas(scale as u8);
        if let Some(atlas) = self.content.take_atlas() {
            a.renderer.hud.set_atlas(&a.gpu, atlas);
        }
        // The pictures of abilities and statuses (CONTENT.md 8), after the atlas and on
        // their own: a phone takes the second sheet whatever its scale.
        let touch = self.pointer.fingers.seen;
        self.content.want_icons(if touch { 2 } else { scale as u8 });
        if let Some(sheet) = self.content.take_icons() {
            a.renderer.hud.set_icons(&a.gpu, sheet);
        }
        a.renderer.hud.begin((a.config.width, a.config.height));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = &self.playback {
            p.hud(&mut a.renderer.hud);
        }
        let acting = self.screens.moments.watching();
        if watching || bench || acting || self.screens.front_up || self.screens.title.is_some() {
            self.hud_kept.ui.seen.clear();
            self.hud_kept.layout = None;
            return;
        }
        let began = Instant::now();
        // Why an item's key used nothing (MODES.md 11.3) is a toast, once a press.
        if let Some(note) = self.online.as_ref().and_then(|o| o.kit_note.as_ref())
            && self.hud_kept.noted != Some(note.at)
        {
            self.hud_kept.noted = Some(note.at);
            // (By its reason: a press refused for another one is not the same said again.)
            let id = format!("item.{}", note.word());
            match &mut self.screens.bag {
                Some(bag) => bag.say_for_now(note.said()),
                None => self
                    .screens
                    .notices
                    .toast_here(&id, crate::notice::Tone::Bad, note.said()),
            }
        }
        // What the zone's state says this frame, in a player's words; nothing of it
        // without a zone (an offline look has the names and the aim).
        let fingers = self.pointer.fingers.seen;
        let up = self.screens.menu.is_some()
            || self.screens.bag.is_some()
            || self.screens.smithy.is_some()
            || self.screens.forge.is_some()
            || self.screens.rack.is_some()
            || self.screens.people.is_some()
            || self.screens.gm_up()
            || self.screens.character_page.is_some()
            || self.screens.journey.is_some();
        // A free pointer rests on the HUD's cells (the Classic style, a finger): a tip
        // stands beside the one it is on. Under a screen, and with the pointer the
        // game's, the HUD has none.
        let free = !up && (!self.pointer.grabbed || fingers);
        let cursor = if free {
            self.pointer.cursor
        } else {
            (-1.0e6, -1.0e6)
        };
        let hovered = self
            .hud_kept
            .layout
            .as_ref()
            .and_then(|l| l.cells.iter().position(|r| r.contains(cursor)));
        // (Under the journey's map, a card across the frame, its plates and the names over
        // the bodies would only stick out at the edges.)
        let mapped = self.screens.journey.is_some();
        if let Some(o) = &mut self.online {
            o.hud_keys();
        }
        let facts = match &self.online {
            // (Nothing before the zone has said where the body is: for half a second after a
            // travel the plates said 0 health, and a way from nowhere.)
            Some(o) if !mapped && o.client.as_ref().is_some_and(ClientState::synced) => {
                HudFacts::read(
                    o,
                    &FrameSeen {
                        manifest: self.content.manifest.as_ref(),
                        marks: &self.hud_kept.marks,
                        pools: self.scene.glides.own(),
                        squad: &self.scene.squad_view,
                        party: &self.scene.party_view,
                        target: self.scene.target_view,
                        own_name: &self.opts.character,
                        scoped: self.input.scoped,
                        falls_short: self.scene.falls_short,
                        fingers,
                        hovered,
                        waits: self.rpg.waits(),
                        pointer: cursor,
                        taught: &self.settings.taught,
                        who: &self.opts.name,
                        teaching: self.screens.notices.teaching(),
                    },
                )
            }
            _ => HudFacts::default(),
        };
        // The map's own tags (signs, stalls) join the bodies' for this frame's drawing.
        let mut tags = std::mem::take(&mut self.scene.tags);
        let bodies = mark_tags(
            &solid!(self),
            &self.hud_kept.marks,
            self.online.as_ref(),
            camera,
            &mut tags,
        );
        // What the game says and the chat's plate, as the screens' last frame had them.
        let over: Vec<ui::Rect> = self
            .screens
            .ui
            .seen
            .iter()
            .filter(|seen| {
                seen.id
                    .as_ref()
                    .is_some_and(|id| id.as_str().starts_with("notice."))
            })
            .map(|seen| seen.rect)
            .chain(self.screens.chat.plate)
            .collect();
        let input = UiInput {
            cursor,
            last_cursor: cursor,
            time: self.clock.started.elapsed().as_secs_f32(),
            ..UiInput::default()
        };
        let layout = build_hud(
            &mut a.renderer.hud,
            &mut self.hud_kept.ui,
            &input,
            &facts,
            vp,
            HudView {
                tags: if mapped { &[] } else { &tags },
                picked: self.scene.target_view.map(|t| t.id),
                stand: self
                    .online
                    .as_ref()
                    .and_then(|o| o.client.as_ref())
                    .map_or(camera, |c| c.mover.mv.origin),
                pops: if mapped { &[] } else { &self.scene.pops },
                first_person: self.view.viewport == Viewport::First,
                hurt: self.scene.effects.own_hurt,
                chosen,
                combo: (
                    self.scene.combo.0,
                    self.scene
                        .combo
                        .1
                        .map_or(f32::MAX, |t| t.elapsed().as_secs_f32()),
                ),
                zoom: self.view.zoom,
                touch: TouchHud {
                    buttons: &self.pointer.touch_buttons,
                    held: self
                        .pointer
                        .touch_buttons
                        .iter()
                        .map(|(b, _)| *b)
                        .filter(|b| self.pointer.fingers.holds(*b))
                        .collect(),
                    stick: self.pointer.fingers.stick_drawn(),
                },
                fingers,
                over: &over,
                windows: &self.screens.ui.windows,
            },
        );
        tags.truncate(bodies);
        self.scene.tags = tags;
        self.hud_kept.layout = Some(layout);
        self.hud_kept.cost.0 += began.elapsed().as_secs_f32();
        self.hud_kept.cost.1 += 1;
    }

    /// The frame rendered and presented. `false` when a bench is still waiting for the
    /// models its crowd wears to be on the GPU: the frame is not counted.
    fn present(
        &mut self,
        frame: wgpu::SurfaceTexture,
        vp: Mat4,
        doll: Option<Doll>,
        bench: bool,
    ) -> bool {
        let Some(a) = &mut self.active else {
            return false;
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(a.view_format),
            ..Default::default()
        });
        let doll = doll.as_ref().map(|d| (d.rect, d.vp, d.draws.as_slice()));
        a.renderer.render_with_doll(
            &a.gpu,
            &view,
            vp,
            &self.scene.entities,
            &a.avatars.draws,
            doll,
        );
        a.avatars
            .end_frame(&a.gpu, &mut a.renderer.characters, &mut self.content);
        // A picture the script asked for (CLIENT.md 9): this frame, copied before it is
        // the window system's, once nothing it shows is still on its way to the GPU.
        #[cfg(not(target_arch = "wasm32"))]
        let grab = match &self.screens.shot {
            Some((_, since))
                if a.avatars.cache.as_ref().is_some_and(|c| c.pending() > 0)
                    && since.elapsed().as_secs_f32() < SHOT_PATIENCE_SECS =>
            {
                None
            }
            Some(_) => Some(crate::shot::grab(&a.gpu, &frame.texture)),
            None => None,
        };
        // And a burst's frame (CLIENT.md 9.1): every frame presented while it lasts, whatever
        // is still loading, copied as a shot's and left on the GPU until the last.
        #[cfg(not(target_arch = "wasm32"))]
        let kept = matches!(self.screens.burst, Some(crate::shot::Taking::Keeping(_)))
            .then(|| crate::shot::grab(&a.gpu, &frame.texture));
        a.window.pre_present_notify();
        a.gpu.queue.present(frame);
        #[cfg(not(target_arch = "wasm32"))]
        // (The name is taken only with the frame: a picture that still waits for its
        // models stays asked for.)
        if let Some(grab) = grab
            && let Some(dir) = &self.opts.shots
            && let Some((name, _)) = self.screens.shot.take()
        {
            let path = dir.join(format!("{name}.png"));
            match grab.write(&a.gpu, &path) {
                Ok(()) => {
                    // The frame's record beside its picture: what the interface drew and
                    // where (the contrast probe reads the picture by it). A picture
                    // without one is still a picture.
                    let record = dir.join(format!("{name}.seen.tsv"));
                    if let Err(e) = std::fs::write(&record, self.screens.ui.table()) {
                        log::warn!("shot {name}: the record was not kept: {e}");
                    }
                    log::info!("shot {name}: {}", path.display());
                    println!("ui-script: shot {name}");
                }
                // A picture that could not be kept ends the run in an error
                // (`run_end`): nobody finds a hole in the pictures later.
                Err(e) => {
                    log::error!("shot {name}: {e}");
                    self.clock.exit_requested = true;
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(grab) = kept
                && let Some(crate::shot::Taking::Keeping(b)) = &mut self.screens.burst
            {
                let row = crate::shot::Row {
                    frame: self.clock.presented,
                    secs: (self.clock.last_frame - self.clock.started).as_secs_f64(),
                    render_tick: self.scene.script_seen.render_tick,
                    predicted_tick: self.scene.script_seen.predicted_tick,
                    wav_sample: self.sound.frame_sample(self.clock.presented),
                    pending: a.avatars.cache.as_ref().map_or(0, |c| c.pending()),
                };
                b.keep(row, grab);
                // The last of it: read back and written on a thread (`Burst::write`).
                if b.full()
                    && let Some(dir) = &self.opts.shots
                    && let Some(crate::shot::Taking::Keeping(b)) = self.screens.burst.take()
                {
                    match b.write(&a.gpu, dir) {
                        Ok(w) => self.screens.burst = Some(crate::shot::Taking::Writing(w)),
                        Err(e) => {
                            log::error!("shots: {e}");
                            self.clock.exit_requested = true;
                        }
                    }
                }
            }
            self.clock.presented += 1;
        }
        self.clock.acquire_timeouts = 0;
        // A bench counts frames once every model its crowd wears is on the GPU.
        !(bench
            && a.avatars.cache.as_ref().is_some_and(|c| c.pending() > 0)
            && self.clock.started.elapsed().as_secs_f32() < 60.0)
    }

    /// The frame counted, the first one's time told (WEB.md 9), and the frame rate
    /// capped on the CPU so an uncapped present mode does not spin the GPU at 100%.
    fn clock_frame(&mut self, now: Instant, bench: bool) {
        self.clock.stats.frame();
        #[cfg(target_arch = "wasm32")]
        if self.web.first_frame_ms == 0.0 {
            self.web.first_frame_ms = web_sys::window()
                .and_then(|w| w.performance())
                .map_or(0.0, |p| p.now());
            crate::marks::mark("first_frame");
        }
        #[cfg(not(target_arch = "wasm32"))]
        if !bench && self.opts.max_fps > 0 {
            let budget = std::time::Duration::from_secs_f64(1.0 / self.opts.max_fps as f64);
            let spent = now.elapsed();
            if spent < budget {
                std::thread::sleep(budget - spent);
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = now;
        if bench && self.clock.stats.frames() > 0 && self.clock.stats.frames().is_multiple_of(60) {
            log::debug!("bench frame {}", self.clock.stats.frames());
        }
    }

    /// Once a second: a developer's numbers in the window's title, and the settings kept if
    /// they changed.
    fn title_frame(&mut self) {
        if self.clock.last_title.elapsed().as_secs_f32() < 1.0 || self.active.is_none() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.opts.report {
            self.numbers_title();
        }
        self.clock.last_title = Instant::now();
        self.keep_settings();
    }

    /// The window's title under `--report`: where and who, the bars, the frame rate. A
    /// player's window has the game's name and nothing else, from its first frame on
    /// (WORDS.md 3.9).
    #[cfg(not(target_arch = "wasm32"))]
    fn numbers_title(&mut self) {
        let Some(a) = &self.active else { return };
        let r = self.clock.stats.report_since(self.clock.title_frame);
        let vp = match self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .map(|c| c.sheet.kit.mode)
        {
            Some(mode) => mode.name(),
            None => match self.view.viewport {
                Viewport::First => "1st",
                Viewport::Third => "3rd",
            },
        };
        let title = match &self.online {
            Some(o) => {
                let (hp, max_hp, st, fo, corr, delay) =
                    o.client.as_ref().map_or((0, 0, 0.0, 0.0, 0, 0), |c| {
                        (
                            c.own_health,
                            c.sheet.derived.health,
                            c.mover.stamina,
                            c.mover.focus,
                            c.stats.corrections,
                            c.delay_ticks,
                        )
                    });
                let models = a.avatars.stats();
                format!(
                    "gamengine [{}{} team {} {vp}]  hp {hp}/{max_hp}  st {st:.0}  fo {fo:.0}  k {} d {}  {} players  {} stalls  {} models  delay {delay}  corr {corr}  {:.0} fps",
                    if o.zone_name.is_empty() {
                        String::new()
                    } else {
                        format!("{} ", o.zone_name)
                    },
                    o.build_name,
                    o.team,
                    o.kills,
                    o.deaths,
                    o.names.len(),
                    o.stalls.len(),
                    models.ready,
                    r.fps_avg
                )
            }
            None => format!(
                "gamengine [{vp}]  {:.0} fps  {:.2} ms  {} / {} faces",
                r.fps_avg, r.ms_avg, a.renderer.faces_drawn, self.world.faces_total
            ),
        };
        a.window.set_title(&title);
        self.clock.title_frame = self.clock.stats.frames();
    }

    /// How a scripted run ends: after its frames (a bench), after its seconds, with the
    /// report line told once a second (`--report`, WEB.md 8) and whole at the end in a
    /// browser.
    fn run_end(&mut self, event_loop: &ActiveEventLoop) {
        // The frame itself failed (a picture that could not be written).
        #[cfg(not(target_arch = "wasm32"))]
        if self.clock.exit_requested {
            event_loop.exit();
        }
        if let Some(n) = self.opts.bench_frames
            && self.clock.stats.frames() >= n as usize
        {
            event_loop.exit();
        }
        if self.opts.report && self.clock.last_report.elapsed().as_secs_f32() >= 1.0 {
            self.clock.last_report = Instant::now();
            let line = self.report_line();
            #[cfg(not(target_arch = "wasm32"))]
            println!("stats: {line}");
            #[cfg(target_arch = "wasm32")]
            crate::web::tell_page("stats", &line);
        }
        if self.opts.seconds > 0.0
            && self.clock.started.elapsed().as_secs_f32() >= self.opts.seconds
        {
            #[cfg(target_arch = "wasm32")]
            {
                // The whole run in one line, for whoever scripted it.
                self.clock.report_frame = 0;
                let line = self.report_line();
                if let Some(o) = &mut self.online {
                    o.net.close();
                }
                if let Some(hub) = &self.session.hub {
                    hub.logout();
                }
                crate::web::tell_page("done", &line);
            }
            event_loop.exit();
        }
    }

    /// What the screens, the menu and the chat line asked for in this frame, done.
    fn take_actions(&mut self, actions: Actions, event_loop: &ActiveEventLoop) {
        let [answered, clicked] = actions.front;
        self.bag_act(actions.bag);
        self.smithy_act(actions.smithy);
        self.forge_act(actions.forge);
        self.rack_act(actions.rack);
        self.people_act(actions.people);
        #[cfg(not(target_arch = "wasm32"))]
        self.gm_act(actions.gm);
        self.character_act(actions.character);
        self.journey_act(actions.journey);
        self.act(answered, actions.menu, actions.said, event_loop);
        self.act(clicked, MenuAction::None, None, event_loop);
    }
}

/// The Essence (SKILLS.md 4): its form's name, and whether the weapon in hand holds it.
pub(super) fn essence_of(o: &super::online::Online) -> Option<(String, bool)> {
    let i = o.worn.essence?;
    let name = o
        .pack
        .as_ref()?
        .abilities
        .get(i as usize)?
        .ability
        .name
        .clone();
    Some((name, o.worn.signature.is_some()))
}
