//! The sound sets as the client hears them (SOUND.md 2.1, FEEL.md 4): the manifest's sets,
//! resolved for the zone's pack (by its abilities' keys) and the own kit (by its slots), and
//! for each beat the line of the ability a body is acting: its row's own set, else the set of
//! the verb that makes the beat (`verb/<verb>`, today's sound). A client without a manifest
//! knows no set and hears no ability's beat (CONTENT.md 1.4).

use gm_core::build::{ContentPack, Kit, script_release};
use gm_core::vocab::{DamageType, Guard, Riposte, Trigger, Verb};
use gm_model::manifest::{Manifest, of_hundredths};
use gm_model::sound::bank::Table;
use gm_model::sound::{Beat, Cue, HEAVY_WINDUP_SECS, KINDS, RATE, VERBS, samples, verb_index};

/// The verbs, as `gm_model::sound::VERBS` counts them.
pub const MELEE: u8 = 0;
pub const PROJECTILE: u8 = 1;
pub const AREA: u8 = 2;
pub const MOVE: u8 = 4;
pub const GUARD: u8 = 5;

/// A line as the client plays it: its pitch is the step to play (a charge's worked out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    beat: u8,
    pub cue: Cue,
    pub pitch: f32,
    charge: bool,
    pub vary: f32,
    pub gain: f32,
    pub most: u8,
    /// The second patch: its patch, pitch and gain.
    pub layer: Option<(Cue, f32, f32)>,
    /// The recorded sound it names (a number of `Book::names`), its pitch and gain.
    sample: Option<(u8, f32, f32)>,
    /// The recorded sound it plays, by its number in the bank: in place of the patch and the
    /// layer, at `pitch` and `gain` (SOUND.md 2.3); none before the bank has come.
    pub recorded: Option<u16>,
    /// The beats that stop it, a bit each (`1 << Beat as u32`; 0: it runs out).
    pub stop: u32,
    /// Which line of which set it is: what `most` counts by (never 0).
    pub group: u16,
    /// Seconds after its beat it starts (SOUND.md 2.1's `after_ms`).
    pub after: f32,
    /// The units at which it is at half its gain, and the farthest it is heard.
    pub reach: (f32, f32),
    /// The kinds of blow it is for, a bit each (`kind_bits`); 0: every blow.
    pub kind: u8,
    /// Its spread by whose it is alone, not by the cue's count too.
    pub by_body: bool,
    /// It is of a row's own set (not a verb's, nor a status's): what a stagger heard with a
    /// hit is quieter beside (`Scene::take`).
    pub named: bool,
}

/// The bit of a kind of blow, by its place in `gm_model::sound::KINDS` (slash, pierce, blunt,
/// bolt, element, heavy), as a line and an ability carry them; none of a place past them.
pub fn kind_bit(place: u8) -> u8 {
    if usize::from(place) < KINDS.len() {
        1 << place
    } else {
        0
    }
}

pub const SLASH: u8 = 1;
pub const PIERCE: u8 = 2;
pub const BLUNT: u8 = 4;
pub const BOLT: u8 = 8;
pub const ELEMENT: u8 = 16;
pub const HEAVY: u8 = 32;

/// What the client knows of an ability of the zone's pack: its row's own set, the verb of
/// its first step, the ticks its script runs when it is a cast (0 for a blow).
#[derive(Clone, Debug)]
struct Known {
    set: Option<u16>,
    verb: u8,
    cast: u32,
    /// Its first step is a bolt that bursts into an area where it meets something.
    bursts: bool,
    /// Its first step is a parry (the guard whose stance is `PARRY`); the ticks from its
    /// opening within which its riposte's blow lands (its window and the riposte's swing).
    parry: bool,
    riposte: u32,
    /// Its first step is a block (the guard whose stance is `GUARD`), and the prop its row
    /// holds (a shield in the off hand: which block a guarding body raises).
    block: Option<Option<String>>,
    /// The kind of its blow (`kind_bit`s but `HEAVY`), its row's `heavy` flag and its first
    /// blow's wind-up ticks (heavy at `HEAVY_WINDUP_SECS`), whether it is a firearm's.
    kind: u8,
    heavy: bool,
    windup: u32,
    gun: bool,
}

/// Whose a beat is: an ability of the zone's pack (`acting`: its id, from 1), a slot of the
/// own kit, or nobody known (the wire names no ability with a dash or a parry).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Pack(u16),
    Kit(u8),
    /// A status, by its index in `gm_core::vocab::Status::ALL`: its beats are its own set's
    /// (`status/<name>`), whoever laid it (SOUND.md 2.1).
    Status(u8),
    Unknown,
}

impl Of {
    /// A sample's `acting`: 0 is nobody.
    pub fn acting(id: u16) -> Of {
        if id == 0 { Of::Unknown } else { Of::Pack(id) }
    }
}

/// The verb a beat is heard by when its ability's row names no set: the verb of the thing
/// that makes it (a swing, a bolt, an area, a dash, a guard), or the ability's own first
/// verb (a cast, the word of a hit) and this one when the ability is not known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    Verb(u8),
    First(u8),
}

/// The sets a client knows, and what it knows of the pack and its own kit.
#[derive(Clone, Debug, Default)]
pub struct Book {
    /// The recorded sounds the lines name (the manifest's own list), and each one's number in
    /// the bank (none until it has come: `record`).
    names: Vec<String>,
    recorded: Vec<Option<u16>>,
    /// Every set's lines, by beat, a beat's in their table's order.
    sets: Vec<Vec<Line>>,
    /// The set of each verb (`verb/<verb>`).
    verbs: [Option<u16>; VERBS.len()],
    /// The zone's pack, by `acting - 1`.
    pack: Vec<Known>,
    /// The own kit's slots: the pack's id of each.
    kit: Vec<u16>,
    /// The own kit's guard (its parry's slot).
    guard: Option<u8>,
    /// The pack's one parry, by its id (`parry`): found once, not at every body's sample
    /// (review RA3, N2: two thirds of what a frame of sixteen casters cost the scene).
    parry: Option<u16>,
    /// The set of each status (`status/<name>`), by `Status::ALL`'s order.
    statuses: [Option<u16>; STATUSES],
}

/// The statuses a set may be of.
const STATUSES: usize = gm_core::vocab::Status::ALL.len();

impl Book {
    /// The manifest's sets, resolved for the zone's pack when there is one. Lines that name a
    /// beat or a patch this client does not know are left out: it plays what it knows.
    pub fn new(manifest: Option<&Manifest>, pack: Option<&ContentPack>) -> Book {
        let mut book = Book::default();
        let Some(m) = manifest else {
            return book;
        };
        book.names.clone_from(&m.samples);
        let mut group = 0u16;
        for set in &m.sounds {
            let mut lines = Vec::new();
            for l in &set.lines {
                let (Some(beat), Some(cue)) = (Beat::numbered(l.beat), Cue::numbered(l.patch))
                else {
                    continue;
                };
                if cue.is_loop() {
                    continue;
                }
                let layer = l.layer.as_ref().and_then(|y| {
                    Cue::numbered(y.patch)
                        .filter(|c| !c.is_loop())
                        .map(|c| (c, of_hundredths(y.pitch), of_hundredths(y.gain)))
                });
                let sample = l
                    .sample
                    .as_ref()
                    .map(|s| (s.name, of_hundredths(s.pitch), of_hundredths(s.gain)));
                let stop = l
                    .stop
                    .iter()
                    .filter_map(|b| Beat::numbered(*b))
                    .fold(0, |m, b| m | 1 << b as u32);
                group = group.saturating_add(1);
                let reach = l
                    .reach
                    .map_or((super::REFERENCE, super::HEARING), |(half, far)| {
                        (f32::from(half), f32::from(far))
                    });
                lines.push(Line {
                    beat: beat as u8,
                    cue,
                    pitch: of_hundredths(l.pitch),
                    charge: l.charge,
                    vary: of_hundredths(l.vary),
                    gain: of_hundredths(l.gain),
                    most: l.most,
                    layer,
                    sample,
                    recorded: None,
                    stop,
                    group,
                    after: f32::from(l.after_ms.unwrap_or(0)) / 1000.0,
                    reach,
                    kind: l.kind.map_or(0, kind_bit),
                    by_body: l.by_body,
                    named: false,
                });
            }
            book.sets.push(lines);
        }
        let index = |key: &str| m.sounds.iter().position(|s| s.key == key).map(|i| i as u16);
        for (v, name) in VERBS.iter().enumerate() {
            book.verbs[v] = index(&format!("verb/{name}"));
        }
        for (i, status) in gm_core::vocab::Status::ALL.iter().enumerate() {
            book.statuses[i] = index(&format!("status/{}", status.name()));
        }
        if let Some(pack) = pack {
            book.pack = pack
                .abilities
                .iter()
                .map(|d| {
                    let first = d.ability.steps.first().map(|s| &s.verb);
                    let (kind, windup) = blow_of(&d.ability);
                    let row = m.ability(&d.key);
                    Known {
                        set: m
                            .ability(&d.key)
                            .and_then(|a| a.sound.as_deref())
                            .and_then(index),
                        verb: first.map_or(PROJECTILE, |v| verb_index(v) as u8),
                        cast: match first {
                            Some(Verb::MeleeArc(_)) => 0,
                            _ => script_release(&d.ability),
                        },
                        bursts: matches!(first, Some(Verb::Projectile(p))
                            if p.on_hit.iter().any(|t| matches!(t, Trigger::Area(_)))),
                        parry: matches!(first, Some(Verb::Guard(Guard::Parry(_)))),
                        riposte: match first {
                            Some(Verb::Guard(Guard::Parry(p))) => p
                                .on_success
                                .iter()
                                .filter_map(|r| match r {
                                    Riposte::Swing(arc) => {
                                        Some(p.window + arc.timing.windup + arc.timing.active)
                                    }
                                    Riposte::Status(_) => None,
                                })
                                .max()
                                .unwrap_or(0),
                            _ => 0,
                        },
                        block: matches!(first, Some(Verb::Guard(Guard::Block(_))))
                            .then(|| row.and_then(|r| r.prop.clone())),
                        kind,
                        heavy: d.ability.heavy,
                        windup,
                        gun: d.ability.firearm.is_some(),
                    }
                })
                .collect();
            let mut parries = book.pack.iter().enumerate().filter(|(_, k)| k.parry);
            book.parry = match (parries.next(), parries.next()) {
                (Some((i, _)), None) => Some(i as u16 + 1),
                _ => None,
            };
        }
        book
    }

    /// The recorded sounds have come (SOUND.md 2.3): the lines that name one play it from now
    /// on; a name the bank has not plays its patch still.
    pub fn record(&mut self, bank: &Table) {
        self.recorded = self.names.iter().map(|n| bank.find(n)).collect();
    }

    /// The own kit, by the pack's ids of its slots; cheap when it has not changed.
    pub fn kit(&mut self, kit: &Kit) {
        if !self
            .kit
            .iter()
            .copied()
            .eq(kit.abilities.iter().map(|a| a.id.0))
        {
            self.kit = kit.abilities.iter().map(|a| a.id.0).collect();
        }
        self.guard = kit.guard;
    }

    /// The own kit's guard slot.
    pub fn guard(&self) -> Option<u8> {
        self.guard
    }

    fn known(&self, of: Of) -> Option<&Known> {
        let id = match of {
            Of::Pack(id) => id,
            Of::Kit(slot) => *self.kit.get(slot as usize)?,
            Of::Status(_) | Of::Unknown => return None,
        };
        self.pack.get((id as usize).checked_sub(1)?)
    }

    /// The verb of an ability's first step, when the client knows the ability.
    pub fn verb(&self, of: Of) -> Option<u8> {
        self.known(of).map(|k| k.verb)
    }

