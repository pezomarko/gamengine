//! A scripted fight heard through the whole sound (AP5's proof, FEEL.md 9): samples of
//! bodies, bolts and areas as the wire carries them, the own body's actions and the zone's
//! words, fed frame by frame at a fixed clock into `Sound` as the online frame feeds it, the
//! mixer rendered into a WAV by the dump. The same input on two builds is the same file to
//! the byte when they hear the same thing, so the file's hash says whether a change to the
//! sound changed what is heard. Every rule of SOUND.md 3 is in it, each ability's beat by its
//! verbs' sets (no row of the content names a set of its own).

use std::collections::{BTreeMap, VecDeque};

use glam::Vec3;
use gm_core::sim::{Action, anim};
use gm_net::client::Track;
use gm_net::quant;
use gm_net::snapshot::{EntityState, SpawnInfo, flags};

use gm_core::sim::test_content;
use gm_core::tick::TickRate;

use super::cues::{Blow, OwnNow, Struck};
use super::synth::Cue;
use super::{Listener, Sound};

/// The zone's rate, the frame rate, how far the render tick is behind the clock, how long.
const HZ: f32 = 64.0;
const FPS: f32 = 60.0;
const DELAY: f32 = 8.0;
const FRAMES: u64 = 600;

/// The pack's id of an ability of the test pack: what `acting` says.
fn id(key: &str) -> u16 {
    test_content::pack(TickRate::COMBAT)
        .find(key)
        .expect("in the test pack")
        + 1
}

/// A body's record at a place, in a stance, acting an ability.
fn body(id: u32, pos: Vec3, stance: u8, acting: u16, on_ground: bool) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Player {
            frame: 1,
            team: 2,
            aspects: 1,
        },
        pos: quant::quantize_pos3(pos.to_array()),
        yaw: quant::yaw_to_wire(180.0),
        pitch: quant::pitch_to_wire(0.0),
        vel: None,
        anim: stance,
        acting: if anim::acts(stance) { acting } else { 0 },
        health: Some(100),
        flags: flags::ALIVE | if on_ground { flags::ON_GROUND } else { 0 },
        status: 0,
    }
}

/// A bolt's record: where it is, flying along `dir`.
fn bolt(id: u32, owner: u32, shot: u32, pos: Vec3, dir: Vec3) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Projectile {
            owner,
            def: 1,
            input_tick: shot,
            ability: 0,
        },
        pos: quant::quantize_pos3(pos.to_array()),
        yaw: quant::yaw_to_wire(dir.y.atan2(dir.x).to_degrees()),
        pitch: quant::pitch_to_wire(0.0),
        vel: None,
        anim: 0,
        acting: 0,
        health: None,
        flags: 0,
        status: 0,
    }
}

fn area(id: u32, owner: u32, def: u32, pos: Vec3, harmful: bool) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Area {
            owner,
            def,
            radius: 96,
            harmful,
            ability: 0,
        },
        pos: quant::quantize_pos3(pos.to_array()),
        yaw: 0,
        pitch: quant::pitch_to_wire(0.0),
        vel: None,
        anim: 0,
        acting: 0,
        health: None,
        flags: 0,
        status: 0,
    }
}

