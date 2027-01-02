//! Every weapon in the hands of every body, in each stance of its hold (LOOK.md 6.3), and the
//! count of the frames in which it goes through its holder or a hand is off it ([`count`]).
//! The bodies move by the client's own road: `Animator::advance_motion` with the set's rows,
//! `Rest` on the ground, the hands' shapes and attaches of `gm_model::hand` (`Avatars::push`).
//! `gm-tools content build` and `content check` refuse a table by this count, and the pose
//! bench (LOOK.md 6.9) asks it of the rows as the owner changes them, so that both say the
//! same of them. (Moved here from gm-tools for that, 2026-12-28.)

pub mod count;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use glam::{Mat4, Vec3};
use gm_core::build::{AbilityDef, ContentPack, Slot};
use gm_core::sim::anim;
use gm_core::tick::TickRate;
use gm_core::vocab::Ability;
use gm_model::anim::{Act, Animator, Held, Motion, row_of};
use gm_model::clips::{ClipSet, hold};
use gm_model::grip::{Grip, Hull, Rig};
use gm_model::hand::{self, HAFT, HandShape, Hands};
use gm_model::manifest::{AvatarEntry, Manifest};
use gm_model::raster::ModelSoup;
use gm_model::rest::{self, Fit, Ground, Rest};
use gm_model::rig::{self, BONES, bone};
use gm_model::stow::{Back, Outline};
use gm_model::{Model, Pose, skin_matrices};

use crate::looks::Looks;

/// The client's frame.
pub const DT: f32 = 1.0 / 60.0;
/// A run and a walk, units a second.
pub const RUN: f32 = 290.0;
pub const WALK: f32 = 60.0;

/// One body of the bundle, as the count and the sheets need it.
pub struct Body {
    pub key: String,
    pub model: Model,
    pub soup: ModelSoup,
    pub pivots: [Vec3; BONES],
    pub fit: Fit,
    pub hands: Hands,
    pub hull: Hull,
    pub back: Back,
    closed: Mutex<hand::Solved>,
    pub solid: count::Solid,
}

pub struct Prop {
    pub model: Model,
    pub soup: ModelSoup,
    pub outline: Outline,
    pub reach: (Vec3, Vec3),
    pub haft: count::Haft,
    pub points: Vec<Vec3>,
}

/// A weapon as it is carried here: a shield with a sword, a book with a wand.
#[derive(Clone)]
pub struct Weapon {
    pub key: String,
    pub right: String,
    pub off: Option<String>,
    /// A firearm: reloaded, and never on the back (LOOK.md 6.7).
    pub fires: bool,
    /// The abilities it acts, the primary first.
    pub acts: Vec<(String, Ability)>,
}

impl Weapon {
    /// Judged in the left hand.
    pub fn on_arm(&self) -> bool {
        self.off.is_some()
    }
}

pub struct World {
    pub set: ClipSet,
    pub bodies: Arc<Vec<Body>>,
    pub props: Arc<BTreeMap<String, Prop>>,
    pub weapons: Arc<Vec<Weapon>>,
    /// The content the bodies act by.
    pub pack: Arc<ContentPack>,
}

/// So long in a stance of the server's word, at a ground speed.
#[derive(Clone, Copy)]
pub struct Beat {
    pub state: u8,
    pub secs: f32,
    pub speed: f32,
}

/// Something a body does with a weapon, from its first beat to its last.
pub struct Stance {
    pub name: String,
    pub beats: Vec<Beat>,
    /// Counted from this second on (the settling before it is not).
    pub from: f32,
    pub act: Option<(Act, String)>,
    pub sheathed: bool,
    pub crouched: bool,
    /// The moments drawn: a name and the second.
    pub shots: Vec<(String, f32)>,
}

/// The hands of a body on the ground, and which of them has let go of what it put away.
pub type OnGround = ([HandShape; 2], [bool; 2]);

