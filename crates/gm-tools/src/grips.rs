//! `gm-tools content grips` (LOOK.md 6.3): every weapon of the bundle in the hands of the twelve
//! bodies, in each stance of its hold, as sheets of 1920 x 1080 from the front, the side and
//! behind; and a count of the frames in which it goes through its holder or a hand is off it.
//! The bodies move by the client's own road: `Animator::advance_motion` with the set's rows,
//! `Rest` on the ground, and the attaches of `gm_model::pose` (`Avatars::push`).

mod count;
mod draw;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result, anyhow, bail};
use glam::{Mat4, Vec3};
use gm_content::looks::Looks;
use gm_core::build::ContentPack;
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::Ability;
use gm_model::anim::{Act, Animator, Motion};
use gm_model::clips::{ClipSet, hold};
use gm_model::manifest::{AvatarEntry, Manifest};
use gm_model::raster::ModelSoup;
use gm_model::rest::{self, Fit, Ground, Rest};
use gm_model::rig::{self, BONES, bone};
use gm_model::{Model, Pose, pose, skin_matrices};

/// The client's frame.
const DT: f32 = 1.0 / 60.0;
/// A run and a walk, units a second.
const RUN: f32 = 290.0;
const WALK: f32 = 60.0;

/// What is asked of `content grips`.
pub struct Asked<'a> {
    pub content: &'a Path,
    pub built: &'a Path,
    pub out: &'a Path,
    /// Props by key; none: every one a hold names.
    pub weapons: &'a [String],
    /// Bodies by key; none: the twelve of `bodies.toml`.
    pub bodies: &'a [String],
    /// The holding hand near, in place of the whole body.
    pub close: bool,
    /// `counts.tsv` alone.
    pub count_only: bool,
}

/// One body of the bundle, as the count and the sheets need it.
struct Body {
    key: String,
    model: Model,
    soup: ModelSoup,
    pivots: [Vec3; BONES],
    fit: Fit,
    solid: count::Solid,
}

struct Prop {
    model: Model,
    soup: ModelSoup,
    reach: (Vec3, Vec3),
    haft: count::Haft,
    points: Vec<Vec3>,
}

/// A weapon as it is carried here: a shield with a sword, a book with a wand.
struct Weapon {
    key: String,
    right: String,
    off: Option<String>,
    /// The abilities it acts, the primary first.
    acts: Vec<(String, Ability)>,
}

impl Weapon {
    /// Judged in the left hand.
    fn on_arm(&self) -> bool {
        self.off.is_some()
    }
}

struct World {
    set: ClipSet,
    bodies: Vec<Body>,
    props: BTreeMap<String, Prop>,
    weapons: Vec<Weapon>,
}

/// So long in a stance of the server's word, at a ground speed.
#[derive(Clone, Copy)]
struct Beat {
    state: u8,
    secs: f32,
    speed: f32,
}

/// Something a body does with a weapon, from its first beat to its last.
struct Stance {
    name: String,
    beats: Vec<Beat>,
    /// Counted from this second on (the settling before it is not).
    from: f32,
    act: Option<(Act, String)>,
    sheathed: bool,
    /// The moments drawn: a name and the second.
    shots: Vec<(String, f32)>,
}

/// One drawn frame.
struct Frame {
    skin: [Mat4; BONES],
    right: Mat4,
    left: Mat4,
    /// The right hand's prop is on the back.
    back: bool,
}

fn load(built: &Path, file: &str) -> Result<Model> {
    let path = built.join(file);
    let bytes = std::fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    Model::decode(&bytes).map_err(|e| anyhow!("{file}: {e}"))
}