    /// Whether an ability's row names a set of its own: its beats are heard by the rules of
    /// the beats (SOUND.md 3: the own cast from its first tick and its release at its
    /// release, a cut, a bolt that bursts heard once, a body an area caught), where a row
    /// heard by the verbs' sets keeps the rules those sets are the sound of (today's).
    pub fn named(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.set.is_some())
    }

    /// The ability another body's `PARRY` stance is of: the pack's one parry (no `acting`
    /// goes with the stance, and only a parry's guard is drawn so), else nobody known.
    pub fn parry(&self) -> Of {
        self.parry.map_or(Of::Unknown, Of::Pack)
    }

    /// The ticks after a parry opens within which its riposte's blow lands (review RA3, N1):
    /// its window and its riposte's swing; 0 for a row that is no parry, or ripostes no blow.
    pub fn riposte_ticks(&self, of: Of) -> u32 {
        self.known(of).map_or(0, |k| k.riposte)
    }

    /// Whether an ability's hits are an area's (its first step an area, or a bolt that
    /// bursts into one): the bodies it catches are heard as its `caught`.
    pub fn catches(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.verb == AREA || k.bursts)
    }

    /// Whether an ability's cast is let go as a thing made: its first step a bolt or an area
    /// (review RA3, S2: another body's cast is heard as cut when none of its comes).
    pub fn makes(&self, of: Of) -> bool {
        self.known(of)
            .is_some_and(|k| k.verb == PROJECTILE || k.verb == AREA)
    }

    /// Whether an ability is a bolt that bursts into an area (the Fireball).
    pub fn bursts(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.bursts)
    }

    /// The ticks an ability's cast runs before it is let go, at the zone's rate; 0 for a
    /// blow or an ability not known.
    pub fn cast_ticks(&self, of: Of) -> u32 {
        self.known(of).map_or(0, |k| k.cast)
    }

    /// The set `of`'s beats are heard by: its row's, else the set of the verb that makes the
    /// beat; a status's own.
    fn set_of(&self, of: Of, maker: Maker) -> Option<&[Line]> {
        let known = self.known(of);
        let set = if let Of::Status(i) = of {
            (*self.statuses.get(i as usize)?)?
        } else {
            match known.and_then(|k| k.set) {
                Some(set) => set,
                None => {
                    let verb = match maker {
                        Maker::Verb(v) => v,
                        Maker::First(otherwise) => known.map_or(otherwise, |k| k.verb),
                    };
                    (*self.verbs.get(verb as usize)?)?
                }
            }
        };
        self.sets.get(set as usize).map(Vec::as_slice)
    }

    /// The lines `beat` plays for `of`, from its row's set, else from the set of the verb
    /// that makes it: each that is for every blow or for one of `kind`'s kinds (`kind_bit`s),
    /// in the table's order; a charge's pitch is the patch's length over the cast's (`dt` a
    /// tick's seconds), 1 for what is no cast. A line whose recorded sound is there plays it,
    /// and then the beat's lines that have none are silent: their patches are the same
    /// sound's other parts.
    pub fn lines(&self, of: Of, beat: Beat, maker: Maker, kind: u8, dt: f32) -> Vec<Line> {
        let Some(set) = self.set_of(of, maker) else {
            return Vec::new();
        };
        let cast = self.known(of).map_or(0, |k| k.cast) as f32 * dt;
        let named = !matches!(of, Of::Status(_)) && self.named(of);
        let mut lines: Vec<Line> = set
            .iter()
            .filter(|l| l.beat == beat as u8 && (l.kind == 0 || l.kind & kind != 0))
            .map(|&l| {
                let mut line = Line { named, ..l };
                let sample = line.sample.and_then(|(name, pitch, gain)| {
                    let sound = self.recorded.get(usize::from(name)).copied().flatten()?;
                    Some((sound, pitch, gain))
                });
                if let Some((sound, pitch, gain)) = sample {
                    (line.pitch, line.gain, line.layer) = (pitch, gain, None);
                    line.recorded = Some(sound);
                } else if line.charge {
                    line.pitch = if cast > 0.0 {
                        samples(&line.cue.patch()) as f32 / RATE as f32 / cast
                    } else {
                        1.0
                    };
                }
                line
            })
            .collect();
        if lines.iter().any(|l| l.recorded.is_some()) {
            lines.retain(|l| l.recorded.is_some());
        }
        lines
    }

    /// The first line `beat` plays for `of`, a blow of its own kind (`lines`).
    pub fn line(&self, of: Of, beat: Beat, maker: Maker, dt: f32) -> Option<Line> {
        self.lines(of, beat, maker, self.kind(of, dt), dt)
            .into_iter()
            .next()
    }

    /// The kind of `of`'s blow (`kind_bit`s): its damage's, and `HEAVY` for a row whose
    /// `heavy` flag is set or whose first blow winds up `HEAVY_WINDUP_SECS` or more at the
    /// zone's rate (`dt` a tick's seconds); 0 for what is not known.
    pub fn kind(&self, of: Of, dt: f32) -> u8 {
        self.known(of).map_or(0, |k| {
            let heavy = k.heavy || k.windup as f32 * dt >= HEAVY_WINDUP_SECS - 1e-4;
            k.kind | if heavy { HEAVY } else { 0 }
        })
    }

    /// Whether an ability is a firearm's: its shot is heard at its one-tick cast.
    pub fn gun(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.gun)
    }

    /// The block a guarding body raises: the pack's block whose row holds the prop in that
    /// body's off hand (`prop`: a shield), else the one that holds none (a weapon's block),
    /// else nobody known (no `acting` goes with a guard on the wire).
    pub fn block(&self, prop: Option<&str>) -> Of {
        let mut bare = None;
        for (i, k) in self.pack.iter().enumerate() {
            let Some(holds) = &k.block else { continue };
            if holds.as_deref() == prop {
                return Of::Pack(i as u16 + 1);
            }
            if holds.is_none() && bare.is_none() {
                bare = Some(i as u16 + 1);
            }
        }
        bare.map_or(Of::Unknown, Of::Pack)
    }

    /// Whether an ability's first step is a move of the body (a dash): its own move is heard
    /// as its `release` when its row names a set.
    pub fn moves(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.verb == MOVE)
    }

    /// The committed bundle's manifest with no row naming a set: every ability heard by the
    /// verbs' sets, today's sound (what the scripted fight is pinned on: FEEL.md 9).
    #[cfg(test)]
    pub fn unnamed() -> Manifest {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/content/manifest.gmc"
        );
        let mut m =
            Manifest::decode(&std::fs::read(path).expect("the committed bundle's manifest"))
                .expect("a manifest this client reads");
        for a in &mut m.abilities {
            a.sound = None;
        }
        m
    }

    /// The sets of the committed bundle, for tests: what a client reads at start.
    #[cfg(test)]
    pub fn shipped(pack: Option<&ContentPack>) -> Book {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../assets/built/content/manifest.gmc"
        );
        let bytes = std::fs::read(path).expect("the committed bundle's manifest");
        let m = Manifest::decode(&bytes).expect("a manifest this client reads");
        Book::new(Some(&m), pack)
    }
}

