//! A weapon's own pose for something it does, set by hand on the whole body (LOOK.md 6.9, "A guard
//! by hand"), as a file of its own: `my-moves/staff_guard.toml` beside his tables. That the file is
//! there is all it takes: it stands in the place of what the tables have for that weapon. It holds
//! what it is laid over (a clip of the game, one in a file beside it, or nothing) and, in one key or
//! in several in time, how each bone is turned away from that; no picture and no film.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use glam::{Quat, Vec3};
use gm_model::clips::{Clip, ClipSet, DRIVEN};
use gm_model::keyed::{Ease, Key, Timed, Track};
use gm_model::reach::Places;
use gm_model::rig;

use super::pair;
use super::toml::{self, Item, Section};

/// The way such a file is written that this bench writes and reads.
const FORMAT: f32 = 1.0;
/// What stands before the key of a clip of the game, and before the name of one beside the file.
const GAME: &str = "game:";
const FILE: &str = "file:";
const NOTHING: &str = "none";
/// The body moves no farther from where its clip has it than this, hips' heights.
const FAR: f32 = 4.0;
/// Keys stand on the frames of the bench: no nearer to each other than one, seconds.
pub const STEP: f32 = 1.0 / 60.0;
/// So many keys, and so long, at the most.
pub const MOST: usize = 64;
const LONGEST: f32 = 20.0;
/// The largest clip's file.
const LARGEST: u64 = 1 << 20;
/// What is steadied is called so in the file, the left hand's first.
const STEADIED: [&str; 2] = ["left_steadied", "right_steadied"];
/// How far each hand is turned over on the haft is called so, the left hand's first; and it is one of
/// these, degrees.
const OVER: [&str; 2] = ["left_over", "right_over"];
const OVERS: [f32; 3] = [0.0, 180.0, -180.0];
/// A weapon is rolled no farther than so many whole turns, degrees.
pub const ROLLS: f32 = 3600.0;
/// What a key's way on to the next one is called in the file, and on the screen.
pub const EASES: [(Ease, &str, &str); 3] = [
    (Ease::Smooth, "smooth", "Smooth"),
    (Ease::Straight, "straight", "Straight"),
    (Ease::Hold, "hold", "Hold"),
];

/// What the keys are laid over.
#[derive(Clone, Debug, PartialEq)]
pub enum Base {
    /// A clip of the game, by its key.
    Game(String),
    /// One that lies beside the file, by its name there: what the bench showed, or a film's.
    File(String, Arc<Clip>),
    /// Nothing: the keys are whole poses.
    Nothing,
}

/// A key: numbers as they are written, so that what is read back is the same.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stop {
    /// Seconds of the movement, on a frame.
    pub t: f32,
    pub ease: Ease,
    /// The body's offset beside the clip's, hips' heights; the bones that are turned, by name,
    /// each a turn vector in degrees.
    pub offset: [f32; 3],
    pub turns: BTreeMap<String, [f32; 3]>,
    /// How far the weapon is rolled about itself in the fists, degrees, beside what lies under it;
    /// not wrapped: 360 is a whole turn.
    pub roll: f32,
}

/// The take that a movement was cut out of, for whoever wants the film beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    /// Its folder in `takes/`.
    pub folder: String,
    /// The second of the take's clip that is the movement's first.
    pub from: f32,
}

