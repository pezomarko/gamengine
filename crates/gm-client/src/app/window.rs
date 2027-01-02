use super::*;

pub(super) struct Active {
    pub(super) window: Arc<Window>,
    pub(super) surface: wgpu::Surface<'static>,
    pub(super) config: wgpu::SurfaceConfiguration,
    /// The format frames are drawn in: the surface's, or its sRGB twin as a view format
    /// where the surface itself is not sRGB (a WebGPU canvas).
    pub(super) view_format: wgpu::TextureFormat,
    pub(super) gpu: Gpu,
    pub(super) renderer: Renderer,
    pub(super) avatars: Avatars,
    /// The leaves the visible faces were last gathered from.
    pub(super) drawn_from: Vec<usize>,
}

/// The frame's size in device pixels: the window's natively. In a browser the page owns
/// the canvas's CSS size and winit never sets its backing size (WEB.md 3.5), so a canvas
/// on a phone of 2.6 device pixels a CSS pixel was drawn at a third of its pixels, and
/// fingers (reported in device pixels) landed outside the frame: the backing is the CSS
/// size times the device pixel ratio, which configuring the surface sets on the canvas.
pub(super) fn frame_size(window: &Window) -> winit::dpi::PhysicalSize<u32> {
    #[cfg(target_arch = "wasm32")]
    if let Some(size) = crate::web::canvas_device_size() {
        return size;
    }
    window.inner_size()
}

impl App {
    /// Give up for a reason of the machine's: the log has it, and leave the loop. (In a
    /// browser the page is told too, and has a sentence of its own for whoever reads it.)
    pub(super) fn fail(&mut self, event_loop: &ActiveEventLoop, why: &str) {
        log::error!("{why}");
        #[cfg(target_arch = "wasm32")]
        crate::web::tell_page("error", why);
        self.clock.exit_requested = true;
        event_loop.exit();
    }

    /// Give up for a reason a player may read: `why` is the log's, `told` a sentence of the
    /// table, which a browser's page shows as it is.
    pub(super) fn give_up(&mut self, event_loop: &ActiveEventLoop, why: &str, told: &str) {
        log::error!("{why}");
        #[cfg(target_arch = "wasm32")]
        crate::web::tell_page("ended", told);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = told;
        self.clock.exit_requested = true;
        event_loop.exit();
    }