/// The tracks of the fight: every sample of every entity, by tick, and the removals.
fn tracks() -> BTreeMap<u32, Track> {
    let (sword, firebolt, fireball) = (id("sword"), id("firebolt"), id("fireball"));
    let mut t: BTreeMap<u32, Track> = BTreeMap::new();
    let mut put = |tick: u32, e: EntityState| {
        let track = t.entry(e.id).or_insert_with(|| Track {
            samples: VecDeque::new(),
            seen: tick,
            removed_at: None,
        });
        track.samples.push_back((tick, e));
        track.seen = tick;
    };
    // The swordsman: walks, a blow, a blow too short to be sampled, a stagger, a dash, a
    // jump that lands, and his death.
    let mut at = Vec3::new(300.0, -100.0, 24.0);
    for k in 0..=420u32 {
        let (stance, ground) = match k {
            20..=79 => (anim::RUN, true),
            80..=89 => (anim::WINDUP, true),
            90..=93 => (anim::SWING, true),
            94..=113 => (anim::RECOVER, true),
            140..=149 => (anim::WINDUP, true),
            150..=159 => (anim::RECOVER, true),
            200..=219 => (anim::STAGGER, true),
            230..=239 => (anim::DASH, true),
            260..=279 => (anim::AIR, false),
            400.. => (anim::DEAD, true),
            _ => (anim::IDLE, true),
        };
        if stance == anim::RUN {
            at.y += 300.0 / HZ;
        }
        let mut here = at;
        if stance == anim::AIR {
            let up = (k - 260) as f32;
            here.z += (up * (20.0 - up)).max(0.0) * 0.6;
        }
        put(k, body(2, here, stance, sword, ground));
    }
    // The caster: a Firebolt and a Fireball cast, a parry that met a blow, one that ran out.
    for k in 0..=420u32 {
        let (stance, acting) = match k {
            40..=52 => (anim::CAST, firebolt),
            90..=115 => (anim::CAST, fireball),
            300..=302 => (anim::PARRY, 0),
            340..=399 => (anim::PARRY, 0),
            _ => (anim::IDLE, 0),
        };
        put(
            k,
            body(3, Vec3::new(200.0, 200.0, 24.0), stance, acting, true),
        );
    }
    // The body the blows land on: it staggers once.
    for k in 0..=420u32 {
        let stance = if (100..=130).contains(&k) {
            anim::STAGGER
        } else {
            anim::IDLE
        };
        put(k, body(4, Vec3::new(500.0, 0.0, 24.0), stance, 0, true));
    }
    // The Firebolt: from the caster to the body it strikes, gone beside it.
    let from = Vec3::new(200.0, 200.0, 40.0);
    let to = Vec3::new(500.0, 0.0, 40.0);
    let dir = (to - from).normalize();
    for k in 53..=70u32 {
        let flown = 30.0 + (k - 53) as f32 * 20.0;
        put(
            k,
            bolt(
                40,
                3,
                0,
                from + dir * flown.min((to - from).length() - 20.0),
                dir,
            ),
        );
    }
    let mut gone = vec![(40, 71)];
    // The Fireball: along +x into a wall at x = 900, and its burst there.
    for k in 116..=150u32 {
        let x = 230.0 + (k - 116) as f32 * 19.0;
        put(
            k,
            bolt(41, 3, 0, Vec3::new(x.min(890.0), 200.0, 40.0), Vec3::X),
        );
    }
    gone.push((41, 151));
    put(151, area(50, 3, 0, Vec3::new(900.0, 200.0, 0.0), true));
    gone.push((50, 190));
    // A helpful area, and a stranger's harmful one: silent.
    put(160, area(51, 3, 2, Vec3::new(200.0, 200.0, 0.0), false));
    put(165, area(52, 99, 2, Vec3::new(600.0, 600.0, 0.0), true));
    // A bolt from nobody in sight: silent as it comes and as it goes.
    for k in 170..=180u32 {
        put(k, bolt(42, 99, 0, Vec3::new(1500.0, 0.0, 40.0), -Vec3::X));
    }
    gone.push((42, 181));
    // The own body's shots, as the zone sends them: one the prediction made (silent), one
    // it did not (heard at the listener).
    for k in 240..=250u32 {
        let x = 300.0 + (k - 240) as f32 * 20.0;
        put(k, bolt(44, 1, 700, Vec3::new(x, 0.0, 40.0), Vec3::X));
        put(k, bolt(45, 1, 705, Vec3::new(x, 40.0, 40.0), Vec3::X));
    }
    // The own area, as the zone sends it after the own body cast it.
    put(262, area(53, 1, 2, Vec3::new(150.0, 0.0, 0.0), true));
    for (id, at) in gone {
        t.get_mut(&id).expect("a track").removed_at = Some(at);
    }
    t
}

