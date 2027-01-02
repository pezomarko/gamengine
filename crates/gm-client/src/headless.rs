//! Offscreen rendering for CI and benchmarks: no window, same renderer, optional PPM screenshot.

use std::time::{Duration, Instant};

use gm_bsp::Bsp;
use gm_core::movement::MoveInput;

use crate::app::Sim;
use crate::avatars::Avatars;
use crate::render::{EntityDraw, Gpu, Renderer, view_proj};
use crate::stats::{FrameStats, Parts, print_bench, print_bench_avatars, process_cpu_ms};
use crate::world;
use crate::{Error, Options};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// How long the crowd's models may take to load before the frames are counted anyway.
const WARM_UP: Duration = Duration::from_secs(60);

pub fn run(opts: &Options) -> Result<(), Error> {
    // A replay names its own map.
    let mut opts_with_map;
    let mut playback = None;
    let opts = if opts.replay.is_some() {
        opts_with_map = clone_for_replay(opts);
        playback = crate::app::open_replay(&mut opts_with_map)?;
        &opts_with_map
    } else {
        opts
    };
    crate::marks::mark("start");
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let gpu = Gpu::new(&instance, None, opts.software, opts.texture_format)?;
    // A land in place of a map (WORLD.md 8): as far as this adapter draws it, about the
    // start, and a map of nothing where the rest of the client expects a map.
    let mut land = match &opts.land {
        Some(dir) => {
            let cpu = gpu.info.device_type == wgpu::DeviceType::Cpu;
            Some(crate::land::Land::open_for(dir, opts, cpu)?)
        }
        None => None,
    };
    crate::marks::mark("land");
    let mut bsp = match &land {
        Some(land) => land.bare_map(),
        None => Bsp::load(&opts.map).map_err(|e| format!("loading {}: {e}", opts.map.display()))?,
    };
    let palette = world::load_palette(&opts.palette);
    crate::art::set_root(&crate::install_root().join(&opts.assets));
    let mesh = world::build(&bsp, &palette);
    let faces_total = mesh
        .face_ranges
        .iter()
        .filter(|r| r.index_count > 0)
        .count();

    let (w, h) = (opts.width.max(1), opts.height.max(1));
    let mut renderer = Renderer::new(&gpu, FORMAT, &mesh, (w, h));
    if let Some(land) = &mut land {
        renderer.set_land(&gpu, FORMAT, land, &palette, opts.land_cell);
    }
    crate::marks::mark("land_gpu");
    let bundle = crate::install_root()
        .join(&opts.assets)
        .join(crate::content::DIR);
    if !opts.no_scenery {
        renderer
            .scenery
            .set_map(&gpu, &bsp, &bundle.to_string_lossy());
        // A piece's props stand in its own baked light (WORLD.md 8).
        for piece in land.iter().flat_map(|land| land.world.pieces()) {
            let came = crate::land::stand(&mut bsp, piece);
            renderer.scenery.stand_piece(&gpu, &bsp, &came, piece);
        }
    }
    let ground = land
        .as_ref()
        .map(|l| &l.world as &dyn gm_core::trace::CollisionWorld);
    let mut avatars = Avatars::new(&gpu, &mut renderer.characters, opts, &bsp, ground, None)?;
    // A body on land is lit by the sun and the dome, as the windowed client lights it.
    avatars.land_light = land.as_ref().map(|land| land.body_light());
    let mut content = crate::content::Content::load(&crate::install_root().join(&opts.assets));
    content.prefer(gpu.wanted);
    // The official avatars of the bundle (CONTENT.md 3.2), worn as the windowed client
    // wears them: what stands in for each frame, and no other (a crowd is of frames).
    for (frame, key, _, stands_in) in content.avatar_entries() {
        if !stands_in {
            continue;
        }
        let slot = content.avatar_by_key(&key, &gpu, &mut renderer.characters, &mut avatars);
        avatars.set_official(frame, slot);
    }
    // `--prop KEY` and `--off KEY` (CONTENT.md 9): the crowd armed from the bundle, as the
    // windowed client arms it, so a screenshot shows a prop in each hand.
    if opts.prop.is_some()
        || opts.off.is_some()
        || !opts.crowd_props.is_empty()
        || !opts.crowd_offs.is_empty()
    {
        let mut slot_of = |key: &Option<String>| {
            let key = key.as_ref()?;
            let slot = content.prop(key, |model| {
                Some(renderer.characters.add_model(&gpu, model))
            });
            if slot.is_none() {
                log::warn!("--prop/--off {key}: the bundle has no such prop");
            }
            if let Some(slot) = slot {
                avatars.prop_keys.insert(slot, key.clone());
                if content.is_shield(key) {
                    avatars.flat.insert(slot);
                }
            }
            slot
        };
        avatars.crowd_prop = slot_of(&opts.prop);
        avatars.crowd_off = slot_of(&opts.off);
        // `--crowd-props`, `--crowd-offs`: a member's own, an empty entry nothing.
        let mut each = |keys: &[String]| -> Vec<Option<Option<usize>>> {
            keys.iter()
                .map(|k| {
                    Some(if k.is_empty() {
                        None
                    } else {
                        slot_of(&Some(k.clone()))
                    })
                })
                .collect()
        };
        avatars.crowd_props = each(&opts.crowd_props);
        avatars.crowd_offs = each(&opts.crowd_offs);
    }
    // `--worn KEY[,KEY...]`: the crowd's strikers wear the overlays (LOOK.md 6.6,
    // EQUIPMENT.md 5.2).
    if let Some(keys) = &opts.worn {
        for key in keys.split(',').map(str::trim).filter(|k| !k.is_empty()) {
            // A patch armour (LOOK.md 6.6): the patch for the official striker, laid into
            // its atlas when the crowd's strikers are drawn.
            if content.is_patch(key) {
                let id = content.patch(key, None, 1, |p| Some(avatars.add_patch(p.clone())));
                match id {
                    Some(id) => avatars.crowd_patches.push(id),
                    None => {
                        log::warn!("--worn {key}: the bundle has no such patch for the striker")
                    }
                }
                continue;
            }
            let slot = content.overlay(key, None, 1, |model| {
                Some(renderer.characters.add_model(&gpu, model))
            });
            match slot {
                Some(s) => avatars.crowd_worn.push((s, content.covers(key))),
                None => log::warn!("--worn {key}: the bundle has no such overlay for the striker"),
            }
        }
    }
    // `--sheathed`: the crowd's props on their backs (LOOK.md 6.7).
    avatars.crowd_sheathed = opts.sheathed;
    // The clips of the shared animation set (MODELS.md 9.1), as the windowed client plays
    // them; `--no-clips` leaves the procedural poses.
    if !opts.no_clips {
        avatars.clips = content.take_clips();
    }
    let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("offscreen"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    // `--scene KEY`: a row of the scene table as a film (docs/SCENES.md 8.1).
    if opts.scene.is_some() {
        let set = crate::scene::bench::Set {
            gpu: &gpu,
            bsp: &bsp,
            renderer: &mut renderer,
            avatars: &mut avatars,
            content: &mut content,
            target: &target,
            view: &view,
            size: (w, h),
        };
        return crate::scene::bench::film(opts, set);
    }

    // The map's fires, drawn every frame as the windowed client draws them (LOOK.md 13.16).
    let fire_beds = crate::fx::fire::beds_of(&bsp);
    // Let the player settle on the floor, then sweep the camera like the windowed bench does.
    let mut sim = Sim::at(&bsp, opts.start);
    if let Some(land) = &land {
        sim.curr.origin = land.free_start(sim.curr.origin);
        sim.prev = sim.curr;
    }
    let idle = MoveInput {
        yaw: sim.yaw,
        ..Default::default()
    };
    match &land {
        Some(land) => {
            // A view's start may stand anywhere over the land (a height read off a map):
            // the body falls until it stands, a quarter of a second a step as `advance`
            // takes them, for as long as a fall from the highest mountain lasts.
            for _ in 0..64 {
                sim.advance(&land.world, &idle, 2.0);
                if sim.curr.on_ground {
                    break;
                }
            }
            0
        }
        None => sim.advance(&bsp, &idle, 2.0),
    };
    // `--pieces FILE`: loose models stood and pictured one after another, and nothing else.
    if let Some(book) = &opts.pieces {
        let mut studio = crate::pieces::Studio {
            gpu: &gpu,
            renderer: &mut renderer,
            avatars: &mut avatars,
            bsp: &bsp,
            content: &mut content,
            target: &target,
            at: (sim.feet(), sim.yaw),
        };
        return crate::pieces::run(opts, book, &mut studio);
    }
    // `--walk FILE`: the body walks the file's places at a run (WORLD.md 8).
    if let (Some(file), Some(land)) = (&opts.walk, &mut land) {
        let walk = Walk::read(file)?;
        let set = WalkSet {
            gpu: &gpu,
            renderer: &mut renderer,
            avatars: &mut avatars,
            target: &target,
            view: &view,
            size: (w, h),
        };
        return walk.run(set, land, &mut sim);
    }
    let yaw0 = sim.yaw;
    let frames = opts.bench_frames.unwrap_or(120);
    let dt = 1.0 / 60.0;
    let mut stats = FrameStats::new();
    let mut parts = Parts::default();
    let mut process_ms_before = 0.0;
    let mut leaf = None;
    let mut boxes: Vec<EntityDraw> = Vec::new();
    // `--stalls N`: stalls open on the market's first tiles, as a zone would tell them.
    let stalls: Vec<gm_net::control::StallEntry> = match bsp.stall_grids().first() {
        Some(g) => (0..opts.stalls as i32)
            .filter_map(|i| g.centre(g.base_x + i % g.cols, g.base_y + i / g.cols))
            .enumerate()
            .map(|(i, at)| gm_net::control::StallEntry {
                id: i as i64 + 1,
                pos: at.into(),
                yaw: g.yaw,
                owner: String::new(),
                frame: 0,
                model: None,
                body: None,
                look: gm_net::control::Look::EMPTY,
            })
            .collect(),
        None => Vec::new(),
    };
    let warm_up = Instant::now();
    let mut counted = 0;
    while counted < frames {
        let frame_start = Instant::now();
        // The scene's clock is the counted frames': a screenshot after N frames is of the
        // same moment however long the crowd's models took to load.
        let time = (counted + 1) as f32 * dt;
        if avatars.crowd_len() > 0 {
            sim.yaw = yaw0 + 22.0 * (time * 0.7).sin();
        } else {
            sim.yaw += 20.0 * dt;
        }
        // The land about the body (WORLD.md 8, the land held by the eye).
        if let (Some(land), Some(drawn)) = (&mut land, &mut renderer.land) {
            let mut shown = crate::land::OnGpu { drawn, gpu: &gpu };
            land.tend(&mut shown, sim.origin(), dt);
        }
        let mut eye = sim.eye();
        let mut bodies: Vec<crate::avatars::Body> = Vec::new();
        boxes.clear();
        // A replay: the scene of its next moment, from the followed body's eyes or from
        // behind it.
        let mut replay_camera = None;
        if let Some(p) = &mut playback {
            p.advance(dt);
            let (at, yaw, pitch) = p.scene(opts.third_person, &mut bodies, &mut boxes);
            eye = at;
            replay_camera = Some(if opts.third_person {
                let lens = crate::render::near_half(w as f32 / h as f32);
                let seat = crate::app::seat_of_eye(at, yaw, pitch, lens);
                (crate::camera::Rig::still(&bsp, &seat).eye, yaw, pitch)
            } else {
                (at, yaw, pitch)
            });
        }
        let (camera, cam_yaw, cam_pitch) = if let Some(cam) = replay_camera {
            cam
        } else {
            (eye, sim.yaw, sim.pitch)
        };
        let l = bsp.leaf_for_point(eye);
        if leaf != Some(l) {
            leaf = Some(l);
            if l == 0 {
                renderer.set_visible_faces(&gpu, None);
            } else {
                renderer.set_visible_faces(&gpu, Some(&bsp.visible_faces(l)));
            }
        }
        avatars.begin_frame();
        for body in &bodies {
            avatars.push(body, dt, &bsp, &renderer.characters, &mut boxes);
        }
        let n = counted as u64;
        avatars.push_crowd(time, n, dt, camera, &bsp, &renderer.characters, &mut boxes);
        // A stall is the pack's model where the adapter draws it, else its boxes.
        renderer.scenery.extras.clear();
        for stall in &stalls {
            let stand = crate::avatars::stall_stand(stall);
            let scenery = &mut renderer.scenery;
            let model = !opts.stall_boxes;
            if model && scenery.shows(stand.model, stand.at, stand.scale, camera) {
                scenery.extras.push(stand);
            } else {
                crate::avatars::stall_boxes(stall, &mut boxes);
            }
        }
        // The bodies' shadows on the ground (LOOK.md 14), as the windowed frame lays them.
        let ground: &dyn gm_core::trace::CollisionWorld = match &land {
            Some(land) => &land.world,
            None => &bsp,
        };
        crate::fx::blobs(ground, &avatars.shadows, camera, &mut renderer.fx);
        // The crowd's fight over them (`--crowd-fx`), and what the effects come to (LOOK.md 13.6).
        avatars.effects_made(n, &mut renderer.fx);
        crate::fx::fire::fires(&mut renderer.fx, &fire_beds, time, camera);
        // A still picture is in its room's air at once (LOOK.md 14.7).
        renderer.air_at(camera, f32::INFINITY);
        let vp = view_proj(camera, cam_yaw, cam_pitch, w as f32 / h as f32);
        renderer.hud.begin((w, h));
        if let Some(p) = &playback {
            p.hud(&mut renderer.hud);
        }
        renderer.render(&gpu, &view, vp, &boxes, &avatars.draws);
        avatars.end_frame(&gpu, &mut renderer.characters, &mut content);
        let submitted = Instant::now();
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| format!("poll: {e}"))?;
        let done = Instant::now();
        // Frames count once every model the crowd wears is on the GPU.
        let loading = avatars.cache.as_ref().is_some_and(|c| c.pending() > 0);
        if loading && warm_up.elapsed() < WARM_UP {
            std::thread::sleep(Duration::from_millis(2));
            continue;
        }
        crate::marks::mark("first_frame");
        stats.frame();
        // (The first counted frame only starts the clock of `stats`: its parts are left
        // out too, so the two lines are of the same frames.)
        if counted > 0 {
            parts.frame(frame_start, submitted, done);
        } else {
            process_ms_before = process_cpu_ms();
        }
        counted += 1;
    }

    if let Some(path) = &opts.screenshot {
        write_ppm(&gpu, &target, w, h, path)?;
        log::info!("screenshot written to {}", path.display());
    }
    let report = stats.report();
    print_bench(
        &report,
        &gpu.info,
        "headless",
        renderer.faces_drawn,
        faces_total,
        renderer.draw_calls,
    );
    if let Some(line) = parts.line(process_cpu_ms() - process_ms_before) {
        println!("{line}");
    }
    crate::stats::print_bench_scenery(&renderer);
    print_bench_avatars(&report, &avatars, &renderer);
    if let (Some(land), Some(drawn)) = (&land, &renderer.land) {
        println!("{}", land.bench_line(drawn));
        let at = sim.origin();
        println!(
            "bench: body at={:.1},{:.1},{:.1} on_ground={}",
            at.x, at.y, at.z, sim.curr.on_ground as u8
        );
        println!("bench: marks={}", crate::marks::line());
    }
    Ok(())
}