    /// The window has its device: configure the surface and build the renderer on it.
    pub(super) fn activate(
        &mut self,
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        gpu: Gpu,
    ) -> Result<(), Error> {
        crate::marks::mark("gpu");
        let (config, view_format) = self.configure(&window, &surface, &gpu)?;
        let mesh = self
            .world
            .mesh
            .take()
            .ok_or("world mesh already consumed")?;
        let mut renderer = Renderer::new(&gpu, view_format, &mesh, (config.width, config.height));
        if let Some(land) = &mut self.land {
            renderer.set_land(
                &gpu,
                view_format,
                land,
                &self.world.palette,
                self.opts.land_cell,
            );
        }
        crate::marks::mark("renderer");
        if !self.opts.no_scenery {
            renderer
                .scenery
                .set_map(&gpu, &self.bsp, self.content.base());
        }
        crate::marks::mark("scenery");
        // The bundle's atlas is the HUD's texture from here on (LOOK.md 2.2).
        if let Some(atlas) = self.content.take_atlas() {
            renderer.hud.set_atlas(&gpu, atlas);
        }
        // The bundle's models in the format this GPU samples (MODELS.md 5.2).
        self.content.prefer(gpu.wanted);
        // Models come from the hub, on whatever session is logged in when one is wanted.
        let source = self.session.hub.as_ref().map(|h| h.model_source());
        let avatars = Avatars::new(
            &gpu,
            &mut renderer.characters,
            &self.opts,
            &self.bsp,
            None,
            source,
        )?;
        // A body on land is lit by the sun and the dome (WORLD.md 8).
        #[cfg(not(target_arch = "wasm32"))]
        let avatars = {
            let mut avatars = avatars;
            avatars.land_light = self.land.as_ref().map(|land| land.body_light());
            avatars
        };
        self.clock.adapter_info = Some(gpu.info.clone());
        self.active = Some(Active {
            window: window.clone(),
            surface,
            config,
            view_format,
            gpu,
            renderer,
            avatars,
            drawn_from: vec![usize::MAX],
        });
        if let Some(land) = self.land.take() {
            self.stand_pieces(land.world.pieces());
            self.land = Some(land);
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.fitting_room();
        // A browser gives the pointer only to a click (WEB.md 3.4): there the first click grabs.
        if cfg!(not(target_arch = "wasm32")) && self.wants_pointer() && self.focused() {
            self.set_grab(true);
        }
        self.screens.was_up = self.screen_up();
        self.apply_settings();
        crate::marks::mark("window");
        self.clock.last_frame = Instant::now();
        self.clock.started = Instant::now();
        // Offline there is nothing left to wait for; online the status clears at `Welcome`.
        #[cfg(target_arch = "wasm32")]
        if self.online.is_none() {
            crate::web::tell_page("status", "");
        }
        window.request_redraw();
        Ok(())
    }

    /// The surface configured for the window: frames are drawn in sRGB (where the
    /// surface has no sRGB format of its own, a WebGPU canvas being `bgra8unorm`, its
    /// sRGB twin is asked for as a view format), and presented as asked, or by Mailbox:
    /// no tearing, no blocking, and it works where Fifo stalls (X11 with a compositing
    /// window manager on RADV presented one frame per second); a benchmark measures
    /// throughput, so it runs without vsync unless told otherwise.
    fn configure(
        &self,
        window: &Window,
        surface: &wgpu::Surface<'static>,
        gpu: &Gpu,
    ) -> Result<(wgpu::SurfaceConfiguration, wgpu::TextureFormat), Error> {
        let size = frame_size(window);
        let caps = surface.get_capabilities(&gpu.adapter);
        let mut config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("surface not supported by the adapter")?;
        let view_format = match caps.formats.iter().copied().find(|f| f.is_srgb()) {
            Some(format) => {
                config.format = format;
                format
            }
            None => {
                config.format = caps.formats[0];
                let srgb = config.format.add_srgb_suffix();
                if srgb != config.format {
                    config.view_formats.push(srgb);
                }
                srgb
            }
        };
        let bench = self.opts.bench_frames.is_some();
        config.present_mode = match self.opts.present {
            Some(mode) if caps.present_modes.contains(&mode) => mode,
            Some(mode) => {
                log::warn!(
                    "present mode {mode:?} unsupported here (available: {:?}); using the default",
                    caps.present_modes
                );
                wgpu::PresentMode::AutoVsync
            }
            // A browser presents with the display, whatever is asked.
            None if cfg!(target_arch = "wasm32") => wgpu::PresentMode::AutoVsync,
            None if bench || !self.opts.vsync => wgpu::PresentMode::AutoNoVsync,
            None if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) => {
                wgpu::PresentMode::Mailbox
            }
            None => wgpu::PresentMode::AutoVsync,
        };
        log::info!("present modes available: {:?}", caps.present_modes);
        // `--shots DIR` (CLIENT.md 9): the frames presented are read back, which the
        // surface must be made for. Where it cannot be, that is said now and not found
        // out at the first picture.
        #[cfg(not(target_arch = "wasm32"))]
        if self.opts.shots.is_some() {
            if !caps.usages.contains(wgpu::TextureUsages::COPY_SRC)
                || !crate::shot::readable(config.format)
            {
                return Err(
                    "--shots: this surface cannot be read back: run with --software, \
                            or grab the display from outside"
                        .into(),
                );
            }
            config.usage |= wgpu::TextureUsages::COPY_SRC;
        }
        config.desired_maximum_frame_latency = 2;
        surface.configure(&gpu.device, &config);
        log::info!(
            "surface {}x{} {:?} (drawn as {:?}) {:?}",
            config.width,
            config.height,
            config.format,
            view_format,
            config.present_mode
        );
        Ok((config, view_format))
    }

