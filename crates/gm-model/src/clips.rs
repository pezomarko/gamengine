//! Authored clips for the shared animation set (MODELS.md 9.1): `clips.gmk` of the content
//! bundle, its strict reader, and the sampler. A clip is frames of 21 bone rotations and the
//! body's offset on the standard rig; like a procedural pose it drives any model, because a
//! bone is its pivot and a rotation is in model axes relative to the T-pose. The set is the
//! game's: an upload still carries none, and what a clip plays is decided by the snapshot's
//! stance and timed by the server's ticks ([`crate::anim::Animator`]), so no art can hide or
//! shorten a wind-up.

use glam::{Quat, Vec3};

use crate::pose::Pose;

/// Bones a clip drives: the rig's first 21 (the three prop bones follow their parents).
pub const DRIVEN: usize = 21;
/// One frame: three 16-bit words a bone, and the offset's three.
pub const FRAME_BYTES: usize = DRIVEN * 6 + 6;
/// An offset of one hips' height, as stored: a body multiplies by its own hips' height.
pub const OFFSET_ONE: f32 = 8192.0;
/// No mark.
pub const NO_MARK: u16 = u16::MAX;

pub const SET_MAGIC: [u8; 4] = *b"GMK1";
pub const CLIP_MAGIC: [u8; 4] = *b"GMKC";
/// The set's own version: a client plays the procedural poses under a set of another.
/// (2 since 2026-12-23: the holds are the table's, a play may name an ability, another
/// clip's legs, or be laid over the procedural pose.)
/// (3 since 2026-12-24, CH-11: a play may be a look's own, so that a smith stands as a
/// smith and a keeper as a keeper.)
/// (4 since 2026-12-25, AP13: a clip has a third mark, `contact`, where the blade passes
/// the reach, and a play may name a clip played on after its stance, `after`.)
pub const SET_VERSION: u16 = 4;
/// No clip, no ability: what a play's `legs` and `ability` hold when it names none.
pub const NONE: u16 = u16::MAX;

/// Bounds a reader holds before it allocates.
pub mod limits {
    pub const MAX_CLIPS: usize = 256;
    pub const MAX_FRAMES: usize = 600;
    pub const MAX_PLAYS: usize = 1024;
    pub const MAX_HOLDS: usize = 512;
    pub const MAX_KEY: usize = 48;
    pub const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
    pub const MAX_RAW_BYTES: usize = 8 * 1024 * 1024;
}

/// What the right hand holds, as far as motion cares. The holds are `anims.toml`'s
/// (`[holds]`: a name and the props that are it), numbered 1 and up in the table's order;
/// three are fixed.
pub mod hold {
    /// A play row for every hold; never a body's.
    pub const ANY: u8 = 255;
    /// A prop no list names.
    pub const OTHER: u8 = 254;
    pub const EMPTY: u8 = 0;
    /// The most named holds a table may have.
    pub const MOST: usize = 64;
}

/// A play row's flags.
pub mod play {
    /// The clip's motion from its first frame is laid over the stance's procedural pose
    /// (a flinch over the stagger) instead of standing in its place.
    pub const OVER: u8 = 1;
    /// On an idle row: the arms keep this clip's hold while the body strides or is in
    /// the air (a two-hander carried in both hands, a crossbow kept levelled).
    pub const CARRY: u8 = 2;
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ClipError {
    #[error("not a clip file")]
    Magic,
    #[error("clip format {0}; this build reads {SET_VERSION}")]
    Version(u16),
    #[error("the file ends early or runs on")]
    Length,
    #[error("{0} out of range")]
    Range(&'static str),
    #[error("{0} bytes; at most {1}")]
    TooLarge(usize, usize),
    #[error("the payload does not inflate")]
    Inflate,
}

/// One clip: its frames as stored (`FRAME_BYTES` each), decoded when sampled.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub key: String,
    pub fps: u8,
    pub looped: bool,
    /// The frame where the wind-up ends (the blow lands, the bolt leaves, the guard is up),
    /// and the frame where the active part ends; `NO_MARK` without one.
    pub strike: u16,
    pub rest: u16,
    /// The frame where the blade passes the reach, inside the active part (FEEL.md 3.6: a
    /// striker's hold starts there); `NO_MARK` without one, and the hold starts at `strike`.
    pub contact: u16,
    /// Ground a loop covers, in hips' heights (0 for a clip that stands).
    pub stride: f32,
    data: Vec<u8>,
}

/// A row of the play table: the clip a stance plays for a hold; for the run, the ground
/// speed (units a second) at which it is played pure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Play {
    pub state: u8,
    pub hold: u8,
    pub clip: u16,
    pub speed: u16,
    /// The clip the hips and the legs are taken from (looped), the row's own clip giving
    /// the body from the spine up: a guard that stands on the idle's legs. `NONE`: the
    /// clip's own.
    pub legs: u16,
    /// The ability whose stance this row is for, an index into the set's `abilities`
    /// (a blow of its own: the sparring master's drill); `NONE`: any ability's.
    pub ability: u16,
    /// The look whose stance this row is for, an index into the set's `models` (a smith's
    /// idle, a keeper's): the key of an official look, as the zone names it (`Look.body`,
    /// CONTENT.md 3.2); `NONE`: anybody's.
    pub model: u16,
    /// The clip played on once after the row's stance ends into the idle or the stride
    /// (`anim::Animator`, MODELS.md 9.1): the row's own clip goes on from where the stance
    /// left it, another begins; `NONE`: none.
    pub after: u16,
    /// `play::OVER`, `play::CARRY`.
    pub flags: u8,
}