/// The options with their own `map`, for a replay to point at its map.
fn clone_for_replay(o: &Options) -> Options {
    Options {
        map: o.map.clone(),
        palette: o.palette.clone(),
        maps_dir: o.maps_dir.clone(),
        replay: o.replay.clone(),
        follow: o.follow.clone(),
        from: o.from,
        third_person: o.third_person,
        bench_frames: o.bench_frames,
        headless: o.headless,
        software: o.software,
        no_scenery: o.no_scenery,
        stalls: o.stalls,
        stall_boxes: o.stall_boxes,
        width: o.width,
        height: o.height,
        screenshot: o.screenshot.clone(),
        cache_dir: o.cache_dir.clone(),
        cache_mb: o.cache_mb,
        vram_mb: o.vram_mb,
        ..Options::default()
    }
}

fn write_ppm(
    gpu: &Gpu,
    texture: &wgpu::Texture,
    w: u32,
    h: u32,
    path: &std::path::Path,
) -> Result<(), Error> {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let bytes_per_row = (w * 4).div_ceil(align) * align;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("screenshot"),
        size: (bytes_per_row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("screenshot"),
        });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |r| {
        let _ = tx.send(r);
    });
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| format!("poll: {e}"))?;
    rx.recv()??;
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    {
        let data = buffer
            .get_mapped_range(..)
            .map_err(|e| format!("map range: {e}"))?;
        for y in 0..h {
            let row = &data[(y * bytes_per_row) as usize..(y * bytes_per_row + w * 4) as usize];
            for px in row.chunks(4) {
                out.extend_from_slice(&px[..3]);
            }
        }
    }
    buffer.unmap();
    std::fs::write(path, out)?;
    Ok(())
}