impl World {
    fn load(asked: &Asked<'_>) -> Result<World> {
        let manifest = Manifest::decode(&std::fs::read(asked.built.join("manifest.gmc"))?)?;
        let clips = manifest.clips.as_ref().context("the bundle has no clips")?;
        let set = ClipSet::decode(&std::fs::read(asked.built.join(&clips.file))?)?;
        let pack = gm_content::load_dir(asked.content, TickRate::COMBAT)?;
        let looks = Looks::load_dir(asked.content)?;
        let bodies: Vec<String> = if asked.bodies.is_empty() {
            pack.bodies.iter().map(|b| b.key.clone()).collect()
        } else {
            asked.bodies.to_vec()
        };
        // A body's own look, else its frame's (the soldier's); else a look by its key.
        let look = |key: &String| {
            let frame = pack.bodies.iter().find(|b| b.key == *key);
            let frame = frame.map(|b| rig::frame_index(b.frame));
            let mut all = manifest.avatars.iter();
            let own = all.clone().find(|a| a.body.as_ref() == Some(key));
            own.or_else(|| {
                let of = |a: &&AvatarEntry| a.body.is_none() && !a.named && Some(a.frame) == frame;
                all.clone().find(of)
            })
            .or_else(|| all.find(|a| a.key == *key))
        };
        let bodies = (bodies.iter())
            .map(|key| {
                let a = look(key).with_context(|| format!("no body `{key}` in the bundle"))?;
                Ok(Body::new(key, load(asked.built, &a.file)?))
            })
            .collect::<Result<Vec<Body>>>()?;
        let keys: Vec<String> = if asked.weapons.is_empty() {
            set.holds.iter().map(|(k, _)| k.clone()).collect()
        } else {
            asked.weapons.to_vec()
        };
        let mut props = BTreeMap::new();
        let mut weapons = Vec::new();
        for key in keys {
            let weapon = weapon(&key, &set, &pack, &looks);
            for held in [Some(&weapon.right), weapon.off.as_ref()] {
                let Some(held) = held.filter(|k| !props.contains_key(*k)) else {
                    continue;
                };
                let entry = manifest.props.iter().find(|p| p.key == *held);
                let entry = entry.with_context(|| format!("no prop `{held}` in the bundle"))?;
                props.insert(held.clone(), Prop::new(load(asked.built, &entry.file)?));
            }
            weapons.push(weapon);
        }
        if bodies.is_empty() || weapons.is_empty() {
            bail!("no such body or weapon in the bundle");
        }
        Ok(World {
            set,
            bodies,
            props,
            weapons,
        })
    }

    fn is(&self, prop: &str, like: &str) -> bool {
        self.set.hold_of(prop) == self.set.hold_of(like)
    }

    /// Whether the second hand is on it too: a great weapon's, a spear's and a long gun's
    /// always but on the way to the ground and in a reload; the staff's in its guard and its
    /// blows (it hangs from one hand between them, and casts with one). A bow's draws the
    /// string.
    fn both(&self, weapon: &Weapon, stance: &Stance) -> bool {
        let key = weapon.key.as_str();
        let does = |states: &[u8]| stance.beats.iter().any(|b| states.contains(&b.state));
        if does(&[anim::SIT, anim::RELOAD]) {
            false
        } else if self.is(key, "greatsword") || self.is(key, "spear") {
            true
        } else if self.is(key, "musket") {
            key != "pistol"
        } else {
            self.is(key, "staff") && does(&[anim::GUARD, anim::SWING])
        }
    }

    /// The clip a stance is drawn from, as `Animator` picks it.
    fn clip(&self, weapon: &Weapon, stance: &Stance) -> String {
        let motion = self.motion(weapon, stance);
        // What it does, before the ground it does it over.
        let mut does = stance.beats.iter().filter(|b| b.state != anim::IDLE);
        let does = (does.clone().find(|b| b.state != anim::RUN)).or_else(|| does.next());
        let Some(beat) = does else {
            let row = self
                .set
                .play(anim::IDLE, motion.hold, None, None, None)
                .and_then(|p| self.set.clip_of(p));
            return row.map_or("-", |c| &c.key).into();
        };
        let shielded = beat.state == anim::GUARD && motion.off != hold::EMPTY;
        let held = if shielded { motion.off } else { motion.hold };
        let row = (self.set).play(
            beat.state,
            held,
            motion.ability,
            None,
            motion.act.map(|a| a.windup),
        );
        let row = row.filter(|p| !shielded || p.hold == held);
        match row.and_then(|p| self.set.clip_of(p)) {
            _ if beat.state == anim::RUN => {
                let mut idle = self.set.plays(anim::IDLE, motion.hold, None, None);
                let carry = idle.find(|p| p.flags & gm_model::clips::play::CARRY != 0);
                match carry.and_then(|p| self.set.clip_of(p)) {
                    Some(c) => format!("stride+{}", c.key),
                    None => "stride".into(),
                }
            }
            Some(c) => c.key.clone(),
            None => "-".into(),
        }
    }