impl Play {
    /// A row for a stance and a hold that plays a clip whole, for any ability.
    pub fn plain(state: u8, hold: u8, clip: u16, speed: u16) -> Play {
        Play {
            state,
            hold,
            clip,
            speed,
            legs: NONE,
            ability: NONE,
            model: NONE,
            after: NONE,
            flags: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClipSet {
    pub clips: Vec<Clip>,
    pub plays: Vec<Play>,
    /// A prop's hold, by prop key.
    pub holds: Vec<(String, u8)>,
    /// The abilities that have rows of their own, by key (`Play.ability`).
    pub abilities: Vec<String>,
    /// The looks that have rows of their own, by key (`Play.model`).
    pub models: Vec<String>,
}

fn unpack_quat(b: &[u8]) -> Quat {
    let w = [
        u16::from_le_bytes([b[0], b[1]]),
        u16::from_le_bytes([b[2], b[3]]),
        u16::from_le_bytes([b[4], b[5]]),
    ];
    let dropped = ((w[0] >> 15) | ((w[1] >> 15) << 1)) as usize;
    let part = |v: u16| ((v & 0x7fff) as f32 - 16384.0) / (16383.0 * std::f32::consts::SQRT_2);
    let three = [part(w[0]), part(w[1]), part(w[2])];
    let last = (1.0 - three.iter().map(|c| c * c).sum::<f32>())
        .max(0.0)
        .sqrt();
    let mut q = [0.0f32; 4];
    let mut k = 0;
    for (i, c) in q.iter_mut().enumerate() {
        if i == dropped {
            *c = last;
        } else {
            *c = three[k];
            k += 1;
        }
    }
    Quat::from_xyzw(q[0], q[1], q[2], q[3]).normalize()
}

/// A rotation as a frame stores it: the largest component dropped (and made positive), the
/// other three in 15 bits each of ±1/√2, the dropped one's index in the two top bits.
pub fn pack_quat(q: Quat) -> [u8; 6] {
    let q = q.normalize();
    let mut c = [q.x, q.y, q.z, q.w];
    let mut dropped = 0;
    for i in 1..4 {
        if c[i].abs() > c[dropped].abs() {
            dropped = i;
        }
    }
    if c[dropped] < 0.0 {
        c = c.map(|v| -v);
    }
    let mut words = [0u16; 3];
    let mut k = 0;
    for (i, v) in c.iter().enumerate() {
        if i != dropped {
            let n = (v * std::f32::consts::SQRT_2 * 16383.0).round() as i32 + 16384;
            words[k] = n.clamp(1, 32767) as u16;
            k += 1;
        }
    }
    words[0] |= ((dropped & 1) as u16) << 15;
    words[1] |= ((dropped >> 1) as u16) << 15;
    let mut out = [0u8; 6];
    for (i, w) in words.iter().enumerate() {
        out[i * 2..i * 2 + 2].copy_from_slice(&w.to_le_bytes());
    }
    out
}

/// A pose as one frame's bytes (the tools' and the tests' writer).
pub fn pack_frame(rot: &[Quat; DRIVEN], offset: Vec3) -> [u8; FRAME_BYTES] {
    let mut out = [0u8; FRAME_BYTES];
    for (i, q) in rot.iter().enumerate() {
        out[i * 6..i * 6 + 6].copy_from_slice(&pack_quat(*q));
    }
    for (i, v) in offset.to_array().iter().enumerate() {
        let n = (v * OFFSET_ONE).round().clamp(-32767.0, 32767.0) as i16;
        out[DRIVEN * 6 + i * 2..DRIVEN * 6 + i * 2 + 2].copy_from_slice(&n.to_le_bytes());
    }
    out
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], ClipError> {
        let end = self.at.checked_add(n).ok_or(ClipError::Length)?;
        let out = self.bytes.get(self.at..end).ok_or(ClipError::Length)?;
        self.at = end;
        Ok(out)
    }

    fn u8(&mut self) -> Result<u8, ClipError> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, ClipError> {
        let b = self.take(2)?;
        Ok(u16::from_le_bytes([b[0], b[1]]))
    }

    fn f32(&mut self) -> Result<f32, ClipError> {
        let b = self.take(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn key(&mut self) -> Result<String, ClipError> {
        let n = self.u8()? as usize;
        if n == 0 || n > limits::MAX_KEY {
            return Err(ClipError::Range("a key's length"));
        }
        let s = std::str::from_utf8(self.take(n)?).map_err(|_| ClipError::Range("a key"))?;
        Ok(s.to_string())
    }
}

fn write_key(out: &mut Vec<u8>, key: &str) {
    out.push(key.len() as u8);
    out.extend_from_slice(key.as_bytes());
}

impl Clip {
    /// A clip of frames as stored. `data` is `FRAME_BYTES` a frame.
    pub fn new(key: &str, fps: u8, looped: bool, stride: f32, data: Vec<u8>) -> Clip {
        Clip {
            key: key.to_string(),
            fps,
            looped,
            strike: NO_MARK,
            rest: NO_MARK,
            contact: NO_MARK,
            stride,
            data,
        }
    }

    /// A clip's source file (`assets/content/anims/<key>.gmk`, written by
    /// `scripts/art/clips.py`): `GMKC`, version 1, the rate, the frame count, the stride,
    /// the frames. The key, the loop and the marks are `anims.toml`'s.
    pub fn from_source(key: &str, file: &[u8]) -> Result<Clip, ClipError> {
        let mut r = Reader { bytes: file, at: 0 };
        if r.take(4)? != CLIP_MAGIC {
            return Err(ClipError::Magic);
        }
        let version = r.u8()?;
        if version != 1 {
            return Err(ClipError::Version(version as u16));
        }
        let fps = r.u8()?;
        let frames = r.u16()? as usize;
        let stride = r.f32()?;
        let data = r.take(frames * FRAME_BYTES)?.to_vec();
        if r.at != file.len() {
            return Err(ClipError::Length);
        }
        let clip = Clip::new(key, fps, false, stride, data);
        clip.validate()?;
        Ok(clip)
    }

    fn validate(&self) -> Result<(), ClipError> {
        let frames = self.frames();
        if self.key.is_empty() || self.key.len() > limits::MAX_KEY {
            return Err(ClipError::Range("a key's length"));
        }
        if !(1..=120).contains(&self.fps) {
            return Err(ClipError::Range("a clip's rate"));
        }
        if !(2..=limits::MAX_FRAMES).contains(&frames) || self.data.len() != frames * FRAME_BYTES {
            return Err(ClipError::Range("a clip's frames"));
        }
        if !self.stride.is_finite() || !(0.0..=64.0).contains(&self.stride) {
            return Err(ClipError::Range("a clip's stride"));
        }
        let marked = |m: u16| m == NO_MARK || (m as usize) < frames;
        if !marked(self.strike) || !marked(self.rest) || !marked(self.contact) {
            return Err(ClipError::Range("a mark"));
        }
        let before = |a: u16, b: u16| a == NO_MARK || b == NO_MARK || a < b;
        let inside = |a: u16, b: u16| a == NO_MARK || b == NO_MARK || a <= b;
        if !before(self.strike, self.rest)
            || !inside(self.strike, self.contact)
            || !inside(self.contact, self.rest)
        {
            return Err(ClipError::Range("the marks' order"));
        }
        Ok(())
    }

    pub fn frames(&self) -> usize {
        self.data.len() / FRAME_BYTES
    }

    /// The clip's own length in seconds: its last frame's time.
    pub fn seconds(&self) -> f32 {
        (self.frames().saturating_sub(1)) as f32 / self.fps.max(1) as f32
    }

    /// A mark in seconds, when the clip has it.
    pub fn mark(&self, frame: u16) -> Option<f32> {
        (frame != NO_MARK).then(|| frame as f32 / self.fps.max(1) as f32)
    }

    /// Where the `contact` mark is in the active part, 0 (at the strike) to 1 (at the rest),
    /// as the swing stretches that part over a blow's active ticks (`anim::Animator`): the
    /// strike from the start without one, the rest the clip's end without one. `None`
    /// without the mark.
    pub fn contact_share(&self) -> Option<f32> {
        if self.contact == NO_MARK {
            return None;
        }
        let frame = |m: u16, or: usize| if m == NO_MARK { or } else { m as usize };
        let s = frame(self.strike, 0);
        let r = frame(self.rest, self.frames().saturating_sub(1));
        let c = self.contact as usize;
        Some(if r > s {
            (c.saturating_sub(s) as f32 / (r - s) as f32).min(1.0)
        } else {
            0.0
        })
    }

    fn frame(&self, i: usize) -> ([Quat; DRIVEN], Vec3) {
        let b = &self.data[i * FRAME_BYTES..(i + 1) * FRAME_BYTES];
        let mut rot = [Quat::IDENTITY; DRIVEN];
        for (k, q) in rot.iter_mut().enumerate() {
            *q = unpack_quat(&b[k * 6..k * 6 + 6]);
        }
        let at = DRIVEN * 6;
        let part = |k: usize| i16::from_le_bytes([b[at + k * 2], b[at + k * 2 + 1]]) as f32;
        (rot, Vec3::new(part(0), part(1), part(2)) / OFFSET_ONE)
    }

    /// The pose `seconds` into the clip for a body whose hips stand `hips_z` high: between
    /// the two frames around that time. A loop wraps (its last frame is its first); a clip
    /// that ends holds its last frame.
    pub fn sample(&self, seconds: f32, hips_z: f32) -> Pose {
        let last = (self.frames() - 1) as f32;
        let mut f = seconds.max(0.0) * self.fps as f32;
        f = if self.looped {
            f.rem_euclid(last.max(1.0))
        } else {
            f.min(last)
        };
        let i = (f.floor() as usize).min(self.frames() - 1);
        let j = (i + 1).min(self.frames() - 1);
        let t = f - i as f32;
        let (a, ao) = self.frame(i);
        let (b, bo) = self.frame(j);
        let mut pose = Pose::REST;
        for k in 0..DRIVEN {
            pose.rot[k] = a[k].lerp(b[k], t);
        }
        pose.offset = ao.lerp(bo, t) * hips_z;
        pose
    }
}

impl ClipSet {
    pub fn clip(&self, key: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.key == key)
    }

    /// The hold of a prop by its key: `OTHER` for one no list names.
    pub fn hold_of(&self, prop: &str) -> u8 {
        self.holds
            .iter()
            .find(|(k, _)| k == prop)
            .map_or(hold::OTHER, |(_, h)| *h)
    }

    /// The rows a stance plays: the acted ability's own when it has any; else the look's
    /// own for what it holds, else the look's for any hold; else the hold's own; else the
    /// rows for any hold.
    pub fn plays(
        &self,
        state: u8,
        held: u8,
        ability: Option<&str>,
        look: Option<&str>,
    ) -> impl Iterator<Item = &Play> {
        let index = |keys: &[String], key: Option<&str>| {
            key.and_then(|key| keys.iter().position(|k| k == key))
                .map_or(NONE, |i| i as u16)
        };
        let any = |ability: u16, model: u16, hold: Option<u8>| {
            self.plays.iter().any(|p| {
                p.state == state
                    && p.ability == ability
                    && p.model == model
                    && hold.is_none_or(|h| p.hold == h)
            })
        };
        let (acted, worn) = (index(&self.abilities, ability), index(&self.models, look));
        // (ability, model, hold): the first of these that has a row.
        let want = if acted != NONE && any(acted, NONE, None) {
            (acted, NONE, None)
        } else if worn != NONE && any(NONE, worn, Some(held)) {
            (NONE, worn, Some(held))
        } else if worn != NONE && any(NONE, worn, Some(hold::ANY)) {
            (NONE, worn, Some(hold::ANY))
        } else if any(NONE, NONE, Some(held)) {
            (NONE, NONE, Some(held))
        } else {
            (NONE, NONE, Some(hold::ANY))
        };
        self.plays.iter().filter(move |p| {
            p.state == state
                && p.ability == want.0
                && p.model == want.1
                && want.2.is_none_or(|h| p.hold == h)
        })
    }

    /// The row a stance plays for a hold, an ability and a look: of several, the one whose
    /// clip's own wind-up is nearest `windup` seconds (a quick bolt plays the short cast),
    /// the first when the time is not known or the clips have no mark.
    pub fn play(
        &self,
        state: u8,
        held: u8,
        ability: Option<&str>,
        look: Option<&str>,
        windup: Option<f32>,
    ) -> Option<&Play> {
        let mut best: Option<(&Play, f32)> = None;
        for p in self.plays(state, held, ability, look) {
            let Some(clip) = self.clips.get(p.clip as usize) else {
                continue;
            };
            let off = match (windup, clip.mark(clip.strike)) {
                (Some(w), Some(s)) if w > 0.0 && s > 0.0 => (s / w).ln().abs(),
                _ => f32::MAX,
            };
            if best.is_none_or(|(_, least)| off < least) {
                best = Some((p, off));
            }
        }
        best.map(|(p, _)| p)
    }

    /// The clip of a row.
    pub fn clip_of(&self, p: &Play) -> Option<&Clip> {
        self.clips.get(p.clip as usize)
    }

    fn validate(&self) -> Result<(), ClipError> {
        if self.clips.len() > limits::MAX_CLIPS {
            return Err(ClipError::Range("the clips' count"));
        }
        if self.plays.len() > limits::MAX_PLAYS
            || self.holds.len() > limits::MAX_HOLDS
            || self.abilities.len() > limits::MAX_PLAYS
            || self.models.len() > limits::MAX_PLAYS
        {
            return Err(ClipError::Range("a table's length"));
        }
        for c in &self.clips {
            c.validate()?;
        }
        let clip = |i: u16| (i as usize) < self.clips.len();
        if self.plays.iter().any(|p| {
            !clip(p.clip)
                || (p.legs != NONE && !clip(p.legs))
                || (p.after != NONE && !clip(p.after))
                || (p.ability != NONE && p.ability as usize >= self.abilities.len())
                || (p.model != NONE && p.model as usize >= self.models.len())
        }) {
            return Err(ClipError::Range(
                "a play's clip, legs, ability, look or after",
            ));
        }
        let mut keys = self
            .holds
            .iter()
            .map(|(k, _)| k)
            .chain(&self.abilities)
            .chain(&self.models);
        if keys.any(|k| k.is_empty() || k.len() > limits::MAX_KEY) {
            return Err(ClipError::Range("a key's length"));
        }
        Ok(())
    }

    /// `clips.gmk` (MODELS.md 9.1). Deterministic: the same set is the same bytes.
    pub fn encode(&self) -> Result<Vec<u8>, ClipError> {
        self.validate()?;
        let mut raw = Vec::new();
        raw.extend_from_slice(&(self.clips.len() as u16).to_le_bytes());
        raw.extend_from_slice(&(self.plays.len() as u16).to_le_bytes());
        raw.extend_from_slice(&(self.holds.len() as u16).to_le_bytes());
        raw.extend_from_slice(&(self.abilities.len() as u16).to_le_bytes());
        raw.extend_from_slice(&(self.models.len() as u16).to_le_bytes());
        for c in &self.clips {
            write_key(&mut raw, &c.key);
            raw.push(c.fps);
            raw.push(c.looped as u8);
            raw.extend_from_slice(&(c.frames() as u16).to_le_bytes());
            raw.extend_from_slice(&c.strike.to_le_bytes());
            raw.extend_from_slice(&c.rest.to_le_bytes());
            raw.extend_from_slice(&c.contact.to_le_bytes());
            raw.extend_from_slice(&c.stride.to_le_bytes());
            raw.extend_from_slice(&c.data);
        }
        for p in &self.plays {
            raw.push(p.state);
            raw.push(p.hold);
            raw.extend_from_slice(&p.clip.to_le_bytes());
            raw.extend_from_slice(&p.speed.to_le_bytes());
            raw.extend_from_slice(&p.legs.to_le_bytes());
            raw.extend_from_slice(&p.ability.to_le_bytes());
            raw.extend_from_slice(&p.model.to_le_bytes());
            raw.extend_from_slice(&p.after.to_le_bytes());
            raw.push(p.flags);
            raw.push(0);
        }
        for (key, h) in &self.holds {
            raw.push(*h);
            write_key(&mut raw, key);
        }
        for key in self.abilities.iter().chain(&self.models) {
            write_key(&mut raw, key);
        }
        if raw.len() > limits::MAX_RAW_BYTES {
            return Err(ClipError::TooLarge(raw.len(), limits::MAX_RAW_BYTES));
        }
        let mut out = Vec::with_capacity(12 + raw.len() / 2);
        out.extend_from_slice(&SET_MAGIC);
        out.extend_from_slice(&SET_VERSION.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(&(raw.len() as u32).to_le_bytes());
        out.extend_from_slice(&miniz_oxide::deflate::compress_to_vec_zlib(&raw, 6));
        if out.len() > limits::MAX_FILE_BYTES {
            return Err(ClipError::TooLarge(out.len(), limits::MAX_FILE_BYTES));
        }
        Ok(out)
    }

    pub fn decode(file: &[u8]) -> Result<ClipSet, ClipError> {
        if file.len() > limits::MAX_FILE_BYTES {
            return Err(ClipError::TooLarge(file.len(), limits::MAX_FILE_BYTES));
        }
        if file.len() < 12 || file[..4] != SET_MAGIC {
            return Err(ClipError::Magic);
        }
        let version = u16::from_le_bytes([file[4], file[5]]);
        if version != SET_VERSION {
            return Err(ClipError::Version(version));
        }
        let raw_len = u32::from_le_bytes([file[8], file[9], file[10], file[11]]) as usize;
        if raw_len > limits::MAX_RAW_BYTES {
            return Err(ClipError::TooLarge(raw_len, limits::MAX_RAW_BYTES));
        }
        let raw = miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(&file[12..], raw_len)
            .map_err(|_| ClipError::Inflate)?;
        if raw.len() != raw_len {
            return Err(ClipError::Length);
        }
        let mut r = Reader { bytes: &raw, at: 0 };
        let (clips, plays, holds) = (r.u16()? as usize, r.u16()? as usize, r.u16()? as usize);
        let abilities = r.u16()? as usize;
        let models = r.u16()? as usize;
        if clips > limits::MAX_CLIPS
            || plays.max(abilities).max(models) > limits::MAX_PLAYS
            || holds > limits::MAX_HOLDS
        {
            return Err(ClipError::Range("a table's length"));
        }
        let mut set = ClipSet::default();
        for _ in 0..clips {
            let key = r.key()?;
            let (fps, looped) = (r.u8()?, r.u8()?);
            let frames = r.u16()? as usize;
            let (strike, rest, contact) = (r.u16()?, r.u16()?, r.u16()?);
            let stride = r.f32()?;
            if looped > 1 || frames > limits::MAX_FRAMES {
                return Err(ClipError::Range("a clip's header"));
            }
            let data = r.take(frames * FRAME_BYTES)?.to_vec();
            set.clips.push(Clip {
                key,
                fps,
                looped: looped == 1,
                strike,
                rest,
                contact,
                stride,
                data,
            });
        }
        for _ in 0..plays {
            let play = Play {
                state: r.u8()?,
                hold: r.u8()?,
                clip: r.u16()?,
                speed: r.u16()?,
                legs: r.u16()?,
                ability: r.u16()?,
                model: r.u16()?,
                after: r.u16()?,
                flags: r.u8()?,
            };
            r.take(1)?;
            set.plays.push(play);
        }
        for _ in 0..holds {
            let h = r.u8()?;
            set.holds.push((r.key()?, h));
        }
        for _ in 0..abilities {
            set.abilities.push(r.key()?);
        }
        for _ in 0..models {
            set.models.push(r.key()?);
        }
        if r.at != raw.len() {
            return Err(ClipError::Length);
        }
        set.validate()?;
        Ok(set)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A named hold of the tests' tables.
    const BLADE: u8 = 1;

    fn turning(frames: usize) -> Clip {
        let mut data = Vec::new();
        for f in 0..frames {
            let mut rot = [Quat::IDENTITY; DRIVEN];
            for (k, q) in rot.iter_mut().enumerate() {
                *q = Quat::from_rotation_y((f as f32 * 7.0 + k as f32 * 3.0).to_radians())
                    * Quat::from_rotation_x((k as f32 * 11.0 - f as f32).to_radians());
            }
            data.extend_from_slice(&pack_frame(&rot, Vec3::new(0.0, 0.01 * f as f32, -0.1)));
        }
        Clip::new("turning", 30, false, 0.0, data)
    }

    #[test]
    fn a_rotation_survives_its_six_bytes_within_a_tenth_of_a_degree() {
        let mut worst = 0.0f32;
        for i in 0..2000 {
            let a = i as f32 * 0.731;
            let q = Quat::from_euler(glam::EulerRot::ZYX, a, a * 1.7 + 0.3, a * 0.37 - 1.0);
            let back = unpack_quat(&pack_quat(q));
            worst = worst.max(q.angle_between(back).to_degrees());
        }
        // (Most of this is f32's own noise in an angle so near none: the 15 bits a
        // component give 0.005 degrees.)
        assert!(worst < 0.1, "worst error {worst} degrees");
        // The dropped component may be any of the four.
        for q in [
            Quat::from_xyzw(1.0, 0.0, 0.0, 0.0),
            Quat::IDENTITY,
            -Quat::IDENTITY,
        ] {
            assert!(q.angle_between(unpack_quat(&pack_quat(q))).to_degrees() < 0.1);
        }
    }

    #[test]
    fn a_set_is_its_bytes_and_a_reader_refuses_what_is_not_one() {
        let mut clip = turning(12);
        clip.strike = 4;
        clip.rest = 8;
        clip.contact = 5;
        // The contact a quarter into the active part; without it, none.
        assert_eq!(clip.contact_share(), Some(0.25));
        assert_eq!(turning(12).contact_share(), None);
        let set = ClipSet {
            clips: vec![
                clip,
                Clip {
                    looped: true,
                    stride: 6.0,
                    key: "run".into(),
                    ..turning(9)
                },
            ],
            plays: vec![
                Play::plain(3, BLADE, 0, 0),
                Play::plain(1, hold::ANY, 1, 264),
                Play {
                    legs: 1,
                    ability: 0,
                    after: 1,
                    flags: play::OVER,
                    ..Play::plain(3, hold::ANY, 0, 0)
                },
            ],
            holds: vec![("sword".into(), BLADE)],
            abilities: vec!["drill".into()],
            models: vec!["smith".into()],
        };
        let bytes = set.encode().unwrap();
        assert_eq!(ClipSet::decode(&bytes).unwrap(), set);
        assert_eq!(set.encode().unwrap(), bytes, "the same set, the same bytes");
        assert_eq!(set.hold_of("sword"), BLADE);
        assert_eq!(set.hold_of("spoon"), hold::OTHER);
        let key = |p: Option<&Play>| p.and_then(|p| set.clip_of(p)).map(|c| c.key.as_str());
        assert_eq!(key(set.play(3, BLADE, None, None, None)), Some("turning"));
        assert!(
            set.play(3, 9, None, None, None).is_none(),
            "no row for that hold in that stance"
        );
        assert_eq!(key(set.play(1, 9, None, None, None)), Some("run"));
        // An ability with rows of its own plays them whatever is held; another does not.
        let own = set
            .play(3, 9, Some("drill"), None, None)
            .expect("the drill's own");
        assert_eq!((own.legs, own.flags), (1, play::OVER));
        let other = set
            .play(3, BLADE, Some("sword"), None, None)
            .map(|p| p.ability);
        assert_eq!(other, Some(NONE));
        // A look with rows of its own plays them: for what it holds before for any hold,
        // and before the hold's own rows; an ability's row still wins; another look does
        // not see them.
        let mut town = set.clone();
        let smith = |hold: u8, clip: u16| Play {
            model: 0,
            ..Play::plain(3, hold, clip, 0)
        };
        town.plays.push(smith(hold::ANY, 1));
        let of = |s: &ClipSet, held: u8, ability: Option<&str>, look: Option<&str>| {
            s.play(3, held, ability, look, None)
                .map(|p| (p.clip, p.model))
        };
        assert_eq!(of(&town, BLADE, None, Some("smith")), Some((1, 0)));
        assert_eq!(of(&town, BLADE, None, Some("keeper")), Some((0, NONE)));
        assert_eq!(of(&town, BLADE, None, None), Some((0, NONE)));
        assert_eq!(
            of(&town, BLADE, Some("drill"), Some("smith")),
            Some((0, NONE))
        );
        town.plays.push(smith(hold::EMPTY, 0));
        assert_eq!(of(&town, hold::EMPTY, None, Some("smith")), Some((0, 0)));
        assert_eq!(of(&town, BLADE, None, Some("smith")), Some((1, 0)));
        let bytes = town.encode().unwrap();
        assert_eq!(ClipSet::decode(&bytes).unwrap(), town);
        // Of two clips a stance may play, the one whose own wind-up is nearest the
        // ability's: a quick blow the short one, a slow blow the long one.
        let mut two = set.clone();
        let mut long = turning(40);
        long.key = "long".into();
        long.strike = 30;
        long.rest = 35;
        two.clips.push(long);
        two.plays.push(Play::plain(3, BLADE, 2, 0));
        let pick = |w: f32| two.play(3, BLADE, None, None, Some(w)).map(|p| p.clip);
        assert_eq!((pick(0.1), pick(0.9)), (Some(0), Some(2)));
        assert_eq!(
            two.play(3, BLADE, None, None, None).map(|p| p.clip),
            Some(0)
        );
        // Not one: another magic, another version, a file cut short.
        let mut other = bytes.clone();
        other[0] = b'X';
        assert_eq!(ClipSet::decode(&other), Err(ClipError::Magic));
        let mut newer = bytes.clone();
        newer[4] = 9;
        assert_eq!(ClipSet::decode(&newer), Err(ClipError::Version(9)));
        assert!(ClipSet::decode(&bytes[..bytes.len() - 9]).is_err());
        // A play that names no clip, and marks out of order, are refused by the writer too.
        let mut bad = set.clone();
        bad.plays[0].clip = 7;
        assert!(bad.encode().is_err());
        let mut bad = set.clone();
        bad.clips[0].rest = 2;
        assert!(bad.encode().is_err());
        let mut bad = set.clone();
        bad.plays[2].after = 9;
        assert!(bad.encode().is_err(), "an after that names no clip");
        // A contact outside the active part, or past the clip, is refused; at either end of
        // it, taken.
        for (contact, ok) in [(3, false), (4, true), (8, true), (9, false), (12, false)] {
            let mut marked = set.clone();
            marked.clips[0].contact = contact;
            assert_eq!(marked.encode().is_ok(), ok, "contact at frame {contact}");
        }
    }

    #[test]
    fn a_sample_is_between_its_frames_holds_the_end_and_a_loop_wraps() {
        let clip = turning(10);
        let hips = 30.0;
        let (rot, off) = clip.frame(3);
        let at = clip.sample(3.0 / 30.0, hips);
        assert!(at.rot[5].angle_between(rot[5]).to_degrees() < 0.05);
        assert!((at.offset - off * hips).length() < 1e-3);
        // Half way between two frames is half way between their offsets.
        let mid = clip.sample(3.5 / 30.0, hips);
        let next = clip.frame(4).1;
        assert!((mid.offset - (off + next) * 0.5 * hips).length() < 1e-3);
        // Past its end a clip holds its last frame; a loop is back at its start.
        let end = clip.sample(99.0, hips);
        assert!(end.rot[2].angle_between(clip.frame(9).0[2]).to_degrees() < 0.05);
        let looped = Clip {
            looped: true,
            ..clip.clone()
        };
        let again = looped.sample(looped.seconds() + 2.0 / 30.0, hips);
        assert!(again.rot[2].angle_between(clip.frame(2).0[2]).to_degrees() < 0.05);
        // The prop bones are left to follow their parents.
        assert_eq!(at.rot[crate::rig::bone::PROP_R], Quat::IDENTITY);
        assert_eq!(clip.mark(4), Some(4.0 / 30.0));
        assert_eq!(clip.mark(NO_MARK), None);
    }

    #[test]
    fn a_source_file_is_read_whole_or_not_at_all() {
        let clip = turning(5);
        let mut file = Vec::new();
        file.extend_from_slice(&CLIP_MAGIC);
        file.extend_from_slice(&[1, 30]);
        file.extend_from_slice(&5u16.to_le_bytes());
        file.extend_from_slice(&1.5f32.to_le_bytes());
        file.extend_from_slice(&clip.data);
        let read = Clip::from_source("turning", &file).unwrap();
        assert_eq!(read.frames(), 5);
        assert_eq!(read.stride, 1.5);
        assert_eq!(read.data, clip.data);
        assert!(Clip::from_source("turning", &file[..file.len() - 3]).is_err());
        file.push(0);
        assert!(Clip::from_source("turning", &file).is_err());
    }
}
