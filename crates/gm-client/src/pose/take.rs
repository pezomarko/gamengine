//! A filmed take (LOOK.md 6.9, "A film beside the bodies"): a folder in `takes/` beside the
//! tables, with `take.toml` and the frames of one movement as pictures. It says of which of
//! the game's blows the movement is, which frames are the blow's parts 0 to 3, which way he
//! faces, and has the movement's moments in the terms of `grips.toml`. Here it is found, read
//! and held to its rules; whatever is wrong with one is a sentence, and the others go on. (One of
//! the format 2 is his whole body: [`super::whole`].)

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use gm_content::grips::{BlowRow, Grips};

use super::table;
use super::toml::{self, Item};
use super::whole::{self, Whole};

/// The folder of the takes, beside the grips' table.
const FOLDER: &str = "takes";
/// What says of a take what it is.
const FILE: &str = "take.toml";
/// The way a take of the weapon's path is written that this bench reads.
const FORMAT: f32 = 1.0;
/// The most letters of a name. (The bench cuts one that has no room where it stands.)
const NAME: usize = 60;
/// The most frames: over a minute of 120 a second.
const MOST: usize = 9999;
/// How often the folder is looked at for takes, seconds.
const LOOKS: f32 = 2.0;

/// A take that is whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Take {
    pub dir: PathBuf,
    pub name: String,
    /// The movement of the table that it is of.
    pub like: String,
    /// The weapon it is shown with at first, by its key; none: as *New from this* has it.
    pub show: Option<String>,
    pub fps: f32,
    pub frames: usize,
    /// The frames, from 0, of the blow's parts 0, 1, 2, 3.
    pub moments: [usize; 4],
    /// How the bodies are turned from facing the camera to be seen as he was, degrees.
    pub turn: f32,
    /// The moments of the movement; `two`, where the take says it.
    pub row: BlowRow,
    pub two: Option<bool>,
}

impl Take {
    /// The frame, from 0, of a moment of the blow, 0 to 3: straight between those of its parts.
    pub fn frame_of(&self, moment: f32) -> usize {
        let part = (moment.max(0.0) as usize).min(2);
        let on = (moment - part as f32).clamp(0.0, 1.0);
        let (from, to) = (self.moments[part] as f32, self.moments[part + 1] as f32);
        (from + (to - from) * on).round() as usize
    }

    /// Seconds he took for it.
    pub fn secs(&self) -> f32 {
        self.frames as f32 / self.fps
    }
}

fn file_name(frame: usize) -> String {
    format!("{:04}.jpg", frame + 1)
}

/// The file of a frame, from 0, of the take in a folder.
pub fn file(dir: &Path, frame: usize) -> PathBuf {
    dir.join("frames").join(file_name(frame))
}

/// Of either sort: the weapon's path alone, or his whole body with it.
#[derive(Clone, Debug, PartialEq)]
pub enum Either {
    Path(Take),
    Whole(Box<Whole>),
}

/// A folder in `takes/`, and what is in it, or why it cannot be opened.
#[derive(Clone, Debug)]
pub struct Found {
    pub folder: String,
    /// The weapon and the skill he filmed it for, by its own words.
    pub of: Option<(String, String)>,
    pub take: Result<Either, String>,
}

/// The takes beside a table.
#[derive(Default)]
pub struct Takes {
    /// Whether there are any, broken or whole; and when that was asked.
    pub any: bool,
    asked: Option<f32>,
    /// The folders as they were then, and when the words of each were last written.
    there: Vec<(PathBuf, Option<SystemTime>)>,
    /// They, as they were when the list was opened.
    pub list: Vec<Found>,
}

/// The folders of the takes, by their names. (One whose name begins with a point is being
/// copied there.)
fn folders(table: &Path) -> Vec<PathBuf> {
    let there = table.with_file_name(FOLDER);
    let all = std::fs::read_dir(there).into_iter().flatten().flatten();
    let hidden = |p: &PathBuf| folder_name(p).starts_with('.');
    let mut out: Vec<PathBuf> = all
        .map(|e| e.path())
        .filter(|p| p.is_dir() && !hidden(p))
        .collect();
    out.sort();
    out
}