    fn motion<'a>(&'a self, weapon: &'a Weapon, stance: &'a Stance) -> Motion<'a> {
        Motion {
            clips: Some(&self.set),
            hold: match stance.sheathed {
                true => hold::EMPTY,
                false => self.set.hold_of(&weapon.right),
            },
            off: (weapon.off.as_ref())
                .filter(|_| !stance.sheathed)
                .map_or(hold::EMPTY, |k| self.set.hold_of(k)),
            act: stance.act.as_ref().map(|a| a.0),
            ability: stance.act.as_ref().map(|a| a.1.as_str()),
            ..Motion::NONE
        }
    }

    /// Every frame of a stance from its start, as `Avatars::push` draws one.
    fn play(&self, body: &Body, weapon: &Weapon, stance: &Stance) -> Vec<Frame> {
        let motion = self.motion(weapon, stance);
        let quiet = Motion {
            act: None,
            ability: None,
            ..motion
        };
        let mut animator = Animator::new(stance.beats[0].state);
        let mut rest = Rest::first(stance.beats[0].state);
        let ends: Vec<f32> = (stance.beats.iter())
            .scan(0.0, |t, b| {
                *t += b.secs;
                Some(*t)
            })
            .collect();
        let frames = (ends.last().unwrap_or(&0.0) / DT).ceil() as usize;
        (0..frames)
            .map(|n| {
                let t = (n as f32 + 0.5) * DT;
                let at = ends.iter().position(|e| t < *e);
                let beat = stance.beats[at.unwrap_or(stance.beats.len() - 1)];
                let motion = if anim::acts(beat.state) {
                    &motion
                } else {
                    &quiet
                };
                let laid = rest.drawn(beat.state);
                let state = if laid {
                    Rest::under(beat.state)
                } else {
                    beat.state
                };
                let moved = Vec3::X * beat.speed * DT;
                let hips = body.pivots[bone::HIPS].z;
                let mut p =
                    animator.advance_motion(state, false, DT, moved, 0.0, hips, 0.0, motion);
                if laid {
                    rest.lay(beat.state, DT, &mut p, |u, t| {
                        (body.fit).resting(u, t, 0.0, weapon.on_arm(), &Ground::LEVEL)
                    });
                }
                self.frame(body, weapon, &p, stance.sheathed, laid && rest.down())
            })
            .collect()
    }

    /// Where the props of a posed body are drawn: the client's own attaches.
    fn frame(&self, body: &Body, weapon: &Weapon, p: &Pose, sheathed: bool, sits: bool) -> Frame {
        let skin = skin_matrices(&body.pivots, body.model.bone_mask, p);
        let right = if sits {
            let reach = self.props[&weapon.right].reach;
            rest::attach_back(&body.pivots, &skin, reach, false, &Ground::LEVEL)
        } else if sheathed {
            pose::prop_attach_back(&body.pivots, &skin)
        } else {
            pose::prop_attach(&body.pivots, &skin)
        };
        Frame {
            left: pose::prop_attach_left(&body.pivots, &skin),
            right,
            skin,
            back: sheathed || sits,
        }
    }

    /// The stances of a weapon: those the sheets draw first, then what is only counted.
    fn stances(&self, body: &Body, weapon: &Weapon) -> Vec<Stance> {
        let beat = |state, secs, speed| Beat { state, secs, speed };
        let plain = |name: &str, beats: Vec<Beat>, from: f32, shots: Vec<(String, f32)>| Stance {
            name: name.into(),
            beats,
            from,
            act: None,
            sheathed: false,
            shots,
        };
        let shot = |name: &str, t: f32| vec![(name.to_string(), t)];
        // One stride at a run: the quickest clip's ground over the speed.
        let quickest = (self.set.plays(anim::RUN, hold::EMPTY, None, None))
            .max_by_key(|p| p.speed)
            .and_then(|p| self.set.clip_of(p));
        let hips = body.pivots[bone::HIPS].z;
        let stride = quickest.map_or(0.6, |c| c.stride * hips / RUN).max(0.2);
        let runs = (0..4).map(|k| (format!("run {}", k + 1), 0.6 + stride * k as f32 / 4.0));
        let mut all = vec![
            plain(
                "idle",
                vec![beat(anim::IDLE, 2.0, 0.0)],
                0.0,
                shot("idle", 0.5),
            ),
            plain(
                "guard",
                vec![beat(anim::IDLE, 0.3, 0.0), beat(anim::GUARD, 1.0, 0.0)],
                0.3,
                shot("guard", 0.9),
            ),
        ];
        for (n, (key, ability)) in weapon.acts.iter().enumerate() {
            all.push(blow(key, ability, 0.0, n == 0));
        }
        all.push(plain(
            "run",
            vec![beat(anim::RUN, 0.6 + stride * 2.0, RUN)],
            0.6,
            runs.collect(),
        ));
        all.push(plain(
            "rest",
            vec![beat(anim::IDLE, 0.3, 0.0), beat(anim::SIT, 2.0, 0.0)],
            0.3,
            shot("rest", 2.0),
        ));
        all.push(plain("walk", vec![beat(anim::RUN, 2.0, WALK)], 0.6, vec![]));
        if let Some((key, ability)) = weapon.acts.first() {
            all.push(blow(key, ability, RUN, false));
        }
        if self.is(&weapon.key, "musket") {
            let beats = vec![beat(anim::IDLE, 0.3, 0.0), beat(anim::RELOAD, 1.0, 0.0)];
            all.push(plain("reload", beats, 0.3, vec![]));
        } else if !weapon.on_arm() {
            for (name, state, speed) in
                [("idle_back", anim::IDLE, 0.0), ("run_back", anim::RUN, RUN)]
            {
                let mut s = plain(name, vec![beat(state, 1.6, speed)], 0.6, vec![]);
                s.sheathed = true;
                all.push(s);
            }
        }
        all
    }
}