/// The fight heard: the WAV's bytes and the trace's lines. `sets`: the sound sets the client
/// knows (the bundle's, for the test pack and its kit, as `App::on_content` and `App::hear`
/// give them).
pub(crate) fn fight(sets: impl FnOnce(&mut Sound)) -> (Vec<u8>, String) {
    fight_with(sets, false)
}

/// The ids of what a Sorceress beside the fight is and makes (`her_tracks`): she, the body
/// her Flame Burst catches, her Firebolt, her cone's area.
const HERS: [u32; 4] = [7, 8, 47, 57];

/// A Sorceress beside the fight whose rows name sets of their own (review RA3, the
/// architect's answer 6): a Firebolt into the fight's struck body, a Flame Burst catching a
/// body of hers, far from the fight's bodies.
fn her_tracks(t: &mut BTreeMap<u32, Track>) {
    let (firebolt, flame) = (id("firebolt"), id("flame_burst"));
    let mut put = |tick: u32, e: EntityState| {
        let track = t.entry(e.id).or_insert_with(|| Track {
            samples: VecDeque::new(),
            seen: tick,
            removed_at: None,
        });
        track.samples.push_back((tick, e));
        track.seen = tick;
    };
    let her = Vec3::new(-300.0, 500.0, 24.0);
    for k in 0..=420u32 {
        let (stance, acting) = match k {
            30..=42 => (anim::CAST, firebolt),
            260..=272 => (anim::CAST, flame),
            _ => (anim::IDLE, 0),
        };
        put(k, body(7, her, stance, acting, true));
        put(
            k,
            body(8, Vec3::new(-300.0, 700.0, 24.0), anim::IDLE, 0, true),
        );
    }
    // Her Firebolt to the fight's struck body, gone beside it.
    let to = Vec3::new(500.0, 0.0, 40.0);
    let from = her + Vec3::Z * 16.0;
    let dir = (to - from).normalize();
    for k in 43..=60u32 {
        let flown = 30.0 + (k - 43) as f32 * 52.0;
        put(
            k,
            bolt(
                47,
                7,
                0,
                from + dir * flown.min((to - from).length() - 20.0),
                dir,
            ),
        );
    }
    put(273, area(57, 7, 0, Vec3::new(-300.0, 680.0, 0.0), true));
    t.get_mut(&47).expect("her bolt").removed_at = Some(61);
    t.get_mut(&57).expect("her area").removed_at = Some(300);
}

