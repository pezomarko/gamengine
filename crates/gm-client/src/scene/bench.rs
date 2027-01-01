//! The bench (docs/SCENES.md 8.1): any row of the scene table played offline, in any map,
//! with stand-ins for its cast, as a film. The clock is stepped, never read: the same
//! frames on every machine and on every run. The cast is seated by the functions of
//! `gm_core::scene` the zone's runner uses and drawn by the player a watcher's client
//! runs; what the bench is not is the zone (who is held, what a scene gives, how it ends
//! under danger: the runner's tests and the live film).
//!
//! `gm-client --offline --headless --map M --scene KEY --scene-pack FILE --film DIR ...`,
//! through `scripts/dev/scene.sh`.

use std::path::{Path, PathBuf};

use glam::Vec3;
use gm_bsp::Bsp;
use gm_core::fixture::{FixtureIs, FixtureKind, Fixtures, Motion, chest};
use gm_core::scene::{BeatKind, FLOOR, Frame, NO_MARK, Part, SceneDef, Seat, Start, seating};
use gm_core::sim::anim;
use gm_core::trace::{CollisionWorld, Hull};

use super::{Playing, draw};
use crate::avatars::{Avatars, Body};
use crate::render::{EntityDraw, Gpu, Renderer, view_proj_zoomed};
use crate::ui::{Ui, UiInput, UiState};
use crate::{Error, Options};

/// What the bench was asked for (`--scene KEY` and what goes with it).
#[derive(Clone, Debug)]
pub struct Ask {
    /// The row's key.
    pub key: String,
    /// The rows, as `gm-tools scene-pack` wrote them.
    pub pack: PathBuf,
    /// The anchor: `fixture:KEY` (a `gm_fixture` of the map: its place, its front, its
    /// scale and the set of marks it names), `altar` (the map's first altar: its stone,
    /// fronting where one stands at it), `area:KEY[:YAW]` (the middle of a room of the
    /// map), `X,Y,Z,YAW` (a place on the floor and its front). Without it: the altar for
    /// a row about a post.
    pub at: Option<String>,
    /// The players in the cast, and the companions of each.
    pub cast: u32,
    pub squads: u32,
    /// A named set of the row's marks.
    pub set: String,
    /// The watcher's own camera, where a shot leaves him to it: first person, or behind
    /// his body.
    pub first_person: bool,
    /// The watcher's hands are fingers: the way out is the button a phone draws, and the
    /// interface is at a phone's scale.
    pub touch: bool,
    /// He leaves the watching so many seconds after the call.
    pub leave: Option<f32>,
    /// What the starter hands the scene: its words, its model, the opener's element, and
    /// the colour of an `ink = "given"`. Words, model and colour that are not said are
    /// what a zone hands a scene at this fixture (`handed`).
    pub words: Vec<String>,
    pub thing: String,
    pub ink: u8,
    pub given: Option<[f32; 3]>,
    /// Where the anchor's model has its named points (`keyhole`, `inside`), in the
    /// anchor's frame: what a fixture of the map will say itself.
    pub points: Vec<(String, [f32; 3])>,
    /// Where the frames go, how far apart the sheet's are in seconds, and how many a
    /// second the film has (0: no film).
    pub film: PathBuf,
    pub step: f32,
    pub fps: u32,
}

impl Default for Ask {
    fn default() -> Ask {
        Ask {
            key: String::new(),
            pack: PathBuf::new(),
            at: None,
            cast: 1,
            squads: 0,
            set: String::new(),
            first_person: false,
            touch: false,
            leave: None,
            words: Vec::new(),
            thing: String::new(),
            ink: 255,
            given: None,
            points: Vec::new(),
            film: PathBuf::from("film"),
            step: 0.25,
            fps: 30,
        }
    }
}

