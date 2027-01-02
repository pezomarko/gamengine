use super::*;

impl App {
    /// One line of what the client measured since the last one (`--report`, WEB.md 8):
    /// the frames, the models, the zone and the hotbar, the UI's scale, where the body
    /// is, and what was heard.
    pub(super) fn report_line(&mut self) -> String {
        let r = self.clock.stats.report_since(self.clock.report_frame);
        self.clock.report_frame = self.clock.stats.frames();
        let mut line = format!(
            "fps={:.1} frame_ms_avg={:.2} frame_ms_p99={:.2} frame_ms_max={:.2}",
            r.fps_avg, r.ms_avg, r.ms_p99, r.ms_max
        );
        self.report_models(&mut line);
        // Where the local walk's body is (a walk by script is judged by its place).
        if self.online.is_none() {
            let (at, v) = (self.sim.curr.origin, self.sim.curr.velocity);
            line.push_str(&format!(
                " at={:.1},{:.1},{:.1} speed={:.0} on_ground={} walked={:.1}",
                at.x,
                at.y,
                at.z,
                v.truncate().length(),
                self.sim.curr.on_ground as u8,
                self.sim.walked
            ));
        }
        if let Some(land) = self.active.as_ref().and_then(|a| a.renderer.land.as_ref()) {
            let s = &land.seen;
            line.push_str(&format!(
                " land_tiles={} land_steps={}/{}/{}/{} land_solid_meshes={} land_pieces={} land_trees={}+{} land_triangles={}",
                s.tiles,
                s.by_step[0],
                s.by_step[1],
                s.by_step[2],
                s.by_step[3],
                s.solid_meshes,
                s.pieces,
                s.trees[0],
                s.trees[1],
                s.triangles
            ));
        }
        // What the land holds about the eye (WORLD.md 8), and in a browser what its files
        // came to: as read, and over the network.
        if let Some(land) = &self.land {
            let (held, fine) = land.stream.held();
            let c = &land.stream.counts;
            line.push_str(&format!(
                " land_held={held} land_held_fine={fine} land_taken={} land_worlds={} land_longest_take_ms={:.1}",
                c.taken, c.worlds, c.longest_ms
            ));
            #[cfg(target_arch = "wasm32")]
            {
                let f = crate::land::fetch::fetched();
                line.push_str(&format!(
                    " land_mesh_ms_max={:.1} land_mesh_ms_mean={:.2} land_world_ms_max={:.1} land_waiting={} land_files={} land_bytes={} land_net_bytes={} land_failed={}",
                    c.mesh_ms_max,
                    c.mesh_ms_sum / c.meshes.max(1) as f32,
                    c.world_ms_max,
                    land.stream.waiting(),
                    f.files,
                    f.bytes,
                    f.net_bytes,
                    f.failed
                ));
            }
        }
        self.report_zone(&mut line);
        self.report_ui(&mut line);
        // The HUD's own cost on the CPU: reading its facts and laying it out, a frame
        // (LOOK.md 3; `[look].max_hud_ms` is the whole of it on the reference GPU).
        line.push_str(&format!(" hud_ms={:.3}", self.hud_kept.take_cost_ms()));
        // What the frame's effects drew since the last line, and uploaded for that one draw
        // (LOOK.md 13.6): the mean and the most a frame.
        if let Some(a) = &mut self.active {
            let drawn = std::mem::take(&mut a.avatars.fx_reported);
            line.push(' ');
            line.push_str(&drawn.fields());
        }
        // What was heard, in the same line (the gates read it as `GM-DONE ... sound: ...`).
        line.push(' ');
        line.push_str(&self.sound.report());
        line
    }

    /// The renderer and the model cache, when there is a renderer.
    fn report_models(&self, line: &mut String) {
        let Some(a) = &self.active else { return };
        let m = a.avatars.stats();
        line.push_str(&format!(
            " backend={:?} draw_calls={} characters={} with_model={} models={} fetched={} fetched_bytes={} cache_hits={} failed={} refused={}",
            a.gpu.info.backend,
            a.renderer.draw_calls,
            a.renderer.characters.drawn,
            a.avatars.with_model,
            m.ready,
            m.fetched,
            m.fetched_bytes,
            m.disk_hits,
            m.failed,
            m.refused
        ));
        #[cfg(target_arch = "wasm32")]
        if let Some(cache) = &a.avatars.cache {
            line.push_str(&format!(
                " cache_bytes={} cache_cap_bytes={}",
                cache.loader.store.total(),
                cache.loader.store.cap()
            ));
        }
    }