/// The fight heard, with `beside`: and a Sorceress beside it (`her_tracks`), with the zone's
/// words of her: her Firebolt's hit and her Burn's pulses on the fight's struck body (her sets
/// play nothing for them), one of them two ticks before the sword's hit on it there (review
/// RA3, M1), and her cone's catch.
fn fight_with(sets: impl FnOnce(&mut Sound), beside: bool) -> (Vec<u8>, String) {
    // (A folder of each run's own: the tests run at once in one process.)
    static RUNS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gm-fight-{}-{run}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (wav, trace) = (dir.join("fight.wav"), dir.join("fight.tsv"));
    let mut sound = Sound::new(70, true, Some(wav.clone()));
    sound.trace_into(&trace).unwrap();
    sound.set_rate(1.0 / HZ);
    sets(&mut sound);
    let mut tracks = tracks();
    if beside {
        her_tracks(&mut tracks);
    }
    let wall = |from: Vec3, to: Vec3| from.x < 900.0 && to.x >= 900.0;
    let listener = Listener {
        pos: Vec3::new(0.0, 0.0, 46.0),
        yaw: 0.0,
    };
    let frame_dt = 1.0 / FPS;
    let fire = |ability: u8| Action::Fire {
        ability,
        step: 0,
        turn: (0.0, 0.0),
        kick: (0.0, 0.0),
        cone_deg: 0.0,
        headshot: 1.0,
        target: 0,
    };
    let mut strike_at = None;
    for frame in 0..FRAMES {
        let now = frame as f32 * frame_dt;
        sound.frame_begins(frame, now as f64);
        // The predicted tick of the own body, and the whole render tick of the others.
        let tick = (now * HZ) as u32 + 10;
        let t = (now * HZ - DELAY).floor() as u32;
        match frame {
            5 => sound.play(Cue::Click),
            6 => sound.play(Cue::Blip),
            7 => sound.play(Cue::Chime),
            _ => {}
        }
        // `App::own_bolts`: an own bolt's drawn flight ends beside a body, then on a wall
        // (the shot of frame 150, client tick 700).
        match frame {
            175 => sound.landed((Vec3::new(480.0, 0.0, 32.0), 700)),
            200 => sound.landed((Vec3::new(2000.0, 0.0, 32.0), 700)),
            _ => {}
        }
        // `App::told`: the zone's words, due.
        match frame {
            400 => sound.struck(Struck::Body {
                id: 4,
                by: 2,
                at: Vec3::new(500.0, 0.0, 32.0),
                tick: 300,
                blow: Blow::HIT,
            }),
            402 => sound.struck(Struck::Body {
                id: 4,
                by: 2,
                at: Vec3::new(500.0, 0.0, 32.0),
                tick: 302,
                blow: Blow::HIT,
            }),
            430 => sound.struck(Struck::Own {
                tick: 330,
                by: 2,
                blow: Blow::HIT,
            }),
            440 => sound.struck(Struck::Parried),
            _ => {}
        }
        // Her words, as the zone tells them, shown when they are due.
        if beside {
            let on_four = |tick: u32| Struck::Body {
                id: 4,
                by: 7,
                at: Vec3::new(500.0, 0.0, 32.0),
                tick,
                blow: Blow::HIT,
            };
            match frame {
                70 => sound.struck(on_four(59)),
                262 => sound.struck(Struck::Body {
                    id: 8,
                    by: 7,
                    at: Vec3::new(-300.0, 700.0, 32.0),
                    tick: 272,
                    blow: Blow::HIT,
                }),
                398 => sound.struck(on_four(298)),
                460 => sound.struck(on_four(362)),
                _ => {}
            }
        }
        // `App::hear`.
        // (The newest snapshot's tick: the render delay on.)
        sound.feed(&tracks, (t, t + DELAY as u32), &wall);
        let mut actions: Vec<(u32, Action)> = Vec::new();
        let mut anims: Vec<(u32, u8)> = Vec::new();
        match frame {
            100 => {
                strike_at = Some(tick + 10);
                actions.push((
                    tick,
                    Action::Swing {
                        ability: 0,
                        step: 0,
                        active_from: tick + 10,
                        active_until: tick + 14,
                    },
                ));
            }
            150 => actions.push((700, fire(1))),
            210 => actions.push((
                tick,
                Action::Area {
                    ability: 2,
                    step: 0,
                    target: 0,
                },
            )),
            260 => anims.push((tick, anim::STAGGER)),
            500 => anims.push((tick, anim::DEAD)),
            _ => {}
        }
        let airborne = (300..320).contains(&frame);
        let me = OwnNow {
            id: 1,
            pos: Vec3::new(
                0.0,
                0.0,
                24.0 + if airborne {
                    (frame - 300) as f32 * 3.0
                } else {
                    0.0
                },
            ),
            on_ground: !airborne,
            travel: if (30..90).contains(&frame) { 5.0 } else { 0.0 },
            health: 100,
            alive: frame < 500,
        };
        sound.own(now, me, &anims, &actions);
        let script = strike_at.filter(|s| tick <= s + 3).map(|_| 0);
        sound.predicted(tick, script);
        sound.end_frame(frame_dt, listener);
    }
    sound.finish().unwrap();
    let out = (
        std::fs::read(&wav).unwrap(),
        std::fs::read_to_string(&trace).unwrap(),
    );
    let _ = std::fs::remove_dir_all(&dir);
    out
}

