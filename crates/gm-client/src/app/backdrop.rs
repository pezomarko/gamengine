//! What is behind the screens while no zone is played (CLIENT.md 2): the title scene
//! (`title.bsp`, BUILDING.md "Maps") through the cameras the map names. The login has
//! `title`, a slow walk up the road and back; whoever shows a body has `creation`, still,
//! looking at the map's `gm_stage` of that name. From one to the other the eye travels. A
//! map without cameras turns about its start, as every backdrop did until 2026-12-24.

use gm_bsp::Camera;

use super::*;

/// The map the screens stand in front of when nobody named another.
pub(super) const TITLE_MAP: &str = "title";

/// From one camera to another in this many seconds.
const TRAVEL_S: f32 = 1.8;

/// Where the backdrop is seen from this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shot {
    pub(super) eye: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
    pub(super) zoom: f32,
}

impl Shot {
    /// `camera` after `t` seconds: there in its `secs`, eased at both ends, and back.
    fn of(camera: &Camera, t: f32) -> Shot {
        let eye = camera.drift.map_or(camera.origin, |(to, secs)| {
            let along = 0.5 - 0.5 * (std::f32::consts::PI * t / secs).cos();
            camera.origin.lerp(to, along)
        });
        Shot {
            eye,
            yaw: camera.yaw,
            pitch: camera.pitch,
            zoom: camera.zoom,
        }
    }

    fn towards(self, to: Shot, k: f32) -> Shot {
        let mix = |a: f32, b: f32| a + (b - a) * k;
        // The short way round.
        let turn = (to.yaw - self.yaw + 180.0).rem_euclid(360.0) - 180.0;
        Shot {
            eye: self.eye.lerp(to.eye, k),
            yaw: (self.yaw + turn * k).rem_euclid(360.0),
            pitch: mix(self.pitch, to.pitch),
            zoom: mix(self.zoom, to.zoom),
        }
    }
}

/// The cameras of the map that is loaded, and which one is looked through.
pub(super) struct Backdrop {
    cameras: Vec<Camera>,
    /// The name asked for last, and when.
    view: &'static str,
    since: f32,
    /// Where the eye was when it was asked for, and last frame.
    from: Option<Shot>,
    last: Option<Shot>,
}

impl Backdrop {
    pub(super) fn of(bsp: &Bsp) -> Backdrop {
        Backdrop {
            cameras: bsp.cameras(),
            view: "",
            since: 0.0,
            from: None,
            last: None,
        }
    }

    /// The view called `view` at `now` seconds; `title` where the map has none of that
    /// name, nothing where it has neither.
    pub(super) fn shot(&mut self, view: &'static str, now: f32) -> Option<Shot> {
        let named = |name: &str| self.cameras.iter().find(|c| c.name == name);
        let there = Shot::of(named(view).or_else(|| named("title"))?, now);
        if self.view != view {
            (self.view, self.since, self.from) = (view, now, self.last);
        }
        let k = ((now - self.since) / TRAVEL_S).clamp(0.0, 1.0);
        let shot = match self.from {
            Some(from) if k < 1.0 => from.towards(there, k * k * (3.0 - 2.0 * k)),
            _ => there,
        };
        self.last = Some(shot);
        Some(shot)
    }
}

impl App {
    /// The frame's camera behind the screens, with the map's fires burning.
    pub(super) fn backdrop_frame(&mut self) -> (Vec3, f32, f32) {
        self.scene.entities.clear();
        self.scene.bodies.clear();
        let now = self.clock.started.elapsed().as_secs_f32();
        let view = match &self.screens.front {
            Some(front) => front.screen.view(),
            None => "title",
        };
        let shot = self.backdrop.shot(view, now).unwrap_or_else(|| Shot {
            eye: self.sim.eye(),
            // (The zone's own map, loaded and its body not here yet: held still.)
            yaw: if self.online.is_some() {
                self.sim.yaw
            } else {
                (self.view.bench_yaw0 + BACKDROP_DEG_PER_S * now).rem_euclid(360.0)
            },
            pitch: 0.0,
            zoom: 1.0,
        });
        self.view.zoom = shot.zoom;
        self.fires(shot.eye);
        (shot.eye, shot.yaw, shot.pitch)
    }