/// An ability acted from its first tick to its last (`script_anim`) and let go; `speed`: over
/// the ground.
fn blow(key: &str, ability: &Ability, speed: f32, drawn: bool) -> Stance {
    const SETTLED: f32 = 0.6;
    let act = Act::of(ability, TickRate::COMBAT.dt());
    let beat = |state, secs| Beat { state, secs, speed };
    let stands = if speed > 0.0 { anim::RUN } else { anim::IDLE };
    let melee = act.active + act.recover > 0.0;
    let mut beats = vec![beat(stands, SETTLED)];
    if melee {
        beats.push(beat(anim::WINDUP, act.windup));
        beats.push(beat(anim::SWING, act.active));
        beats.push(beat(anim::RECOVER, act.recover));
    } else {
        let last = ability.steps.last().map_or(0, |s| s.at) as f32 * TickRate::COMBAT.dt();
        beats.push(beat(anim::CAST, last.max(act.windup) + DT));
    }
    beats.push(beat(stands, 0.25));
    let struck = SETTLED + act.windup;
    let let_go = struck + act.active;
    let shots = if drawn {
        vec![
            ("wind-up".to_string(), struck - DT),
            ("strike".to_string(), let_go.max(struck + DT * 0.5)),
            ("recover".to_string(), let_go + 0.13),
        ]
    } else {
        Vec::new()
    };
    let over = if speed > 0.0 { "running " } else { "" };
    Stance {
        name: format!("{over}{key}"),
        beats,
        from: SETTLED,
        act: Some((act, key.into())),
        sheathed: false,
        shots,
    }
}

