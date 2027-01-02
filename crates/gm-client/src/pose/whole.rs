//! A filmed take of the whole body (LOOK.md 6.9, "His whole body, filmed"): `take.toml` of the
//! format 2, with his movement as a clip of the game (`clip.gmk`) and the film of the same
//! stretch as pictures. Here it is read and held to its rules, and the marks he sets are kept
//! beside it (`marks.toml`). It is played by [`super::acted`]; no build and no table is asked.

use std::path::{Path, PathBuf};

use gm_model::clips::Clip;

use super::take;
use super::toml::{self, Item};

/// The way such a take is written that this bench reads.
pub const FORMAT: f32 = 2.0;
/// His marks, beside the take's own words: a take that comes again brings none.
const MARKS: &str = "marks.toml";
/// The least that is left between the two marks, seconds.
pub const LEAST: f32 = 0.1;
/// The largest clip's file: twenty seconds have 80 kB.
const LARGEST: u64 = 1 << 20;

/// A whole-body take that is whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Whole {
    pub dir: PathBuf,
    pub name: String,
    /// The weapon he played, and the skill, by their keys.
    pub show: Option<String>,
    pub skill: Option<String>,
    /// The pictures: how many a second, and how many. The first is the clip's first moment.
    pub fps: f32,
    pub frames: usize,
    /// How the body is turned from facing the camera to be seen as he was, degrees.
    pub turn: f32,
    /// From when to when he moves, seconds: as the film was read, and as he marked it.
    pub moves: (f32, f32),
    pub marks: (f32, f32),
    /// Where his two hands were on what he held, centimetres from its butt (the right one, the
    /// left one), and from when to when the left one was on it too.
    pub hands: Option<(f32, f32)>,
    pub both: Vec<(f32, f32)>,
    /// What the phone did not see of him.
    pub hidden: String,
    pub clip: Clip,
}

impl Whole {
    pub fn long(&self) -> f32 {
        self.clip.seconds()
    }

    /// The picture, from 0, of a second of the clip.
    pub fn frame_of(&self, t: f32) -> usize {
        ((t.max(0.0) * self.fps).round() as usize).min(self.frames - 1)
    }

    /// Two marks within the clip, apart by the least there is.
    pub fn kept(&self, (from, to): (f32, f32)) -> (f32, f32) {
        let from = from.clamp(0.0, (self.long() - LEAST).max(0.0));
        (from, to.clamp(from + LEAST, self.long().max(from + LEAST)))
    }

    /// The marks into their file, or away with it where they are the film's own again.
    pub fn keep_marks(&self) -> Result<(), String> {
        let path = self.dir.join(MARKS);
        let done = if self.marks == self.moves {
            match std::fs::remove_file(&path) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                other => other,
            }
        } else {
            let (from, to) = self.marks;
            let text = format!(
                "# Where this take begins and ends, seconds of its clip: set in the pose bench.\n\
                 start = {from:.3}\nend = {to:.3}\n"
            );
            std::fs::write(&path, text)
        };
        done.map_err(|e| {
            format!(
                "The two marks are set here, but could not be kept in {} ({e}): the next start of \
                 the bench has the film's own again",
                path.display()
            )
        })
    }
}

/// The take of the words `text` in the folder `dir`.
pub fn of_text(dir: &Path, text: &str) -> Result<Whole, String> {
    let sections =
        toml::read(text).map_err(|e| format!("its take.toml is not well written ({e})"))?;
    let head = &sections[0];
    let number = |key: &str| head.get(key).and_then(Item::num).filter(|v| v.is_finite());
    let words = |key: &str| {
        let text = head.get(key).and_then(Item::text).map(str::trim);
        text.filter(|t| !t.is_empty()).map(str::to_string)
    };
    let name = take::name_of(words("name"))?;
    let file = words("body").ok_or("it does not say which file has his movement (body)")?;
    let clip = clip(dir, &file)?;
    let fps = number("fps").filter(|v| *v >= 1.0);
    let fps = fps.ok_or("it does not say how many pictures a second it has (fps)")?;
    let frames = take::frames_of(number("frames"))?;
    take::all_there(dir, frames)?;
    let turn = number("faces").filter(|v| v.abs() <= 180.0);
    let turn = turn.ok_or("it does not say which way he stood (faces: degrees, 90 is right)")?;
    let hands = head.get("hands").and_then(Item::nums::<2>);
    let two: Vec<f32> = match head.get("both") {
        Some(item) => item.list().iter().filter_map(Item::num).collect(),
        None => Vec::new(),
    };
    let ordered = two.windows(2).all(|w| w[0] <= w[1]) && two.iter().all(|v| v.is_finite());
    if !two.len().is_multiple_of(2) || !ordered {
        return Err(
            "when both his hands held it is not in pairs of seconds, one after the \
                    other (both)"
                .into(),
        );
    }
    let mut out = Whole {
        dir: dir.to_path_buf(),
        name,
        show: words("show"),
        skill: words("skill"),
        fps,
        frames,
        turn,
        moves: (0.0, clip.seconds()),
        marks: (0.0, 0.0),
        hands: hands.map(|[right, left]| (right, left)),
        both: two.chunks(2).map(|c| (c[0], c[1])).collect(),
        hidden: words("hidden").unwrap_or_default(),
        clip,
    };
    if let (Some(from), Some(to)) = (number("start"), number("end")) {
        out.moves = out.kept((from, to));
    }
    out.marks = marks_in(dir).map_or(out.moves, |marks| out.kept(marks));
    Ok(out)
}

fn clip(dir: &Path, file: &str) -> Result<Clip, String> {
    // (A name in this folder and no way out of it.)
    if Path::new(file).file_name().is_none_or(|n| n != file) {
        return Err(format!(
            "its movement is to be a file beside it, and not {file}"
        ));
    }
    let path = dir.join(file);
    let large = std::fs::metadata(&path).map(|m| m.len());
    let large = large.map_err(|e| format!("his movement, {file}, cannot be read ({e})"))?;
    if large > LARGEST {
        return Err(format!("his movement, {file}, is too large to be one"));
    }
    let bytes = std::fs::read(&path).map_err(|e| format!("his movement, {file}: {e}"))?;
    let clip = Clip::from_source("filmed", &bytes);
    clip.map_err(|e| format!("his movement, {file}, is not one the game can play ({e})"))
}

/// The marks he set before; none, or none that can be read: the film's own.
fn marks_in(dir: &Path) -> Option<(f32, f32)> {
    let text = std::fs::read_to_string(dir.join(MARKS)).ok()?;
    let sections = toml::read(&text).ok()?;
    let number = |key: &str| sections[0].get(key).and_then(Item::num);
    let (from, to) = (number("start")?, number("end")?);
    (from.is_finite() && to.is_finite() && from < to).then_some((from, to))
}
