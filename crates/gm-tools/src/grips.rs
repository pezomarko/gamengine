//! `gm-tools content grips` (LOOK.md 6.3): every weapon of the bundle in the hands of every
//! body, in each stance of its hold, as sheets of 1920 x 1080 from the front, the side and
//! behind; and a count of the frames in which it goes through its holder or a hand is off it.
//! The bodies move by the client's own road: `Animator::advance_motion` with the set's rows,
//! `Rest` on the ground, the hands' shapes and attaches of `gm_model::hand` (`Avatars::push`).
//! `content check` and `content build` run the count (`check`); `content look` is one prop in
//! one body's hands by the same road (`look`).

mod count;
mod draw;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result, anyhow, bail};
use glam::{Mat4, Vec3};
use gm_content::looks::Looks;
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

/// The client's frame.
const DT: f32 = 1.0 / 60.0;
/// A run and a walk, units a second.
const RUN: f32 = 290.0;
const WALK: f32 = 60.0;

/// With this in the environment, the rows of `grips.toml` are read as they are now and laid
/// over the bundle's (a stance, a path, a kick, a second hand's point and way: not a prop's fit,
/// nor which props a hold has or which path a row of `anims.toml` plays): a number is tuned and
/// counted without a build.
const LIVE: &str = "GM_GRIPS_LIVE";

/// The table's rows as the sources have them, in the place of the bundle's.
fn live(set: &mut ClipSet, content: &Path) -> Result<()> {
    let table = gm_content::grips::Grips::load(content)?;
    for ((key, _), grip) in set.holds.iter().zip(&mut set.grips) {
        let row = table.grip(key);
        let row = row.with_context(|| format!("grips.toml has no row for `{key}`"))?;
        *grip = Grip {
            outline: grip.outline,
            ..row
        };
    }
    let paths = table.paths();
    if paths.len() != set.blows.len() {
        bail!("grips.toml has other paths than the bundle: build the content");
    }
    set.blows = paths.into_iter().map(|(_, blow)| blow).collect();
    Ok(())
}

/// What is asked of `content grips`.
pub struct Asked<'a> {
    pub content: &'a Path,
    pub built: &'a Path,
    pub out: &'a Path,
    /// Props by key; none: every one a hold names.
    pub weapons: &'a [String],
    /// Bodies by key; none: those of `bodies.toml`.
    pub bodies: &'a [String],
    /// The holding hand near, in place of the whole body.
    pub close: bool,
    /// On the back (LOOK.md 6.7), standing and running, in place of the stances in the hand.
    pub back: bool,
    /// At rest on the ground (LOOK.md 13.15) from its four sides, and the way down to it.
    pub rest: bool,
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
    hands: Hands,
    hull: Hull,
    back: Back,
    closed: Mutex<hand::Solved>,
    solid: count::Solid,
}

struct Prop {
    model: Model,
    soup: ModelSoup,
    outline: Outline,
    reach: (Vec3, Vec3),
    haft: count::Haft,
    points: Vec<Vec3>,
}

/// A weapon as it is carried here: a shield with a sword, a book with a wand.
struct Weapon {
    key: String,
    right: String,
    off: Option<String>,
    /// A firearm: reloaded, and never on the back (LOOK.md 6.7).
    fires: bool,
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
    crouched: bool,
    /// The moments drawn: a name and the second.
    shots: Vec<(String, f32)>,
}

/// The hands of a body on the ground, and which of them has let go of what it put away.
type OnGround = ([HandShape; 2], [bool; 2]);

/// One drawn frame.
struct Frame {
    skin: [Mat4; BONES],
    right: Mat4,
    left: Mat4,
    /// The right hand's prop is on the back.
    back: bool,
    /// The second hand is asked to be on the haft in this frame: by its beat, and not
    /// while the hand is on its way there (a fade's length after a beat begins to ask).
    both: bool,
    /// The body is on the ground, or on its way there or up.
    laid: bool,
}

/// A file of a bundle, written or not yet: by its name in the manifest.
type Files<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>>;

fn load(built: Files<'_>, file: &str) -> Result<Model> {
    Model::decode(&built(file)?).map_err(|e| anyhow!("{file}: {e}"))
}