/// The kind of an ability's blow (`kind_bit`s but `HEAVY`) and its first blow's wind-up in
/// ticks: by its first step that deals damage, a melee arc by its damage's kind (an element
/// is `ELEMENT`), a bolt `BOLT` or `ELEMENT`, an area by its damage's kind; nothing for an
/// ability that deals none.
fn blow_of(a: &gm_core::vocab::Ability) -> (u8, u32) {
    let of = |d: DamageType| match d {
        DamageType::Slash => SLASH,
        DamageType::Pierce => PIERCE,
        DamageType::Blunt => BLUNT,
        _ => ELEMENT,
    };
    for s in &a.steps {
        match &s.verb {
            Verb::MeleeArc(m) => return (of(m.damage.dtype), m.timing.windup),
            Verb::Projectile(p) => {
                let bolt = if of(p.damage.dtype) == ELEMENT {
                    ELEMENT
                } else {
                    BOLT
                };
                return (bolt, 0);
            }
            Verb::AreaEffect(e) if e.damage.is_some() => {
                return (e.damage.map_or(0, |d| of(d.dtype)), 0);
            }
            _ => {}
        }
    }
    (0, 0)
}

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use gm_core::sim::{Action, anim, test_content};
    use gm_core::tick::TickRate;
    use gm_model::manifest::{self, SoundSetEntry};

    use super::*;
    use crate::sound::cues::{Heard, Kind, OwnNow, Sample, Scene};
    use crate::sound::{Listener, Sound};

    const DT: f32 = 1.0 / 64.0;

    /// A line as the table writes it, for the tests' own sets: names and decimals, which
    /// `packed` makes the manifest's numbers.
    #[derive(Clone, Default)]
    struct SoundLine {
        beat: String,
        patch: String,
        pitch: f32,
        charge: bool,
        vary: f32,
        gain: f32,
        stop: Vec<String>,
        most: u8,
        layer: Option<SoundLayer>,
        /// (Its place among `Manifest::samples`, its pitch and its gain.)
        sample: Option<(u8, f32, f32)>,
        after_ms: u16,
        half: f32,
        far: f32,
        kind: Option<String>,
        by_body: bool,
    }

    #[derive(Clone, Default)]
    struct SoundLayer {
        patch: String,
        pitch: f32,
        gain: f32,
    }

    fn packed(lines: Vec<SoundLine>) -> Vec<manifest::SoundLine> {
        let n = |x: f32| (x * 100.0).round() as u16;
        let patch = |p: &str| Cue::named(p).expect("a patch") as u8;
        let beat = |b: &str| Beat::named(b).expect("a beat") as u8;
        let pack = |l: SoundLine| manifest::SoundLine {
            beat: beat(&l.beat),
            patch: patch(&l.patch),
            pitch: n(l.pitch),
            charge: l.charge,
            vary: n(l.vary) as u8,
            gain: n(l.gain) as u8,
            stop: l.stop.iter().map(|b| beat(b)).collect(),
            most: l.most,
            layer: l.layer.map(|y| manifest::SoundLayer {
                patch: patch(&y.patch),
                pitch: n(y.pitch),
                gain: n(y.gain) as u8,
            }),
            sample: l.sample.map(|(name, pitch, gain)| manifest::SoundSample {
                name,
                pitch: n(pitch),
                gain: n(gain) as u8,
            }),
            after_ms: Some(l.after_ms).filter(|ms| *ms > 0),
            reach: (l.far > 0.0).then_some((l.half as u16, l.far as u16)),
            kind: l
                .kind
                .map(|k| KINDS.iter().position(|n| *n == k).expect("a kind") as u8),
            by_body: l.by_body,
        };
        lines.into_iter().map(pack).collect()
    }

    fn line(beat: &str, patch: &str, pitch: f32, gain: f32) -> SoundLine {
        SoundLine {
            beat: beat.into(),
            patch: patch.into(),
            pitch,
            gain,
            ..Default::default()
        }
    }

    /// Test content (as the repository's tests make theirs, no real row changed): the
    /// committed bundle's manifest, with the Sword's row naming a set of its own whose strike
    /// is the parry's clang at 1.5 and 0.6, the Firebolt's one whose cast is a charge and
    /// whose release is a chime at 0.75 and 0.4 with a dash under it, and the Hammer's none.
    fn own_sets() -> Manifest {
        let mut m = Book::unnamed();
        m.sounds.push(SoundSetEntry {
            key: "test/blade".into(),
            lines: packed(vec![line("strike", "parry", 1.5, 0.6)]),
        });
        m.sounds.push(SoundSetEntry {
            key: "test/bolt".into(),
            lines: packed(vec![
                SoundLine {
                    charge: true,
                    ..line("cast", "cast", 1.0, 0.5)
                },
                SoundLine {
                    layer: Some(SoundLayer {
                        patch: "dash".into(),
                        pitch: 1.2,
                        gain: 0.3,
                    }),
                    ..line("release", "chime", 0.75, 0.4)
                },
            ]),
        });
        for (key, set) in [("sword", "test/blade"), ("firebolt", "test/bolt")] {
            m.abilities
                .iter_mut()
                .find(|a| a.key == key)
                .expect("a row of the content")
                .sound = Some(set.into());
        }
        m
    }

    fn body(id: u32, tick: u32, x: f32, stance: u8, acting: u16) -> Sample {
        Sample {
            id,
            kind: Kind::Body,
            tick,
            pos: Vec3::new(x, 0.0, 24.0),
            anim: stance,
            on_ground: true,
            owner: 0,
            harmful: false,
            dir: Vec3::ZERO,
            shot: 0,
            acting,
            def: 0,
            status: 0,
            radius: 0.0,
            acted: 0,
        }
    }

    fn played(h: &[Heard]) -> Vec<(Cue, f32, f32, f32, bool)> {
        h.iter()
            .map(|h| (h.cue, h.pitch, h.vary, h.gain, h.layer))
            .collect()
    }

    /// FEEL.md 4, SOUND.md 2.1 (AP5's proof): a row that names a set of its own is heard by
    /// it. Another body's strike plays that set's patch at that set's pitch and gain, and so
    /// does the own body's; a cast's charge is the patch's length over the cast's; a bolt's
    /// release is its set's line with its layer; a row that names none (the Hammer) is heard
    /// by its verb's set, as before.
    #[test]
    fn a_row_that_names_a_set_is_heard_by_it() {
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).expect("in the test pack") + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&own_sets()), Some(&pack));
        let o = Vec3::ZERO;
        // Another body's Sword: its strike is the set's clang, unvaried.
        s.sample(body(2, 1, 300.0, anim::IDLE, 0));
        s.sample(body(2, 2, 300.0, anim::WINDUP, id("sword")));
        s.sample(body(2, 3, 300.0, anim::SWING, id("sword")));
        assert_eq!(played(&s.take(o)), [(Cue::Parry, 1.5, 0.0, 0.6, false)]);
        // A Hammer's strike: the melee arc's set, today's swing varied by 8%.
        s.sample(body(3, 1, 300.0, anim::IDLE, 0));
        s.sample(body(3, 2, 300.0, anim::WINDUP, id("hammer")));
        s.sample(body(3, 3, 300.0, anim::SWING, id("hammer")));
        assert_eq!(played(&s.take(o)), [(Cue::Swing, 1.0, 0.08, 1.0, false)]);
        // A caster's Firebolt: the cast's charge ends on its release (the cast patch's 0.3 s
        // over the script's ticks), then its bolt's release, the chime and the dash under it.
        let ticks = script_release(&pack.abilities[id("firebolt") as usize - 1].ability);
        let charge = samples(&Cue::Cast.patch()) as f32 / RATE as f32 / (ticks as f32 * DT);
        s.sample(body(4, 1, 0.0, anim::IDLE, 0));
        s.sample(body(4, 2, 0.0, anim::CAST, id("firebolt")));
        assert_eq!(played(&s.take(o)), [(Cue::Cast, charge, 0.0, 0.5, false)]);
        assert!(
            charge > 1.0,
            "a 300 ms patch over a cast of {ticks} ticks: {charge}"
        );
        s.sample(body(4, 2 + ticks, 0.0, anim::IDLE, 0));
        s.sample(Sample {
            kind: Kind::Projectile,
            owner: 4,
            harmful: true,
            dir: Vec3::X,
            ..body(40, 2 + ticks, 300.0, 0, 0)
        });
        assert_eq!(
            played(&s.take(o)),
            [
                (Cue::Chime, 0.75, 0.0, 0.4, false),
                (Cue::Dash, 1.2, 0.0, 0.3, true)
            ]
        );
        // The own body's Sword, at its strike: the same set.
        let sheet = test_content::phase2_sheet(TickRate::COMBAT);
        s.book.kit(&sheet.kit);
        let slot = sheet.kit.primary.expect("a primary");
        let me = OwnNow {
            id: 1,
            pos: Vec3::ZERO,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        s.own(0.0, me, &[], &[]);
        let swing = Action::Swing {
            ability: slot,
            step: 0,
            active_from: 20,
            active_until: 24,
        };
        s.own(0.1, me, &[], &[(10, swing)]);
        s.predicted(20, Some(slot));
        assert_eq!(played(&s.take(o)), [(Cue::Parry, 1.5, 0.0, 0.6, false)]);
    }

    /// AP5's report 1.4, made exact (AP7a): an own bolt's drawn end is heard by the ability of
    /// its own shot, not by the last one let go. Two own bolts of two abilities (the crossbow's
    /// set ends on a blip, the Firebolt's on a chime) in the air at once, drawn and flown by
    /// the effects as `App::own_bolts` flies them: the first let go ends on its body while the
    /// second still flies, then the second ends on its own; each end plays its own set.
    #[test]
    fn an_own_bolt_s_end_is_heard_by_its_own_shot() {
        use crate::fx::{Effects, Shot};
        use gm_core::build::{Build, Sheet};
        use gm_core::collide::BoxWorld;
        use gm_core::geom::Capsule;
        let pack = test_content::pack(TickRate::COMBAT);
        let mut m = own_sets();
        for (key, set, patch) in [
            ("crossbow", "test/one", "blip"),
            ("firebolt", "test/two", "chime"),
        ] {
            m.sounds.push(SoundSetEntry {
                key: set.into(),
                lines: packed(vec![
                    line("impact", patch, 1.0, 1.0),
                    line("impact_body", patch, 1.0, 1.0),
                ]),
            });
            m.abilities
                .iter_mut()
                .find(|a| a.key == key)
                .expect("a row of the content")
                .sound = Some(set.into());
        }
        let build = Build {
            primary: pack.find("crossbow").unwrap(),
            secondary: pack.find("firebolt").unwrap(),
            ..test_content::phase2_build(&pack)
        };
        let sheet = Sheet::new(build, &pack, 0);
        let slot = |key: &str| {
            let id = pack.find(key).unwrap() + 1;
            let i = sheet.kit.abilities.iter().position(|a| a.id.0 == id);
            i.expect("in the kit") as u8
        };
        let (crossbow, firebolt) = (slot("crossbow"), slot("firebolt"));
        assert_ne!(crossbow, firebolt);
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&m), Some(&pack));
        s.book.kit(&sheet.kit);
        let me = OwnNow {
            id: 1,
            pos: Vec3::ZERO,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        s.own(0.0, me, &[], &[]);
        let fire = |ability: u8| Action::Fire {
            ability,
            step: 0,
            turn: (0.0, 0.0),
            kick: (0.0, 0.0),
            cone_deg: 0.0,
            headshot: 1.0,
            target: 0,
        };
        // Each shot at a body of its own: the crossbow's at 250 units, let go first; the
        // Firebolt's at 450, three frames later.
        let shot = |tick: u32, y: f32| Shot {
            tick,
            from: Vec3::new(0.0, y, 40.0),
            vel: Vec3::new(1200.0, 0.0, 0.0),
            fall: 0.0,
            radius: 8.0,
            life: 1.0,
            pierce: 0,
            ink: crate::fx::BOLT,
        };
        let body = |x: f32, y: f32| Capsule {
            a: Vec3::new(x, y, 16.0),
            b: Vec3::new(x, y, 56.0),
            radius: 16.0,
        };
        let bodies = [(7, body(250.0, 100.0)), (8, body(450.0, -100.0))];
        let world = BoxWorld::floor();
        let mut fx = Effects::default();
        let mut ends = Vec::new();
        for frame in 0..60u32 {
            let now = frame as f32 / 60.0;
            fx.begin(1.0 / 60.0);
            match frame {
                0 => {
                    s.own(now, me, &[], &[(100, fire(crossbow))]);
                    fx.launch(shot(100, 100.0));
                }
                3 => {
                    s.own(now, me, &[], &[(105, fire(firebolt))]);
                    fx.launch(shot(105, -100.0));
                }
                _ => s.own(now, me, &[], &[]),
            }
            for end in fx.fly(&world, &bodies) {
                s.landed(end);
                let heard: Vec<(Cue, f32)> = s
                    .take(Vec3::ZERO)
                    .iter()
                    .map(|h| (h.cue, h.at.map_or(0.0, |p| p.y)))
                    .collect();
                ends.push((end.1, heard, fx.bolts_drawn()));
            }
            // (The casts let go are their sets' `cast`, which these sets do not have.)
            assert!(s.take(Vec3::ZERO).is_empty());
        }
        // (A bolt is drawn at its end on the frame it ends: two bolts drawn, then one.)
        assert_eq!(
            ends,
            [
                (100, vec![(Cue::Blip, 100.0)], 2),
                (105, vec![(Cue::Chime, -100.0)], 1)
            ],
            "the crossbow's end while the Firebolt flies, then the Firebolt's"
        );
    }

    /// The same through the mixer: the voice the trace names is the set's patch at the set's
    /// pitch, and its gain in each ear the distance's times the set's.
    #[test]
    fn a_set_s_pitch_and_gain_reach_the_voice() {
        let dir = std::env::temp_dir().join(format!("gm-sets-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pack = test_content::pack(TickRate::COMBAT);
        let sword = pack.find("sword").unwrap() + 1;
        let mut sound = Sound::new(70, true, Some(dir.join("s.wav")));
        sound.trace_into(&dir.join("s.tsv")).unwrap();
        sound.set_rate(DT);
        sound.know(Some(&own_sets()), Some(&pack));
        let listener = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        let at = Vec3::new(256.0, 0.0, 0.0);
        sound.scene.sample(body(2, 1, at.x, anim::IDLE, 0));
        sound.scene.sample(body(2, 2, at.x, anim::WINDUP, sword));
        sound.scene.sample(body(2, 3, at.x, anim::SWING, sword));
        sound.end_frame(0.016, listener);
        sound.finish().unwrap();
        let trace = std::fs::read_to_string(dir.join("s.tsv")).unwrap();
        let v: Vec<&str> = trace.lines().nth(1).expect("a voice").split('\t').collect();
        let (left, right) =
            crate::sound::ears(listener, Some(Vec3::new(at.x, 0.0, 24.0))).expect("in hearing");
        assert_eq!((v[4], v[5], v[6]), ("stance", "parry", "1.5"), "{trace}");
        assert_eq!(v[7].parse::<f32>().unwrap(), left * 0.6);
        assert_eq!(v[8].parse::<f32>().unwrap(), right * 0.6);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A charge over a cast of one tick (Quickening's, 1/64 s) would be a step of 19: it is
    /// played at the mixer's 4 in both builds, as the trace says.
    #[test]
    fn a_step_past_the_mixer_s_is_its_four() {
        let dir = std::env::temp_dir().join(format!("gm-charge-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pack = test_content::pack(TickRate::COMBAT);
        let haste = pack.find("haste").unwrap() + 1;
        let mut m = own_sets();
        m.sounds.push(SoundSetEntry {
            key: "test/quick".into(),
            lines: packed(vec![SoundLine {
                charge: true,
                ..line("cast", "cast", 1.0, 1.0)
            }]),
        });
        m.abilities
            .iter_mut()
            .find(|a| a.key == "haste")
            .unwrap()
            .sound = Some("test/quick".into());
        let book = Book::new(Some(&m), Some(&pack));
        let line = book
            .line(Of::Pack(haste), Beat::Cast, Maker::First(PROJECTILE), DT)
            .unwrap();
        assert!(line.pitch > 4.0, "{}", line.pitch);
        let mut sound = Sound::new(70, true, Some(dir.join("c.wav")));
        sound.trace_into(&dir.join("c.tsv")).unwrap();
        sound.set_rate(DT);
        sound.know(Some(&m), Some(&pack));
        sound.scene.sample(body(2, 1, 100.0, anim::IDLE, 0));
        sound.scene.sample(body(2, 2, 100.0, anim::CAST, haste));
        let listener = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        sound.end_frame(0.016, listener);
        sound.finish().unwrap();
        let trace = std::fs::read_to_string(dir.join("c.tsv")).unwrap();
        let v: Vec<&str> = trace.lines().nth(1).expect("a voice").split('\t').collect();
        assert_eq!((v[5], v[6]), ("cast", "4"), "{trace}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// SOUND.md 2.1's `stop` (AP6a): the scene remembers which voice a body's beat started
    /// and stops it on a beat its line names, of the same body's same ability: one caster's
    /// charge is stopped when its own bolt's first sample is read, another caster's of the
    /// same ability is not, and a beat that plays nothing still stops (this set has no line
    /// for an impact).
    #[test]
    fn a_line_s_stop_stops_the_voice_its_body_s_beat_started() {
        let pack = test_content::pack(TickRate::COMBAT);
        let firebolt = pack.find("firebolt").unwrap() as u16 + 1;
        let mut m = own_sets();
        m.sounds
            .iter_mut()
            .find(|s| s.key == "test/bolt")
            .unwrap()
            .lines[0]
            .stop = vec![Beat::Release as u8, Beat::Cut as u8];
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&m), Some(&pack));
        for (id, x) in [(4, 0.0), (5, 600.0)] {
            s.sample(body(id, 1, x, anim::IDLE, 0));
            s.sample(body(id, 2, x, anim::CAST, firebolt));
        }
        let charges: Vec<(u32, u32)> = s
            .take(Vec3::ZERO)
            .iter()
            .map(|h| (h.key, h.voice))
            .collect();
        assert_eq!(charges.len(), 2);
        assert!(charges.iter().all(|&(_, v)| v != 0), "{charges:?}");
        assert!(s.stops().is_empty());
        // Body 4's bolt leaves: its charge stops, and its release plays.
        s.sample(body(4, 15, 0.0, anim::IDLE, 0));
        s.sample(Sample {
            kind: Kind::Projectile,
            owner: 4,
            harmful: true,
            dir: Vec3::X,
            ..body(40, 15, 300.0, 0, 0)
        });
        let heard = s.take(Vec3::ZERO);
        assert_eq!(
            heard.iter().map(|h| h.cue).collect::<Vec<_>>(),
            [Cue::Chime, Cue::Dash]
        );
        assert_eq!(
            s.stops(),
            [(charges[0].1, Cue::Cast)],
            "body 4's charge, not body 5's"
        );
        // Once stopped it is forgotten: a second release stops nothing.
        s.sample(Sample {
            kind: Kind::Projectile,
            owner: 4,
            harmful: true,
            dir: Vec3::X,
            ..body(41, 16, 300.0, 0, 0)
        });
        s.take(Vec3::ZERO);
        assert!(s.stops().is_empty());
    }

    /// A test set of a cast's beats (SOUND.md 2.1): its charge to its release, stopped there
    /// or at its cut, a cut, a release, an impact on the world and on a body (with a layer),
    /// named by the rows `keys` of the committed bundle's manifest.
    fn cast_sets(keys: &[&str]) -> Manifest {
        let mut m = own_sets();
        m.sounds.push(SoundSetEntry {
            key: "test/cast".into(),
            lines: packed(vec![
                SoundLine {
                    charge: true,
                    stop: vec!["release".into(), "cut".into()],
                    ..line("cast", "cast", 1.0, 0.5)
                },
                line("cut", "blip", 1.3, 0.5),
                line("release", "chime", 1.0, 0.8),
                SoundLine {
                    layer: Some(SoundLayer {
                        patch: "burst".into(),
                        pitch: 1.0,
                        gain: 0.6,
                    }),
                    ..line("impact", "impact", 0.8, 1.0)
                },
                line("impact_body", "impact", 1.1, 0.85),
            ]),
        });
        for key in keys {
            m.abilities
                .iter_mut()
                .find(|a| a.key == *key)
                .expect("a row of the content")
                .sound = Some("test/cast".into());
        }
        m
    }

    fn me() -> OwnNow {
        OwnNow {
            id: 1,
            pos: Vec3::ZERO,
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        }
    }

    fn fire(ability: u8) -> Action {
        Action::Fire {
            ability,
            step: 0,
            turn: (0.0, 0.0),
            kick: (0.0, 0.0),
            cone_deg: 0.0,
            headshot: 1.0,
            target: 0,
        }
    }

    /// SOUND.md 3 (AP6a): the own cast of a row that names a set is heard from its first
    /// tick (`own_casts`' `Began`, its `cast`, the charge pitched to end on the release), and
    /// is let go by its `release`, which stops the charge; a cast stopped before it was let
    /// go is cut: its `cut` plays and the charge stops. A row heard by the verbs' sets (the
    /// crossbow's) is heard as before: nothing at its first tick, its `cast` as it is let go.
    #[test]
    fn the_own_cast_is_heard_from_its_first_tick_and_cut_or_let_go() {
        use crate::sound::cues::{OwnCast, Rule};
        use gm_core::build::{Build, Sheet};
        let pack = test_content::pack(TickRate::COMBAT);
        let build = Build {
            primary: pack.find("crossbow").unwrap(),
            secondary: pack.find("firebolt").unwrap(),
            ..test_content::phase2_build(&pack)
        };
        let sheet = Sheet::new(build, &pack, 0);
        let slot = |key: &str| {
            let id = pack.find(key).unwrap() + 1;
            sheet
                .kit
                .abilities
                .iter()
                .position(|a| a.id.0 == id)
                .unwrap() as u8
        };
        let (crossbow, firebolt) = (slot("crossbow"), slot("firebolt"));
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&cast_sets(&["firebolt"])), Some(&pack));
        s.book.kit(&sheet.kit);
        s.own(0.0, me(), &[], &[]);
        let rules = |h: &[Heard]| h.iter().map(|h| (h.rule, h.cue)).collect::<Vec<_>>();
        // The first tick: the charge, a voice a later beat stops.
        s.own_casts(&[(10, OwnCast::Began(firebolt))]);
        let cast = s.take(Vec3::ZERO);
        assert_eq!(rules(&cast), [(Rule::OwnCast, Cue::Cast)]);
        let ticks = s.book.cast_ticks(Of::Kit(firebolt));
        let charge = samples(&Cue::Cast.patch()) as f32 / RATE as f32 / (ticks as f32 * DT);
        assert_eq!((cast[0].pitch, cast[0].at), (charge, None));
        assert_ne!(cast[0].voice, 0);
        // Let go: its release, and its charge stopped.
        s.own(0.2, me(), &[], &[(10 + ticks, fire(firebolt))]);
        assert_eq!(rules(&s.take(Vec3::ZERO)), [(Rule::OwnShot, Cue::Chime)]);
        assert_eq!(s.stops(), [(cast[0].voice, Cue::Cast)]);
        // Cut before it was let go: its cut, its charge stopped; nothing more when it ends.
        s.own_casts(&[
            (40, OwnCast::Began(firebolt)),
            (44, OwnCast::Stopped(firebolt)),
        ]);
        let cut = s.take(Vec3::ZERO);
        assert_eq!(
            rules(&cut),
            [(Rule::OwnCast, Cue::Cast), (Rule::OwnCut, Cue::Blip)]
        );
        assert_eq!(s.stops(), [(cut[0].voice, Cue::Cast)]);
        // The crossbow, of the verbs' sets: today's rule.
        s.own_casts(&[(60, OwnCast::Began(crossbow))]);
        assert!(
            s.take(Vec3::ZERO).is_empty(),
            "no first tick for a row without a set"
        );
        s.own(0.5, me(), &[], &[(70, fire(crossbow))]);
        assert_eq!(rules(&s.take(Vec3::ZERO)), [(Rule::OwnShot, Cue::Cast)]);
    }

    /// SOUND.md 3 (AP6a; review RA3's S2): another body's cast of a row that names a set and
    /// is let go as a bolt or an area is cut when its stance leaves the cast before it could
    /// have let it go (its first sample's tick and its cast's ticks) and nothing of its is
    /// made since the cast began: its `cut` plays at the frame's end and its charge stops. A
    /// cast that ran its course is no cut; one that left early (a late first sample) is none
    /// when its bolt came, and one when nothing did.
    #[test]
    fn another_body_s_cast_cut_is_heard_and_stops_its_charge() {
        let pack = test_content::pack(TickRate::COMBAT);
        let firebolt = pack.find("firebolt").unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&cast_sets(&["firebolt"])), Some(&pack));
        let ticks = s.book.cast_ticks(Of::Pack(firebolt));
        assert!(ticks > 8, "{ticks}");
        let cues = |h: Vec<Heard>| h.iter().map(|h| h.cue).collect::<Vec<_>>();
        // Staggered two ticks in.
        s.sample(body(4, 1, 0.0, anim::IDLE, 0));
        s.sample(body(4, 2, 0.0, anim::CAST, firebolt));
        let charge = s.take(Vec3::ZERO);
        s.sample(body(4, 4, 0.0, anim::STAGGER, 0));
        assert_eq!(cues(s.take(Vec3::ZERO)), [Cue::Stagger, Cue::Blip]);
        assert_eq!(s.stops(), [(charge[0].voice, Cue::Cast)]);
        // Its course run (the stance leaves the cast on its release tick), or left six ticks
        // early (its first sample six ticks late) with its bolt made: no cut. The bolt is read
        // after its caster in the frame, as a track of a higher id is.
        let bolt = |sid: u32, tick: u32| Sample {
            kind: Kind::Projectile,
            owner: 4,
            harmful: true,
            dir: Vec3::X,
            ..body(sid, tick, 20.0, 0, 0)
        };
        for (n, end) in [2 + ticks, 2 + ticks - 6].into_iter().enumerate() {
            let start = 100 + 200 * n as u32;
            s.sample(body(4, start, 0.0, anim::IDLE, 0));
            s.sample(body(4, start + 2, 0.0, anim::CAST, firebolt));
            s.take(Vec3::ZERO);
            s.sample(body(4, start + end, 0.0, anim::IDLE, 0));
            s.sample(bolt(40 + n as u32, start + end));
            let heard = s.take(Vec3::ZERO);
            assert!(
                !heard.iter().any(|h| h.cue == Cue::Blip),
                "left at {end}: {:?}",
                cues(heard)
            );
            s.stops();
        }
        // Left six ticks early and nothing made: cut.
        s.sample(body(4, 600, 0.0, anim::IDLE, 0));
        s.sample(body(4, 602, 0.0, anim::CAST, firebolt));
        s.take(Vec3::ZERO);
        s.sample(body(4, 602 + ticks - 6, 0.0, anim::IDLE, 0));
        assert_eq!(cues(s.take(Vec3::ZERO)), [Cue::Blip]);
    }

    /// SOUND.md 3 (AP6a), for rows that name a set: a bolt that bursts into an area is heard
    /// once, by its area's `impact`, not again where the bolt went (another body's
    /// Fireball); the own body's area is heard as it is let go and its copy from the zone is
    /// not heard again, nor the area of an own bolt heard where its drawn flight ended. Rows
    /// heard by the verbs' sets hear both, as before.
    #[test]
    fn a_thing_of_a_named_row_is_heard_once() {
        use crate::sound::cues::Rule;
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let fireball = id("fireball");
        let bolt = |sid: u32, tick: u32, x: f32| Sample {
            kind: Kind::Projectile,
            owner: 3,
            harmful: true,
            dir: Vec3::X,
            ..body(sid, tick, x, 0, 0)
        };
        let area = |sid: u32, tick: u32, owner: u32, def: u32| Sample {
            kind: Kind::Area,
            owner,
            harmful: true,
            def,
            ..body(sid, tick, 900.0, 0, 0)
        };
        let wall = |from: Vec3, to: Vec3| from.x < 900.0 && to.x >= 900.0;
        for named in [true, false] {
            let keys: &[&str] = if named {
                &["fireball", "flame_burst"]
            } else {
                &[]
            };
            let mut s = Scene::new(DT);
            s.book = Book::new(Some(&cast_sets(keys)), Some(&pack));
            let rules = |s: &mut Scene| {
                s.take(Vec3::ZERO)
                    .iter()
                    .map(|h| (h.rule, h.cue))
                    .collect::<Vec<_>>()
            };
            s.sample(body(3, 1, 200.0, anim::CAST, fireball));
            s.sample(bolt(41, 20, 880.0));
            s.sample(bolt(41, 21, 890.0));
            rules(&mut s);
            s.removed(41, &wall);
            s.sample(area(50, 22, 3, 0));
            let heard = rules(&mut s);
            if named {
                assert_eq!(
                    heard,
                    [(Rule::AreaMade, Cue::Impact), (Rule::AreaMade, Cue::Burst)],
                    "once, by its area"
                );
            } else {
                assert_eq!(
                    heard,
                    [(Rule::BoltGone, Cue::Impact), (Rule::AreaMade, Cue::Burst)]
                );
            }
        }
    }

    /// The manifest with the first kit's other beats as test sets (AP6a): an area's catch
    /// (three at most), a parry's window, a status landing and ending, a refused cast, a
    /// bolt's flight stopped where it ends.
    fn beat_sets() -> Manifest {
        let mut m = cast_sets(&[]);
        // (The bundle's own status sets give way to the test's.)
        m.sounds.retain(|s| !s.key.starts_with("status/"));
        let set = |key: &str, lines: Vec<SoundLine>| SoundSetEntry {
            key: key.into(),
            lines: packed(lines),
        };
        m.sounds.push(set(
            "test/cone",
            vec![SoundLine {
                most: 3,
                ..line("caught", "impact", 1.2, 0.6)
            }],
        ));
        m.sounds.push(set(
            "test/guard",
            vec![
                line("open", "swing", 1.6, 0.3),
                line("parried", "parry", 1.0, 1.0),
                line("whiff", "swing", 0.8, 0.25),
            ],
        ));
        m.sounds.push(set(
            "status/haste",
            vec![
                line("mark", "chime", 1.2, 0.8),
                line("ends", "blip", 1.2, 0.5),
            ],
        ));
        m.sounds.push(set(
            "status/silence",
            vec![line("refused", "click", 1.3, 0.5)],
        ));
        m.sounds.push(set(
            "test/flight",
            vec![
                line("release", "launch", 0.75, 1.0),
                SoundLine {
                    stop: vec!["impact".into(), "impact_body".into()],
                    ..line("travel", "cast", 0.55, 0.45)
                },
                line("impact", "burst", 0.8, 1.0),
            ],
        ));
        for (key, set) in [
            ("flame_burst", "test/cone"),
            ("parry", "test/guard"),
            ("fireball", "test/flight"),
        ] {
            m.abilities.iter_mut().find(|a| a.key == key).unwrap().sound = Some(set.into());
        }
        m
    }

    /// SOUND.md 3 (AP6a), one rule a scene: the bodies an area caught (its row's `caught`,
    /// the nearest three of four); a status heard by its bit, landing and ending, on another
    /// body and on the own one; another body's parry window opened, and closed on nothing
    /// once it ran 0.25 s, or met (its `parried`, no whiff); the own window opened from the
    /// prediction and its whiff by the zone's word; a cast refused while Silenced; a bolt's
    /// flight heard as it is let go and stopped where it bursts.
    #[test]
    fn the_first_kit_s_other_beats_are_heard_by_their_rules() {
        use crate::sound::cues::{Blow, OwnCast, Rule, Struck};
        use gm_core::vocab::Status;
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let book = Book::new(Some(&beat_sets()), Some(&pack));
        let heard = |s: &mut Scene| {
            s.take(Vec3::ZERO)
                .iter()
                .map(|h| (h.rule, h.cue))
                .collect::<Vec<_>>()
        };
        // Caught: four bodies by a Flame Burst's words, three heard, the nearest.
        let mut s = Scene::new(DT);
        s.book = book.clone();
        s.sample(body(3, 1, 0.0, anim::CAST, id("flame_burst")));
        for (i, x) in [400.0, 100.0, 300.0, 200.0].into_iter().enumerate() {
            let on = 10 + i as u32;
            s.sample(body(on, 1, x, anim::IDLE, 0));
            let at = Vec3::new(x, 0.0, 32.0);
            s.struck(Struck::Body {
                id: on,
                by: 3,
                at,
                tick: 20,
                blow: Blow::HIT,
            });
        }
        // (Its words come a tick before its area's sample: held until it lands.)
        assert!(s.take(Vec3::ZERO).is_empty());
        // (The cone's area reaches the four: its largest extent, as the wire says it.)
        s.sample(Sample {
            kind: Kind::Area,
            owner: 3,
            harmful: true,
            radius: 300.0,
            ..body(60, 21, 300.0, 0, 0)
        });
        let caught = s.take(Vec3::ZERO);
        let xs: Vec<f32> = caught.iter().map(|h| h.at.unwrap().x).collect();
        assert_eq!(xs, [100.0, 200.0, 300.0], "{:?}", heard(&mut s));
        assert!(
            caught
                .iter()
                .all(|h| h.cue == Cue::Impact && h.rule == Rule::WordHit)
        );
        // A word long after its area (a Burn's pulse): no catch, and her sets have no `hit`.
        let late = Vec3::new(400.0, 0.0, 32.0);
        s.struck(Struck::Body {
            id: 10,
            by: 3,
            at: late,
            tick: 90,
            blow: Blow::HIT,
        });
        s.sample(body(10, 120, 400.0, anim::IDLE, 0));
        assert!(s.take(Vec3::ZERO).is_empty(), "a pulse is no catch");
        // A status by its bit: Quickened lands on a body and ends; on the own body too.
        let haste = 1u32 << Status::Haste.index();
        let mut s = Scene::new(DT);
        s.book = book.clone();
        s.sample(body(5, 1, 100.0, anim::IDLE, 0));
        s.sample(Sample {
            status: haste,
            ..body(5, 2, 100.0, anim::IDLE, 0)
        });
        assert_eq!(heard(&mut s), [(Rule::Status, Cue::Chime)]);
        s.sample(body(5, 3, 100.0, anim::IDLE, 0));
        assert_eq!(heard(&mut s), [(Rule::Status, Cue::Blip)]);
        s.own(0.0, me(), &[], &[]);
        s.own_status(0);
        s.own_status(haste);
        s.own_status(haste);
        s.own_status(0);
        assert_eq!(
            heard(&mut s),
            [(Rule::OwnStatus, Cue::Chime), (Rule::OwnStatus, Cue::Blip)]
        );
        // Another body's parry: opened, and run on: its whiff at 0.25 s; met: its parried.
        s.sample(body(6, 1, 150.0, anim::IDLE, 0));
        s.sample(body(6, 2, 150.0, anim::PARRY, 0));
        assert_eq!(heard(&mut s), [(Rule::Guard, Cue::Swing)]);
        s.sample(body(6, 12, 150.0, anim::PARRY, 0));
        assert!(heard(&mut s).is_empty(), "0.16 s: not yet");
        s.sample(body(6, 20, 150.0, anim::PARRY, 0));
        s.sample(body(6, 30, 150.0, anim::PARRY, 0));
        assert_eq!(heard(&mut s), [(Rule::Guard, Cue::Swing)], "once");
        s.sample(body(6, 40, 150.0, anim::IDLE, 0));
        s.sample(body(6, 41, 150.0, anim::PARRY, 0));
        s.sample(body(6, 45, 150.0, anim::IDLE, 0));
        assert_eq!(
            heard(&mut s),
            [(Rule::Guard, Cue::Swing), (Rule::ParryMet, Cue::Parry)]
        );
        // The own window: opened by the prediction; its whiff by the zone's word.
        let build = gm_core::build::Build {
            guard: Some(pack.find("parry").unwrap()),
            ..test_content::phase2_build(&pack)
        };
        let sheet = gm_core::build::Sheet::new(build, &pack, 0);
        s.book.kit(&sheet.kit);
        assert!(sheet.kit.guard.is_some());
        s.own(1.0, me(), &[], &[(70, Action::ParryOpened)]);
        assert_eq!(heard(&mut s), [(Rule::OwnGuard, Cue::Swing)]);
        s.own(1.1, me(), &[(72, anim::PARRY)], &[]);
        s.own(1.2, me(), &[(80, anim::PARRY)], &[]);
        assert!(heard(&mut s).is_empty());
        s.own(1.3, me(), &[(89, anim::PARRY), (100, anim::IDLE)], &[]);
        assert_eq!(heard(&mut s), [(Rule::OwnGuard, Cue::Swing)]);
        // A cast refused while Silenced.
        s.own_casts(&[(110, OwnCast::Refused(0))]);
        assert_eq!(heard(&mut s), [(Rule::OwnRefused, Cue::Click)]);
        // A Fireball's flight: heard as it leaves, stopped where it bursts (by its area).
        let mut s = Scene::new(DT);
        s.book = book.clone();
        s.sample(body(3, 1, 0.0, anim::CAST, id("fireball")));
        s.sample(Sample {
            kind: Kind::Projectile,
            owner: 3,
            harmful: true,
            dir: Vec3::X,
            ..body(41, 30, 300.0, 0, 0)
        });
        let flight = s.take(Vec3::ZERO);
        assert_eq!(
            flight.iter().map(|h| h.cue).collect::<Vec<_>>(),
            [Cue::Launch, Cue::Cast]
        );
        s.removed(41, &|_, _| true);
        s.sample(Sample {
            kind: Kind::Area,
            owner: 3,
            harmful: true,
            ..body(50, 40, 900.0, 0, 0)
        });
        assert_eq!(
            heard(&mut s),
            [(Rule::AreaMade, Cue::Burst)],
            "once, by its area"
        );
        assert_eq!(s.stops(), [(flight[1].voice, Cue::Cast)]);
    }

    /// The manifest with the blow's cues' test sets (AP6b): a blade whose hit is a bite and
    /// whose miss has a line, a heavy blow with a wind-up stopped at its strike or its cut, a
    /// shield's guard (raised, a blow blocked by kind with the heavy one under it, broken), a
    /// musket (its shot of a reach of its own, its reload's timed lines), a dash, and the
    /// knockdown's fall and its getting up.
    fn blow_sets() -> Manifest {
        let mut m = Book::unnamed();
        m.sounds.retain(|s| s.key != "status/knockdown");
        let set = |key: &str, lines: Vec<SoundLine>| SoundSetEntry {
            key: key.into(),
            lines: packed(lines),
        };
        let layer = |patch: &str, pitch: f32, gain: f32| {
            Some(SoundLayer {
                patch: patch.into(),
                pitch,
                gain,
            })
        };
        m.sounds.push(set(
            "test/sword",
            vec![
                line("strike", "slash_swing", 1.0, 0.75),
                line("hit", "slash_hit", 1.0, 0.9),
                line("miss", "swing", 0.5, 0.3),
            ],
        ));
        m.sounds.push(set(
            "test/heavy",
            vec![
                SoundLine {
                    stop: vec!["strike".into(), "cut".into()],
                    ..line("windup", "dash", 0.55, 0.3)
                },
                line("strike", "slash_swing", 0.62, 0.8),
                line("hit", "slash_hit", 0.55, 0.9),
            ],
        ));
        m.sounds.push(set(
            "test/wall",
            vec![
                line("open", "blunt_swing", 0.7, 0.25),
                SoundLine {
                    kind: Some("slash".into()),
                    layer: layer("shield_iron", 1.0, 0.55),
                    ..line("blocked", "shield_wood", 1.1, 0.7)
                },
                SoundLine {
                    kind: Some("blunt".into()),
                    ..line("blocked", "shield_wood", 0.85, 0.9)
                },
                SoundLine {
                    kind: Some("heavy".into()),
                    ..line("blocked", "blunt_hit", 0.6, 0.5)
                },
                SoundLine {
                    layer: layer("blunt_hit", 0.6, 0.9),
                    ..line("broken", "shield_iron", 0.7, 1.0)
                },
            ],
        ));
        let near = |after_ms: u16, l: SoundLine| SoundLine {
            after_ms,
            half: 128.0,
            far: 400.0,
            ..l
        };
        m.sounds.push(set(
            "test/musket",
            vec![
                SoundLine {
                    half: 768.0,
                    far: 4096.0,
                    ..line("release", "gunshot", 1.0, 1.0)
                },
                line("hit", "pierce_hit", 0.85, 0.9),
                near(50, line("reload", "click", 0.8, 0.4)),
                near(450, line("reload", "dash", 2.2, 0.15)),
                near(950, line("reload", "ram", 1.0, 0.45)),
            ],
        ));
        m.sounds
            .push(set("test/dash", vec![line("release", "dash", 1.2, 0.5)]));
        m.sounds.push(set(
            "status/knockdown",
            vec![
                SoundLine {
                    after_ms: 260,
                    layer: layer("blunt_hit", 0.55, 0.4),
                    ..line("mark", "land", 0.7, 0.6)
                },
                line("ends", "dash", 1.6, 0.3),
            ],
        ));
        for (key, set) in [
            ("sword", "test/sword"),
            ("overhead", "test/heavy"),
            ("shield_wall", "test/wall"),
            ("musket", "test/musket"),
            ("dash", "test/dash"),
        ] {
            m.abilities.iter_mut().find(|a| a.key == key).unwrap().sound = Some(set.into());
        }
        m
    }

    /// The Soldier's kit as the own body's (the test pack): the Sword, the Shield Wall,
    /// Mighty Strike and the dash; and a gun build's, the musket in hand.
    fn soldier(pack: &gm_core::build::ContentPack, gun: bool) -> gm_core::build::Sheet {
        use gm_core::build::{Build, Sheet};
        let find = |key: &str| pack.find(key).expect("in the test pack");
        let build = if gun {
            Build {
                mode: gm_core::vocab::Mode::Fps,
                primary: find("musket"),
                secondary: find("kick"),
                guard: None,
                actives: vec![find("overhead")],
                ..test_content::phase2_build(pack)
            }
        } else {
            Build {
                guard: Some(find("shield_wall")),
                actives: vec![find("overhead"), find("dash")],
                ..test_content::phase2_build(pack)
            }
        };
        Sheet::new(build, pack, 0)
    }

    fn slot_of(sheet: &gm_core::build::Sheet, pack: &gm_core::build::ContentPack, key: &str) -> u8 {
        let id = pack.find(key).unwrap() + 1;
        let i = sheet.kit.abilities.iter().position(|a| a.id.0 == id);
        i.expect("in the kit") as u8
    }

    /// What a frame starts: by rule, patch and gain.
    fn by_rule(h: &[Heard]) -> Vec<(crate::sound::cues::Rule, Cue, f32)> {
        h.iter().map(|h| (h.rule, h.cue, h.gain)).collect()
    }

    /// Review RA3's N1 (AP6b): a riposte names no ability on the wire. A hit of a parrier's
    /// within its parry's riposte (its window and the riposte's swing after the parry opened)
    /// is heard by the parry's set, its `hit` (another body's as the own: the reviewer's proof
    /// is the own); a hit of the same body's later by what it acted.
    #[test]
    fn a_riposte_is_heard_by_its_parry_s_set() {
        use crate::sound::cues::{Blow, Rule, Struck};
        let pack = test_content::pack(TickRate::COMBAT);
        let sword = pack.find("sword").unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::shipped(Some(&pack));
        let span = s.book.riposte_ticks(s.book.parry());
        assert!(span > 0, "the pack's parry ripostes a blow");
        s.sample(body(5, 90, 60.0, anim::SWING, sword));
        s.sample(body(9, 90, 0.0, anim::IDLE, 0));
        s.sample(body(5, 100, 60.0, anim::PARRY, 0));
        s.take(Vec3::ZERO);
        let hit = |s: &mut Scene, tick: u32| {
            s.struck(Struck::Body {
                id: 9,
                by: 5,
                at: Vec3::new(30.0, 0.0, 32.0),
                tick,
                blow: Blow::HIT,
            });
            s.take(Vec3::ZERO)
                .iter()
                .filter(|h| h.rule == Rule::WordHit)
                .map(|h| (h.cue, h.gain))
                .collect::<Vec<_>>()
        };
        assert_eq!(hit(&mut s, 102), [(Cue::Hit, 0.8)], "the riposte's word");
        // Its sword's blow long after: the sword's own bite.
        s.sample(body(5, 200, 60.0, anim::SWING, sword));
        assert_eq!(
            hit(&mut s, 220),
            [(Cue::SlashHit, 0.9)],
            "a blow of its sword"
        );
    }

    /// SOUND.md 3 (AP6b; the architect's answer 7 to the Soldier's kit): every word of a hit
    /// of a row that names a set is heard, on every body it struck. Two words 6 ticks apart on
    /// one body (a Backcut on its Sword's recovery at 64 Hz: 0.094 s, where today's 0.3 s gap
    /// swallowed it) are two bites; a stranger's hit is heard too; a lasting harm's pulse
    /// (`Blow::pulse`, FEEL.md 3.6's `a_pulse`) keeps the gap; a death blow is
    /// the death's. A row heard by the verbs' sets keeps today's rule: one hit in 0.3 s, a
    /// stranger's not heard.
    #[test]
    fn every_word_of_a_named_row_s_hit_is_heard_on_every_struck_body() {
        use crate::sound::cues::{Blow, Rule, Struck};
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let at = Vec3::new(60.0, 0.0, 32.0);
        let word = |on: u32, by: u32, tick: u32, blow: Blow| Struck::Body {
            id: on,
            by,
            at,
            tick,
            blow,
        };
        let stranger = Blow {
            known: false,
            ..Blow::HIT
        };
        let pulse = Blow {
            pulse: true,
            ..Blow::HIT
        };
        s.sample(body(2, 1, 0.0, anim::SWING, id("sword")));
        s.sample(body(3, 1, 0.0, anim::SWING, id("hammer")));
        s.take(Vec3::ZERO);
        for w in [
            word(9, 2, 10, Blow::HIT),
            word(9, 2, 16, Blow::HIT),
            word(10, 2, 17, stranger),
            word(9, 2, 20, pulse),
            word(9, 2, 61, Blow::HIT),
            word(
                9,
                2,
                62,
                Blow {
                    killed: true,
                    ..Blow::HIT
                },
            ),
            word(11, 3, 10, Blow::HIT),
            word(11, 3, 16, Blow::HIT),
            word(12, 3, 17, stranger),
        ] {
            s.struck(w);
        }
        let heard: Vec<(Cue, u32)> = s.take(Vec3::ZERO).iter().map(|h| (h.cue, h.key)).collect();
        assert_eq!(
            heard,
            [
                (Cue::SlashHit, 9),
                (Cue::SlashHit, 9),
                (Cue::SlashHit, 10),
                (Cue::SlashHit, 9),
                (Cue::Hit, 11)
            ]
        );
        // (A pulse after the gap is heard.)
        s.struck(word(9, 2, 90, pulse));
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [(Rule::WordHit, Cue::SlashHit, 0.9)]
        );
    }

    /// SOUND.md 3 (AP6b; the architect's answer 7): a stagger heard in the frame a hit of a
    /// row that names a set is heard on the same body is at 0.6; beside a hit of a row heard by
    /// the verbs' sets, or alone, at 1 as before.
    #[test]
    fn a_stagger_beside_a_named_hit_is_quieter() {
        use crate::sound::cues::{Blow, Struck};
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let at = Vec3::new(60.0, 0.0, 32.0);
        s.sample(body(2, 1, 0.0, anim::SWING, id("sword")));
        s.sample(body(3, 1, 0.0, anim::SWING, id("hammer")));
        for who in [9, 11, 12] {
            s.sample(body(who, 1, 60.0, anim::IDLE, 0));
        }
        s.take(Vec3::ZERO);
        for (on, by) in [(9, 2), (11, 3)] {
            s.struck(Struck::Body {
                id: on,
                by,
                at,
                tick: 20,
                blow: Blow::HIT,
            });
        }
        for who in [9, 11, 12] {
            s.sample(body(who, 21, 60.0, anim::STAGGER, 0));
        }
        let staggers: Vec<(u32, f32)> = s
            .take(Vec3::ZERO)
            .iter()
            .filter(|h| h.cue == Cue::Stagger)
            .map(|h| (h.key, h.gain))
            .collect();
        assert_eq!(staggers, [(9, 0.6), (11, 1.0), (12, 1.0)]);
    }

    /// SOUND.md 3 (AP6b): a blow's `windup` from its first tick, a voice its strike or its
    /// `cut` stops: another body's from its first `WINDUP` sample, stopped by its swing, or
    /// cut when the wind-up goes to anything but the blow (a stagger); the own body's from its
    /// press, stopped at its strike, or cut when its script stops first.
    #[test]
    fn a_heavy_blow_s_windup_is_heard_from_its_first_tick_and_stopped() {
        use crate::sound::cues::Rule;
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let heavy = id("overhead");
        s.sample(body(2, 1, 100.0, anim::IDLE, 0));
        s.sample(body(3, 1, 200.0, anim::IDLE, 0));
        s.sample(body(2, 2, 100.0, anim::WINDUP, heavy));
        s.sample(body(3, 2, 200.0, anim::WINDUP, heavy));
        let windups = s.take(Vec3::ZERO);
        assert_eq!(
            by_rule(&windups),
            [
                (Rule::Stance, Cue::Dash, 0.3),
                (Rule::Stance, Cue::Dash, 0.3)
            ]
        );
        s.sample(body(2, 25, 100.0, anim::SWING, heavy));
        s.sample(body(3, 10, 200.0, anim::STAGGER, 0));
        let cues: Vec<Cue> = s.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        assert_eq!(cues, [Cue::SlashSwing, Cue::Stagger], "the nearer first");
        let mut stopped: Vec<u32> = s
            .stops()
            .iter()
            .map(|&(v, c)| {
                assert_eq!(c, Cue::Dash);
                v
            })
            .collect();
        stopped.sort();
        let mut want = vec![windups[0].voice, windups[1].voice];
        want.sort();
        assert_eq!(stopped, want, "the swing's and the cut's");
        // The own body's: from the press, stopped at its strike; cut when its script stops.
        let sheet = soldier(&pack, false);
        s.book.kit(&sheet.kit);
        let slot = slot_of(&sheet, &pack, "overhead");
        s.own(0.0, me(), &[], &[]);
        let swing = |from: u32| Action::Swing {
            ability: slot,
            step: 0,
            active_from: from,
            active_until: from + 4,
        };
        s.own(0.1, me(), &[], &[(5, swing(28))]);
        let own = s.take(Vec3::ZERO);
        assert_eq!(by_rule(&own), [(Rule::OwnWindup, Cue::Dash, 0.3)]);
        s.predicted(20, Some(slot));
        assert!(s.take(Vec3::ZERO).is_empty() && s.stops().is_empty());
        s.predicted(28, Some(slot));
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [(Rule::OwnStrike, Cue::SlashSwing, 0.8)]
        );
        assert_eq!(s.stops(), [(own[0].voice, Cue::Dash)]);
        s.own(0.5, me(), &[], &[(40, swing(63))]);
        let own = s.take(Vec3::ZERO);
        s.predicted(45, None);
        assert!(
            s.take(Vec3::ZERO).is_empty(),
            "cut: its set has no `cut` line"
        );
        assert_eq!(s.stops(), [(own[0].voice, Cue::Dash)]);
    }

    /// SOUND.md 3 (AP6b): a blow that struck nothing as its window closed is its `miss`:
    /// another body's when its swing ends with no word of its hand's hit shown since its
    /// strike; the own body's once the zone has run its window (the newest tick of the own the
    /// zone has run, `acked`) with no word of the own hand since its strike.
    #[test]
    fn a_blow_that_struck_nothing_is_its_miss() {
        use crate::sound::cues::{Blow, Rule, Struck};
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let sword = id("sword");
        s.sample(body(2, 1, 100.0, anim::WINDUP, sword));
        s.sample(body(2, 5, 100.0, anim::SWING, sword));
        s.sample(body(2, 9, 100.0, anim::RECOVER, sword));
        let rules: Vec<(Rule, Cue)> = s.take(Vec3::ZERO).iter().map(|h| (h.rule, h.cue)).collect();
        assert_eq!(
            rules,
            [(Rule::Stance, Cue::SlashSwing), (Rule::Miss, Cue::Swing)]
        );
        s.sample(body(2, 20, 100.0, anim::WINDUP, sword));
        s.sample(body(2, 24, 100.0, anim::SWING, sword));
        s.take(Vec3::ZERO);
        s.struck(Struck::Body {
            id: 9,
            by: 2,
            at: Vec3::ZERO,
            tick: 25,
            blow: Blow::HIT,
        });
        s.sample(body(2, 28, 100.0, anim::RECOVER, sword));
        let cues: Vec<Cue> = s.take(Vec3::ZERO).iter().map(|h| h.cue).collect();
        assert_eq!(cues, [Cue::SlashHit], "it struck: no miss");
        // The own: a blow that met nothing, then one whose word came.
        let sheet = soldier(&pack, false);
        s.book.kit(&sheet.kit);
        let slot = slot_of(&sheet, &pack, "sword");
        s.own(0.0, me(), &[], &[]);
        let swing = |from: u32| Action::Swing {
            ability: slot,
            step: 0,
            active_from: from,
            active_until: from + 4,
        };
        s.own(0.1, me(), &[], &[(30, swing(40))]);
        s.predicted(40, Some(slot));
        s.own_hands(false, false, 43);
        assert_eq!(
            s.take(Vec3::ZERO)
                .iter()
                .map(|h| h.rule)
                .collect::<Vec<_>>(),
            [Rule::OwnStrike],
            "its window not yet run by the zone"
        );
        s.own_hands(false, false, 44);
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [(Rule::OwnMiss, Cue::Swing, 0.3)]
        );
        s.own(0.5, me(), &[], &[(60, swing(70))]);
        s.predicted(70, Some(slot));
        s.struck(Struck::Body {
            id: 9,
            by: 1,
            at: Vec3::ZERO,
            tick: 400,
            blow: Blow::HIT,
        });
        s.own_hands(false, false, 80);
        let rules: Vec<Rule> = s.take(Vec3::ZERO).iter().map(|h| h.rule).collect();
        assert_eq!(rules, [Rule::OwnStrike, Rule::WordHit], "its word: no miss");
    }

    /// SOUND.md 3 (AP6b): a guard of a row that names a set, on both bodies: another body's
    /// block by what its off hand holds (a shield: the Shield Wall), raised (its `open`), a
    /// blow on it blocked (the word's `absorbed`: its `blocked` by the blow's kind, the heavy
    /// line under a heavy blow's, no bite), broken (its guard to a stagger: its `broken`, then
    /// the stagger); a body with nothing in its off hand raises a weapon's block (no set of
    /// its own: the blow's hit, as before). The own body's guard raised, a blow on it blocked
    /// (no hurt), broken.
    #[test]
    fn a_block_and_a_guard_broken_are_heard_by_the_guard_s_set() {
        use crate::sound::cues::{Blow, Rule, Struck};
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        s.off_hands([(9, Some("shield")), (10, None)].into_iter());
        s.sample(body(2, 1, 0.0, anim::SWING, id("sword")));
        s.sample(body(3, 1, 0.0, anim::SWING, id("overhead")));
        for who in [9, 10] {
            s.sample(body(who, 1, 60.0, anim::IDLE, 0));
            s.sample(body(who, 2, 60.0, anim::GUARD, 0));
        }
        // (A weapon's block, no set of its own: no line for its raising.)
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [(Rule::Guard, Cue::BluntSwing, 0.25)]
        );
        let blocked = Blow {
            absorbed: 4,
            ..Blow::HIT
        };
        let word = |on: u32, by: u32, tick: u32| Struck::Body {
            id: on,
            by,
            at: Vec3::new(60.0, 0.0, 32.0),
            tick,
            blow: blocked,
        };
        s.struck(word(9, 2, 5));
        s.struck(word(9, 3, 40));
        s.struck(word(10, 2, 5));
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [
                (Rule::WordBlocked, Cue::ShieldWood, 0.7),
                (Rule::WordBlocked, Cue::ShieldIron, 0.55),
                (Rule::WordBlocked, Cue::ShieldWood, 0.7),
                (Rule::WordBlocked, Cue::ShieldIron, 0.55),
                (Rule::WordBlocked, Cue::BluntHit, 0.5),
                (Rule::WordHit, Cue::SlashHit, 0.9)
            ]
        );
        s.sample(body(9, 50, 60.0, anim::STAGGER, 0));
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [
                (Rule::Guard, Cue::ShieldIron, 1.0),
                (Rule::Guard, Cue::BluntHit, 0.9),
                (Rule::Stance, Cue::Stagger, 1.0)
            ]
        );
        // The own body's.
        let sheet = soldier(&pack, false);
        s.book.kit(&sheet.kit);
        s.own(0.0, me(), &[(10, anim::IDLE)], &[]);
        s.own_hands(true, false, 0);
        s.own_hands(true, false, 0);
        s.own(0.1, me(), &[(12, anim::GUARD)], &[]);
        s.struck(Struck::Own {
            tick: 60,
            by: 2,
            blow: blocked,
        });
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [
                (Rule::OwnGuard, Cue::BluntSwing, 0.25),
                (Rule::WordOwnBlocked, Cue::ShieldWood, 0.7),
                (Rule::WordOwnBlocked, Cue::ShieldIron, 0.55)
            ],
            "raised, blocked: no hurt"
        );
        s.own(0.2, me(), &[(20, anim::STAGGER)], &[]);
        let broken: Vec<(Rule, Cue)> = s.take(Vec3::ZERO).iter().map(|h| (h.rule, h.cue)).collect();
        assert_eq!(
            broken,
            [
                (Rule::OwnGuard, Cue::ShieldIron),
                (Rule::OwnGuard, Cue::BluntHit),
                (Rule::OwnStagger, Cue::Stagger)
            ]
        );
    }

    /// SOUND.md 3 (AP6b): a knockdown is heard by its bit (`status/knockdown`): the body's
    /// fall a line's delay after the bit comes (0.26 s: the frame that far on at 60 frames a
    /// second), with its layer; its getting up as the bit goes.
    #[test]
    fn a_knockdown_falls_and_gets_up() {
        use gm_core::vocab::Status;
        let pack = test_content::pack(TickRate::COMBAT);
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let down = 1u32 << Status::Knockdown.index();
        s.sample(body(5, 1, 60.0, anim::IDLE, 0));
        s.advance(1.0 / 60.0);
        s.take(Vec3::ZERO);
        s.sample(Sample {
            status: down,
            ..body(5, 2, 60.0, anim::DOWN, 0)
        });
        let mut heard = Vec::new();
        for frame in 0..30 {
            s.advance(1.0 / 60.0);
            for h in s.take(Vec3::ZERO) {
                heard.push((frame, h.cue));
            }
        }
        assert_eq!(heard, [(16, Cue::Land), (16, Cue::BluntHit)]);
        s.sample(body(5, 120, 60.0, anim::IDLE, 0));
        s.advance(1.0 / 60.0);
        assert_eq!(
            s.take(Vec3::ZERO).iter().map(|h| h.cue).collect::<Vec<_>>(),
            [Cue::Dash]
        );
    }

    /// SOUND.md 3 (AP6b): a firearm's shot of a row that names a set is its shooter's
    /// one-tick cast, its `release`, of the reach its line says (its bullet's first sample is
    /// not heard again); one heard by the verbs' sets as before (the cast, the bolt's
    /// launch). Its reload is its timed lines from the `RELOAD` stance's first sample, at
    /// their delays; a reload cut short is silent from there; the own body's from its
    /// prediction's reload.
    #[test]
    fn a_gun_s_shot_and_its_reload_are_heard_by_its_set() {
        use crate::sound::cues::Rule;
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let (musket, pistol) = (id("musket"), id("pistol"));
        let bolt = |sid: u32, owner: u32, tick: u32| Sample {
            kind: Kind::Projectile,
            owner,
            harmful: true,
            dir: Vec3::X,
            ..body(sid, tick, 300.0, 0, 0)
        };
        s.sample(body(2, 1, 0.0, anim::IDLE, 0));
        s.sample(body(3, 1, 0.0, anim::IDLE, 0));
        s.sample(body(2, 2, 0.0, anim::CAST, musket));
        s.sample(body(3, 2, 0.0, anim::CAST, pistol));
        s.sample(bolt(40, 2, 2));
        s.sample(bolt(41, 3, 2));
        let shots = s.take(Vec3::ZERO);
        assert_eq!(
            shots.iter().map(|h| (h.key, h.cue)).collect::<Vec<_>>(),
            [(2, Cue::Gunshot), (3, Cue::Cast), (41, Cue::Launch)]
        );
        assert_eq!(shots[0].reach, (768.0, 4096.0));
        // Its reload: the lines at 50, 450 and 950 ms; another's cut short by a stagger.
        s.sample(body(2, 3, 0.0, anim::RELOAD, 0));
        s.sample(body(3, 3, 0.0, anim::RELOAD, 0));
        let mut heard = Vec::new();
        for frame in 0..70 {
            if frame == 20 {
                s.sample(body(3, 30, 0.0, anim::STAGGER, 0));
            }
            s.advance(1.0 / 60.0);
            for h in s.take(Vec3::ZERO) {
                if h.cue != Cue::Stagger {
                    heard.push((frame, h.key, h.cue));
                }
            }
        }
        assert_eq!(
            heard,
            [(3, 2, Cue::Click), (27, 2, Cue::Dash), (57, 2, Cue::Ram)]
        );
        // (A pistol's is the verbs' sets': silent; the musket's reach is its line's.)
        // The own body's: its shot, then its reload.
        let sheet = soldier(&pack, true);
        s.book.kit(&sheet.kit);
        let slot = slot_of(&sheet, &pack, "musket");
        s.own(0.0, me(), &[], &[]);
        s.own(0.1, me(), &[], &[(5, fire(slot))]);
        s.own_hands(false, false, 0);
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO))[0],
            (Rule::OwnShot, Cue::Gunshot, 1.0)
        );
        s.own_hands(false, true, 0);
        let mut own = Vec::new();
        for frame in 0..10 {
            s.advance(1.0 / 60.0);
            s.own_hands(false, true, 0);
            for h in s.take(Vec3::ZERO) {
                own.push((frame, h.rule, h.cue));
            }
        }
        assert_eq!(own, [(3, Rule::OwnReload, Cue::Click)]);
    }

    /// SOUND.md 3 (AP6b): the own move (a dash) of a row that names a set is heard as it goes,
    /// with its script's first tick: its `release`.
    #[test]
    fn the_own_dash_of_a_named_row_is_its_release() {
        use crate::sound::cues::{OwnCast, Rule};
        let pack = test_content::pack(TickRate::COMBAT);
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&blow_sets()), Some(&pack));
        let sheet = soldier(&pack, false);
        s.book.kit(&sheet.kit);
        s.own(0.0, me(), &[], &[]);
        s.own_casts(&[(10, OwnCast::Began(slot_of(&sheet, &pack, "dash")))]);
        assert_eq!(
            by_rule(&s.take(Vec3::ZERO)),
            [(Rule::OwnCast, Cue::Dash, 0.5)]
        );
    }

    /// Review RA1, finding M1 (its test `ra1_a_layer_is_heard_without_its_line`, made to
    /// pass): SOUND.md 3 has eight cues a frame, the nearest, "a layer is a cue of its own,
    /// beside its line". A swordsman 800 units off strikes, his set's clang with a blip under
    /// it, and seven hammers nearer by strike in the same frame: nine cues. The frame starts
    /// the seven and the clang (it took the blip and dropped the clang before); with six
    /// hammers both of his come.
    #[test]
    fn ra1_a_layer_is_never_heard_without_its_line() {
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).expect("in the test pack") + 1;
        let mut m = own_sets();
        m.sounds
            .iter_mut()
            .find(|s| s.key == "test/blade")
            .unwrap()
            .lines = packed(vec![SoundLine {
            layer: Some(SoundLayer {
                patch: "blip".into(),
                pitch: 1.0,
                gain: 0.5,
            }),
            ..line("strike", "parry", 1.5, 0.6)
        }]);
        for (hammers, want) in [
            (7, vec![(Cue::Parry, false)]),
            (6, vec![(Cue::Parry, false), (Cue::Blip, true)]),
        ] {
            let mut s = Scene::new(DT);
            s.book = Book::new(Some(&m), Some(&pack));
            s.sample(body(2, 1, 800.0, anim::WINDUP, id("sword")));
            s.sample(body(2, 2, 800.0, anim::SWING, id("sword")));
            for i in 0..hammers {
                let x = 100.0 + 50.0 * i as f32;
                s.sample(body(10 + i, 1, x, anim::WINDUP, id("hammer")));
                s.sample(body(10 + i, 2, x, anim::SWING, id("hammer")));
            }
            let heard = s.take(Vec3::ZERO);
            let his: Vec<(Cue, bool)> = heard
                .iter()
                .filter(|h| h.cue != Cue::Swing)
                .map(|h| (h.cue, h.layer))
                .collect();
            assert_eq!(heard.len(), 8, "{hammers} hammers");
            assert_eq!(his, want, "{hammers} hammers");
        }
    }

    /// SOUND.md 2.1 (AP6b, the table's growth for the Soldier's kit), one rule a scene: a
    /// beat's second line waits its `after_ms` by the frames' clock (Mighty Strike's front
    /// meeting the floor 0.10 s after its strike: the frame 0.1 s on at 60 frames a second);
    /// a line of a reach of its own is heard as far as it says and as loud (the musket's 768
    /// and 4,096 units, where every other line ends at 2,048); a guard's `blocked` plays the
    /// lines of the blow's kind, and the heavy line under a heavy blow's; a line spread by the
    /// body alone keeps the same step for the same body (the chain's whole tone).
    #[test]
    fn a_line_s_delay_reach_kind_and_spread_are_heard() {
        let pack = test_content::pack(TickRate::COMBAT);
        let id = |key: &str| pack.find(key).unwrap() as u16 + 1;
        let mut m = Book::unnamed();
        m.sounds.push(SoundSetEntry {
            key: "test/heavy".into(),
            lines: packed(vec![
                line("strike", "slash_swing", 0.62, 0.8),
                SoundLine {
                    after_ms: 100,
                    ..line("strike", "land", 0.75, 0.5)
                },
                SoundLine {
                    half: 768.0,
                    far: 4096.0,
                    ..line("release", "gunshot", 1.0, 1.0)
                },
            ]),
        });
        m.sounds.push(SoundSetEntry {
            key: "test/wall".into(),
            lines: packed(vec![
                SoundLine {
                    kind: Some("slash".into()),
                    ..line("blocked", "shield_wood", 1.1, 0.7)
                },
                SoundLine {
                    kind: Some("blunt".into()),
                    ..line("blocked", "shield_wood", 0.85, 0.9)
                },
                SoundLine {
                    kind: Some("heavy".into()),
                    ..line("blocked", "blunt_hit", 0.6, 0.5)
                },
            ]),
        });
        for (key, set, vary) in [("sword", "test/one", 1.0), ("sword_2", "test/two", 1.12)] {
            m.sounds.push(SoundSetEntry {
                key: set.into(),
                lines: packed(vec![SoundLine {
                    vary: 0.03,
                    by_body: true,
                    ..line("strike", "slash_swing", vary, 0.75)
                }]),
            });
            m.abilities.iter_mut().find(|a| a.key == key).unwrap().sound = Some(set.into());
        }
        for (key, set) in [("overhead", "test/heavy"), ("shield_wall", "test/wall")] {
            m.abilities.iter_mut().find(|a| a.key == key).unwrap().sound = Some(set.into());
        }
        let book = Book::new(Some(&m), Some(&pack));
        // The delay: the strike now, the front's landing six frames (0.1 s) on.
        let mut s = Scene::new(DT);
        s.book = book.clone();
        s.sample(body(2, 1, 300.0, anim::WINDUP, id("overhead")));
        s.sample(body(2, 2, 300.0, anim::SWING, id("overhead")));
        let mut heard = Vec::new();
        for frame in 0..12 {
            s.advance(1.0 / 60.0);
            for h in s.take(Vec3::ZERO) {
                heard.push((frame, h.cue));
            }
        }
        assert_eq!(heard, [(0, Cue::SlashSwing), (6, Cue::Land)]);
        // The reach: at 3,000 units only the gunshot's, at its own gain.
        let gun = book.lines(
            Of::Pack(id("overhead")),
            Beat::Release,
            Maker::Verb(PROJECTILE),
            0,
            DT,
        );
        assert_eq!(gun[0].reach, (768.0, 4096.0));
        let strike = book.lines(
            Of::Pack(id("overhead")),
            Beat::Strike,
            Maker::Verb(MELEE),
            0,
            DT,
        );
        assert_eq!(
            strike[0].reach,
            (crate::sound::REFERENCE, crate::sound::HEARING)
        );
        let listener = Listener {
            pos: Vec3::ZERO,
            yaw: 0.0,
        };
        let far = Some(Vec3::new(3000.0, 0.0, 0.0));
        assert_eq!(
            crate::sound::ears_within(listener, far, strike[0].reach),
            None
        );
        let (left, right) = crate::sound::ears_within(listener, far, gun[0].reach).unwrap();
        let gain = 1.0 / (1.0 + 3000.0 / 768.0);
        assert!((left - gain * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert!((left - right).abs() < 1e-6);
        // The kind: a blow's own kind (its damage, heavy by its flag or a wind-up of 250 ms or
        // more at the zone's rate), and the blocked lines of it.
        let kind = |key: &str| book.kind(Of::Pack(id(key)), DT);
        assert_eq!(kind("sword"), SLASH);
        assert_eq!(kind("thrust"), PIERCE);
        assert_eq!(kind("shield_bash"), BLUNT);
        assert_eq!(kind("sword_3"), SLASH | HEAVY);
        assert_eq!(kind("overhead"), SLASH | HEAVY);
        assert_eq!(kind("hammer"), BLUNT | HEAVY);
        assert_eq!(kind("musket"), BOLT);
        assert_eq!(kind("firebolt"), ELEMENT);
        assert_eq!(kind("shield_wall"), 0);
        let town = test_content::pack(TickRate::TOWN);
        let at_20 = Book::new(Some(&m), Some(&town));
        let tid = |key: &str| Of::Pack(town.find(key).unwrap() as u16 + 1);
        assert_eq!(at_20.kind(tid("sword_3"), 0.05), SLASH | HEAVY);
        assert_eq!(at_20.kind(tid("thrust"), 0.05), PIERCE);
        let wall = Of::Pack(id("shield_wall"));
        let blocked = |kind: u8| -> Vec<(Cue, f32)> {
            book.lines(wall, Beat::Blocked, Maker::Verb(GUARD), kind, DT)
                .iter()
                .map(|l| (l.cue, l.pitch))
                .collect()
        };
        assert_eq!(blocked(SLASH), [(Cue::ShieldWood, 1.1)]);
        assert_eq!(blocked(BLUNT), [(Cue::ShieldWood, 0.85)]);
        assert_eq!(
            blocked(SLASH | HEAVY),
            [(Cue::ShieldWood, 1.1), (Cue::BluntHit, 0.6)]
        );
        assert!(blocked(PIERCE).is_empty(), "no line for a point");
        // The spread by the body: one body's Sword and Backcut a whole tone apart whatever
        // their counts; another body's at a step of its own.
        let dir = std::env::temp_dir().join(format!("gm-reach-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut sound = Sound::new(70, true, Some(dir.join("r.wav")));
        sound.trace_into(&dir.join("r.tsv")).unwrap();
        sound.set_rate(DT);
        sound.know(Some(&m), Some(&pack));
        for (tick, key) in [
            (2, "sword"),
            (12, "sword_2"),
            (22, "sword"),
            (32, "sword_2"),
        ] {
            for who in [2, 3] {
                sound
                    .scene
                    .sample(body(who, tick - 1, 100.0, anim::WINDUP, id(key)));
                sound
                    .scene
                    .sample(body(who, tick, 100.0, anim::SWING, id(key)));
            }
            sound.end_frame(0.016, listener);
        }
        sound.finish().unwrap();
        let trace = std::fs::read_to_string(dir.join("r.tsv")).unwrap();
        let steps: Vec<(u32, f32)> = trace
            .lines()
            .skip(1)
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                (f[10].parse().unwrap(), f[6].parse().unwrap())
            })
            .collect();
        let of = |who: u32| {
            steps
                .iter()
                .filter(|s| s.0 == who)
                .map(|s| s.1)
                .collect::<Vec<_>>()
        };
        let (two, three) = (of(2), of(3));
        assert_eq!(two.len(), 4);
        assert_eq!(
            (two[0], two[1]),
            (two[2], two[3]),
            "the same step every time"
        );
        assert!((two[1] / two[0] - 1.12).abs() < 1e-5, "{two:?}");
        assert_ne!(two[0], three[0], "another body's step");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// SOUND.md 2.1's `most`: of a line that says it, at most that many start in a frame, the
    /// nearest, each with its layer; other cues are not counted against it.
    #[test]
    fn a_line_s_most_keeps_the_nearest() {
        let pack = test_content::pack(TickRate::COMBAT);
        let sword = pack.find("sword").unwrap() + 1;
        let mut m = own_sets();
        m.sounds
            .iter_mut()
            .find(|s| s.key == "test/blade")
            .unwrap()
            .lines = packed(vec![SoundLine {
            most: 2,
            layer: Some(SoundLayer {
                patch: "blip".into(),
                pitch: 1.0,
                gain: 0.5,
            }),
            ..line("strike", "parry", 1.5, 0.6)
        }]);
        let mut s = Scene::new(DT);
        s.book = Book::new(Some(&m), Some(&pack));
        // Four swordsmen strike in one frame at 100 to 400 units, and a hammer at 500.
        for (i, x) in [400.0, 100.0, 300.0, 200.0].into_iter().enumerate() {
            let id = 10 + i as u32;
            s.sample(body(id, 1, x, anim::WINDUP, sword));
            s.sample(body(id, 2, x, anim::SWING, sword));
        }
        let hammer = pack.find("hammer").unwrap() + 1;
        s.sample(body(20, 1, 500.0, anim::WINDUP, hammer));
        s.sample(body(20, 2, 500.0, anim::SWING, hammer));
        let heard = s.take(Vec3::ZERO);
        let at: Vec<(Cue, f32)> = heard
            .iter()
            .map(|h| (h.cue, h.at.map_or(0.0, |p| p.x)))
            .collect();
        assert_eq!(
            at,
            [
                (Cue::Parry, 100.0),
                (Cue::Blip, 100.0),
                (Cue::Parry, 200.0),
                (Cue::Blip, 200.0),
                (Cue::Swing, 500.0)
            ]
        );
    }

    /// The repository's recorded sounds' tables.
    fn bank() -> Table {
        let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
        let bank = crate::sound::samples::load(std::path::Path::new(assets));
        bank.expect("the bank").table.clone()
    }

    /// SOUND.md 2.3: until the bank has come a line plays its patch and its layer; then its
    /// recorded sound alone, at the sample's pitch and gain, and the beat's lines without one
    /// are silent beside it; every other line, and a name the bank has not, plays as before.
    #[test]
    fn a_recorded_sound_takes_its_line_s_place_when_it_has_come() {
        let pack = test_content::pack(TickRate::COMBAT);
        let mut m = own_sets();
        m.samples = vec!["fire_hit".into(), "not_made_yet".into()];
        let set = m.sounds.iter_mut().find(|s| s.key == "test/blade").unwrap();
        let under = || {
            Some(SoundLayer {
                patch: "dash".into(),
                pitch: 1.2,
                gain: 0.3,
            })
        };
        set.lines = packed(vec![
            SoundLine {
                layer: under(),
                sample: Some((0, 1.15, 0.4)),
                vary: 0.05,
                ..line("strike", "parry", 1.5, 0.6)
            },
            line("strike", "crack", 1.0, 0.5),
            SoundLine {
                layer: under(),
                sample: Some((1, 1.0, 1.0)),
                ..line("hit", "chime", 0.75, 0.4)
            },
        ]);
        let mut book = Book::new(Some(&m), Some(&pack));
        let sword = Of::Pack(pack.find("sword").unwrap() as u16 + 1);
        let play = |book: &Book, beat| -> Vec<(Cue, f32, f32, bool, Option<u16>)> {
            let lines = book.lines(sword, beat, Maker::Verb(MELEE), 0, DT);
            let said = |l: &Line| (l.cue, l.pitch, l.gain, l.layer.is_some(), l.recorded);
            lines.iter().map(said).collect()
        };
        let strike = [
            (Cue::Parry, 1.5, 0.6, true, None),
            (Cue::Crack, 1.0, 0.5, false, None),
        ];
        let hit = [(Cue::Chime, 0.75, 0.4, true, None)];
        assert_eq!(play(&book, Beat::Strike), strike);
        assert_eq!(play(&book, Beat::Hit), hit);
        let bank = bank();
        book.record(&bank);
        let fire_hit = bank.find("fire_hit");
        assert!(fire_hit.is_some());
        let recorded = [(Cue::Parry, 1.15, 0.4, false, fire_hit)];
        assert_eq!(play(&book, Beat::Strike), recorded);
        assert_eq!(play(&book, Beat::Hit), hit, "the bank has no such sound");
    }

    /// A blow of a row that names recorded sounds, through the whole of it into a file: the
    /// trace names the takes, no take is twice running, and the same blows without the bank
    /// are their patches.
    #[test]
    fn a_blow_is_heard_by_its_takes() {
        let pack = test_content::pack(TickRate::COMBAT);
        let sword = pack.find("sword").unwrap() as u16 + 1;
        let heard = |with: bool| -> Vec<String> {
            let dir = std::env::temp_dir().join(format!("gm-takes-{}-{with}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let mut s = Sound::new(70, false, Some(dir.join("run.wav")));
            s.trace_into(&dir.join("run.tsv")).unwrap();
            if with {
                let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");
                s.samples_from(assets.into());
            }
            s.scene.book = Book::shipped(Some(&pack));
            let ear = Listener {
                pos: Vec3::new(0.0, 0.0, 24.0),
                yaw: 0.0,
            };
            s.end_frame(0.1, ear);
            for blow in 0..12u32 {
                let at = 10 + blow * 40;
                s.scene.sample(body(4, at, 50.0, anim::IDLE, 0));
                s.scene.sample(body(4, at + 1, 50.0, anim::SWING, sword));
                s.end_frame(0.25, ear);
            }
            s.finish();
            let trace = std::fs::read_to_string(dir.join("run.tsv")).unwrap();
            std::fs::remove_file(dir.join("run.wav")).unwrap();
            std::fs::remove_file(dir.join("run.tsv")).unwrap();
            let of = |l: &str| l.split('\t').nth(5).unwrap().to_string();
            let strikes = trace.lines().skip(1).filter(|l| l.contains("\tstance\t"));
            strikes.map(of).collect()
        };
        let takes = heard(true);
        assert_eq!(takes.len(), 12);
        assert!(
            takes.iter().all(|t| t.starts_with("sword_swing#")),
            "{takes:?}"
        );
        assert!(takes.windows(2).all(|w| w[0] != w[1]), "{takes:?}");
        assert_eq!(heard(false), vec!["slash_swing"; 12]);
    }

    /// A recorded reload is one voice as long as the reload: cut short, it is stopped, and
    /// another body's is not.
    #[test]
    fn a_recorded_reload_cut_short_is_stopped() {
        let pack = test_content::pack(TickRate::COMBAT);
        let musket = pack.find("musket").unwrap() as u16 + 1;
        let mut s = Scene::new(DT);
        s.book = Book::shipped(Some(&pack));
        s.book.record(&bank());
        for (id, x) in [(4, 0.0), (5, 600.0)] {
            s.sample(body(id, 1, x, anim::CAST, musket));
            s.sample(body(id, 2, x, anim::RELOAD, musket));
        }
        let mut reloads = Vec::new();
        for _ in 0..8 {
            s.advance(DT);
            let heard = s.take(Vec3::ZERO);
            reloads.extend(heard.into_iter().filter(|h| h.beat == Beat::Reload as u8));
            assert!(s.stops().is_empty());
        }
        assert_eq!(reloads.len(), 2, "one voice each: {reloads:?}");
        assert!(reloads.iter().all(|h| h.recorded.is_some() && h.voice != 0));
        s.sample(body(4, 30, 0.0, anim::STAGGER, 0));
        s.take(Vec3::ZERO);
        let stopped: Vec<u32> = s.stops().iter().map(|(v, _)| *v).collect();
        let own = reloads.iter().find(|h| h.key == 4).unwrap().voice;
        assert_eq!(stopped, [own]);
    }
}