impl Ask {
    /// One of the bench's flags, with its value.
    pub fn flag(&mut self, flag: &str, v: &str) -> Result<(), String> {
        let number = |v: &str| v.parse::<f32>().map_err(|e| format!("{flag} {v}: {e}"));
        let whole = |v: &str| v.parse::<u32>().map_err(|e| format!("{flag} {v}: {e}"));
        match flag {
            "--scene" => self.key = v.to_string(),
            "--scene-pack" => self.pack = PathBuf::from(v),
            "--scene-at" => self.at = Some(v.to_string()),
            "--scene-cast" => self.cast = whole(v)?,
            "--scene-squads" => self.squads = whole(v)?,
            "--scene-set" => self.set = v.to_string(),
            "--scene-style" => self.first_person = v == "fp",
            "--scene-hands" => self.touch = v == "touch",
            "--scene-leave" => self.leave = Some(number(v)?),
            "--scene-words" => self.words = v.split('|').map(str::to_string).collect(),
            "--scene-thing" => self.thing = v.to_string(),
            "--scene-ink" => self.ink = whole(v)? as u8,
            "--scene-given" => {
                let c: Vec<f32> = v.split(',').filter_map(|c| c.trim().parse().ok()).collect();
                let [r, g, b] = c[..] else {
                    return Err(format!("{flag} {v}: a colour is R,G,B"));
                };
                self.given = Some([r, g, b]);
            }
            "--scene-points" => {
                for point in v.split(';').filter(|p| !p.is_empty()) {
                    let (name, at) = point.split_once('=').unwrap_or((point, ""));
                    let n: Vec<f32> = at
                        .split(',')
                        .filter_map(|c| c.trim().parse().ok())
                        .collect();
                    let [x, y, z] = n[..] else {
                        return Err(format!("{flag} {point}: NAME=X,Y,Z"));
                    };
                    self.points.push((name.to_string(), [x, y, z]));
                }
            }
            "--film" => self.film = PathBuf::from(v),
            "--film-step" => self.step = number(v)?,
            "--film-fps" => self.fps = whole(v)?,
            other => return Err(format!("unknown argument {other}")),
        }
        Ok(())
    }
}

impl Ask {
    /// The interface's scale: a phone's three dots a pixel under fingers, else by the frame.
    fn scale(&self) -> u8 {
        if self.touch { 3 } else { 0 }
    }
}

/// What the headless run has made by the time a film begins.
pub(crate) struct Set<'a> {
    pub gpu: &'a Gpu,
    pub bsp: &'a Bsp,
    pub renderer: &'a mut Renderer,
    pub avatars: &'a mut Avatars,
    pub content: &'a mut crate::content::Content,
    pub target: &'a wgpu::Texture,
    pub view: &'a wgpu::TextureView,
    pub size: (u32, u32),
}

/// The doors and chests of the map (START.md 5, "Doors") as a zone would have them while the
/// row plays: the one it is about ready for its press, and gone to the state of the row's
/// beats by the scene's clock.
struct Doors {
    kinds: Vec<FixtureKind>,
    all: Fixtures,
    /// The one the scene is about.
    about: Option<usize>,
    lights: Vec<[f32; 3]>,
}

/// The scene's second 0 in the bench's ticks, a tick a millisecond.
const ZERO: f32 = 10_000.0;

impl Doors {
    /// The kinds are beside the pack's rows (`FILE.kinds`, by the same tool); none there: no
    /// fixture is drawn.
    fn of(bsp: &Bsp, pack: &Path, frame: &Frame) -> Doors {
        let kinds = std::fs::read(pack.with_extension("kinds")).ok();
        let kinds: Vec<FixtureKind> = kinds
            .and_then(|b| bitcode::decode(&b).ok())
            .unwrap_or_default();
        let placed = match kinds.is_empty() {
            true => Vec::new(),
            false => gm_bsp::fixtures::placed(&bsp.fixtures(), &kinds),
        };
        let at = |p: &gm_core::fixture::Placed| (p.origin - frame.origin()).length();
        let about = placed.iter().position(|p| at(p) < 2.0);
        let light = |p: &gm_core::fixture::Placed| crate::scenery::light_at(bsp, p.origin);
        let lights = placed.iter().map(light).collect();
        let mut all = Fixtures::new(placed, &kinds);
        if let Some(i) = about.filter(|&i| all.is(i) == Some(FixtureIs::Chest)) {
            all.set(i, chest::READY, Motion::NONE, 0);
        }
        Doors {
            kinds,
            all,
            about,
            lights,
        }
    }