/// One held pose, or a movement of several.
#[derive(Clone, Debug, PartialEq)]
pub struct Posed {
    /// The prop's key, and what it does: `guard`, `stand`, `jog` or another state of the body,
    /// `blow`, `cast`, or a skill's key.
    pub weapon: String,
    pub action: String,
    pub base: Base,
    /// The body it was set on.
    pub made_on: String,
    /// The left hand is on the weapon too; and where along it this pose has the hands, whatever
    /// the weapon's grip says.
    pub both: bool,
    pub places: Places,
    /// On this body the weapon stays where the keys have it, whatever its arms reach; on another one it
    /// comes nearer where the left arm does not reach it at all. Empty: on none ([`Places::stays`]).
    pub stays_on: String,
    /// From when to when the left hand is on it, seconds, as he was filmed; empty: always, or as the
    /// movement under the keys has it.
    pub when: Vec<(f32, f32)>,
    /// Where the bench has the left hand turn slowly, and where the right one, in the movement under
    /// the keys, seconds: it was turned over there within a frame or two.
    pub steadied: [Vec<(f32, f32)>; 2],
    /// The film under the keys, where it is one.
    pub cut: Option<Cut>,
    /// It goes round and round.
    pub looped: bool,
    /// How long it is where nothing lies under it, seconds; else the clip says it.
    pub long: f32,
    /// Where its wind-up and its active part end, seconds.
    pub marks: Option<[f32; 2]>,
    /// In the order of their seconds; one at the least.
    pub keys: Vec<Stop>,
    /// What the bench laid over them, so that the weapon is out of the body, in the order of their
    /// seconds; nothing until it is asked for it.
    pub aside: Vec<Stop>,
}

/// The number as it is written: so many decimals and no more.
fn tidy(v: f32, places: i32) -> f32 {
    let by = 10f64.powi(places);
    ((f64::from(v) * by).round() / by) as f32 + 0.0
}

/// The nearest frame's second, as it is written.
pub fn on_frame(t: f32) -> f32 {
    tidy((t / STEP).round() * STEP, 4)
}

/// Two seconds are of the same frame.
pub fn same(a: f32, b: f32) -> bool {
    (a - b).abs() < STEP * 0.5
}

/// Whether what is called so goes round and round: its end is its beginning. A file says so itself
/// where its name does not.
pub fn goes_round(action: &str) -> bool {
    matches!(action, "guard" | "stand" | "walk" | "run" | "sprint")
}

impl Stop {
    pub fn as_key(&self) -> Key {
        let mut key = Key::NOTHING;
        for (name, turn) in &self.turns {
            if let Some(b) = driven(name) {
                let turn = Vec3::from(*turn).map(f32::to_radians);
                key.turn[b] = Quat::from_scaled_axis(turn);
            }
        }
        key.offset = Vec3::from(self.offset);
        key.roll = self.roll;
        key
    }

    pub fn put(&mut self, key: &Key) {
        self.offset = key.offset.to_array().map(|v| tidy(v, 4));
        self.roll = tidy(key.roll, 2);
        self.turns.clear();
        for (b, turn) in key.turn.iter().enumerate() {
            let turn = turn.to_scaled_axis().to_array();
            let turn = turn.map(|v| tidy(v.to_degrees(), 2));
            if turn != [0.0; 3] {
                self.turns.insert(rig::NAMES[b].to_string(), turn);
            }
        }
    }

    /// It changes nothing of what lies under it.
    pub fn is_bare(&self) -> bool {
        self.offset == [0.0; 3] && self.turns.is_empty() && self.roll == 0.0
    }
}

/// A movement ready to be asked for its pose at a second.
pub struct Laid<'a> {
    pub base: Option<&'a Clip>,
    keys: Vec<Timed>,
    aside: Vec<Timed>,
    pub secs: f32,
    looped: bool,
}

impl Laid<'_> {
    pub fn track(&self) -> Track<'_> {
        Track {
            base: self.base,
            keys: &self.keys,
            aside: &self.aside,
            secs: self.secs,
            looped: self.looped,
        }
    }
}

impl Posed {
    /// Its name, which is its file's.
    pub fn key(&self) -> String {
        key_of(&self.weapon, &self.action)
    }

    pub fn goes_round(&self) -> bool {
        self.looped
    }

    /// Its keys over what lies under them; none where the content has not that clip.
    pub fn laid<'a>(&'a self, set: &'a ClipSet) -> Option<Laid<'a>> {
        let base = match &self.base {
            Base::Game(key) => Some(set.clip(key)?),
            Base::File(_, clip) => Some(clip.as_ref()),
            Base::Nothing => None,
        };
        let timed = |keys: &[Stop]| {
            let one = |k: &Stop| Timed {
                t: k.t,
                ease: k.ease,
                key: k.as_key(),
            };
            keys.iter().map(one).collect()
        };
        Some(Laid {
            base,
            keys: timed(&self.keys),
            aside: timed(&self.aside),
            secs: base.map_or(self.long, Clip::seconds),
            looped: self.goes_round(),
        })
    }

