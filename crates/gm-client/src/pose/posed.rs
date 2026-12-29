//! A weapon's own pose for something it does, set by hand on the whole body (LOOK.md 6.9, "A guard
//! by hand"), as a file of its own: `my-moves/staff_guard.toml` beside his tables. That the file is
//! there is all it takes: it stands in the place of what the tables have for that weapon. It holds
//! a clip of the game and how each bone is turned away from it; no picture and no film.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use glam::{Quat, Vec3};
use gm_model::clips::DRIVEN;
use gm_model::keyed::Key;
use gm_model::reach::Places;
use gm_model::rig;

use super::pair;
use super::toml::{self, Item, Section};

/// The way such a file is written that this bench writes and reads.
const FORMAT: f32 = 1.0;
/// What stands before the key of a clip of the game.
const GAME: &str = "game:";
/// The body moves no farther from where its clip has it than this, hips' heights.
const FAR: f32 = 4.0;

/// One held pose: numbers as they are written, so that what is read back is the same.
#[derive(Clone, Debug, PartialEq)]
pub struct Posed {
    /// The prop's key, and what it does: `guard`, `stand`.
    pub weapon: String,
    pub action: String,
    /// The clip of the game it stands on.
    pub base: String,
    /// The body it was set on.
    pub made_on: String,
    /// The left hand is on the weapon too; and where along it this pose has the hands, whatever
    /// the weapon's grip says.
    pub both: bool,
    pub places: Places,
    /// The body's offset beside the clip's, hips' heights; the bones that are turned, by name,
    /// each a turn vector in degrees.
    pub offset: [f32; 3],
    pub turns: BTreeMap<String, [f32; 3]>,
}

/// The number as it is written: so many decimals and no more.
fn tidy(v: f32, places: i32) -> f32 {
    let by = 10f64.powi(places);
    ((f64::from(v) * by).round() / by) as f32 + 0.0
}

impl Posed {
    /// Its name, which is its file's.
    pub fn key(&self) -> String {
        key_of(&self.weapon, &self.action)
    }

    pub fn as_key(&self) -> Key {
        let mut key = Key::NOTHING;
        for (name, turn) in &self.turns {
            if let Some(b) = driven(name) {
                let turn = Vec3::from(*turn).map(f32::to_radians);
                key.turn[b] = Quat::from_scaled_axis(turn);
            }
        }
        key.offset = Vec3::from(self.offset);
        key
    }

    pub fn put(&mut self, key: &Key) {
        self.offset = key.offset.to_array().map(|v| tidy(v, 4));
        self.turns.clear();
        for (b, turn) in key.turn.iter().enumerate() {
            let turn = turn.to_scaled_axis().to_array();
            let turn = turn.map(|v| tidy(v.to_degrees(), 2));
            if turn != [0.0; 3] {
                self.turns.insert(rig::NAMES[b].to_string(), turn);
            }
        }
    }

    pub fn written(&self) -> String {
        let three = |v: &[f32; 3]| format!("[{:?}, {:?}, {:?}]", v[0], v[1], v[2]);
        let mut out = format!(
            "# The {}'s own {}, set in the pose bench on the whole body. The game does not read it \
             yet.\nformat = 1\nweapon = \"{}\"\naction = \"{}\"\nbase = \"{GAME}{}\"\nmade_on = \
             \"{}\"\n\n[hold]\nboth = {}\n",
            super::panel::words_of(&self.weapon),
            self.action,
            self.weapon,
            self.action,
            self.base,
            self.made_on,
            self.both
        );
        for (name, place) in [("left", self.places.left), ("right", self.places.right)] {
            if let Some(place) = place {
                out += &format!("{name} = {place:?}   # units along the weapon\n");
            }
        }
        out += &format!(
            "\n[[key]]\nmove = {}   # beside the clip's, hips' heights\n\n[key.turn]   # away from the \
             clip's: a turn vector, degrees\n",
            three(&self.offset)
        );
        for name in rig::NAMES {
            if let Some(turn) = self.turns.get(name) {
                out += &format!("{name} = {}\n", three(turn));
            }
        }
        out
    }

    /// A file's text; what it says beyond what this bench knows is refused, and not lost by a save.
    pub fn read(text: &str) -> Result<Posed, String> {
        let sections = toml::read(text)?;
        let known: [(&[&str], &[&str]); 4] = [
            (&[], &["format", "weapon", "action", "base", "made_on"]),
            (&["hold"], &["both", "left", "right"]),
            (&["key"], &["move"]),
            (&["key", "turn"], &rig::NAMES[..DRIVEN]),
        ];
        let mut found: [Option<&Section>; 4] = [None; 4];
        for s in &sections {
            let at = known.iter().position(|(path, _)| s.path == *path);
            let at = at.ok_or_else(|| format!("[{}] is not known here", s.path.join(".")))?;
            if found[at].replace(s).is_some() {
                return Err(format!(
                    "[{}] is there twice, and this bench knows one held pose",
                    s.path.join(".")
                ));
            }
            if let Some((key, _)) = s
                .entries
                .iter()
                .find(|(k, _)| !known[at].1.contains(&k.as_str()))
            {
                return Err(format!("{key} is not known here"));
            }
        }
        let [head, hold, key, turn] = found;
        let head = head.ok_or("it is empty")?;
        if head.get("format").and_then(Item::num) != Some(FORMAT) {
            return Err("it is written in another format, and this bench reads 1".into());
        }
        let words = |key: &str| {
            let text = head.get(key).and_then(Item::text).filter(|t| !t.is_empty());
            text.map(str::to_string)
                .ok_or(format!("it does not say its {key}"))
        };
        let base = words("base")?;
        let base = base.strip_prefix(GAME).ok_or(format!(
            "its base is {base}, and is to be a clip of the game"
        ))?;
        let three = |item: &Item, name: &str| {
            let v = item.nums::<3>().filter(|v| v.iter().all(|v| v.is_finite()));
            v.ok_or(format!("{name} is to be three numbers"))
        };
        let offset = match key.and_then(|k| k.get("move")) {
            Some(item) => three(item, "move")?,
            None => [0.0; 3],
        };
        if Vec3::from(offset).length() > FAR {
            return Err("its body is moved out of the picture (move)".into());
        }
        let mut turns = BTreeMap::new();
        for (name, item) in turn.map_or(&[][..], |t| &t.entries) {
            turns.insert(name.clone(), three(item, name)?);
        }
        let place = |name: &str| {
            let place = hold.and_then(|h| h.get(name)).map(|p| {
                let p = p.num().filter(|v| v.is_finite());
                p.ok_or(format!("{name} is to be a number"))
            });
            place.transpose()
        };
        Ok(Posed {
            weapon: words("weapon")?,
            action: words("action")?,
            base: base.to_string(),
            made_on: words("made_on").unwrap_or_default(),
            both: hold.and_then(|h| h.get("both")).is_some_and(Item::yes),
            places: Places {
                left: place("left")?,
                right: place("right")?,
            },
            offset,
            turns,
        })
    }
}

pub fn key_of(weapon: &str, action: &str) -> String {
    format!("{weapon}_{action}")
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
            let read = read.and_then(|text| Ok((Posed::read(&text)?, text)));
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
        if Posed::read(&text).as_ref() != Ok(now) {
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