    /// What a zone hands the scene it starts at the fixture this one is about
    /// (`gm-server/src/zone/fixtures.rs`, `scene_at`): the word (a chest's: the name of
    /// the key it holds; a door's: the place beyond it), the model of that key, and the
    /// key's colour. Nothing where the scene is about no fixture of the map.
    fn handed(&self) -> (Option<String>, String, Option<[f32; 3]>) {
        let placed = self.all.placed();
        let Some(about) = self.about.and_then(|i| placed.get(i)) else {
            return (None, String::new(), None);
        };
        let chest = self.kinds.get(about.kind).map(|k| k.is) == Some(FixtureIs::Chest);
        // The door it is about: itself, or the one a chest's key is for.
        let door = match chest {
            true => about.opens.and_then(|d| placed.get(d)),
            false => Some(about),
        };
        let key = door.and_then(|d| self.kinds.get(d.kind));
        let word = door.map(|d| match chest {
            true => gm_words::fixture::key(&d.key).to_string(),
            false => gm_words::fixture::beyond(&d.key).to_string(),
        });
        let model = key.map(|k| k.key_model.clone()).unwrap_or_default();
        (word, model, key.and_then(|k| k.key_ink))
    }

    /// Drawn as they are `t` seconds into `row`.
    fn draw(&self, row: &SceneDef, t: f32, gpu: &Gpu, scenery: &mut crate::scenery::Scenery) {
        let (mut all, tick) = (self.all.clone(), |t: f32| (ZERO + t * 1000.0) as u32);
        for beat in row.beats.iter().filter(|b| b.at <= t) {
            if let (BeatKind::State { state, secs, ease }, Some(i)) = (&beat.kind, self.about)
                && let Some(state) = all.is(i).and_then(|is| is.state(state))
            {
                let motion = Motion {
                    ticks: (secs * 1000.0) as u16,
                    ease: *ease,
                };
                all.set(i, state, motion, tick(beat.at));
            }
        }
        for (i, p) in all.placed().iter().enumerate() {
            let Some(kind) = self.kinds.get(p.kind) else {
                continue;
            };
            let moved = |part| all.part(kind, i, part, tick(t), 0.0);
            crate::fixtures::stand(kind, p, moved, |model, at| {
                scenery.thing(gpu, model, at, self.lights[i]);
            });
        }
    }
}

/// A stand-in of the cast: where it stood before the scene, and its seat in it (on a
/// mark, or `NO_MARK`: it keeps its own place).
struct Member {
    seat: Seat,
    stood: (Vec3, f32),
}