/// What a weapon is held with and acts: every ability that names it as its `prop` or that it
/// brings as its second move. Its primary first: the ability of its own name, else the first;
/// for the staff the bolt, which is what its bearers play.
fn weapon(key: &str, set: &ClipSet, pack: &ContentPack, looks: &Looks) -> Weapon {
    let like = |other: &str| set.hold_of(key) == set.hold_of(other);
    let (right, off) = if like("shield") {
        ("sword", Some(key.to_string()))
    } else if like("focus") {
        ("wand", Some(key.to_string()))
    } else {
        (key, None)
    };
    let first = if key == "staff" { "firebolt" } else { key };
    let mut keys: Vec<&str> = (looks.abilities.iter())
        .filter(|a| !a.retired)
        .filter(|a| a.prop.as_deref() == Some(key) || a.secondary_of.iter().any(|k| k == key))
        .map(|a| a.key.as_str())
        .collect();
    // (A wall is a guard: it is counted as one.)
    keys.retain(|k| *k != "shield_wall");
    keys.sort_by_key(|k| *k != first);
    let act = |k: &&str| {
        let def = pack.abilities.iter().find(|d| d.key == **k)?;
        Some((k.to_string(), def.ability.clone()))
    };
    Weapon {
        key: key.into(),
        right: right.into(),
        off,
        acts: keys.iter().filter_map(act).collect(),
    }
}

impl Body {
    fn new(key: &str, model: Model) -> Body {
        let soup = ModelSoup::new(&model);
        let pivots = model.pivots.map(Vec3::from);
        Body {
            key: key.into(),
            fit: Fit::of_model(&model),
            solid: count::Solid::new(&soup, &pivots),
            soup,
            pivots,
            model,
        }
    }
}

impl Prop {
    fn new(model: Model) -> Prop {
        let soup = ModelSoup::new(&model);
        let reach = soup.positions.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(lo, hi), p| (lo.min(*p), hi.max(*p)),
        );
        let points = count::points(&soup);
        Prop {
            haft: count::Haft::new(&points),
            points,
            reach,
            soup,
            model,
        }
    }
}

/// `work` on every item, on every core; the results in the items' order.
fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some((i, item)) = {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    items.get(i).map(|item| (i, item))
                } {
                    let r = work(item);
                    done.lock().expect("no worker panicked").push((i, r));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("no worker panicked");
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

/// The sheets and `counts.tsv`, written; what the count found by weapon, printed.
pub fn run(asked: &Asked<'_>) -> Result<()> {
    let world = World::load(asked)?;
    std::fs::create_dir_all(asked.out)?;
    let rows = count::all(&world);
    let tsv: PathBuf = asked.out.join("counts.tsv");
    std::fs::write(&tsv, count::tsv(&rows))
        .with_context(|| format!("writing {}", tsv.display()))?;
    print!("{}", count::table(&count::totals(&rows)));
    println!("content: {} rows -> {}", rows.len(), tsv.display());
    if asked.count_only {
        return Ok(());
    }
    let sheets = draw::sheets(&world, asked.close);
    let written = each(&sheets, |sheet| {
        let (name, rgba) = draw::sheet(&world, sheet);
        let png = gm_ingest::write::png(draw::WIDTH as u32, draw::HEIGHT as u32, &rgba);
        std::fs::write(asked.out.join(name), png)
    });
    for w in written {
        w.with_context(|| format!("writing into {}", asked.out.display()))?;
    }
    println!(
        "content: {} sheets of {} x {} -> {}",
        sheets.len(),
        draw::WIDTH,
        draw::HEIGHT,
        asked.out.display()
    );
    Ok(())
}