    /// The zone played: the prediction's statistics, the score, the hotbar as drawn
    /// (LOOK.md 3.2: key, ability, state, and how ready), the item cells (key, what is
    /// set, how many carried) with the last refusal's words while they show, what is
    /// held, and the bytes over the wire in a browser.
    fn report_zone(&self, line: &mut String) {
        let Some(o) = &self.online else { return };
        if let Some(c) = &o.client {
            let s = c.stats;
            line.push_str(&format!(
                " entity={} snapshots={} gaps={} max_gap={} corrections={} unexplained={} inputs={} health={}",
                c.my_id,
                s.snapshots,
                s.gaps,
                s.max_gap,
                s.corrections,
                s.corrections_unexplained,
                s.inputs_sent,
                c.own_health
            ));
        }
        line.push_str(&format!(
            " kills={} deaths={} players={} zone={}",
            o.kills,
            o.deaths,
            o.names.len(),
            if o.zone_name.is_empty() {
                "-"
            } else {
                &o.zone_name
            }
        ));
        let cells: Vec<String> = hotbar(o)
            .iter()
            .map(|c| format!("{}:{}:{}:{:.2}", c.key, c.ability, c.state, c.ready))
            .collect();
        if !cells.is_empty() {
            line.push_str(&format!(" hotbar={}", cells.join(",")));
        }
        if let Some(c) = &o.client {
            let items: Vec<String> = item_cells(o, c)
                .iter()
                .map(|i| format!("{}:{}:{}", i.key, i.ability, i.count.unwrap_or(0)))
                .collect();
            line.push_str(&format!(" items={}", items.join(",")));
            if let Some(why) = kit_note_of(o.kit_note.as_ref()) {
                line.push_str(&format!(" item_refused={}", why.replace(' ', "-")));
            }
        }
        let held: Vec<String> = o
            .looks
            .iter()
            .filter_map(|(id, l)| o.props.get(l.held as usize).map(|k| format!("{id}:{k}")))
            .collect();
        line.push_str(&format!(
            " held={} props_loaded={}",
            held.len(),
            self.content
                .props
                .values()
                .filter(|p| matches!(p, crate::content::PropState::Loaded(_)))
                .count()
        ));
        #[cfg(target_arch = "wasm32")]
        {
            let (rx, tx) = o.net.bytes();
            line.push_str(&format!(" rx_bytes={rx} tx_bytes={tx}"));
        }
    }

    /// The UI's scale and the density of the atlas it is drawn with (LOOK.md 2.2): the
    /// same number when the bundle has that atlas, offline too (the phone gate); where
    /// the body is and looks (offline, the local walk's), and whether a finger has
    /// touched the screen (WEB.md 3.5); a browser's memory and its first frame's time.
    fn report_ui(&self, line: &mut String) {
        if let Some(a) = &self.active {
            line.push_str(&format!(
                " ui_scale={} atlas_density={} size={}x{} dpr={:.3}",
                ui::scale_for(a.renderer.hud.size, PANEL_UNITS, self.ui_scale_choice()),
                a.renderer.hud.density(),
                a.config.width,
                a.config.height,
                a.window.scale_factor()
            ));
        }
        let pos = self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .map_or(self.sim.curr.origin, |c| c.mover.mv.origin);
        let axes = self.input.axes();
        line.push_str(&format!(
            " yaw={:.0} pos={:.0},{:.0},{:.0} touch={} axes={:.2},{:.2}",
            self.sim.yaw, pos.x, pos.y, pos.z, self.pointer.fingers.seen as u8, axes.0, axes.1
        ));
        // The world's tiles (CONTENT.md 15; in a browser WEB.md 4.1): the files the map
        // in front asked for and those that are here, the level above the base chain
        // among them, and what came over the network this session.
        let art = crate::art::progress();
        line.push_str(&format!(
            " art_wanted={} art_here={} art_hi={} art_wanted_bytes={} art_here_bytes={} art_net_bytes={} art_fraction={:.2} art_done={}",
            art.wanted,
            art.arrived,
            art.arrived_hi,
            art.wanted_bytes,
            art.arrived_bytes,
            art.fetched_bytes,
            art.fraction(),
            art.done() as u8
        ));
        // Where the time before the first frame went (WEB.md 9.1).
        line.push_str(&format!(" marks={}", crate::marks::line()));
        #[cfg(target_arch = "wasm32")]
        line.push_str(&format!(
            " wasm_memory_bytes={} first_frame_ms={:.0}",
            crate::web::wasm_memory_bytes(),
            self.web.first_frame_ms
        ));
    }
}