/// FNV-1a over a file's bytes.
fn hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// The fight's WAV and trace, kept where `GM_FIGHT_OUT` says (by hand, to look at them).
fn keep(wav: &[u8], trace: &str) {
    if let Ok(dir) = std::env::var("GM_FIGHT_OUT") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("fight.wav"), wav).unwrap();
        std::fs::write(dir.join("fight.trace.tsv"), trace).unwrap();
    }
}

/// The sets a client with the committed bundle knows, for the test pack and its kit, with
/// no row naming a set of its own: every ability by the verbs' sets (since AP6a the first
/// kit's rows name theirs; the fight is the proof that a row without one sounds as before).
fn shipped(sound: &mut Sound) {
    let pack = test_content::pack(TickRate::COMBAT);
    let unnamed = super::sets::Book::unnamed();
    sound.scene.book = super::sets::Book::new(Some(&unnamed), Some(&pack));
    sound.kit(&test_content::phase2_sheet(TickRate::COMBAT).kit);
}

/// Review RA3, the architect's answer 6: every row without a set sounds as before beside rows
/// with sets. The fight heard by the verbs' sets alone (every row stripped, as its pin is
/// heard) against the same fight with the bundle's sets, a Sorceress beside it (her rows name
/// theirs; every other row stripped) whose words fall on the fight's struck body, one two ticks
/// before the sword's hit on it, and whose cone catches a body: the voices of the fight's rows
/// without a set start on the same frames, by the same rules, as the same patches at the same
/// gains. (Not their pitch: a spread cue's step is by how many cues started before it.) The
/// fight's caster acts her rows (her Firebolt, her Fireball, her Parry) and is left out.
#[test]
fn every_row_without_a_set_sounds_as_before_beside_rows_with_sets() {
    let her_rows = [
        "firebolt",
        "flame_burst",
        "parry",
        "haste",
        "fireball",
        "seal_of_silence",
        "fire_blow",
        "staff",
        "kick",
    ];
    let with_hers = |sound: &mut Sound| {
        let pack = test_content::pack(TickRate::COMBAT);
        let mut m = super::sets::Book::unnamed();
        for a in &mut m.abilities {
            if her_rows.contains(&a.key.as_str()) {
                a.sound = Some(a.key.clone());
            }
        }
        sound.scene.book = super::sets::Book::new(Some(&m), Some(&pack));
        sound.kit(&test_content::phase2_sheet(TickRate::COMBAT).kit);
    };
    let (_, base) = fight(shipped);
    let (_, beside) = fight_with(with_hers, true);
    // The fight's caster and her things (bolts 40, 41; areas 50, 51), and the Sorceress's.
    let left_out = [3, 40, 41, 50, 51]
        .iter()
        .chain(&HERS)
        .copied()
        .collect::<Vec<u32>>();
    let theirs = |trace: &str| -> Vec<(String, String, String, String, String)> {
        trace
            .lines()
            .skip(1)
            .map(|l| l.split('\t').map(str::to_string).collect::<Vec<_>>())
            .filter(|f| f[4] != "stop" && !left_out.iter().any(|id| f[10] == id.to_string()))
            .map(|f| {
                (
                    f[0].clone(),
                    f[4].clone(),
                    f[5].clone(),
                    f[7].clone(),
                    f[8].clone(),
                )
            })
            .collect()
    };
    let (a, b) = (theirs(&base), theirs(&beside));
    assert!(a.len() > 20, "{} voices of rows without a set", a.len());
    assert_eq!(
        a, b,
        "the fight's rows without a set, alone and beside hers"
    );
    assert!(
        beside.lines().any(|l| l.contains("fire_release")),
        "her rows were heard"
    );
}