    /// The key at a second; else where among them one would stand.
    pub fn at(&self, t: f32) -> Result<usize, usize> {
        match self.keys.iter().position(|k| same(k.t, t)) {
            Some(i) => Ok(i),
            None => Err(self.keys.partition_point(|k| k.t < t)),
        }
    }

    /// One key that is there from the start: a held pose, and no movement.
    fn is_held(&self) -> bool {
        matches!(&self.keys[..], [k] if k.t == 0.0 && k.ease == Ease::Smooth)
    }

    pub fn written(&self) -> String {
        let three = |v: &[f32; 3]| format!("[{:?}, {:?}, {:?}]", v[0], v[1], v[2]);
        let base = match &self.base {
            Base::Game(key) => format!("{GAME}{key}"),
            Base::File(name, _) => format!("{FILE}{name}"),
            Base::Nothing => NOTHING.into(),
        };
        let does = match self.action.as_str() {
            "guard" | "stand" => self.action.clone(),
            other => super::panel::words_of(other),
        };
        let mut out = format!(
            "# The {}'s own {does}, set in the pose bench on the whole body. The game does not read it \
             yet.\nformat = 1\nweapon = \"{}\"\naction = \"{}\"\nbase = \"{base}\"\nmade_on = \
             \"{}\"\n",
            super::panel::words_of(&self.weapon),
            self.weapon,
            self.action,
            self.made_on,
        );
        if let Some(cut) = &self.cut {
            out += &format!(
                "film = \"{}\"   # in takes/: the base was cut out of it\nfilm_from = {:?}   # the \
                 second of it that is the first here\n",
                cut.folder, cut.from
            );
        }
        if self.looped != goes_round(&self.action) {
            out += &format!("loop = {}   # it goes round and round\n", self.looped);
        }
        if self.base == Base::Nothing {
            out += &format!("long = {:?}   # seconds\n", self.long);
        }
        if let Some([strike, rest]) = self.marks {
            out += &format!(
                "strike = {strike:?}   # seconds: the wind-up ends\nrest = {rest:?}   # the active \
                 part ends\n"
            );
        }
        out += &format!("\n[hold]\nboth = {}\n", self.both);
        for (name, place) in [("left", self.places.left), ("right", self.places.right)] {
            if let Some(place) = place {
                out += &format!("{name} = {place:?}   # units along the weapon\n");
            }
        }
        if let Some(place) = self.places.taken {
            out += &format!(
                "taken = {place:?}   # units: where the keys have the hand that leads; it is slid from \
                 there\n"
            );
        }
        for (name, over) in OVER.into_iter().zip(self.places.over) {
            if over != 0.0 {
                out += &format!(
                    "{name} = {over:?}   # degrees: that hand is turned over on the haft\n"
                );
            }
        }
        if self.places.stays {
            out += &format!(
                "stays = \"{}\"   # on this body the weapon stays where the keys have it: a hand that \
                 does not reach its place comes as near along it as it can\n",
                self.stays_on
            );
        }
        if !self.when.is_empty() {
            let each = self.when.iter().map(|(a, b)| format!("[{a:?}, {b:?}]"));
            let each: Vec<String> = each.collect();
            out += &format!(
                "when = [{}]   # seconds, from and to: the left hand is on it\n",
                each.join(", ")
            );
        }
        for (name, all) in STEADIED.into_iter().zip(&self.steadied) {
            if !all.is_empty() {
                let each: Vec<String> =
                    all.iter().map(|(a, b)| format!("[{a:?}, {b:?}]")).collect();
                out += &format!(
                    "{name} = [{}]   # seconds: the bench has that hand turn slowly there; the base \
                     turned it over at once\n",
                    each.join(", ")
                );
            }
        }
        let (moved, turned) = match self.base {
            Base::Nothing => ("hips' heights", "from the body at rest"),
            _ => ("beside the clip's, hips' heights", "away from the clip's"),
        };
        let own = self.keys.iter().map(|k| ("key", self.is_held(), k));
        let bench = self.aside.iter().map(|k| ("aside", false, k));
        for (i, (name, held, key)) in own.chain(bench).enumerate() {
            if i == self.keys.len() {
                out += "\n# From here on the bench's, and not yours: laid over the keys above, so that \
                        the weapon is\n# out of the body. Without them the movement is as you set it.\n";
            }
            out += &format!("\n[[{name}]]\n");
            if !held {
                let ease = EASES.iter().find(|e| e.0 == key.ease).map_or("", |e| e.1);
                out += &format!("t = {:?}\nease = \"{ease}\"\n", key.t);
            }
            let (moved, turned) = match name {
                "key" => (moved, turned),
                _ => ("beside your keys', hips' heights", "away from your keys'"),
            };
            if key.roll != 0.0 {
                out += &format!(
                    "roll = {:?}   # degrees: the weapon about itself in the fists; 360 is a whole \
                     turn\n",
                    key.roll
                );
            }
            out += &format!(
                "move = {}   # {moved}\n\n[{name}.turn]   # {turned}: a turn vector, degrees\n",
                three(&key.offset)
            );
            for name in rig::NAMES {
                if let Some(turn) = key.turns.get(name) {
                    out += &format!("{name} = {}\n", three(turn));
                }
            }
        }
        out
    }