    /// A zone was left: the screens stand in front of the title scene again, where they
    /// did when the client started.
    pub(super) fn back_to_title(&mut self) {
        if !self.opts.title_scene {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = self.opts.maps_dir.join(format!("{TITLE_MAP}.bsp"));
            match std::fs::read(&path).map(|bytes| fnv1a64(&bytes)) {
                Ok(hash) => match Bsp::load(&path) {
                    Ok(bsp) => self.world.pending_map = Some((bsp, hash)),
                    Err(e) => log::warn!("{}: {e}", path.display()),
                },
                Err(e) => log::warn!("{}: {e}", path.display()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let (slot, assets) = (self.web.pending_title.clone(), self.opts.assets.clone());
            wasm_bindgen_futures::spawn_local(async move {
                match fetch_map(&assets, TITLE_MAP, None).await {
                    Ok(map) => *slot.borrow_mut() = Some(map),
                    Err(e) => log::warn!("the title scene: {e}"),
                }
            });
        }
    }

    /// The title scene, fetched again, takes the left zone's place; not while another zone
    /// is being joined or played.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn title_arrived(&mut self) {
        let arrived = self.web.pending_title.borrow_mut().take();
        if self.online.is_none() && self.screens.front_up && arrived.is_some() {
            self.world.pending_map = arrived;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(name: &str, at: [f32; 3], yaw: f32, drift: Option<([f32; 3], f32)>) -> Camera {
        Camera {
            name: name.into(),
            origin: at.into(),
            yaw,
            pitch: 0.0,
            zoom: 1.5,
            drift: drift.map(|(to, secs)| (to.into(), secs)),
        }
    }

    fn backdrop(cameras: Vec<Camera>) -> Backdrop {
        Backdrop {
            cameras,
            view: "",
            since: 0.0,
            from: None,
            last: None,
        }
    }

    #[test]
    fn the_title_eases_there_and_back_and_never_jumps() {
        let road = camera("title", [0.0; 3], 90.0, Some(([0.0, 400.0, 10.0], 40.0)));
        let mut b = backdrop(vec![road]);
        assert_eq!(b.shot("title", 0.0).unwrap().eye, Vec3::ZERO);
        let there = b.shot("title", 40.0).unwrap().eye;
        assert!((there - Vec3::new(0.0, 400.0, 10.0)).length() < 0.01);
        assert!(b.shot("title", 80.0).unwrap().eye.length() < 0.01);
        // At 60 frames a second no frame moves the eye by more than the drift's top speed.
        let mut last = b.shot("title", 0.0).unwrap().eye;
        for i in 1..6000 {
            let eye = b.shot("title", i as f32 / 60.0).unwrap().eye;
            assert!((eye - last).length() < 0.3, "frame {i}");
            last = eye;
        }
    }

    #[test]
    fn another_screen_travels_to_its_camera_the_short_way_round() {
        let mut b = backdrop(vec![
            camera("title", [0.0; 3], 350.0, None),
            camera("creation", [100.0, 0.0, 0.0], 20.0, None),
        ]);
        let title = b.shot("title", 5.0).unwrap();
        assert_eq!(b.shot("creation", 5.0).unwrap(), title, "no cut");
        let half = b.shot("creation", 5.0 + TRAVEL_S * 0.5).unwrap();
        assert!((half.eye.x - 50.0).abs() < 0.1);
        assert!(half.yaw < 6.0 || half.yaw > 354.0, "{}", half.yaw);
        let there = b.shot("creation", 5.0 + TRAVEL_S).unwrap();
        assert_eq!((there.eye.x, there.yaw), (100.0, 20.0));
    }

    #[test]
    fn a_map_without_the_view_shows_its_title_and_one_without_cameras_none() {
        let mut b = backdrop(vec![camera("title", [7.0; 3], 0.0, None)]);
        assert_eq!(b.shot("creation", 1.0).unwrap().eye, Vec3::splat(7.0));
        assert_eq!(backdrop(Vec::new()).shot("title", 1.0), None);
    }

    /// The seam for whoever stands a body on the stage (CH-06): 72 units on `gm_stage
    /// creation` stand, through each screen's camera, where that screen draws its
    /// paperdoll (`front`'s rectangles): (the camera, the feet across and down the frame,
    /// the body's height), in fractions of the frame.
    #[test]
    fn a_body_on_the_stage_stands_where_each_screen_draws_it() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/maps/built/title.bsp"
        );
        let bsp = Bsp::load(std::path::Path::new(path)).expect("title.bsp is built");
        let stage = bsp.stage("creation").expect("the stage");
        for (view, across, down, tall) in [
            ("creation", 0.50, 0.73, 0.67),
            ("creation_style", 0.50, 0.85, 0.40),
            ("creation_name", 0.29, 0.88, 0.82),
        ] {
            let shot = Backdrop::of(&bsp).shot(view, 0.0).expect(view);
            let vp = crate::render::view_proj_zoomed(
                shot.eye,
                shot.yaw,
                shot.pitch,
                16.0 / 9.0,
                shot.zoom,
            );
            let at = |z: f32| {
                let p = vp.project_point3(stage.origin + Vec3::Z * z);
                (0.5 + p.x * 0.5, 0.5 - p.y * 0.5)
            };
            let (feet, head) = (at(0.0), at(72.0));
            assert!((feet.0 - across).abs() < 0.02, "{view}: across {}", feet.0);
            assert!((feet.1 - down).abs() < 0.03, "{view}: down {}", feet.1);
            assert!(
                (feet.1 - head.1 - tall).abs() < 0.04,
                "{view}: {feet:?} {head:?}"
            );
            // Three quarters: the front is turned towards the eye.
            let (sin, cos) = stage.yaw.to_radians().sin_cos();
            let to_eye = (shot.eye - stage.origin).truncate().normalize();
            assert!(to_eye.dot(glam::Vec2::new(cos, sin)) > 0.8);
        }
    }
}