/// One drawn frame.
pub struct Frame {
    /// The body's pose with its hands closed, and the bones as it puts them.
    pub pose: Pose,
    pub skin: [Mat4; BONES],
    pub right: Mat4,
    pub left: Mat4,
    /// The right hand's prop is on the back.
    pub back: bool,
    /// The second hand is asked to be on the haft in this frame: by its beat, and not
    /// while the hand is on its way there (a fade's length after a beat begins to ask).
    pub both: bool,
    /// The body is on the ground, or on its way there or up.
    pub laid: bool,
}

/// A file of a bundle, written or not yet: by its name in the manifest.
pub type Files<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

fn load(built: Files<'_>, file: &str) -> Result<Model, String> {
    Model::decode(&built(file)?).map_err(|e| format!("{file}: {e}"))
}

impl World {
    /// The world of a bundle's files, on the disk or as they were just built.
    /// `keys`: props; none: every one a hold names. `bodies`: none: those of `bodies.toml`.
    pub fn of(
        content: &Path,
        built: Files<'_>,
        keys: &[String],
        bodies: &[String],
    ) -> Result<World, String> {
        let words = |e: &dyn std::fmt::Display| e.to_string();
        let manifest = Manifest::decode(&built("manifest.gmc")?).map_err(|e| words(&e))?;
        let clips = manifest.clips.as_ref().ok_or("the bundle has no clips")?;
        let set = ClipSet::decode(&built(&clips.file)?).map_err(|e| words(&e))?;
        let pack = crate::load_dir(content, TickRate::COMBAT).map_err(|e| words(&e))?;
        let looks = Looks::load_dir(content).map_err(|e| words(&e))?;
        let bodies: Vec<String> = if bodies.is_empty() {
            pack.bodies.iter().map(|b| b.key.clone()).collect()
        } else {
            bodies.to_vec()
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
                let a = look(key).ok_or(format!("no body `{key}` in the bundle"))?;
                Ok(Body::new(key, load(built, &a.file)?))
            })
            .collect::<Result<Vec<Body>, String>>()?;
        let keys = if keys.is_empty() {
            held_keys(&set, &looks)
        } else {
            keys.to_vec()
        };
        let mut props = BTreeMap::new();
        let mut weapons = Vec::new();
        for key in keys {
            let weapon = weapon(&key, &pack, &looks);
            for held in [Some(&weapon.right), weapon.off.as_ref()] {
                let Some(held) = held.filter(|k| !props.contains_key(*k)) else {
                    continue;
                };
                let entry = manifest.props.iter().find(|p| p.key == *held);
                let entry = entry.ok_or(format!("no prop `{held}` in the bundle"))?;
                props.insert(held.clone(), Prop::new(load(built, &entry.file)?));
            }
            weapons.push(weapon);
        }
        if bodies.is_empty() || weapons.is_empty() {
            return Err("no such body or weapon in the bundle".into());
        }
        Ok(World {
            set,
            bodies: Arc::new(bodies),
            props: Arc::new(props),
            weapons: Arc::new(weapons),
            pack: Arc::new(pack),
        })
    }

    /// The same bodies and weapons with other rows: those of a table that is being changed.
    pub fn with(&self, set: ClipSet) -> World {
        World {
            set,
            bodies: self.bodies.clone(),
            props: self.props.clone(),
            weapons: self.weapons.clone(),
            pack: self.pack.clone(),
        }
    }

    /// The grip's row of a prop (LOOK.md 6.3), when the set has the table.
    pub fn grip(&self, key: &str) -> Option<Grip> {
        self.set.grip_of(key).copied()
    }

    /// What a stance does: its first beat that is neither standing nor striding, else its
    /// stride, else its standing.
    fn does(stance: &Stance) -> Option<Beat> {
        let mut does = stance.beats.iter().filter(|b| b.state != anim::IDLE);
        let acts = does.clone().find(|b| b.state != anim::RUN);
        acts.or_else(|| does.next())
            .or(stance.beats.first())
            .copied()
    }

    /// Whether the second hand is to be on it too. By the content's own word, its row of
    /// grips.toml (EQUIPMENT.md 5.3): a thing with a second point is held in both in its
    /// hold's stance where the stance is of two hands, and in the states its hold names (a
    /// great weapon always; a staff in a blow and in the guard, it stands in one hand between
    /// them and casts with one; a bow never, the right hand draws). Not on the way to the
    /// ground, and not on the back.
    pub fn both(&self, weapon: &Weapon, stance: &Stance) -> bool {
        Self::does(stance).is_some_and(|beat| self.asked(weapon, stance, &beat))
    }

    /// The same for one beat of a stance: a staff's blow is both hands', the standing before
    /// and after it one's.
    fn asked(&self, weapon: &Weapon, stance: &Stance, beat: &Beat) -> bool {
        let sits = stance.beats.iter().any(|b| b.state == anim::SIT);
        let grip = self.grip(&weapon.key).filter(|g| g.second.is_some());
        // (On a path, by the path's word: LOOK.md 6.8. In a row that holds it in both
        // hands, `two` of a `[[play]]` row, by the row's: EQUIPMENT.md 5.3.)
        let row = anim::acts(beat.state)
            .then(|| row_of(&self.set, beat.state, &self.motion(None, weapon, stance)))
            .flatten();
        let path = row.and_then(|row| self.set.blows.get(row.path as usize));
        let by_row = row.is_some_and(|row| row.flags & gm_model::clips::play::TWO != 0);
        !weapon.on_arm()
            && !sits
            && !stance.sheathed
            && grip.is_some_and(|g| match path {
                Some(blow) => blow.two,
                None => by_row || g.two_handed(beat.state, true),
            })
    }

    /// The clip a stance is drawn from, as `Animator` picks it.
    pub fn clip(&self, weapon: &Weapon, stance: &Stance) -> String {
        let motion = self.motion(None, weapon, stance);
        // What it does, before the ground it does it over.
        let does = Self::does(stance).filter(|b| b.state != anim::IDLE);
        let Some(beat) = does else {
            let row = self
                .set
                .play(anim::IDLE, motion.hold, None, None, None)
                .and_then(|p| self.set.clip_of(p));
            return row.map_or("-", |c| &c.key).into();
        };
        let row = row_of(&self.set, beat.state, &motion);
        match row.and_then(|p| self.set.clip_of(p)) {
            _ if beat.state == anim::RUN => {
                // (Under a stride the holding arm is its hold's stance, where it has one.)
                let grip = self.grip(&weapon.key).filter(|_| !stance.sheathed);
                match grip.is_some_and(|g| g.carried(anim::RUN)) {
                    true => "stride+stance".into(),
                    false => "stride".into(),
                }
            }
            Some(c) => c.key.clone(),
            None => "-".into(),
        }
    }

    fn motion<'a>(
        &'a self,
        held: Option<Held<'a>>,
        weapon: &'a Weapon,
        stance: &'a Stance,
    ) -> Motion<'a> {
        Motion {
            held: held.filter(|_| !stance.sheathed),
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
    pub fn play(&self, body: &Body, weapon: &Weapon, stance: &Stance) -> Vec<Frame> {
        // What the hands hold is held as its rows say, on this body's own arms.
        let grips = (
            self.grip(&weapon.right),
            weapon.off.as_ref().and_then(|k| self.grip(k)),
        );
        let held = Held {
            rig: body.rig(),
            right: grips.0.as_ref(),
            off: grips.1.as_ref(),
        };
        let motion = self.motion(Some(held), weapon, stance);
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
        // From when each beat asks for the second hand: the start of the run of beats that
        // ask which it is in (a body appears with its hands where they belong: the first
        // beat's are on at once).
        let asks: Vec<bool> = (stance.beats.iter())
            .map(|b| self.asked(weapon, stance, b))
            .collect();
        let since = |at: usize| {
            let first = (0..=at).rev().take_while(|k| asks[*k]).last()?;
            Some(match first {
                0 => f32::MIN,
                k => ends[k - 1] + gm_model::anim::FADE_SECS + DT,
            })
        };
        (0..frames)
            .map(|n| {
                let t = (n as f32 + 0.5) * DT;
                let at = ends.iter().position(|e| t < *e);
                let at = at.unwrap_or(stance.beats.len() - 1);
                let beat = stance.beats[at];
                let both = since(at).is_some_and(|from| t >= from);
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
                let mut p = animator.advance_motion(
                    state,
                    stance.crouched && !laid,
                    DT,
                    moved,
                    0.0,
                    hips,
                    0.0,
                    motion,
                );
                let under = p;
                if laid {
                    rest.lay(beat.state, DT, &mut p, |u, t| {
                        (body.fit).resting(u, t, 0.0, false, &Ground::LEVEL)
                    });
                }
                let second = motion.held.is_some() && !laid && animator.second_on();
                let stowed = (stance.sheathed || laid)
                    .then(|| self.stowed(body, weapon, (&rest, &under), &mut p, stance.sheathed));
                let station = |k: &String| self.grip(k).unwrap_or_default().back.station;
                let free = |k: Option<&String>| laid && k.is_none_or(|k| rest.freed(station(k)));
                let free = [free(Some(&weapon.right)), free(weapon.off.as_ref())];
                let down = laid.then(|| (rest.hands(), free));
                Frame {
                    both,
                    ..self.frame(body, weapon, &p, (stance.sheathed, down, second), stowed)
                }
            })
            .collect()
    }

    /// Where the props lie that are put away, or on their way there, the hands with them.
    fn stowed(
        &self,
        body: &Body,
        weapon: &Weapon,
        (rest, under): (&Rest, &Pose),
        p: &mut Pose,
        sheathed: bool,
    ) -> [Mat4; 2] {
        let held = |key: &String, off: bool| rest::Held {
            grip: self.grip(key).unwrap_or_default(),
            outline: &self.props[key].outline,
            off,
            in_hand: !sheathed || off,
        };
        let held = [
            Some(held(&weapon.right, false)),
            weapon.off.as_ref().map(|k| held(k, true)),
        ];
        rest.put_away(p, under, (&body.rig(), &[&body.back]), &Ground::LEVEL, held)
    }

    /// Where the props of a posed body are drawn: the client's own attaches. `second`: the
    /// second hand is on a two-hander's haft (the player says so); `down`: the hands of a body
    /// that is on the ground, and which of them has let go; `stowed`: where what is put
    /// away lies.
    pub fn frame(
        &self,
        body: &Body,
        weapon: &Weapon,
        p: &Pose,
        (sheathed, down, second): (bool, Option<OnGround>, bool),
        stowed: Option<[Mat4; 2]>,
    ) -> Frame {
        // (The hands closed as the client closes them: MODELS.md 9.2. Round what they hold,
        // at its row's radius; a bow is the left hand's.)
        let on_back = sheathed || down.is_some_and(|(_, free)| free[0]);
        let grip = self.grip(&weapon.right);
        let round = |radius: f32| HandShape::Round { radius };
        let main = round(grip.map_or(HAFT, |g| g.radius));
        let other = match grip.and_then(|g| g.second) {
            _ if weapon.on_arm() => round(HAFT),
            Some(point) if second => round(point.radius),
            _ => HandShape::Relaxed,
        };
        let left = grip.is_some_and(|g| g.left);
        let mut shapes = if left { [other, main] } else { [main, other] };
        if sheathed {
            shapes[usize::from(left)] = HandShape::Relaxed;
        }
        // (On the ground a hand that has let go is the resting pose's.)
        if let Some((resting, free)) = down {
            let free = if left { [true, free[0]] } else { free };
            for ((shape, resting), free) in shapes.iter_mut().zip(resting).zip(free) {
                if free {
                    *shape = resting;
                }
            }
        }
        let mut closed = body.closed.lock().expect("the hands");
        let p = hand::shaped_with(&mut closed, &body.hands, shapes, *p);
        drop(closed);
        let skin = skin_matrices(&body.pivots, body.model.bone_mask, &p);
        let rig = body.rig();
        let off = weapon.off.as_ref().and_then(|k| self.grip(k));
        let [right, left] = stowed.unwrap_or_else(|| {
            let grip = grip.unwrap_or_default();
            [
                grip.attach(grip.hand(false), &rig, &skin),
                off.unwrap_or_default().attach(true, &rig, &skin),
            ]
        });
        Frame {
            pose: p,
            left,
            right,
            skin,
            back: on_back,
            both: false,
            laid: stowed.is_some(),
        }
    }

    /// The stances of a weapon: those the sheets draw first, then what is only counted.
    pub fn stances(&self, body: &Body, weapon: &Weapon) -> Vec<Stance> {
        let beat = |state, secs, speed| Beat { state, secs, speed };
        let plain = |name: &str, beats: Vec<Beat>, from: f32, shots: Vec<(String, f32)>| Stance {
            name: name.into(),
            beats,
            from,
            act: None,
            sheathed: false,
            crouched: false,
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
            runs.clone().collect(),
        ));
        all.push(plain(
            "rest",
            vec![beat(anim::IDLE, 0.3, 0.0), beat(anim::SIT, 2.0, 0.0)],
            0.3,
            shot("rest", 2.0),
        ));
        all.push(plain(
            "rise",
            vec![
                beat(anim::IDLE, 0.3, 0.0),
                beat(anim::SIT, 1.0, 0.0),
                beat(anim::RISE, rest::UP_SECS, 0.0),
                beat(anim::IDLE, 0.3, 0.0),
            ],
            1.3,
            vec![],
        ));
        all.push(plain("walk", vec![beat(anim::RUN, 2.0, WALK)], 0.6, vec![]));
        if let Some((key, ability)) = weapon.acts.first() {
            all.push(blow(key, ability, RUN, false));
        }
        if weapon.fires {
            let beats = vec![beat(anim::IDLE, 0.3, 0.0), beat(anim::RELOAD, 1.0, 0.0)];
            all.push(plain("reload", beats, 0.3, vec![]));
        } else if !weapon.on_arm() {
            for (name, state, speed) in
                [("idle_back", anim::IDLE, 0.0), ("run_back", anim::RUN, RUN)]
            {
                let shots = if speed > 0.0 {
                    runs.clone().collect()
                } else {
                    shot("idle", 0.7)
                };
                let mut s = plain(
                    name,
                    vec![beat(state, 0.6 + 2.0 * stride, speed)],
                    0.6,
                    shots,
                );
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
        crouched: false,
        shots,
    }
}

/// Everything a hand holds, by its prop's key: what `[holds]` names, and the models of the
/// weapons and shields of `items.toml` that it does not.
fn held_keys(set: &ClipSet, looks: &Looks) -> Vec<String> {
    let mut keys: Vec<String> = set.holds.iter().map(|(k, _)| k.clone()).collect();
    for t in looks.templates.iter().filter(|t| !t.retired) {
        let Some(model) = &t.model else { continue };
        if matches!(t.kind.as_str(), "weapon" | "shield") && !keys.contains(model) {
            keys.push(model.clone());
        }
    }
    keys
}

/// What a weapon is held with and acts, all of it read from the content. What its template puts
/// in the left hand is carried with the weapon a body starts with beside it, else the one a
/// preset `holds` beside it, else that of the first body that starts with anything there. It
/// acts every ability that names it as its `prop` and those it brings as a second move.
fn weapon(key: &str, pack: &ContentPack, looks: &Looks) -> Weapon {
    let of = |id: &str| looks.templates.iter().find(|t| t.key == id);
    let mine = looks
        .templates
        .iter()
        .find(|t| t.model.as_deref() == Some(key));
    let left = mine.filter(|t| t.held == "left");
    let model = |id: &str| of(id).and_then(|t| t.model.clone());
    let beside = left.and_then(|t| {
        let starts = || pack.bodies.iter().map(|b| &b.start);
        let presets = looks.builds.iter().map(|b| &b.worn);
        let preset = || {
            let mut with = presets.filter(|w| w.off.as_ref() == Some(&t.key));
            with.find_map(|w| w.holds.as_deref().and_then(model))
        };
        let started = starts().find(|s| s.off == t.key);
        let any = || starts().find(|s| !s.off.is_empty());
        (started.and_then(|s| model(&s.weapon)))
            .or_else(preset)
            .or_else(|| any().and_then(|s| model(&s.weapon)))
    });
    let mut acts: Vec<&AbilityDef> = (looks.abilities.iter())
        .filter(|a| {
            let second = mine.and_then(|t| t.secondary.as_ref()) == Some(&a.key);
            let brought = a.secondary_of.iter().any(|k| k == key);
            !a.retired && (a.prop.as_deref() == Some(key) || second || brought)
        })
        .filter_map(|a| pack.abilities.iter().find(|d| d.key == a.key))
        .filter(|d| d.slot != Slot::Guard)
        .collect();
    // The primary first: of the element of the body that starts with it (the staff's bolt), else
    // the one of its own name.
    let bearer = pack
        .bodies
        .iter()
        .find(|b| model(&b.start.weapon).as_deref() == Some(key));
    let element = bearer.and_then(|b| b.element);
    acts.sort_by_key(|d| {
        let its = d.slot == Slot::Primary && d.aspect.is_some() && d.aspect == element;
        (!its, d.key != key, d.slot != Slot::Primary)
    });
    Weapon {
        key: key.into(),
        right: beside.clone().unwrap_or(key.into()),
        off: beside.map(|_| key.into()),
        fires: left.is_none() && acts.iter().any(|d| d.ability.firearm.is_some()),
        acts: (acts.iter())
            .map(|d| (d.key.clone(), d.ability.clone()))
            .collect(),
    }
}

impl Body {
    fn new(key: &str, model: Model) -> Body {
        let soup = ModelSoup::new(&model);
        let pivots = model.pivots.map(Vec3::from);
        Body {
            key: key.into(),
            fit: Fit::of_model(&model),
            hands: Hands::of_model(&model),
            closed: Mutex::default(),
            solid: count::Solid::new(&soup, &pivots),
            hull: Hull::of_model(&model),
            back: Back::of_model(&model),
            soup,
            pivots,
            model,
        }
    }

    /// The body as the grips are solved on it (LOOK.md 6.3).
    pub fn rig(&self) -> Rig<'_> {
        Rig {
            pivots: &self.pivots,
            mask: self.model.bone_mask,
            hull: self.hull,
            hands: Some(self.hands),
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
            outline: Outline::of_model(&model),
            reach,
            soup,
            model,
        }
    }
}