    /// A file's text, of one that needs no clip beside it.
    #[cfg(test)]
    pub fn read(text: &str) -> Result<Posed, String> {
        Posed::read_with(text, |name| Err(format!("{name} is not beside it")))
    }

    /// A file's text; what it says beyond what this bench knows is refused, and not lost by a save.
    /// `clip`: the movement beside it that has this name.
    pub fn read_with(
        text: &str,
        clip: impl Fn(&str) -> Result<Arc<Clip>, String>,
    ) -> Result<Posed, String> {
        let sections = toml::read(text)?;
        let Parts {
            head,
            hold,
            keys,
            aside,
        } = parts(&sections)?;
        if head.get("format").and_then(Item::num) != Some(FORMAT) {
            return Err("it is written in another format, and this bench reads 1".into());
        }
        let words = |key: &str| {
            let text = head.get(key).and_then(Item::text).filter(|t| !t.is_empty());
            text.map(str::to_string)
                .ok_or(format!("it does not say its {key}"))
        };
        let base = words("base")?;
        let base = match (base.strip_prefix(GAME), base.strip_prefix(FILE)) {
            (Some(key), _) => Base::Game(key.to_string()),
            (_, Some(name)) if name.contains(['/', '\\']) || name.starts_with('.') => {
                return Err(format!("its base is {name}, and is to lie beside it"));
            }
            (_, Some(name)) => Base::File(name.to_string(), clip(name)?),
            _ if base == NOTHING => Base::Nothing,
            _ => {
                return Err(format!(
                    "its base is {base}, and is to be a clip of the game, a file beside it or none"
                ));
            }
        };
        let place = |name: &str| number(hold.and_then(|h| h.get(name)), name);
        let long = number(head.get("long"), "long")?;
        let long = match (&base, long) {
            (Base::Nothing, Some(v)) if (STEP * 2.0..=LONGEST).contains(&v) => v,
            (Base::Nothing, _) => return Err("it does not say how long it is (long)".into()),
            (_, None) => 0.0,
            _ => return Err("it says how long it is, and so does its base".into()),
        };
        let marks = match (
            number(head.get("strike"), "strike")?,
            number(head.get("rest"), "rest")?,
        ) {
            (Some(strike), Some(rest)) if 0.0 < strike && strike < rest => Some([strike, rest]),
            (None, None) => None,
            _ => return Err("strike and rest are to be two seconds, one after the other".into()),
        };
        let cut = match (
            words("film").ok(),
            number(head.get("film_from"), "film_from")?,
        ) {
            (Some(folder), Some(from)) => Some(Cut { folder, from }),
            (None, None) => None,
            _ => return Err("film and film_from are to be there both, or neither".into()),
        };
        let stays_on = match hold.and_then(|h| h.get("stays")) {
            Some(item) => (item.text().filter(|t| !t.is_empty()))
                .ok_or("stays is to be a body's name")?
                .to_string(),
            None => String::new(),
        };
        let read = Posed {
            cut,
            when: whens(hold, "when")?,
            steadied: [whens(hold, STEADIED[0])?, whens(hold, STEADIED[1])?],
            weapon: words("weapon")?,
            looped: match head.get("loop") {
                Some(item) => item.yes(),
                None => goes_round(&words("action")?),
            },
            action: words("action")?,
            base,
            made_on: words("made_on").unwrap_or_default(),
            both: hold.and_then(|h| h.get("both")).is_some_and(Item::yes),
            places: Places {
                left: place("left")?,
                right: place("right")?,
                taken: place("taken")?,
                over: [over(hold, OVER[0])?, over(hold, OVER[1])?],
                stays: !stays_on.is_empty(),
            },
            stays_on,
            long,
            marks,
            keys: match stops(&keys)? {
                none if none.is_empty() => vec![Stop::default()],
                keys => keys,
            },
            aside: stops(&aside)?,
        };
        let end = match &read.base {
            Base::File(_, clip) => clip.seconds(),
            Base::Nothing => read.long,
            // (The game's own clip is asked when it is laid.)
            Base::Game(_) => LONGEST,
        };
        let last = [&read.keys, &read.aside].map(|k| k.last().map_or(0.0, |k| k.t));
        let last = last[0].max(last[1]);
        let last = read.marks.map_or(last, |m| last.max(m[1]));
        match last <= end + STEP {
            true => Ok(read),
            false => Err(format!("something of it stands at {last}, after its end")),
        }
    }
}