/// FEEL.md 9 (AP5): the fight sounds as it did on 72e8c9b1, before the sound sets, to the
/// byte: every patch, pitch, gain and onset, 39 voices. Whoever changes what is heard
/// changes the hash here on purpose, and says why. (AP7a: the native mixer holds its patches
/// in 16 bits, SOUND.md 2. The file was 0xf1bccacd0551a88c; 51,295 of its 441,000 samples
/// moved, each by one step of its own 16 bits, 77.3 dB under the fight's RMS; the trace is
/// the same, voice for voice.)
/// Review RA3's edge of RA1's M3: the gate's "bolts and areas heard let go" (`let_go` in the
/// report) is a bolt or an area made or let go, by the rules that make them: a dash's
/// `release` is in `b_release`, not in it. Another body dashes; then a bolt of its flies.
#[test]
fn a_dash_is_no_bolt_let_go() {
    let heard = |bolt_too: bool| {
        static RUNS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let run = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("gm-let-go-{}-{run}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // (Dumped, never played: no device is opened.)
        let mut sound = Sound::new(70, true, Some(dir.join("let-go.wav")));
        sound.set_rate(1.0 / HZ);
        shipped(&mut sound);
        let mut t: BTreeMap<u32, Track> = BTreeMap::new();
        let mut put = |tick: u32, e: EntityState| {
            let track = t.entry(e.id).or_insert_with(|| Track {
                samples: VecDeque::new(),
                seen: tick,
                removed_at: None,
            });
            track.samples.push_back((tick, e));
            track.seen = tick;
        };
        for k in 0..=60u32 {
            let stance = if (20..26).contains(&k) {
                anim::DASH
            } else {
                anim::IDLE
            };
            put(k, body(3, Vec3::new(200.0, 0.0, 24.0), stance, 0, true));
            if bolt_too && k >= 40 {
                let at = Vec3::new(240.0 + 20.0 * (k - 40) as f32, 0.0, 40.0);
                put(k, bolt(40, 3, 0, at, Vec3::X));
            }
        }
        let listener = Listener {
            pos: Vec3::new(0.0, 0.0, 46.0),
            yaw: 0.0,
        };
        let world = |_: Vec3, _: Vec3| false;
        for frame in 0..80u64 {
            let now = frame as f32 / FPS;
            sound.frame_begins(frame, now as f64);
            let tick = (now * HZ) as u32;
            sound.feed(&t, (tick, tick), &world);
            sound.end_frame(1.0 / FPS, listener);
        }
        let report = sound.report();
        sound.finish().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let field = |name: &str| -> u32 {
            report
                .split(' ')
                .find_map(|f| f.strip_prefix(name)?.strip_prefix('=')?.parse().ok())
                .unwrap_or_else(|| panic!("{name} in {report}"))
        };
        (field("b_release"), field("let_go"))
    };
    assert_eq!(
        heard(false),
        (1, 0),
        "a dash alone: a release, nothing let go"
    );
    let (released, let_go) = heard(true);
    assert!(
        released == 2 && let_go == 1,
        "a dash and a bolt: {released} released, {let_go} let go"
    );
}

#[test]
fn the_scripted_fight_sounds_as_it_did() {
    let (wav, trace) = fight(shipped);
    keep(&wav, &trace);
    let voices = trace.lines().count() - 1;
    println!(
        "fight: {} bytes, {voices} voices, hash 0x{:016x}",
        wav.len(),
        hash(&wav)
    );
    for line in trace.lines().skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        println!("  {} {} {} {}", f[0], f[4], f[5], f[6]);
    }
    assert_eq!((wav.len(), voices), (882_044, 39));
    // (Pinned again 2026-12-25, review T5 and the architect's answer 5 to it: an area is
    // heard as it comes, on the frame its ring is drawn, the render delay sooner; the fight's
    // two areas start 8 frames sooner, every voice by the same rule, patch and gains, the
    // spread ones a step apart by their new order. It was 0xc68e_8ce7_6d04_594f. Again for
    // T5's ceiling, the architect's answer 2: a death and the own hurt at 0.7, a dump at the
    // master's `FULL`, 0.9; it was 0xf33e_d96f_e611_84f4. Again, the ceiling held on the
    // gate's own fight too: today's `cast` at 0.8 and `burst` at 0.7, the master 0.8; it was
    // 0x6467_2730_6d90_94ff.)
    assert_eq!(
        hash(&wav),
        0xf104_96db_f151_d9b4,
        "the fight sounds otherwise"
    );
}