/// The film of a row: the frames of the sheet (`fNNNN.png`, `step` apart, from the call
/// to half a second past the end), then the film's (`film/NNNNN.png`), and the line a
/// gate reads.
pub(crate) fn film(opts: &Options, set: Set<'_>) -> Result<(), Error> {
    let ask = opts.scene.as_ref().expect("a scene to film");
    let bytes = std::fs::read(&ask.pack)
        .map_err(|e| format!("--scene-pack {}: {e}", ask.pack.display()))?;
    let rows: Vec<SceneDef> =
        bitcode::decode(&bytes).map_err(|e| format!("{}: {e}", ask.pack.display()))?;
    let Some(index) = rows.iter().position(|r| r.key == ask.key) else {
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        return Err(format!("--scene {}: the pack has {}", ask.key, keys.join(", ")).into());
    };
    let row = &rows[index];
    let (frame, named) = anchor(set.bsp, row, ask.at.as_deref())?;
    // The set of marks: the one asked for, else the one the anchor's entity names, else
    // the first that seats the players here.
    let named = if ask.set.is_empty() {
        named
    } else {
        ask.set.clone()
    };
    let marks = match named.is_empty() {
        true => set_for(set.bsp, row, &frame),
        false => row.set(&named).0,
    };
    let members = cast_of(set.bsp, row, &frame, (ask, marks));
    let staged = members.iter().filter(|m| m.seat.mark != NO_MARK).count();
    let doors = Doors::of(set.bsp, &ask.pack, &frame);
    let (word, model, colour) = doors.handed();
    let start = Start {
        id: 1,
        row: index as u16,
        set: marks,
        frame,
        cast: members.iter().map(|m| m.seat).collect(),
        words: match ask.words.is_empty() {
            true => word.into_iter().collect(),
            false => ask.words.clone(),
        },
        thing: match ask.thing.is_empty() {
            true => model,
            false => ask.thing.clone(),
        },
        ink: ask.ink,
        given: ask.given.or(colour),
        ..Start::default()
    };
    let flames: Vec<Vec3> = set.bsp.flames().iter().map(|f| f.origin).collect();
    let about = doors.about.and_then(|i| doors.all.placed().get(i));
    let kind = about.and_then(|p| doors.kinds.get(p.kind));
    let point = |name: &str| {
        let own = || Some(crate::fixtures::point(kind?, name)?.to_array());
        point_of(&ask.points, name).or_else(own)
    };
    let mut reel = Reel {
        playing: Playing::new(row, start, &point, &flames),
        doors,
        members,
        ask,
        set,
        ui: UiState::default(),
        cues: 0,
        frames: 0,
    };
    // The interface's atlas at the frame's scale, as the windowed client's HUD has it:
    // the name is set in the title's face.
    let size = (reel.set.size.0 as f32, reel.set.size.1 as f32);
    let scale = crate::ui::scale_for(size, 340.0, ask.scale());
    reel.set.content.want_atlas(scale as u8);
    if let Some(atlas) = reel.set.content.take_atlas() {
        reel.set.renderer.hud.set_atlas(reel.set.gpu, atlas);
    }
    std::fs::create_dir_all(&ask.film)?;
    let (from, to) = (-row.lead, row.lasts + 0.5);
    let steps = ((to - from) / ask.step.max(0.01)).floor() as usize;
    // (What a sheet is labelled by, and where the scene's own dark makes a frame black.)
    let mut times = String::new();
    for n in 0..=steps {
        let t = from + n as f32 * ask.step;
        let name = format!("f{n:04}.png");
        reel.frame((t, ask.step), &ask.film.join(&name), true)?;
        let dark = if reel.watching(t) { row.dark(t) } else { 0.0 };
        times.push_str(&format!("{name}\t{t:.3}\t{dark:.2}\n"));
    }
    std::fs::write(ask.film.join("times.tsv"), times)?;
    if ask.fps > 0 {
        let dir = ask.film.join("film");
        std::fs::create_dir_all(&dir)?;
        let frames = ((to - from) * ask.fps as f32).floor() as usize;
        for n in 0..=frames {
            let t = from + n as f32 / ask.fps as f32;
            reel.frame(
                (t, 1.0 / ask.fps as f32),
                &dir.join(format!("{n:05}.png")),
                false,
            )?;
        }
    }
    let squads = reel.members.len() - ask.cast.min(5) as usize;
    let shots = row.beats.iter().enumerate().filter_map(|(n, b)| {
        let BeatKind::Shot(_) = b.kind else {
            return None;
        };
        Some(match reel.playing.stand_of(n) {
            Some(Some(stand)) => format!("shot {n} stand {stand}"),
            _ => format!("shot {n} own eyes"),
        })
    });
    let shots: Vec<String> = shots.collect();
    let (ended, at) = match ask.leave {
        Some(left) if left - row.lead < row.lasts => ("AllLeft", (left - row.lead).max(0.0)),
        _ => ("Done", row.lasts),
    };
    let set_name = &row.set_at(marks).name;
    let on_mark = |m: &&Member| m.seat.part != Part::Companion && m.seat.mark != NO_MARK;
    let players_staged = reel.members.iter().filter(on_mark).count();
    println!(
        "scene: {} cast {}+{}: staged {} of {} (players {} of {}) on the {} marks, {}, cues {}, ended {} at {:.2}, {} frames",
        row.key,
        ask.cast.min(5),
        squads,
        staged,
        reel.members.len(),
        players_staged,
        ask.cast.min(5),
        if set_name.is_empty() {
            "row's"
        } else {
            set_name.as_str()
        },
        if shots.is_empty() {
            "no shot".into()
        } else {
            shots.join(", ")
        },
        reel.cues,
        ended,
        at,
        reel.frames,
    );
    Ok(())
}

/// A named point of the anchor's model, as the bench was told it.
fn point_of(points: &[(String, [f32; 3])], name: &str) -> Option<[f32; 3]> {
    points.iter().find(|(n, _)| n == name).map(|(_, p)| *p)
}

/// The film as it is made.
struct Reel<'a> {
    playing: Playing,
    doors: Doors,
    members: Vec<Member>,
    ask: &'a Ask,
    set: Set<'a>,
    ui: UiState,
    cues: usize,
    frames: usize,
}