/// `work` on every item, on every core; the results in the items' order.
pub fn each<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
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

/// What the count is held to (`over`): the build's and the check's word.
pub mod ceilings {
    /// What the count may find by weapon, over every body and stance: frames in the head, in
    /// the trunk, the right hand off, the left hand off. **Lower a number when a pose is
    /// mended; never raise one.** A weapon with no line here may show nothing at all.
    /// (2026-12-27, origin/main a4d26e88: what the owner saw, before the grips were remade:
    /// `campaign/shots/GRIP/before/counts.tsv`. Measured again the same day with a grip's row a
    /// prop, a stance a hold, the second hand solved on each body and the haft seated on the palm
    /// (LOOK.md 6.3): over all weapons 10,032 frames in the head became 1,015, 26,442 in the
    /// trunk 6,032, and 26,752 with the left hand off 509. Against that before set these are
    /// HIGHER, and are named so that nobody takes it for the rule: greatsword in the head 10 to
    /// 102, claymore in the head 0 to 59 and in the trunk 103 to 212, warhammer in the head 1 to
    /// 11 and in the trunk 37 to 44, scythe in the head 0 to 15, maul in the head 17 to 28. Both
    /// hands are on a great weapon through its whole blow now, which draws it nearer in the
    /// wind-up, and its blade is in the head or the trunk for a few frames more than it was in one
    /// hand; the blow is a clip written for one hand, which the weapon's own path is to take the
    /// place of. What has a long haft is carried in a mixed grip, the hands apart (EQUIPMENT.md
    /// 3). What is put away, or on its way there or back, is in nobody since `gm_model::stow`
    /// (LOOK.md 6.7): `nothing_put_away_is_in_the_ground_the_head_or_the_trunk`.
    /// Later that night, with the blows on their weapons' paths and what is held kept out of
    /// its holder (LOOK.md 6.8), NOTHING is left in any stance of any weapon but the tower
    /// shield's bash: its board's edge in a small body's trunk 38 frames and head 5 (227 and
    /// 10 before). Sword 71 and 83, katana 45 and 23, axe 115 and 87, dagger 26, great sword
    /// 102 and 439, claymore 59 and 212, great axe 130 and 31, war hammer 11 and 44, scythe
    /// 15 and 35, maul 28 and 104, all to nothing; and the staves' left hand 465 and 32 to
    /// nothing, which is the count's own mending as much as the staff's: it asks for the
    /// second hand beat by beat now, and not while that hand is on its way (a staff stands
    /// in one hand before and after its blow).)
    pub const CEILINGS: &[(&str, [usize; 4])] = &[
        ("sword", [0, 0, 0, 0]),
        ("katana", [0, 0, 0, 0]),
        ("axe", [0, 0, 0, 0]),
        ("mace", [0, 0, 0, 0]),
        ("hammer", [0, 0, 0, 0]),
        ("practice_sword", [0, 0, 0, 0]),
        ("bow", [0, 0, 0, 0]),
        ("dagger", [0, 0, 0, 0]),
        ("focus", [0, 0, 0, 0]),
        ("crossbow", [0, 0, 0, 0]),
        ("musket", [0, 0, 0, 0]),
        ("pistol", [0, 0, 0, 0]),
        ("greatsword", [0, 0, 0, 0]),
        ("claymore", [0, 0, 0, 0]),
        ("greataxe", [0, 0, 0, 0]),
        ("warhammer", [0, 0, 0, 0]),
        ("scythe", [0, 0, 0, 0]),
        ("maul", [0, 0, 0, 0]),
        ("shield", [0, 0, 0, 0]),
        ("buckler", [0, 0, 0, 0]),
        ("tower_shield", [5, 38, 0, 0]),
        ("spear", [0, 0, 0, 0]),
        ("staff", [0, 0, 0, 0]),
        ("thorn_staff", [0, 0, 0, 0]),
        ("wand", [0, 0, 0, 0]),
    ];
    /// Frames a number may be over by: another machine's rounding.
    pub const GIVE: usize = 3;
}

/// What the build refuses a table for: so many frames of a weapon in its holder, or without a
/// hand that should be on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Over {
    pub weapon: String,
    /// `in the head`, `in the trunk`, `right hand off`, `left hand off`.
    pub what: &'static str,
    pub frames: usize,
    pub most: usize,
}

impl std::fmt::Display for Over {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Over {
            weapon,
            what,
            frames,
            most,
        } = self;
        write!(f, "{weapon}: {frames} frames {what}, at most {most}")
    }
}

/// What the count finds over its ceilings: the build's word.
pub fn over(totals: &[count::Total]) -> Vec<Over> {
    const WHAT: [&str; 4] = [
        "in the head",
        "in the trunk",
        "right hand off",
        "left hand off",
    ];
    let mut over = Vec::new();
    for (key, found) in totals {
        let most = ceilings::CEILINGS.iter().find(|(k, _)| k == key);
        let most = most.map_or([0; 4], |(_, n)| *n);
        for ((what, n), most) in WHAT.iter().zip(&found[1..]).zip(most) {
            if *n > most + ceilings::GIVE {
                over.push(Over {
                    weapon: key.clone(),
                    what,
                    frames: *n,
                    most,
                });
            }
        }
    }
    over
}