/// What a walk draws with (`--walk`).
struct WalkSet<'a> {
    gpu: &'a Gpu,
    renderer: &'a mut Renderer,
    avatars: &'a mut Avatars,
    target: &'a wgpu::Texture,
    view: &'a wgpu::TextureView,
    size: (u32, u32),
}

/// A line of a walk's file: a place to walk to (`X Y`, units), or a picture taken where
/// the body stands, looking at a yaw and a pitch in degrees (`shot FILE YAW [PITCH]`, the
/// file beside the walk's own). A line `frames FILE` asks for every frame's time to be
/// written there at the walk's end (`Walk::frames`).
#[derive(Clone, Debug, PartialEq)]
enum Leg {
    To([f32; 2]),
    Shot(std::path::PathBuf, f32, f32),
}

/// A walk over a land, headless: its places in order (`--walk FILE`), and where its frames'
/// times go: a line a frame, `SECONDS MS X Y` (the walk's clock at the frame's start, the
/// frame's own work, where the eye stood), for a measure of the frames by a line the walk
/// crosses (docs/WORLD.md 11, "The world walk": the longest frame within 2 s of a border).
#[derive(Debug, PartialEq)]
struct Walk {
    legs: Vec<Leg>,
    frames: Option<std::path::PathBuf>,
}