impl Reel<'_> {
    /// The watcher has left by `t`, or the scene is over.
    fn watching(&self, t: f32) -> bool {
        let row = &self.playing.row;
        let left = self.ask.leave.is_some_and(|l| t + row.lead >= l);
        !left && t < row.lasts
    }

    /// Where a member is, how it faces and its stance `t` seconds in: where it stood
    /// through the lead, then as the scene has it; standing where the scene left it after.
    fn posed(&self, member: &Member, t: f32) -> (u8, Vec3, f32) {
        if t < 0.0 {
            return (anim::IDLE, member.stood.0, member.stood.1);
        }
        let row = &self.playing.row;
        // (When the last watcher has left, the zone ends the scene and everybody stands.)
        let over = self.ask.leave.is_some_and(|l| t + row.lead >= l);
        match self.playing.posed(member.seat.id, t) {
            Some((stance, at, yaw)) if !over => (stance, at, yaw),
            Some((_, at, yaw)) => (anim::IDLE, at, yaw),
            None => (anim::IDLE, member.stood.0, member.stood.1),
        }
    }

    /// One frame of the film, `step` seconds after the one before, written to `path`.
    /// `counted`: its cues count for the line.
    fn frame(&mut self, (t, step): (f32, f32), path: &Path, counted: bool) -> Result<(), Error> {
        let (w, h) = self.set.size;
        let watching = self.watching(t);
        self.playing.choose(t, self.set.bsp, &[]);
        let picture = self.playing.picture(t);
        if counted {
            self.cues += self.playing.cues(t).len();
        }
        let poses: Vec<(u8, Vec3, f32)> = self.members.iter().map(|m| self.posed(m, t)).collect();
        // The eye: the scene's, or the watcher's own (the opener's stand-in).
        let (_, own_at, own_yaw) = poses[0];
        let scene_eye = picture.view.filter(|_| watching);
        let own_eye = own_at + Vec3::Z * Hull::Player.eye_height();
        let (camera, yaw, pitch, zoom) = match scene_eye {
            Some(view) => (view.eye, view.yaw, view.pitch, view.zoom),
            None if self.ask.first_person => (own_eye, own_yaw, 0.0, 1.0),
            None => {
                let lens = crate::render::near_half(w as f32 / h as f32);
                let seat = crate::app::seat_of_eye(own_eye, own_yaw, 8.0, lens);
                (
                    crate::camera::Rig::still(self.set.bsp, &seat).eye,
                    own_yaw,
                    8.0,
                    1.0,
                )
            }
        };
        // Until every model a stand-in wears is on the GPU, the frame is drawn again.
        let waited = web_time::Instant::now();
        let mut step = step;
        loop {
            let eye = (camera, yaw, pitch, zoom);
            self.draw((t, step), eye, &poses, scene_eye.is_none(), &picture);
            // (Drawn again, the bodies' poses have had their time.)
            step = 0.0;
            let loading = self
                .set
                .avatars
                .cache
                .as_ref()
                .is_some_and(|c| c.pending() > 0);
            if !loading || waited.elapsed().as_secs() > 60 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        crate::shot::grab(self.set.gpu, self.set.target).write(self.set.gpu, path)?;
        self.frames += 1;
        Ok(())
    }

    fn draw(
        &mut self,
        (t, step): (f32, f32),
        (camera, yaw, pitch, zoom): (Vec3, f32, f32, f32),
        poses: &[(u8, Vec3, f32)],
        own_eyes: bool,
        picture: &super::Picture,
    ) {
        let (w, h) = self.set.size;
        let watching = self.watching(t);
        let (gpu, bsp) = (self.set.gpu, self.set.bsp);
        let renderer = &mut *self.set.renderer;
        let avatars = &mut *self.set.avatars;
        let leaf = bsp.leaf_for_point(camera);
        if leaf == 0 {
            renderer.set_visible_faces(gpu, None);
        } else {
            renderer.set_visible_faces(gpu, Some(&bsp.visible_faces(leaf)));
        }
        let mut boxes: Vec<EntityDraw> = Vec::new();
        avatars.begin_frame();
        for (n, (stance, at, facing)) in poses.iter().enumerate() {
            // From his own eyes in the first person, the watcher's body is not drawn; nor,
            // while he watches, one of the cast who kept his own place near the anchor.
            let id = self.members[n].seat.id;
            let kept = watching && n > 0 && !self.playing.shows(id, true, false);
            if (n == 0 && own_eyes && self.ask.first_person) || kept {
                continue;
            }
            let body = stand_in(self.members[n].seat.id, n, (*stance, *at, *facing), camera);
            // (A stepped clock: the poses move by the film's own step.)
            avatars.push(&body, step, bsp, &renderer.characters, &mut boxes);
        }
        crate::fx::blobs(bsp, &avatars.shadows, camera, &mut renderer.fx);
        renderer.scenery.clear_things();
        self.doors
            .draw(&self.playing.row, t, gpu, &mut renderer.scenery);
        if watching {
            self.playing.light(&mut renderer.fx, t, camera);
            for thing in &picture.things {
                let at = Vec3::from(thing.at.translation);
                let light = super::own_light(crate::avatars::light_at(bsp, at));
                if (renderer.scenery).thing(gpu, &thing.model, thing.at, light) {
                    continue;
                }
                let fx = &mut renderer.fx;
                fx.glint(at, 6.0 * thing.size, camera, [1.0, 0.92, 0.62, 0.95]);
                fx.glint(at, 14.0 * thing.size, camera, [1.0, 0.82, 0.4, 0.35]);
            }
        }
        renderer.air_at(camera, f32::INFINITY);
        let vp = view_proj_zoomed(camera, yaw, pitch, w as f32 / h as f32, zoom);
        renderer.hud.begin((w, h));
        if watching {
            let input = UiInput::default();
            let chosen = self.ask.scale();
            let mut ui = Ui::begin_at(
                &mut renderer.hud,
                &mut self.ui,
                &input,
                "scene",
                340.0,
                chosen,
            );
            ui.touch = self.ask.touch;
            draw::draw(&mut ui, picture.bars, picture.dark, &picture.words);
            let row = &self.playing.row;
            if t + row.lead >= row.leave_from {
                let platform = match self.ask.touch {
                    true => crate::keys::Platform::Touch,
                    false => crate::keys::Platform::Native,
                };
                let keys = (crate::keys::Style::default(), platform);
                let (key, tap) = (gm_words::W::SceneLeaveKey, gm_words::W::SceneLeave);
                draw::hint(&mut ui, (gm_words::w(key), gm_words::w(tap)), keys);
            }
            ui.end();
        }
        renderer.render(gpu, self.set.view, vp, &boxes, &avatars.draws);
        avatars.end_frame(gpu, &mut renderer.characters, self.set.content);
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
    }
}