/// A number, where it is there; and refused where it is something else.
fn number(item: Option<&Item>, name: &str) -> Result<Option<f32>, String> {
    let number = item.map(|p| {
        let p = p.num().filter(|v| v.is_finite());
        p.ok_or(format!("{name} is to be a number"))
    });
    number.transpose()
}

/// How far a hand is turned over: not at all, or half round.
fn over(hold: Option<&Section>, name: &str) -> Result<f32, String> {
    let by = number(hold.and_then(|h| h.get(name)), name)?.unwrap_or(0.0);
    match OVERS.contains(&by) {
        true => Ok(by),
        false => Err(format!("{name} is to be 180 or -180")),
    }
}

/// Pairs of seconds, each from and to.
fn whens(hold: Option<&Section>, name: &str) -> Result<Vec<(f32, f32)>, String> {
    let all = hold.and_then(|h| h.get(name));
    let all = all.map_or(&[][..], Item::list).iter();
    let pair = |item: &Item| {
        let two = item
            .nums::<2>()
            .filter(|[a, b]| a.is_finite() && b.is_finite() && a <= b);
        let two = two.map(|[a, b]| (a, b));
        two.ok_or(format!("{name} is to be pairs of seconds, from and to"))
    };
    all.map(pair).collect()
}

/// A key's own lines and those of its turns.
type KeyLines<'a> = (&'a Section, Option<&'a Section>);

/// The head, the hands, the keys of a file and what the bench laid over them.
struct Parts<'a> {
    head: &'a Section,
    hold: Option<&'a Section>,
    keys: Vec<KeyLines<'a>>,
    aside: Vec<KeyLines<'a>>,
}