/// How near a place the body comes before the walk goes on to the next, units.
const WALK_NEAR: f32 = 64.0;
/// How long the body may take to reach a place before the walk says it was stuck there
/// and goes on to the next, seconds.
const WALK_STUCK: f32 = 30.0;

impl Walk {
    fn read(file: &std::path::Path) -> Result<Walk, Error> {
        let text =
            std::fs::read_to_string(file).map_err(|e| format!("--walk {}: {e}", file.display()))?;
        let dir = file.parent().unwrap_or(std::path::Path::new("."));
        Walk::parse(&text, dir).map_err(|e| format!("--walk {}: {e}", file.display()).into())
    }

    fn parse(text: &str, dir: &std::path::Path) -> Result<Walk, String> {
        let (mut legs, mut frames) = (Vec::new(), None);
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |w: &str| {
                w.parse::<f32>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or(format!("line {}: {w} is not a number", n + 1))
            };
            if let ["frames", file] = words.as_slice() {
                frames = Some(dir.join(file));
                continue;
            }
            legs.push(match words.as_slice() {
                ["shot", file, yaw] => Leg::Shot(dir.join(file), number(yaw)?, 0.0),
                ["shot", file, yaw, pitch] => {
                    Leg::Shot(dir.join(file), number(yaw)?, number(pitch)?)
                }
                [x, y] => Leg::To([number(x)?, number(y)?]),
                _ => {
                    return Err(format!(
                        "line {}: a place is X Y, a picture shot FILE YAW [PITCH], the frames' times frames FILE",
                        n + 1
                    ));
                }
            });
        }
        if legs.is_empty() {
            return Err("it names no place".into());
        }
        Ok(Walk { legs, frames })
    }

    /// The walk, a frame a sixtieth of a second, the body running at each place in turn;
    /// at its end a line of what it took: its frames' times (the frame's own work, from
    /// its beginning to the GPU's end, the pacing's sleep left out), the longest of them
    /// and where, and the process's peak memory.
    fn run(
        &self,
        set: WalkSet<'_>,
        land: &mut crate::land::Land,
        sim: &mut Sim,
    ) -> Result<(), Error> {
        let WalkSet {
            gpu,
            renderer,
            avatars,
            target,
            view,
            size: (w, h),
        } = set;
        let dt = 1.0 / 60.0;
        let mut times: Vec<(f32, [f32; 2])> = Vec::new();
        let mut clock: Vec<f32> = Vec::new();
        let (mut stuck, mut distance, mut shots) = (0usize, 0f64, 0usize);
        let began = Instant::now();
        for leg in &self.legs {
            let goal = match leg {
                Leg::To(goal) => *goal,
                Leg::Shot(file, yaw, pitch) => {
                    let eye = sim.eye();
                    renderer.air_at(eye, f32::INFINITY);
                    let vp = view_proj(eye, *yaw, *pitch, w as f32 / h as f32);
                    renderer.hud.begin((w, h));
                    avatars.begin_frame();
                    renderer.render(gpu, view, vp, &[], &avatars.draws);
                    write_ppm(gpu, target, w, h, file)?;
                    shots += 1;
                    println!(
                        "bench: walk shot {} at={:.0},{:.0},{:.0} yaw={yaw}",
                        file.display(),
                        eye.x,
                        eye.y,
                        eye.z
                    );
                    continue;
                }
            };
            let mut spent = 0.0;
            loop {
                let at = sim.origin();
                let to = glam::Vec2::new(goal[0] - at.x, goal[1] - at.y);
                if to.length() <= WALK_NEAR {
                    break;
                }
                if spent > WALK_STUCK {
                    stuck += 1;
                    log::warn!("walk: stuck at {at:.0} short of {goal:?}");
                    break;
                }
                let frame_start = Instant::now();
                clock.push(frame_start.duration_since(began).as_secs_f32());
                if let Some(drawn) = &mut renderer.land {
                    let mut shown = crate::land::OnGpu { drawn, gpu };
                    land.tend(&mut shown, at, dt);
                }
                sim.yaw = to.y.atan2(to.x).to_degrees();
                let input = MoveInput {
                    yaw: sim.yaw,
                    forward: 1.0,
                    ..Default::default()
                };
                let before = sim.origin();
                sim.advance(&land.world, &input, dt);
                distance += (sim.origin() - before).truncate().length() as f64;
                let eye = sim.eye();
                renderer.air_at(eye, dt);
                let vp = view_proj(eye, sim.yaw, sim.pitch, w as f32 / h as f32);
                renderer.hud.begin((w, h));
                avatars.begin_frame();
                renderer.render(gpu, view, vp, &[], &avatars.draws);
                gpu.device
                    .poll(wgpu::PollType::wait_indefinitely())
                    .map_err(|e| format!("poll: {e}"))?;
                let took = frame_start.elapsed();
                times.push((took.as_secs_f32() * 1000.0, [eye.x, eye.y]));
                spent += dt;
                if let Some(rest) = Duration::from_secs_f32(dt).checked_sub(took) {
                    std::thread::sleep(rest);
                }
            }
        }
        let mut sorted: Vec<f32> = times.iter().map(|t| t.0).collect();
        sorted.sort_by(f32::total_cmp);
        let at = |q: f64| {
            sorted
                .get(((sorted.len() as f64 - 1.0) * q).round() as usize)
                .copied()
                .unwrap_or(0.0)
        };
        let over = |ms: f32| sorted.iter().filter(|&&t| t > ms).count();
        let (_, peak) = crate::stats::rss_bytes();
        let end = sim.origin();
        println!(
            "bench: walk frames={} seconds={:.1} distance={:.0} median_ms={:.2} p99_ms={:.2} longest_ms={:.1} over_33ms={} over_50ms={} stuck={stuck} shots={shots} peak_rss_mb={:.1} end={:.0},{:.0},{:.0} adapter=\"{}\"",
            times.len(),
            began.elapsed().as_secs_f32(),
            distance,
            at(0.5),
            at(0.99),
            at(1.0),
            over(33.3),
            over(50.0),
            peak as f64 / 1_048_576.0,
            end.x,
            end.y,
            end.z,
            gpu.info.name
        );
        if let Some(drawn) = &renderer.land {
            println!("{}", land.bench_line(drawn));
        }
        if let Some(file) = &self.frames {
            let lines: String = clock
                .iter()
                .zip(&times)
                .map(|(t, (ms, at))| format!("{t:.4} {ms:.3} {:.0} {:.0}\n", at[0], at[1]))
                .collect();
            std::fs::write(file, lines).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        let mut longest: Vec<&(f32, [f32; 2])> = times.iter().collect();
        longest.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (k, (ms, at)) in longest.iter().take(8).enumerate() {
            println!(
                "bench: walk longest {k} {ms:.1} ms at {:.0},{:.0}",
                at[0], at[1]
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod walk_tests {
    use super::*;

    #[test]
    fn a_walks_file_names_places_and_pictures_and_refuses_anything_else() {
        let dir = std::path::Path::new("/w");
        let walk = Walk::parse(
            "# the pass\n50080 92960\nshot a.ppm 180 -5 # back\n\nframes t.txt\n0 288\n",
            dir,
        )
        .unwrap();
        assert_eq!(walk.frames, Some(dir.join("t.txt")));
        assert_eq!(
            walk.legs,
            vec![
                Leg::To([50080.0, 92960.0]),
                Leg::Shot(dir.join("a.ppm"), 180.0, -5.0),
                Leg::To([0.0, 288.0]),
            ]
        );
        for bad in [
            "",
            "# nothing",
            "1",
            "1 2 3",
            "shot a.ppm",
            "x 2",
            "1 inf",
            "frames t.txt",
        ] {
            assert!(Walk::parse(bad, dir).is_err(), "{bad:?}");
        }
    }
}