/// A stand-in's body: the four frames in turn, each in an element's colour.
fn stand_in(id: u32, n: usize, (stance, at, yaw): (u8, Vec3, f32), camera: Vec3) -> Body {
    Body {
        key: id,
        origin: at,
        yaw,
        pitch: 0.0,
        anim: stance,
        crouched: false,
        frame: (n % 4) as u8,
        aspects: 1 << (n % 6),
        body: None,
        named: None,
        status: 0,
        model: None,
        distance: (at - camera).length(),
        lit: 0.0,
        tint: [1.0; 3],
        prop: None,
        off: None,
        worn: [None; gm_net::control::BODY_PLACES],
        hide: 0,
        patches: [None; gm_net::control::BODY_PLACES],
        sheathed: false,
    }
}

/// The floor under `at` within a step's height, as the hull's origin standing on it.
fn on_floor(world: &dyn CollisionWorld, at: Vec3) -> Option<Vec3> {
    let up = -Hull::Player.mins().z;
    let from = at + Vec3::Z * (up + 24.0);
    let tr = world.trace(Hull::Player, from, at + Vec3::Z * (up - 24.0));
    (!tr.start_solid && tr.fraction < 1.0)
        .then(|| from.lerp(at + Vec3::Z * (up - 24.0), tr.fraction))
}