    /// The fitting rooms of the command line (CONTENT.md 9): `--prop KEY` in the own
    /// hand and the crowd's, from the bundle; `--off KEY` in the left hand; `--worn
    /// KEY[,KEY...]` the armours' overlays on the striker's body (CONTENT.md 3.3,
    /// EQUIPMENT.md 5.2); `--sheathed` the prop on the back (LOOK.md 6.7).
    #[cfg(not(target_arch = "wasm32"))]
    fn fitting_room(&mut self) {
        let Some(a) = self.active.as_mut() else {
            return;
        };
        if let Some(key) = self.opts.prop.clone() {
            let (gpu, characters) = (&a.gpu, &mut a.renderer.characters);
            let slot = self
                .content
                .prop(&key, |model| Some(characters.add_model(gpu, model)));
            if slot.is_none() {
                log::warn!("--prop {key}: the bundle has no such prop on the desktop");
            }
            if let Some(slot) = slot {
                a.avatars.prop_keys.insert(slot, key.clone());
            }
            self.offline.prop = slot;
            a.avatars.crowd_prop = slot;
        }
        if let Some(key) = self.opts.off.clone() {
            let (gpu, characters) = (&a.gpu, &mut a.renderer.characters);
            let slot = self
                .content
                .prop(&key, |model| Some(characters.add_model(gpu, model)));
            if slot.is_none() {
                log::warn!("--off {key}: the bundle has no such prop on the desktop");
            }
            if let Some(slot) = slot {
                a.avatars.prop_keys.insert(slot, key.clone());
                if self.content.is_shield(&key) {
                    a.avatars.flat.insert(slot);
                }
            }
            self.offline.off = slot;
            a.avatars.crowd_off = slot;
        }
        if let Some(keys) = self.opts.worn.clone() {
            let (gpu, characters, avatars) = (&a.gpu, &mut a.renderer.characters, &mut a.avatars);
            let mut worn = Vec::new();
            let mut patches = Vec::new();
            for key in keys.split(',').map(str::trim).filter(|k| !k.is_empty()) {
                if self.content.is_patch(key) {
                    // The patch for the official striker.
                    let id = self
                        .content
                        .patch(key, None, 1, |p| Some(avatars.add_patch(p.clone())));
                    match id {
                        Some(id) => patches.push(id),
                        None => {
                            log::warn!("--worn {key}: the bundle has no such patch for the striker")
                        }
                    }
                    continue;
                }
                let slot = self
                    .content
                    .overlay(key, None, 1, |model| Some(characters.add_model(gpu, model)));
                match slot {
                    Some(s) => worn.push((s, self.content.covers(key))),
                    None => {
                        log::warn!("--worn {key}: the bundle has no such overlay for the striker")
                    }
                }
            }
            self.offline.worn = worn.clone();
            self.offline.patches = patches.clone();
            avatars.crowd_worn = worn;
            avatars.crowd_patches = patches;
        }
        if self.opts.sheathed {
            self.offline.sheathed = true;
            a.avatars.crowd_sheathed = true;
        }
    }

    /// The window has the keyboard. The pointer is taken by itself only then: a zone that
    /// lets the character in while the person looks at another window does not confine
    /// their pointer to this one. (A click on the window takes it whatever the focus.)
    pub(super) fn focused(&self) -> bool {
        self.active.as_ref().is_some_and(|a| a.window.has_focus())
    }

    pub(super) fn set_grab(&mut self, grab: bool) {
        // The keyboard alone (MODES.md 13.1) asks for no pointer: it stays the screens'.
        let grab = grab && !self.settings.keyboard_only;
        let Some(a) = &self.active else { return };
        // In a browser the page asks for the pointer itself: a refusal there is an answer
        // the page takes, not an error left in the console.
        #[cfg(target_arch = "wasm32")]
        if grab {
            self.pointer.grab_asked = Some(Instant::now());
            crate::web::ask_for_pointer();
        } else {
            crate::web::give_pointer_back();
        }
        #[cfg(not(target_arch = "wasm32"))]
        if grab {
            self.pointer.grab_asked = Some(Instant::now());
            let ok = a
                .window
                .set_cursor_grab(CursorGrabMode::Confined)
                .or_else(|_| a.window.set_cursor_grab(CursorGrabMode::Locked))
                .is_ok();
            if !ok {
                log::warn!("cursor grab unsupported here; mouse look still works while focused");
            }
        } else {
            let _ = a.window.set_cursor_grab(CursorGrabMode::None);
        }
        a.window.set_cursor_visible(!grab);
        self.pointer.grabbed = grab;
    }

    pub(super) fn configure_surface(&mut self) {
        let Some(a) = &mut self.active else { return };
        let size = frame_size(&a.window);
        if size.width == 0 || size.height == 0 {
            return;
        }
        a.config.width = size.width;
        a.config.height = size.height;
        a.surface.configure(&a.gpu.device, &a.config);
        a.renderer.resize(&a.gpu, (size.width, size.height));
    }

