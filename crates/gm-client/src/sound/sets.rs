//! The sound sets as the client hears them (SOUND.md 2.1, FEEL.md 4): the manifest's sets,
//! resolved for the zone's pack (by its abilities' keys) and the own kit (by its slots), and
//! for each beat the line of the ability a body is acting: its row's own set, else the set of
//! the verb that makes the beat (`verb/<verb>`, today's sound). A client without a manifest
//! knows no set and hears no ability's beat (CONTENT.md 1.4).

use gm_core::build::{ContentPack, Kit, script_duration};
use gm_core::vocab::{Guard, Trigger, Verb};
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
    /// The beats that stop it, a bit each (`1 << Beat as u32`; 0: it runs out).
    pub stop: u32,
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
    /// Its first step is a bolt that bursts into an area where it meets something.
    bursts: bool,
    /// Its first step is a parry (the guard whose stance is `PARRY`).
    parry: bool,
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
                let stop = l
                    .stop
                    .iter()
                    .filter_map(|b| Beat::named(b))
                    .fold(0, |m, b| m | 1 << b as u32);
                lines[beat as usize] = Some(Line {
                    cue,
                    pitch: l.pitch,
                    charge: l.charge,
                    vary: l.vary,
                    gain: l.gain,
                    most: l.most,
                    layer,
                    stop,
                    group: (i * BEATS + beat as usize + 1).min(u16::MAX as usize) as u16,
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
                        bursts: matches!(first, Some(Verb::Projectile(p))
                            if p.on_hit.iter().any(|t| matches!(t, Trigger::Area(_)))),
                        parry: matches!(first, Some(Verb::Guard(Guard::Parry(_)))),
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
        let mut parries = self.pack.iter().enumerate().filter(|(_, k)| k.parry);
        match (parries.next(), parries.next()) {
            (Some((i, _)), None) => Of::Pack(i as u16 + 1),
            _ => Of::Unknown,
        }
    }

    /// Whether an ability's hits are an area's (its first step an area, or a bolt that
    /// bursts into one): the bodies it catches are heard as its `caught`.
    pub fn catches(&self, of: Of) -> bool {
        self.known(of).is_some_and(|k| k.verb == AREA || k.bursts)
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

    /// The line `beat` plays for `of`, from its row's set, else from the set of the verb
    /// that makes it; a charge's pitch is the patch's length over the cast's (`dt` a tick's
    /// seconds), 1 for what is no cast.
    pub fn line(&self, of: Of, beat: Beat, maker: Maker, dt: f32) -> Option<Line> {
        let known = self.known(of);
        if let Of::Status(i) = of {
            let set = (*self.statuses.get(i as usize)?)?;
            return *self.sets.get(set as usize)?.get(beat as usize)?;
        }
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

#[cfg(test)]
mod tests {
    use glam::Vec3;
    use gm_core::sim::{Action, anim, test_content};
    use gm_core::tick::TickRate;
    use gm_model::manifest::{SoundLayer, SoundLine, SoundSetEntry};

    use super::*;
    use crate::sound::cues::{Heard, Kind, OwnNow, Sample, Scene};
    use crate::sound::{Listener, Sound};

    const DT: f32 = 1.0 / 64.0;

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
            lines: vec![line("strike", "parry", 1.5, 0.6)],
        });
        m.sounds.push(SoundSetEntry {
            key: "test/bolt".into(),
            lines: vec![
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
            ],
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
        let ticks = script_duration(&pack.abilities[id("firebolt") as usize - 1].ability);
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
                lines: vec![
                    line("impact", patch, 1.0, 1.0),
                    line("impact_body", patch, 1.0, 1.0),
                ],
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
            ink: [1.0, 1.0, 1.0, 1.0],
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
            lines: vec![SoundLine {
                charge: true,
                ..line("cast", "cast", 1.0, 1.0)
            }],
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
            .stop = vec!["release".into(), "cut".into()];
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
            lines: vec![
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
            ],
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

    /// SOUND.md 3 (AP6a): another body's cast is cut when its stance leaves the cast before
    /// it could have let it go (its first sample's tick and its cast's ticks, a far band's
    /// interval of slack): its `cut` plays and its charge stops. A cast that ran its course,
    /// or left it within the slack, is no cut.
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
        assert_eq!(cues(s.take(Vec3::ZERO)), [Cue::Blip, Cue::Stagger]);
        assert_eq!(s.stops(), [(charge[0].voice, Cue::Cast)]);
        // Its course run (the stance leaves the cast on its release tick), or left within
        // the slack of a late first sample: no cut.
        for end in [2 + ticks, 2 + ticks - 6] {
            s.sample(body(4, 100, 0.0, anim::IDLE, 0));
            s.sample(body(4, 102, 0.0, anim::CAST, firebolt));
            s.take(Vec3::ZERO);
            s.sample(body(4, 100 + end, 0.0, anim::IDLE, 0));
            assert!(s.take(Vec3::ZERO).is_empty(), "left at {end}");
            s.stops();
        }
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
            lines,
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
        use crate::sound::cues::{OwnCast, Rule, Struck};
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
            .lines[0] = SoundLine {
            layer: Some(SoundLayer {
                patch: "blip".into(),
                pitch: 1.0,
                gain: 0.5,
            }),
            ..line("strike", "parry", 1.5, 0.6)
        };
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
            .lines[0] = SoundLine {
            most: 2,
            layer: Some(SoundLayer {
                patch: "blip".into(),
                pitch: 1.0,
                gain: 0.5,
            }),
            ..line("strike", "parry", 1.5, 0.6)
        };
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
}