/// Where a body stands on the place `at` of a set at this anchor, as the zone's runner
/// judges it (`gm-server/src/zone/scenes.rs`, `standable`): the floor is within a step
/// under it and the anchor is in sight from it. `None`: nobody stands there.
fn standable(world: &dyn CollisionWorld, frame: &Frame, at: Vec3) -> Option<Vec3> {
    let up = -Hull::Player.mins().z;
    let top = at + Vec3::Z * (up + FLOOR);
    let bottom = top - Vec3::Z * (2.0 * FLOOR);
    let down = world.trace(Hull::Player, top, bottom);
    if down.start_solid || down.fraction >= 1.0 {
        return None;
    }
    let origin = top.lerp(bottom, down.fraction);
    let eye = frame.origin() + Vec3::Z * (up + 8.0);
    let sight = world.trace(Hull::Point, eye, origin + Vec3::Z * 8.0);
    (sight.fraction >= 1.0).then_some(origin)
}

/// The set of a row's marks for an anchor that names none, as the runner takes it
/// (`Run::set_for`). A set seats a party here when its opener's mark and at least five
/// of its marks can be stood on: the row's own, if it does; else, of its named sets that
/// do, the one with the most marks to stand on (the first written on a tie); none of
/// them: the row's own.
fn set_for(bsp: &Bsp, row: &SceneDef, frame: &Frame) -> u8 {
    let standing = |set: &gm_core::scene::MarkSet| -> Option<usize> {
        let stands = |mark: u8| {
            let at = row.seat(set, frame, mark, 0);
            at.is_some_and(|(at, _)| standable(bsp, frame, at).is_some())
        };
        let all = (0..set.marks.len() as u8).filter(|m| stands(*m)).count();
        let enough = all >= set.marks.len().min(gm_core::scene::MAX_PLAYERS);
        (stands(0) && enough).then_some(all)
    };
    if row.sets.first().is_some_and(|own| standing(own).is_some()) {
        return 0;
    }
    let named = row.sets.iter().enumerate().skip(1);
    let seating = named.filter_map(|(n, set)| Some((standing(set)?, std::cmp::Reverse(n))));
    seating.max().map_or(0, |(_, n)| n.0 as u8)
}

/// The cast as the zone would seat it: so many players, each with so many companions, by
/// `gm_core::scene::seating` over the places of `set` that can be stood on here. A body
/// no place is left for keeps its own (`NO_MARK`).
fn cast_of(bsp: &Bsp, row: &SceneDef, frame: &Frame, (ask, set): (&Ask, u8)) -> Vec<Member> {
    let players = ask.cast.clamp(1, gm_core::scene::MAX_PLAYERS as u32);
    let squads = ask.squads.min(gm_core::scene::SQUAD as u32);
    let ids: Vec<(u32, Vec<u32>)> = (0..players)
        .map(|p| (1 + p, (0..squads).map(|k| 100 + p * 10 + k).collect()))
        .collect();
    let marks = row.set_at(set);
    let place = |mark: u8, slot: u8| {
        let (at, yaw) = row.seat(marks, frame, mark, slot)?;
        Some((standable(bsp, frame, at)?, yaw))
    };
    let free = |mark: u8, slot: u8| place(mark, slot).is_some();
    let all = (0..marks.marks.len() as u8).filter_map(|m| row.seat(marks, frame, m, 0));
    let all: Vec<Vec3> = all.map(|(at, _)| at).collect();
    let middle = all.iter().sum::<Vec3>() / all.len().max(1) as f32;
    let mut members: Vec<Member> = Vec::new();
    for (n, (id, part, on)) in seating(marks, &ids, &free).into_iter().enumerate() {
        let placed = on.and_then(|(mark, slot)| Some((mark, slot, place(mark, slot)?)));
        // Where he stood when the scene was called: further out than his place in it (one
        // without a place: than the middle of the set's marks) and a little aside, as a
        // party stands about a thing it has come to.
        let from = placed.map_or(middle, |(_, _, (at, _))| at);
        let (aside, _) = gm_core::movement::yaw_vectors(n as f32 * 137.5);
        let out = if placed.is_some() { 1.7 } else { 2.2 };
        let loose = frame.origin() + (from - frame.origin()).truncate().extend(0.0) * out;
        let loose = loose + aside * 22.0;
        let stood = on_floor(bsp, loose).or(placed.map(|(_, _, (at, _))| at));
        let stood = stood.unwrap_or(loose - Vec3::Z * Hull::Player.mins().z);
        let stood = (stood, gm_core::sim::yaw_toward(stood, frame.origin()));
        let (mark, slot, (at, yaw)) = placed.unwrap_or((NO_MARK, 0, stood));
        members.push(Member {
            seat: Seat {
                id,
                part,
                mark,
                slot,
                at: at.into(),
                yaw,
            },
            stood,
        });
    }
    debug_assert!(members.first().is_some_and(|m| m.seat.part == Part::Opener));
    members
}