fn folder_name(dir: &Path) -> String {
    let name = dir.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

impl Takes {
    /// Whether there are takes, asked now and then: one may be copied there while the bench is
    /// open. Whether there are others than before.
    pub fn look(&mut self, table: &Path, now: f32) -> bool {
        if self.asked.is_some_and(|at| now - at < LOOKS) {
            return false;
        }
        let written = |dir: &PathBuf| std::fs::metadata(dir.join(FILE)).ok()?.modified().ok();
        let there = folders(table).into_iter().map(|dir| {
            let when = written(&dir);
            (dir, when)
        });
        let there: Vec<_> = there.collect();
        (self.any, self.asked) = (!there.is_empty(), Some(now));
        std::mem::replace(&mut self.there, there) != self.there
    }

    /// All of them read anew.
    pub fn read(&mut self, table: &Path, blows: &BTreeMap<String, BlowRow>) {
        let found = |dir: PathBuf| Found {
            folder: folder_name(&dir),
            of: filmed_for(&dir),
            take: either(&dir, blows),
        };
        self.list = folders(table).into_iter().map(found).collect();
        // (The whole bodies first, and of them the one that was filmed last.)
        let day = |f: &Found| {
            let at = f.folder.find("-20").map_or(0, |i| i + 1);
            f.folder[at..].to_string()
        };
        let whole = |f: &Found| matches!(f.take, Ok(Either::Whole(_)));
        self.list
            .sort_by_cached_key(|f| (!whole(f), whole(f).then(|| std::cmp::Reverse(day(f)))));
    }

    /// What is wrong with those that cannot be opened, in one sentence each.
    pub fn wrong(&self) -> Vec<String> {
        let wrong = self.list.iter().filter_map(|f| f.take.as_ref().err());
        wrong.cloned().collect()
    }
}

/// The folder of this name among the takes beside a table.
pub fn folder_in(table: &Path, folder: &str) -> PathBuf {
    table.with_file_name(FOLDER).join(folder)
}

/// What a take was filmed for, whether it can be opened or not.
fn filmed_for(dir: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(dir.join(FILE)).ok()?;
    let sections = toml::read(&text).ok()?;
    let words = |key: &str| {
        let text = sections[0].get(key).and_then(Item::text);
        text.filter(|t| !t.is_empty()).map(str::to_string)
    };
    Some((words("weapon")?, words("skill")?))
}

/// The words of the take in a folder, and how one is said to be no take.
fn words_in(dir: &Path) -> Result<(String, impl Fn(String) -> String), String> {
    let called = folder_name(dir);
    let bad = move |why: String| format!("The take {called} cannot be opened: {why}");
    let text = std::fs::read_to_string(dir.join(FILE));
    let text = text.map_err(|e| bad(format!("its {FILE} cannot be read ({e})")))?;
    Ok((text, bad))
}

/// The take in a folder, of whichever sort it says it is.
pub fn either(dir: &Path, blows: &BTreeMap<String, BlowRow>) -> Result<Either, String> {
    let (text, bad) = words_in(dir)?;
    let format = toml::read(&text).ok();
    let format = format.and_then(|s| s[0].get("format").and_then(Item::num));
    match format == Some(whole::FORMAT) {
        true => whole::of_text(dir, &text)
            .map(|take| Either::Whole(Box::new(take)))
            .map_err(bad),
        false => read(dir, blows).map(Either::Path),
    }
}

/// The take of a weapon's path in a folder. `blows`: the movements there are.
pub fn read(dir: &Path, blows: &BTreeMap<String, BlowRow>) -> Result<Take, String> {
    let (text, bad) = words_in(dir)?;
    let take = of_text(dir, &text).map_err(&bad)?;
    if !blows.contains_key(&take.like) {
        return Err(bad(format!(
            "it is of the movement \u{201c}{}\u{201d}, and there is none of that name",
            take.like
        )));
    }
    all_there(dir, take.frames).map_err(bad)?;
    Ok(take)
}

/// What a take says it is called, if the screen can have it.
pub fn name_of(name: Option<String>) -> Result<String, String> {
    let name = name.ok_or("it has no name")?;
    if name.chars().count() > NAME {
        return Err(format!("its name has more than {NAME} letters"));
    }
    Ok(name)
}

/// How many frames a take says it has, if it can have so many.
pub fn frames_of(said: Option<f32>) -> Result<usize, String> {
    let frames = count(said.unwrap_or(0.0)).unwrap_or(0);
    if frames == 0 {
        return Err("it has no frames".into());
    }
    if frames > MOST {
        return Err(format!("it has {frames} frames; at most {MOST}"));
    }
    Ok(frames)
}

fn of_text(dir: &Path, text: &str) -> Result<Take, String> {
    let sections = toml::read(text).map_err(|e| format!("its {FILE} is not well written ({e})"))?;
    let head = &sections[0];
    let number = |key: &str| head.get(key).and_then(Item::num);
    let words = |key: &str| {
        let text = head.get(key).and_then(Item::text).map(str::trim);
        text.filter(|t| !t.is_empty()).map(str::to_string)
    };
    match number("format") {
        Some(FORMAT) => {}
        Some(other) => {
            return Err(format!(
                "it is written in the format {other}, and this bench reads {FORMAT} and {}: a newer \
                 bench is needed",
                whole::FORMAT
            ));
        }
        None => return Err("it does not say its format".into()),
    }
    let name = name_of(words("name"))?;
    let like = words("like").ok_or("it does not say which movement it is of (like)")?;
    let show = words("show");
    let fps = number("fps").filter(|v| *v >= 1.0 && v.is_finite());
    let fps = fps.ok_or("it does not say how many frames a second it has (fps)")?;
    let frames = frames_of(number("frames"))?;
    let moments = moments(head.get("moments"), frames)?;
    let turn = turn(head.get("faces"))?;
    let (row, two) = row(&sections)?;
    Ok(Take {
        dir: dir.to_path_buf(),
        name,
        like,
        show,
        fps,
        frames,
        moments,
        turn,
        row,
        two,
    })
}

fn count(v: f32) -> Option<usize> {
    (v >= 0.0 && v.fract() == 0.0 && v < 1e6).then_some(v as usize)
}

fn moments(of: Option<&Item>, frames: usize) -> Result<[usize; 4], String> {
    let four = of.and_then(Item::nums::<4>);
    let four =
        four.ok_or("its moments are not four frames (start, cut begins, cut is through, end)")?;
    let mut out = [0; 4];
    for (to, v) in out.iter_mut().zip(four) {
        *to = count(v).ok_or(format!("its moments are whole frames, and {v} is none"))?;
    }
    let list = out.map(|m| m.to_string()).join(", ");
    if !out.windows(2).all(|w| w[0] < w[1]) {
        return Err(format!(
            "its moments are out of order ({list}): each comes after the one before"
        ));
    }
    if out[3] >= frames {
        return Err(format!(
            "its moments ({list}) go past its last frame, which is {}",
            frames - 1
        ));
    }
    Ok(out)
}

/// The way he faces in the picture, as the bodies are turned for it: a word, or degrees for
/// what is between them (0 faces the camera, 90 the picture's right, -90 its left).
fn turn(of: Option<&Item>) -> Result<f32, String> {
    let word = of.and_then(Item::text);
    let degrees = of.and_then(Item::num).filter(|v| v.abs() <= 180.0);
    let known = match word {
        Some("right") => Some(90.0),
        Some("left") => Some(-90.0),
        Some("camera") => Some(0.0),
        Some("away") => Some(180.0),
        _ => degrees,
    };
    known.ok_or(
        "it does not say which way he faces: right, left, camera, away, or degrees from the \
         camera (90 is right)"
            .into(),
    )
}

/// The movement's moments, by the table's own reader and held to the table's own rules.
fn row(sections: &[toml::Section]) -> Result<(BlowRow, Option<bool>), String> {
    let blow = sections.iter().find(|s| s.path == ["blow"]);
    let blow = blow.ok_or("it has no movement ([blow])")?;
    let row = table::blow(blow).map_err(|e| format!("its movement: {}", plain(&e)))?;
    let alone = Grips {
        holds: BTreeMap::new(),
        props: BTreeMap::new(),
        blows: BTreeMap::from([(FOLDER.to_string(), row.clone())]),
        of: BTreeMap::new(),
    };
    if let Some(first) = alone.problems().first() {
        // (Said there of a row of a file: here the take's own is the only one.)
        let rule = first.split_once(FOLDER).map_or(first.as_str(), |(_, r)| r);
        let rule = plain(rule.trim_start_matches([':', ',', ' ']));
        return Err(format!("the game does not take its movement: {rule}"));
    }
    Ok((row, blow.get("two").map(Item::yes)))
}

fn plain(rule: &str) -> String {
    rule.replace('`', "")
}

/// Every frame is there.
pub fn all_there(dir: &Path, frames: usize) -> Result<(), String> {
    let gone: Vec<usize> = (0..frames).filter(|i| !file(dir, *i).is_file()).collect();
    let Some(first) = gone.first() else {
        return Ok(());
    };
    let first = file_name(*first);
    let (n, all) = (gone.len(), frames);
    Err(match n {
        _ if n == all => format!("none of its {all} frames is there (frames/{first} and on)"),
        1 => format!("a frame is missing, frames/{first}"),
        _ => format!("{n} of its {all} frames are missing, the first is frames/{first}"),
    })
}