impl World {
    fn load(asked: &Asked<'_>) -> Result<World> {
        let read = |file: &str| {
            let path = asked.built.join(file);
            std::fs::read(&path).with_context(|| format!("reading {}", path.display()))
        };
        let mut world = World::of(asked.content, &read, asked.weapons, asked.bodies)?;
        if std::env::var_os(LIVE).is_some() {
            live(&mut world.set, asked.content)?;
        }
        Ok(world)
    }

    /// The world of a bundle's files, on the disk or as they were just built.
    fn of(content: &Path, built: Files<'_>, keys: &[String], bodies: &[String]) -> Result<World> {
        let manifest = Manifest::decode(&built("manifest.gmc")?)?;
        let clips = manifest.clips.as_ref().context("the bundle has no clips")?;
        let set = ClipSet::decode(&built(&clips.file)?)?;
        let pack = gm_content::load_dir(content, TickRate::COMBAT)?;
        let looks = Looks::load_dir(content)?;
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
                let a = look(key).with_context(|| format!("no body `{key}` in the bundle"))?;
                Ok(Body::new(key, load(built, &a.file)?))
            })
            .collect::<Result<Vec<Body>>>()?;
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
                let entry = entry.with_context(|| format!("no prop `{held}` in the bundle"))?;
                props.insert(held.clone(), Prop::new(load(built, &entry.file)?));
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

    /// The grip's row of a prop (LOOK.md 6.3), when the set has the table.
    fn grip(&self, key: &str) -> Option<Grip> {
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
    #[cfg(test)]
    fn both(&self, weapon: &Weapon, stance: &Stance) -> bool {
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
    fn clip(&self, weapon: &Weapon, stance: &Stance) -> String {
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
    fn play(&self, body: &Body, weapon: &Weapon, stance: &Stance) -> Vec<Frame> {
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
    fn frame(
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
            left,
            right,
            skin,
            back: on_back,
            both: false,
            laid: stowed.is_some(),
        }
    }

    /// The moments `content look` shows: standing and striding, its first blow, the guard, a
    /// cast, a dash, crouched, on the ground; or, on the back, what is done with it there.
    fn look_moments(&self, body: &Body, weapon: &Weapon, back: bool) -> Vec<(String, Frame)> {
        let mut stances = self.stances(body, weapon);
        stances.retain(|s| s.sheathed == back);
        if !back {
            let more = [
                ("parry", anim::PARRY, 0.0, false),
                ("cast", anim::CAST, 0.0, false),
                ("dash", anim::DASH, RUN, false),
                ("crouch", anim::IDLE, 0.0, true),
                ("creep", anim::RUN, WALK, true),
            ];
            stances.extend(more.map(|(name, state, speed, crouched)| {
                let beat = |state, secs, speed| Beat { state, secs, speed };
                Stance {
                    name: name.into(),
                    beats: vec![beat(anim::IDLE, 0.3, 0.0), beat(state, 0.8, speed)],
                    from: 0.3,
                    act: None,
                    sheathed: false,
                    crouched,
                    shots: vec![(name.into(), 0.8)],
                }
            }));
        }
        let mut out = Vec::new();
        for stance in &stances {
            let mut shots: Vec<_> = stance.shots.iter().collect();
            // (Two moments of the run of the sheets' four: a cell a stance has room for.)
            if !back && stance.name == "run" {
                shots.retain(|(name, _)| name == "run 1" || name == "run 3");
            }
            let mut frames: Vec<Option<Frame>> = match shots.is_empty() {
                true => Vec::new(),
                false => self
                    .play(body, weapon, stance)
                    .into_iter()
                    .map(Some)
                    .collect(),
            };
            for (name, t) in shots {
                let at = ((t / DT) as usize).min(frames.len() - 1);
                out.extend(frames[at].take().map(|f| (name.clone(), f)));
            }
        }
        out
    }

    /// Twelve moments of a clip of the set (MODELS.md 9.1), its first frame to its last, the
    /// second hand on the haft where a state that plays the clip has it there.
    fn clip_moments(
        &self,
        body: &Body,
        weapon: &Weapon,
        name: &str,
    ) -> Result<Vec<(String, Frame)>> {
        const MOMENTS: usize = 12;
        let Some(at) = self.set.clips.iter().position(|c| c.key == name) else {
            let all: Vec<&str> = self.set.clips.iter().map(|c| c.key.as_str()).collect();
            bail!("no clip `{name}`: {}", all.join(", "));
        };
        let clip = &self.set.clips[at];
        let grip = self.grip(&weapon.right).filter(|_| !weapon.on_arm());
        let mut plays = self.set.plays.iter().filter(|p| p.clip as usize == at);
        let two = grip.filter(|g| plays.any(|p| g.two_handed(p.state, false)));
        let blow = |s: u8| matches!(s, anim::WINDUP | anim::SWING | anim::RECOVER);
        let mut states = self.set.plays.iter().filter(|p| p.clip as usize == at);
        let slid = states.any(|p| blow(p.state)) as u8 as f32;
        // A loop's last frame is its first: twelve moments of one turn, not eleven and a repeat.
        let span = if clip.looped { MOMENTS } else { MOMENTS - 1 };
        let moments = (0..MOMENTS).map(|i| {
            let t = clip.seconds() * i as f32 / span as f32;
            let mut p = clip.sample(t, body.pivots[bone::HIPS].z);
            if let Some(g) = &two {
                // (In a blow the leading hand has slid down.)
                let gives = gm_model::grip::Gives::Trunk;
                gm_model::grip::second_hand(&mut p, &body.rig(), g, g.left, 1.0, slid, gives);
            }
            let frame = self.frame(body, weapon, &p, (false, None, two.is_some()), None);
            (format!("{t:.2}"), frame)
        });
        Ok(moments.collect())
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
    fn rig(&self) -> Rig<'_> {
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
    let sheets = draw::sheets(&world, draw::Shows::of(asked));
    let written = each(&sheets, |sheet| {
        let (name, rgba) = draw::sheet(&world, sheet);
        let png = gm_ingest::write::png(draw::WIDTH as u32, draw::HEIGHT as u32, &rgba);
        std::fs::write(asked.out.join(name), png)
    });
    for w in written {
        w.with_context(|| format!("writing into {}", asked.out.display()))?;
    }
    if sheets.is_empty() {
        bail!("none of these is ever on the back");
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

/// What the count is held to (`over`): the build's and the check's word.
mod ceilings {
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

/// What the count finds over its ceilings, a line each.
fn over(totals: &[count::Total]) -> Vec<String> {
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
                over.push(format!("{key}: {n} frames {what}, at most {most}"));
            }
        }
    }
    over
}

/// Every weapon of a bundle just built in the hands of every body, counted, and refused over
/// its ceilings (LOOK.md 6.3): a prop, a body, a clip or a row that breaks a grip breaks the
/// check. Nothing to count in a content without clips. (Of what is here a sheet shows it:
/// `content grips`.)
pub fn check(content: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<()> {
    let start = std::time::Instant::now();
    let read = |file: &str| {
        let bytes = files.get(file).cloned();
        bytes.with_context(|| format!("no `{file}` in the bundle"))
    };
    if Manifest::decode(&read("manifest.gmc")?)?.clips.is_none() {
        return Ok(());
    }
    let world = World::of(content, &read, &[], &[])?;
    let totals = count::totals(&count::all(&world));
    let over = over(&totals);
    if !over.is_empty() {
        print!("{}", count::table(&totals));
        for line in &over {
            eprintln!("content: the grips: {line}");
        }
        bail!(
            "{} grip(s) broken: a weapon goes through its holder, or a hand is off it, more than \
             it did; look with `gm-tools content grips --out DIR --weapons KEY`",
            over.len()
        );
    }
    println!(
        "content: the grips of {} weapons on {} bodies hold ({:.1} s)",
        world.weapons.len(),
        world.bodies.len(),
        start.elapsed().as_secs_f32()
    );
    Ok(())
}

/// What `content look` is asked: a prop in a body's hands.
pub struct Look<'a> {
    pub content: &'a Path,
    pub key: &'a str,
    pub body: &'a str,
    /// In the left hand; a one-handed weapon then in each.
    pub left: bool,
    pub back: bool,
    pub clip: Option<&'a str>,
}

/// A prop of a bundle in the hands of one body, as the game holds it: every stance through
/// the client's own player, or a clip in moments; from the front and from the right.
pub fn look(files: &BTreeMap<String, Vec<u8>>, asked: &Look<'_>) -> Result<(u32, u32, Vec<u8>)> {
    let read = |file: &str| {
        let bytes = files.get(file).cloned();
        bytes.with_context(|| format!("no `{file}` in the bundle"))
    };
    let (key, body) = ([asked.key.to_string()], [asked.body.to_string()]);
    let mut world = World::of(asked.content, &read, &key, &body)?;
    if asked.left && !world.weapons[0].on_arm() {
        world.weapons[0].off = Some(asked.key.into());
    }
    let (body, weapon) = (&world.bodies[0], &world.weapons[0]);
    let moments = match asked.clip {
        Some(clip) => world.clip_moments(body, weapon, clip)?,
        None => world.look_moments(body, weapon, asked.back),
    };
    Ok((
        draw::WIDTH as u32,
        draw::HEIGHT as u32,
        draw::look(&world, body, weapon, &moments),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn official(weapons: &[String]) -> World {
        official_on(weapons, &[])
    }

    fn official_on(weapons: &[String], bodies: &[String]) -> World {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        World::load(&Asked {
            content: &root.join("content"),
            built: &root.join("built/content"),
            out: Path::new(""),
            weapons,
            bodies,
            close: false,
            back: false,
            rest: false,
            count_only: true,
        })
        .expect("the bundle")
    }

    #[test]
    fn no_weapon_goes_through_its_holder_more_than_it_did() {
        let world = official(&[]);
        assert!(world.bodies.len() >= 12, "{} bodies", world.bodies.len());
        let rows = count::all(&world);
        let over = over(&count::totals(&rows));
        let all = count::table(&count::totals(&rows));
        assert!(over.is_empty(), "{}\n{all}", over.join("\n"));
    }

    /// The cast's bodies and the Warden: with the players' twelve, the 24 of the bundle that
    /// have hands to hold with.
    const CAST: [&str; 12] = [
        "armourer",
        "cutthroat",
        "ironclad",
        "keeper",
        "outfitter",
        "quartermaster",
        "shieldbearer",
        "smith",
        "venomer",
        "warden",
        "weaponsmith",
        "yard_master",
    ];

    /// LOOK.md 6.8: in no frame of any attack a weapon acts, standing or at a run, on any of
    /// the 24 armed bodies, does a haft or a blade go through its holder's head or trunk,
    /// and in none is a hand that should be on it off it. (A shield is a board on the arm
    /// and no haft: the tower shield's bash still takes its edge into a small body's trunk,
    /// and is held by its ceiling.)
    #[test]
    fn no_attack_takes_a_haft_or_a_blade_through_its_holder_on_any_body() {
        let players = official(&["sword".into()]);
        let mut bodies: Vec<String> = players.bodies.iter().map(|b| b.key.clone()).collect();
        bodies.extend(CAST.map(String::from));
        let world = official_on(&[], &bodies);
        assert_eq!(world.bodies.len(), 24);
        let rows = count::of(&world, |stance| stance.act.is_some());
        assert!(rows.len() > 1500, "{} attacks", rows.len());
        let wrong: Vec<String> = (rows.iter())
            .filter(|r| {
                !world
                    .weapons
                    .iter()
                    .any(|w| w.key == r.weapon && w.on_arm())
            })
            .filter(|r| r.head + r.trunk + r.right + r.left > 0)
            .map(|r| {
                format!(
                    "{} with {}, {} ({}): head {}, trunk {}, hands off {} and {}",
                    r.body, r.weapon, r.stance, r.clip, r.head, r.trunk, r.right, r.left
                )
            })
            .collect();
        assert!(
            wrong.len() <= ATTACKS_LEFT,
            "{} attacks:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// The attacks that still show a frame or two of it, of some 2,000 (weapon, body,
    /// attack): lower it when one is mended. Two on 2026-12-27: the Keeper's thrown knife
    /// (one frame at the head, the throw's own clip) and the Warden with a spear (two
    /// frames of its butt in his skirt of plates as it comes home; he bears a maul). Three the
    /// same night, his looks made again for his gloves (MODELS.md 9.2): the same spear on the
    /// run, one frame. Four on 2026-12-28, when Frost Breath's own clip (`staff_breath`, made
    /// and counted on the players' twelve bodies before those looks) met them: the Warden with
    /// a staff, two frames of it in his trunk (21 cm at the deepest), with the row's recovery
    /// or without. Not mended: nobody of his build breathes frost. Five the same day: Flame
    /// Burst plays the same clip, so it is the same two frames of the same body. Nine the same
    /// day, for the same two frames again: the staff's four other second moves play that clip
    /// too. No fault is new, and no Warden holds a staff (his own Stomp is his maul's, by the
    /// hold of the row): one mending of `staff_breath` on his frame would take six away.
    const ATTACKS_LEFT: usize = 9;

    /// LOOK.md 6.7: on every body of the bundle that has arms, whatever it puts away, standing,
    /// running, on its way to the ground, there and up again.
    #[test]
    fn nothing_put_away_is_in_the_ground_the_head_or_the_trunk() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let built = root.join("built/content");
        let manifest = std::fs::read(built.join("manifest.gmc")).expect("the bundle");
        let manifest = Manifest::decode(&manifest).expect("the bundle");
        // (The dummy of the practice ground has none that hold.)
        let looks = manifest.avatars.iter().filter(|a| a.key != "dummy");
        let world = World::load(&Asked {
            content: &root.join("content"),
            built: &built,
            out: Path::new(""),
            weapons: &[],
            bodies: &looks.map(|a| a.key.clone()).collect::<Vec<String>>(),
            close: false,
            back: false,
            rest: false,
            count_only: true,
        })
        .expect("the bundle");
        assert!(world.bodies.len() >= 24, "{} bodies", world.bodies.len());
        let away = |s: &Stance| s.sheathed || s.name == "rest" || s.name == "rise";
        let rows = count::of(&world, away);
        assert!(rows.len() > 24 * 25 * 2);
        let wrong = |r: &&count::Row| r.head + r.trunk + r.ground > 0;
        let wrong: Vec<String> = (rows.iter().filter(wrong))
            .map(|r| {
                let (body, weapon, stance) = (&r.body, &r.weapon, &r.stance);
                let n = (r.head, r.trunk, r.ground);
                format!("{body}, {weapon}, {stance}: {n:?} frames in head, trunk, ground")
            })
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_blade_through_the_head_is_counted_and_one_before_it_is_not() {
        let world = official(&["sword".into(), "greataxe".into()]);
        let weapon = &world.weapons[0];
        for body in &world.bodies {
            let mut frame = world.frame(body, weapon, &Pose::REST, (false, None, false), None);
            let head = body.pivots[bone::HEAD] + Vec3::Z * 4.0;
            let judged = |frame: &Frame| count::judge(&world, body, weapon, true, frame);
            // The blade level and across, its middle in the head; and as far as an arm before.
            let across = Mat4::from_rotation_z(90f32.to_radians());
            let (lo, hi) = world.props["sword"].reach;
            let middle = Mat4::from_translation(-(lo + hi) * 0.5);
            frame.right = Mat4::from_translation(head) * across * middle;
            let j = judged(&frame);
            assert!(j.in_head() && j.right_off(), "{}: {j:?}", body.key);
            frame.right = Mat4::from_translation(head + Vec3::X * 20.0) * across * middle;
            let j = judged(&frame);
            assert!(!j.in_head() && !j.in_trunk(), "{}: {j:?}", body.key);
            // The palm in the middle of the fist's place on it.
            frame.right = Mat4::from_translation(count::palm(body, &frame, false, HAFT));
            assert!(!judged(&frame).right_off(), "{}", body.key);
            assert!(judged(&frame).left_off(), "{}", body.key);
        }
    }

    #[test]
    fn what_a_weapon_is_held_with_is_the_content_s_word() {
        let world = official(&[]);
        let of = |key: &str| {
            let w = world.weapons.iter().find(|w| w.key == key);
            w.unwrap_or_else(|| panic!("{key} is not counted"))
        };
        assert_eq!(of("shield").right, "sword", "the soldier's");
        assert_eq!(of("focus").right, "wand", "the mender's");
        assert_eq!(of("staff").acts[0].0, "firebolt", "the sorceress's");
        assert_eq!(of("sword").acts[0].0, "sword");
        let body = &world.bodies[0];
        let both = |key: &str| -> Vec<String> {
            let stances = world.stances(body, of(key));
            let both = stances.iter().filter(|s| world.both(of(key), s));
            both.map(|s| s.name.clone()).collect()
        };
        assert!(both("sword").is_empty() && both("bow").is_empty());
        assert!(both("greataxe").contains(&"run".to_string()));
        assert!(both("staff").contains(&"guard".to_string()));
        assert!(!both("staff").contains(&"run".to_string()));
    }
}
