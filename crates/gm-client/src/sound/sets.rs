//! The sound sets as the client hears them (SOUND.md 2.1, FEEL.md 4): the manifest's sets,
//! resolved for the zone's pack (by its abilities' keys) and the own kit (by its slots), and
//! for each beat the line of the ability a body is acting: its row's own set, else the set of
//! the verb that makes the beat (`verb/<verb>`, today's sound). A client without a manifest
//! knows no set and hears no ability's beat (CONTENT.md 1.4).

use gm_core::build::{ContentPack, Kit, script_duration};
use gm_core::vocab::Verb;
use gm_model::manifest::Manifest;
use gm_model::sound::{BEATS, Beat, Cue, RATE, VERBS, samples, verb_index};

/// The verbs, as `gm_model::sound::VERBS` counts them.
pub const MELEE: u8 = 0;
pub const PROJECTILE: u8 = 1;
pub const AREA: u8 = 2;
pub const MOVE: u8 = 4;
pub const GUARD: u8 = 5;

/// A line as the client plays it: its pitch is the step to play (a charge's worked out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub cue: Cue,
    pub pitch: f32,
    charge: bool,
    pub vary: f32,
    pub gain: f32,
    pub most: u8,
    /// The second patch: its patch, pitch and gain.
    pub layer: Option<(Cue, f32, f32)>,
    /// Which set's which beat it is: what `most` counts by (never 0).
    pub group: u16,
}

/// What the client knows of an ability of the zone's pack: its row's own set, the verb of
/// its first step, the ticks its script runs when it is a cast (0 for a blow).
#[derive(Clone, Copy, Debug)]
struct Known {
    set: Option<u16>,
    verb: u8,
    cast: u32,
}

/// Whose a beat is: an ability of the zone's pack (`acting`: its id, from 1), a slot of the
/// own kit, or nobody known (the wire names no ability with a dash or a parry).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Pack(u16),
    Kit(u8),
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
    /// Every set's lines, by beat.
    sets: Vec<[Option<Line>; BEATS]>,
    /// The set of each verb (`verb/<verb>`).
    verbs: [Option<u16>; VERBS.len()],
    /// The zone's pack, by `acting - 1`.
    pack: Vec<Known>,
    /// The own kit's slots: the pack's id of each.
    kit: Vec<u16>,
    /// The own kit's guard (its parry's slot).
    guard: Option<u8>,
}

impl Book {
    /// The manifest's sets, resolved for the zone's pack when there is one. Lines that name a
    /// beat or a patch this client does not know are left out: it plays what it knows.
    pub fn new(manifest: Option<&Manifest>, pack: Option<&ContentPack>) -> Book {
        let mut book = Book::default();
        let Some(m) = manifest else {
            return book;
        };
        for (i, set) in m.sounds.iter().enumerate() {
            let mut lines = [None; BEATS];
            for l in &set.lines {
                let (Some(beat), Some(cue)) = (Beat::named(&l.beat), Cue::named(&l.patch)) else {
                    continue;
                };
                if cue.is_loop() {
                    continue;
                }
                let layer = l.layer.as_ref().and_then(|y| {
                    Cue::named(&y.patch)
                        .filter(|c| !c.is_loop())
                        .map(|c| (c, y.pitch, y.gain))
                });
                lines[beat as usize] = Some(Line {
                    cue,
                    pitch: l.pitch,
                    charge: l.charge,
                    vary: l.vary,
                    gain: l.gain,
                    most: l.most,
                    layer,
                    group: (i * BEATS + beat as usize + 1).min(u16::MAX as usize) as u16,
                });
            }
            book.sets.push(lines);
        }
        let index = |key: &str| m.sounds.iter().position(|s| s.key == key).map(|i| i as u16);
        for (v, name) in VERBS.iter().enumerate() {
            book.verbs[v] = index(&format!("verb/{name}"));
        }
        if let Some(pack) = pack {
            book.pack = pack
                .abilities
                .iter()
                .map(|d| {
                    let first = d.ability.steps.first().map(|s| &s.verb);
                    Known {
                        set: m
                            .ability(&d.key)
                            .and_then(|a| a.sound.as_deref())
                            .and_then(index),
                        verb: first.map_or(PROJECTILE, |v| verb_index(v) as u8),
                        cast: match first {
                            Some(Verb::MeleeArc(_)) => 0,
                            _ => script_duration(&d.ability),
                        },
                    }
                })
                .collect();
        }
        book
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
            Of::Unknown => return None,
        };
        self.pack.get((id as usize).checked_sub(1)?)
    }

    /// The verb of an ability's first step, when the client knows the ability.
    pub fn verb(&self, of: Of) -> Option<u8> {
        self.known(of).map(|k| k.verb)
    }

    /// The line `beat` plays for `of`, from its row's set, else from the set of the verb
    /// that makes it; a charge's pitch is the patch's length over the cast's (`dt` a tick's
    /// seconds), 1 for what is no cast.
    pub fn line(&self, of: Of, beat: Beat, maker: Maker, dt: f32) -> Option<Line> {
        let known = self.known(of);
        let set = match known.and_then(|k| k.set) {
            Some(set) => set,
            None => {
                let verb = match maker {
                    Maker::Verb(v) => v,
                    Maker::First(otherwise) => known.map_or(otherwise, |k| k.verb),
                };
                (*self.verbs.get(verb as usize)?)?
            }
        };
        let mut line = (*self.sets.get(set as usize)?.get(beat as usize)?)?;
        if line.charge {
            let cast = known.map_or(0, |k| k.cast) as f32 * dt;
            line.pitch = if cast > 0.0 {
                samples(&line.cue.patch()) as f32 / RATE as f32 / cast
            } else {
                1.0
            };
        }
        Some(line)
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