/// Those; and nothing else is in it.
fn parts(sections: &[Section]) -> Result<Parts<'_>, String> {
    let known: [(&[&str], &[&str]); 6] = [
        (
            &[],
            &[
                "format",
                "weapon",
                "action",
                "base",
                "made_on",
                "loop",
                "long",
                "strike",
                "rest",
                "film",
                "film_from",
            ],
        ),
        (
            &["hold"],
            &[
                "both",
                "left",
                "right",
                "taken",
                OVER[0],
                OVER[1],
                "stays",
                "when",
                STEADIED[0],
                STEADIED[1],
            ],
        ),
        (&["key"], &["t", "ease", "roll", "move"]),
        (&["key", "turn"], &rig::NAMES[..DRIVEN]),
        (&["aside"], &["t", "ease", "roll", "move"]),
        (&["aside", "turn"], &rig::NAMES[..DRIVEN]),
    ];
    let (mut head, mut hold) = (None, None);
    let mut all: [Vec<KeyLines<'_>>; 2] = Default::default();
    for s in sections {
        let path = s.path.join(".");
        let at = known.iter().position(|(path, _)| s.path == *path);
        let at = at.ok_or_else(|| format!("[{path}] is not known here"))?;
        let mut lines = s.entries.iter();
        if let Some((key, _)) = lines.find(|(k, _)| !known[at].1.contains(&k.as_str())) {
            return Err(format!("{key} is not known here"));
        }
        let twice = match at {
            0 => head.replace(s).is_some(),
            1 => hold.replace(s).is_some(),
            2 | 4 => {
                all[(at - 2) / 2].push((s, None));
                false
            }
            _ => {
                let key = all[(at - 3) / 2].last_mut();
                let of = &s.path[0];
                let key = key.ok_or(format!("[{path}] stands before any [[{of}]]"))?;
                key.1.replace(s).is_some()
            }
        };
        if twice {
            return Err(format!("[{path}] is there twice"));
        }
    }
    let [keys, aside] = all;
    Ok(Parts {
        head: head.ok_or("it is empty")?,
        hold,
        keys,
        aside,
    })
}

fn stops(lines: &[KeyLines<'_>]) -> Result<Vec<Stop>, String> {
    let three = |item: &Item, name: &str| {
        let v = item.nums::<3>().filter(|v| v.iter().all(|v| v.is_finite()));
        v.ok_or(format!("{name} is to be three numbers"))
    };
    let mut out: Vec<Stop> = Vec::new();
    for (key, turn) in lines {
        let mut stop = Stop {
            t: number(key.get("t"), "t")?.unwrap_or(0.0),
            ..Stop::default()
        };
        if let Some(word) = key.get("ease") {
            let known = EASES.iter().find(|e| Some(e.1) == word.text());
            stop.ease = known.ok_or("ease is to be smooth, straight or hold")?.0;
        }
        if let Some(item) = key.get("move") {
            stop.offset = three(item, "move")?;
        }
        stop.roll = number(key.get("roll"), "roll")?.unwrap_or(0.0);
        if stop.roll.abs() > ROLLS {
            return Err("its weapon is rolled more than ten times round (roll)".into());
        }
        if Vec3::from(stop.offset).length() > FAR {
            return Err("its body is moved out of the picture (move)".into());
        }
        for (name, item) in turn.map_or(&[][..], |t| &t.entries) {
            stop.turns.insert(name.clone(), three(item, name)?);
        }
        let before = out.last().map_or(-STEP, |k| k.t);
        if stop.t < before + STEP * 0.5 {
            return Err(format!(
                "a [[{}]] at {} stands at or before the one before it",
                key.path[0], stop.t
            ));
        }
        out.push(stop);
    }
    match out.len() <= MOST {
        true => Ok(out),
        false => Err(format!("it has more than {MOST} keys")),
    }
}

/// `staff_guard`; and `staff_sweep` of the skill that is called so already.
pub fn key_of(weapon: &str, action: &str) -> String {
    match action
        .strip_prefix(weapon)
        .is_some_and(|rest| rest.starts_with('_'))
    {
        true => action.to_string(),
        false => format!("{weapon}_{action}"),
    }
}

/// The name of the file for a movement that lies beside a pose's: the same movement has the same,
/// another one never takes its place.
pub fn name_of_base(key: &str, clip: &Clip) -> String {
    let hash = clip.to_source().iter().fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(*b)).wrapping_mul(0x0100_0193)
    });
    format!("{key}-{hash:08x}.gmk")
}

/// The movement of this name in a folder.
fn beside(dir: &Path, name: &str) -> Result<Arc<Clip>, String> {
    let path = dir.join(name);
    let size = std::fs::metadata(&path).map_or(0, |m| m.len());
    if size > LARGEST {
        return Err(format!("{name} is larger than any movement"));
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| format!("its movement {name} is to lie beside it, and does not ({e})"))?;
    let key = name.strip_suffix(".gmk").unwrap_or(name);
    let key: String = key.chars().take(gm_model::clips::limits::MAX_KEY).collect();
    let clip = Clip::from_source(&key, &bytes);
    clip.map(Arc::new)
        .map_err(|e| format!("its movement {name} is not whole ({e})"))
}