    /// Replace the world (BSP, mesh, renderer) with another map. A land that stood in a
    /// map's place is let go, and the depth of the frames is a map's again.
    pub(super) fn switch_map(&mut self, bsp: Bsp, hash: u64) {
        if self.land.take().is_some() {
            crate::render::Depth::map();
            if let Some(a) = &mut self.active {
                a.renderer.set_depth(&a.gpu, a.view_format);
                a.avatars.land_light = None;
            }
        }
        self.set_map(bsp, hash);
        self.rpg.on_land = false;
    }

    /// Replace the world with a land (WORLD.md 8): the land a zone runs on, opened whole
    /// when the zone took the character. The depth of the frames becomes a land's (the
    /// renderer's pipelines are made again for it; what is on the GPU stays), the map of
    /// nothing with the land's places stands where the client expects a map, and the
    /// land's meshes go on the GPU: all before the first frame of the zone, as a map's.
    pub(super) fn switch_land(&mut self, mut land: crate::land::Land) {
        crate::render::Depth::land(land.far);
        if let Some(a) = &mut self.active {
            a.renderer.set_depth(&a.gpu, a.view_format);
        }
        self.set_map(land.bare_map(), land.hash);
        self.hud_kept.marks.on_land(land.world.zones());
        self.rpg.on_land = true;
        // (Without a renderer yet, `activate` takes the land as it takes one of `--land`.)
        if let Some(a) = &mut self.active {
            a.renderer.set_land(
                &a.gpu,
                a.view_format,
                &mut land,
                &self.world.palette,
                self.opts.land_cell,
            );
            a.avatars.land_light = Some(land.body_light());
            self.stand_pieces(land.world.pieces());
        }
        log::info!(
            "switched to the land ({} tiles, {} pieces, drawn to {} units)",
            land.opened.tiles,
            land.world.pieces().len(),
            land.far
        );
        self.land = Some(land);
    }

    fn stand_pieces(&mut self, pieces: &[gm_land::Piece]) {
        let Some(a) = &mut self.active else { return };
        for piece in pieces {
            let came = crate::land::stand(&mut self.bsp, piece);
            self.sound.air.join(&came);
            if !self.opts.no_scenery {
                let scenery = &mut a.renderer.scenery;
                scenery.stand_piece(&a.gpu, &self.bsp, &came, piece);
            }
        }
        self.waters = super::shrine::Shrines::of(&self.bsp);
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn pieces_come(&mut self) {
        let (Some(a), Some(land)) = (&mut self.active, &mut self.land) else {
            return;
        };
        let pieces = land.take_pieces();
        for piece in &pieces {
            let (place, mesh) = crate::land::piece_mesh(piece, &self.world.palette);
            a.renderer.add_piece(&a.gpu, place, &mesh);
        }
        if !pieces.is_empty() {
            self.stand_pieces(&pieces);
        }
    }

    /// The map that is loaded becomes `bsp`: its mesh, its props, what is read of its
    /// entities, the local walk at its start.
    fn set_map(&mut self, bsp: Bsp, hash: u64) {
        self.rpg.forget_map();
        self.world.map_hash = hash;
        // A map that says what its air is (SOUND.md 3.3) is believed over its name; its
        // places' own air, its fires and its forges sound.
        self.sound.air.place_map(&bsp);
        self.sound.music.map_loaded(&bsp);
        let mesh = world::build(&bsp, &self.world.palette);
        crate::marks::mark("zone_mesh");
        self.world.faces_total = mesh
            .face_ranges
            .iter()
            .filter(|r| r.index_count > 0)
            .count();
        if let Some(a) = &mut self.active {
            a.renderer.set_world(&a.gpu, &mesh);
            crate::marks::mark("zone_world");
            if !self.opts.no_scenery {
                a.renderer
                    .scenery
                    .set_map(&a.gpu, &bsp, self.content.base());
            }
            crate::marks::mark("zone_scenery");
            a.drawn_from = vec![usize::MAX];
        } else {
            self.world.mesh = Some(mesh);
        }
        self.sim = Sim::new(&bsp);
        self.backdrop = Backdrop::of(&bsp);
        self.forges = bsp.forge_posts();
        self.shrines = bsp.points("gm_shrine");
        self.waters = super::shrine::Shrines::of(&bsp);
        self.campfires = bsp.points("gm_campfire");
        self.racks = rack_view::racks_of(&bsp);
        self.altars = bsp.points("gm_altar");
        self.hud_kept.marks = HudMarks::of(&bsp);
        self.bsp = bsp;
        self.keep_fixtures();
        log::info!(
            "switched map ({} faces, {} leaves)",
            self.bsp.faces.len(),
            self.bsp.leaves.len()
        );
    }
}