/// The anchor's frame, and the set of marks its entity names, from what `--scene-at` says.
fn anchor(bsp: &Bsp, row: &SceneDef, at: Option<&str>) -> Result<(Frame, String), Error> {
    let post = row.about == gm_core::scene::About::Post;
    let floor = |p: Vec3| on_floor(bsp, p).map_or(p, |o| o + Vec3::Z * Hull::Player.mins().z);
    let plain = |frame: Frame| Ok((frame, String::new()));
    let fixtures = || {
        bsp.entities
            .iter()
            .filter(|e| e.classname() == "gm_fixture")
    };
    match at {
        None if !post => {
            let keys: Vec<&str> = fixtures().filter_map(|e| e.get("key")).collect();
            let has = format!("the map's fixtures are: {}", keys.join(", "));
            Err(
                format!("--scene-at fixture:KEY | area:KEY[:YAW] | X,Y,Z,YAW is needed; {has}")
                    .into(),
            )
        }
        Some(text) if text.starts_with("fixture:") => {
            let key = &text[8..];
            let fixture = fixtures().find(|e| e.get("key") == Some(key));
            let (Some(e), Some(origin)) = (fixture, fixture.and_then(|e| e.origin())) else {
                let keys: Vec<&str> = fixtures().filter_map(|e| e.get("key")).collect();
                return Err(format!(
                    "--scene-at {text}: the map's fixtures are {}",
                    keys.join(", ")
                )
                .into());
            };
            let yaw = e.f32("angle").unwrap_or(0.0);
            let scale = e.f32("scale").filter(|s| *s > 0.0).unwrap_or(1.0);
            let marks = e.get("marks").unwrap_or_default().to_string();
            Ok((Frame::new(floor(origin), yaw, scale), marks))
        }
        None | Some("altar") => {
            // An altar's stone is the `altar*` prop nearest the map's point of it (where
            // one stands to use it), and its front is the side of that point.
            let point = bsp.points("gm_altar").first().copied();
            let point = point.ok_or("the map has no gm_altar")?;
            let stones = bsp
                .props()
                .into_iter()
                .filter(|p| p.model.starts_with("altar"));
            let stone = gm_core::scene::stone_at(point, stones.map(|p| p.origin))
                .ok_or("no altar's stone stands at the map's gm_altar")?;
            let ground = floor(Vec3::new(point.x, point.y, point.z - 8.0));
            plain(Frame::of_post(stone, ground))
        }
        Some(text) if text.starts_with("area:") => {
            let mut parts = text[5..].split(':');
            let key = parts.next().unwrap_or_default();
            let yaw: f32 = parts.next().and_then(|y| y.parse().ok()).unwrap_or(0.0);
            let areas = bsp.areas();
            let area = areas.iter().find(|a| a.key == key);
            let area = area.ok_or_else(|| {
                let keys: Vec<&str> = areas.iter().map(|a| a.key.as_str()).collect();
                format!("--scene-at {text}: the map's areas are {}", keys.join(", "))
            })?;
            let middle = (area.min + area.max) * 0.5;
            // Down from the middle of the room's box to its floor.
            let tr = bsp.trace(
                Hull::Point,
                middle,
                Vec3::new(middle.x, middle.y, area.min.z - 64.0),
            );
            let ground = middle.lerp(
                Vec3::new(middle.x, middle.y, area.min.z - 64.0),
                tr.fraction,
            );
            plain(Frame::new(ground, yaw, 1.0))
        }
        Some(text) => {
            let n: Vec<f32> = text
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            let [x, y, z, yaw] = n[..] else {
                let ways = "fixture:KEY, altar, area:KEY[:YAW] or X,Y,Z,YAW";
                return Err(format!("--scene-at {text}: {ways}").into());
            };
            plain(Frame::new(floor(Vec3::new(x, y, z)), yaw, 1.0))
        }
    }
}