fn driven(name: &str) -> Option<usize> {
    rig::NAMES[..DRIVEN].iter().position(|n| *n == name)
}

/// The folder of such files, and each file as the bench last read or wrote it.
#[derive(Clone, Debug, Default)]
pub struct Folder {
    pub dir: PathBuf,
    files: BTreeMap<String, String>,
}

impl Folder {
    /// What is in the folder; and in words what of it cannot be read, which is left as it is.
    pub fn open(dir: PathBuf) -> (Folder, BTreeMap<String, Posed>, Vec<String>) {
        let (mut all, mut odd) = (BTreeMap::new(), Vec::new());
        let mut folder = Folder {
            dir,
            files: BTreeMap::new(),
        };
        let Ok(names) = std::fs::read_dir(&folder.dir) else {
            return (folder, all, odd);
        };
        let mut paths: Vec<PathBuf> = names.filter_map(|e| Some(e.ok()?.path())).collect();
        paths.sort();
        paths.retain(|p| p.extension().is_some_and(|e| e == "toml"));
        for path in paths {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            let read = std::fs::read_to_string(&path).map_err(|e| e.to_string());
            let clip = |name: &str| beside(&folder.dir, name);
            let read = read.and_then(|text| Ok((Posed::read_with(&text, clip)?, text)));
            let read = read.and_then(|(posed, text)| match posed.key() == *name {
                true => Ok((posed, text)),
                false => Err(format!("it is of {}, and not named so", posed.key())),
            });
            match read {
                Ok((posed, text)) => {
                    folder.files.insert(name.to_string(), text);
                    all.insert(name.to_string(), posed);
                }
                Err(why) => odd.push(format!(
                    "{} is not shown, and left as it is: {why}",
                    path.display()
                )),
            }
        }
        (folder, all, odd)
    }

    pub fn path(&self, key: &str) -> PathBuf {
        self.dir.join(format!("{key}.toml"))
    }

    /// One of them into its file, or its file put away. What somebody else wrote there meanwhile
    /// goes beside it, and what is taken away is kept beside it too: nothing is lost by a press.
    pub fn save(&mut self, key: &str, now: Option<&Posed>) -> Result<(), String> {
        let path = self.path(key);
        let there = match std::fs::read_to_string(&path) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let mine = there.is_none() || there.as_ref() == self.files.get(key);
        let aside = |what: &str| {
            let to = (1..)
                .map(|n| path.with_extension(format!("toml.{what}-{n}")))
                .find(|p| !p.exists())
                .unwrap_or_default();
            std::fs::rename(&path, &to).map_err(|e| format!("{}: {e}", path.display()))
        };
        if !mine {
            aside("other")?;
        }
        let Some(now) = now else {
            if mine && there.is_some() {
                aside("taken-away")?;
            }
            self.files.remove(key);
            return Ok(());
        };
        let text = now.written();
        // (The movement under it first: a pose whose file is there is whole.)
        if let Base::File(name, clip) = &now.base
            && beside(&self.dir, name).ok().as_deref() != Some(clip)
        {
            let put = std::fs::create_dir_all(&self.dir)
                .and_then(|()| std::fs::write(self.dir.join(name), clip.to_source()));
            put.map_err(|e| format!("{}: {e}", self.dir.join(name).display()))?;
        }
        let read = Posed::read_with(&text, |name| beside(&self.dir, name));
        if read.as_ref() != Ok(now) {
            return Err(format!(
                "{} would not read back as it is here; it is as it was",
                path.display()
            ));
        }
        pair::put(&path, &text)?;
        self.files.insert(key.to_string(), text);
        Ok(())
    }
}

/// The folder that belongs to a table: `my-moves` beside `my-grips.toml`.
pub fn folder_of(grips: &Path) -> PathBuf {
    let name = grips.file_stem().unwrap_or_default().to_string_lossy();
    let name = match name.contains("grips") {
        true => name.replace("grips", "moves"),
        false => format!("moves-{name}"),
    };
    // (Beside the game's own tables too: it is none of them.)
    grips.with_file_name(if name == "moves" { "my-moves" } else { &name })
}
