use super::*;

/// The view model to draw this frame (LOOK.md 6.4), decided by the online frame and
/// pushed once the avatars' frame has begun.
#[derive(Clone, Copy)]
pub(super) struct ViewModel {
    pub(super) slot: usize,
    /// The template's `fit_view` for the prop (LOOK.md 6.4), identity without one.
    pub(super) fit: Mat4,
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
    pub(super) people: PeopleAction,
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) gm: GmAction,
    pub(super) character: CharacterAction,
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
            people: PeopleAction::None,
            #[cfg(not(target_arch = "wasm32"))]
            gm: GmAction::None,
            character: CharacterAction::None,
        }
    }
}

/// How long a picture waits for the models of the frame it shows (CLIENT.md 9): after
/// that it is taken as the frame is.
#[cfg(not(target_arch = "wasm32"))]
const SHOT_PATIENCE_SECS: f32 = 20.0;

/// The paperdoll of a frame (LOOK.md 5): the panel's rectangle, its camera, its bodies.
struct Doll {
    rect: ui::Rect,
    vp: Mat4,
    draws: Vec<CharacterDraw>,
}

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
        if self.view.viewport == Viewport::Third {
            (third_person_camera(&self.bsp, eye, yaw, pitch), yaw, pitch)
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
        self.hud_frame(vp, chosen, watching, bench);
        let actions = if bench {
            Actions::default()
        } else {
            self.screens_frame(chosen, returns)
        };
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
        if let Some((bsp, hash)) = self.world.pending_map.take() {
            self.switch_map(bsp, hash);
        }
        let now = Instant::now();
        let frame_dt = (now - self.clock.last_frame).as_secs_f32();
        self.clock.last_frame = now;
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
                self.set_grab(true);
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
        } else if (self.pointer.grabbed || self.pointer.fingers.turning() || self.pointer.dragged)
            && !up
        {
            let turn = self.settings.sensitivity / self.view.zoom.max(1.0);
            let tilt = if self.settings.invert { -turn } else { turn };
            self.sim.yaw -= self.input.mouse_dx * turn;
            let (low, high) = if self.rpg_mode() {
                (5.0, 80.0)
            } else {
                (-89.0, 89.0)
            };
            self.sim.pitch = (self.sim.pitch + self.input.mouse_dy * tilt).clamp(low, high);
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
    /// watched, the zone being played, the map turning slowly behind a screen with no
    /// zone (CLIENT.md 2), or the local walk. `None` when the frame ends here.
    fn scene_frame(
        &mut self,
        frame_dt: f32,
        event_loop: &ActiveEventLoop,
        watching: bool,
        bench: bool,
    ) -> Option<(Vec3, f32, f32)> {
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
            // The zone has the character: the screens step aside.
            if self.screens.front_up && self.online.as_ref().is_some_and(|o| o.client.is_some()) {
                self.screens.front_up = false;
                self.screens.chat.clear();
            }
            // Its connection ended and a person is here: back to the characters.
            if let Some(why) = self.session.zone_ended.take() {
                self.leave_zone(&why);
            }
            return Some(camera);
        }
        if self.screens.front_up || self.screens.title.is_some() {
            self.scene.entities.clear();
            self.scene.bodies.clear();
            let yaw = self.view.bench_yaw0
                + BACKDROP_DEG_PER_S * self.clock.started.elapsed().as_secs_f32();
            return Some((self.sim.eye(), yaw.rem_euclid(360.0), 0.0));
        }
        Some(self.offline_frame(frame_dt, bench))
    }

    /// The local walk (no zone): the own body against the map, its steps heard, the own
    /// body or the view model to look at (the fitting rooms of CONTENT.md 9).
    fn offline_frame(&mut self, frame_dt: f32, bench: bool) -> (Vec3, f32, f32) {
        let walk = self.opts.script.as_deref() == Some("walk");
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
        } else {
            self.input.move_input(self.sim.yaw)
        };
        self.input.just_pressed.clear();
        self.sim.advance(&self.bsp, &input, frame_dt);
        self.offline_sound(frame_dt);
        self.scene.entities.clear();
        self.scene.bodies.clear();
        match self.view.viewport {
            #[cfg(not(target_arch = "wasm32"))]
            Viewport::First => self.offline_view_model(frame_dt),
            #[cfg(target_arch = "wasm32")]
            Viewport::First => (self.sim.eye(), self.sim.yaw, self.sim.pitch),
            _ => self.offline_body(),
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
        let reload = if self.input.down(KeyCode::KeyR) {
            (t / 2.4).fract()
        } else {
            0.0
        };
        self.view.model = self.offline.prop.map(|slot| ViewModel {
            slot,
            fit: self
                .opts
                .prop
                .as_deref()
                .map_or(Mat4::IDENTITY, |k| view_fit_of(&self.content, k)),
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
            light: crate::avatars::light_at(&self.bsp, eye),
        });
        (eye, self.sim.yaw, self.sim.pitch)
    }

    /// The own body offline, in the third person; natively with what the command line gave
    /// it to hold and wear (`offline_wear`).
    fn offline_body(&mut self) -> (Vec3, f32, f32) {
        let v = self.sim.curr.velocity;
        let body = Body {
            key: OWN,
            origin: self.sim.origin(),
            yaw: self.sim.yaw,
            pitch: self.sim.pitch,
            anim: if !self.sim.curr.on_ground {
                gm_core::sim::anim::AIR
            } else if v.truncate().length() > 20.0 {
                gm_core::sim::anim::RUN
            } else {
                gm_core::sim::anim::IDLE
            },
            // Offline there is no mover: the keys draw the squat, on the ground or off it.
            crouched: self.input.crouch_and_shift().0 || self.input.down(KeyCode::KeyX),
            frame: 1,
            aspects: 0,
            body: None,
            status: 0,
            model: None,
            distance: 0.0,
            lit: 0.0,
            prop: None,
            off: None,
            worn: [None; BODY_PLACES],
            hide: 0,
            patches: [None; BODY_PLACES],
            sheathed: false,
        };
        #[cfg(not(target_arch = "wasm32"))]
        let body = self.offline_wear(body);
        self.scene.bodies.push(body);
        (
            third_person_camera(&self.bsp, self.sim.eye(), self.sim.yaw, self.sim.pitch),
            self.sim.yaw,
            self.sim.pitch,
        )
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

    /// The controls a finger may land on this frame (MODES.md 5.6), which the HUD draws
    /// where they are hit.
    fn touch_frame(&mut self, watching: bool, bench: bool) {
        self.pointer.touch_buttons =
            if self.pointer.fingers.seen && !watching && !bench && !self.screen_up() {
                let size = self.active.as_ref().map_or((1.0, 1.0), |a| {
                    (a.config.width.max(1) as f32, a.config.height.max(1) as f32)
                });
                let use_in_reach = self.use_hint().is_some();
                touch_controls(
                    size,
                    self.ui_scale(),
                    self.online.as_ref(),
                    self.rpg_mode(),
                    use_in_reach,
                )
            } else {
                Vec::new()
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
            let (gpu, characters) = (&a.gpu, &mut a.renderer.characters);
            let avatars = &mut a.avatars;
            self.content.poll(
                |model| Some(characters.add_model(gpu, model)),
                |patch| Some(avatars.add_patch(patch.clone())),
            );
        }
        // The official avatars of the bundle (CONTENT.md 3.2) stand in for the mannequins
        // of their frame: natively a file is read the first time it is asked for, in a
        // browser it is fetched like a prop and lands through `poll`.
        // A body's look (BODIES.md 3.1) goes under the body's index in the pack the zone
        // or the hub sent; one the client has no pack for yet waits for the next frame.
        // (Whose a row is stands in its own enum, not an `Option<Option<u16>>`: the
        // wasm32 build of 1.97 matched the frame's row as a body's with a garbage index,
        // and the striker's look never reached its frame's cell, 2026-10-23.)
        {
            enum RowOf {
                Frame,
                Body(u16),
                Unknown,
            }
            let packs = [
                self.online.as_ref().and_then(|o| o.pack.as_ref()),
                self.screens.front.as_ref().and_then(|f| f.pack()),
            ];
            let row_of = |body: Option<String>| -> RowOf {
                let Some(key) = body else {
                    return RowOf::Frame;
                };
                packs
                    .into_iter()
                    .flatten()
                    .find_map(|p| p.bodies.iter().position(|b| b.key == key))
                    .map_or(RowOf::Unknown, |i| RowOf::Body(i as u16))
            };
            let entries: Vec<(u8, String, RowOf)> = self
                .content
                .avatar_entries()
                .into_iter()
                .map(|(frame, key, body)| (frame, key, row_of(body)))
                .collect();
            let (gpu, characters, avatars) = (&a.gpu, &mut a.renderer.characters, &mut a.avatars);
            for (frame, key, row) in entries {
                if matches!(row, RowOf::Unknown) {
                    continue;
                }
                let slot = self.content.avatar_by_key(&key, |model| {
                    let slot = characters.add_model(gpu, model);
                    // Its atlas stays on the CPU: the cloth patches are laid into a copy
                    // of it when the body wears them (LOOK.md 6.6).
                    avatars.keep_body(slot, &key, model);
                    Some(slot)
                });
                match row {
                    RowOf::Body(index) => avatars.set_body_official(index, slot),
                    RowOf::Frame | RowOf::Unknown => avatars.set_official(frame, slot),
                }
            }
        }
        a.avatars.begin_frame();
        if let Some(v) = self.view.model.take() {
            a.avatars.view_model(
                v.slot, v.fit, v.eye, v.yaw, v.pitch, v.stride, v.kick, v.swing, v.reload, v.light,
            );
        }
        for body in &self.scene.bodies {
            a.avatars.push(
                body,
                frame_dt,
                &self.bsp,
                &a.renderer.characters,
                &mut self.scene.entities,
            );
            // The ring of its aspects at its feet (MODELS.md 9, LOOK.md 13).
            if body.anim != gm_core::sim::anim::DEAD && body.aspects != 0 {
                crate::fx::aspect_ring(
                    &mut self.scene.fx,
                    body.origin + Vec3::Z * Hull::Player.mins().z,
                    body.yaw,
                    body.aspects,
                );
            }
        }
        // The frame's effects go to the renderer, which draws them after the bodies.
        a.renderer.fx.verts.append(&mut self.scene.fx.verts);
        #[cfg(not(target_arch = "wasm32"))]
        a.avatars.push_crowd(
            self.clock.started.elapsed().as_secs_f32(),
            frame_dt,
            camera,
            &self.bsp,
            &a.renderer.characters,
            &mut self.scene.entities,
        );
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
    fn hud_frame(&mut self, vp: Mat4, chosen: u8, watching: bool, bench: bool) {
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
        a.renderer.hud.begin((a.config.width, a.config.height));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(p) = &self.playback {
            p.hud(&mut a.renderer.hud);
        }
        if !watching && !bench && !self.screens.front_up && self.screens.title.is_none() {
            build_hud(
                &mut a.renderer.hud,
                self.online.as_ref(),
                vp,
                HudView {
                    tags: &self.scene.tags,
                    pops: &self.scene.pops,
                    first_person: self.view.viewport == Viewport::First,
                    hurt: self.scene.effects.own_hurt,
                    squad: &self.scene.squad_view,
                    party: &self.scene.party_view,
                    target: self.scene.target_view.as_ref(),
                    scale,
                    manifest: self.content.manifest.as_ref(),
                    time: self.clock.started.elapsed().as_secs_f32(),
                    own_name: &self.opts.character,
                    combo: (
                        self.scene.combo.0,
                        self.scene
                            .combo
                            .1
                            .map_or(f32::MAX, |t| t.elapsed().as_secs_f32()),
                    ),
                    // The body's posture, not the keys: a crouch takes the duck time, and
                    // under a low ceiling it lasts past the key (MODES.md 3.5).
                    crouched: self
                        .online
                        .as_ref()
                        .and_then(|o| o.client.as_ref())
                        .is_some_and(|c| c.mover.crouched),
                    zoom: self.view.zoom,
                    scoped: self.input.scoped,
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
                },
            );
        }
    }

    /// The paperdoll (LOOK.md 5): the own body as the equip panel shows it, idle, turned
    /// by the drag across it, with what it holds, drawn into the panel's rectangle by a
    /// camera of its own; on the selector (CLIENT.md 4.2) the character or the archetype
    /// shown. Nothing without a panel this frame.
    fn doll_frame(&mut self, frame_dt: f32) -> Option<Doll> {
        let (rect, turn, open) = {
            let d = self.screens.ui.paperdolls.first()?;
            (d.rect, d.turn, d.open)
        };
        let shown = rect.w > 1.0 && rect.h > 1.0;
        let draws = if !shown {
            Vec::new()
        } else if self.screens.front_up {
            self.doll_on_selector(frame_dt, turn)
        } else {
            self.doll_of_own(frame_dt, turn)
        };
        let aspect = rect.w / rect.h.max(1.0);
        let vp = if open {
            // The whole body, head to feet, from a little further back.
            view_proj(
                Vec3::new(DOLL_OPEN_DISTANCE, 0.0, 34.0),
                180.0,
                -1.0,
                aspect,
            )
        } else {
            // In front of the body, at its chest, looking back at it.
            view_proj(Vec3::new(82.0, 0.0, 31.0), 180.0, -3.0, aspect)
        };
        Some(Doll { rect, vp, draws })
    }

    /// The selector's body (CLIENT.md 4.2): the character or the archetype shown, in the
    /// open, with what it wears (the hub's list names the templates), as the zone draws
    /// it; an archetype stands bare, as a new character enters. The selector shows the
    /// weapon in the hand: a showcase, not a body in the world.
    fn doll_on_selector(&mut self, frame_dt: f32, turn: f32) -> Vec<CharacterDraw> {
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
        let (overlay, hide, patches) =
            template_overlay(&mut self.content, Some(a), worn, key, frame);
        let body = Body {
            key: DOLL,
            origin: Vec3::new(0.0, 0.0, 24.0),
            yaw: 180.0 + turn * 360.0,
            pitch: 0.0,
            anim: gm_core::sim::anim::IDLE,
            crouched: false,
            frame,
            aspects: build.aspects.0,
            body: build.body,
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
            .doll(&body, frame_dt, &self.bsp, &a.renderer.characters)
    }

    /// The own body on the equip panel, with what it holds and wears in the zone.
    fn doll_of_own(&mut self, frame_dt: f32, turn: f32) -> Vec<CharacterDraw> {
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
            yaw: 180.0 + turn * 360.0,
            pitch: 0.0,
            anim: gm_core::sim::anim::IDLE,
            crouched: false,
            frame,
            aspects: build.aspects.0,
            body: build.body,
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
            .doll(&body, frame_dt, &self.bsp, &a.renderer.characters)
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
        a.avatars.end_frame(&a.gpu, &mut a.renderer.characters);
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

    /// Once a second: the window's title, and the settings kept if they changed. (A page's
    /// title is the page's: what winit is told in a browser ends as the canvas's `alt`.)
    fn title_frame(&mut self) {
        if self.clock.last_title.elapsed().as_secs_f32() < 1.0 || self.active.is_none() {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.window_title();
        self.clock.last_title = Instant::now();
        self.keep_settings();
    }

    /// The window's title: where and who, the bars, the frame rate.
    #[cfg(not(target_arch = "wasm32"))]
    fn window_title(&mut self) {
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
                    "gamengine [{}{} team {} {vp}]  hp {hp}/{max_hp}  st {st:.0}  fo {fo:.0}  k {} d {}  {} players  {} stalls  {} models  delay {delay}  corr {corr}  {:.0} fps  {}",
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
                    r.fps_avg,
                    o.respec_note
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
        self.people_act(actions.people);
        #[cfg(not(target_arch = "wasm32"))]
        self.gm_act(actions.gm);
        self.character_act(actions.character);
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
