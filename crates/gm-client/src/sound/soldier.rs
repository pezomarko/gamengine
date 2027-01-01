//! The blow heard (AP6b's proof, FEEL.md 9): a scripted scene of the Soldier's kit through
//! the whole sound, as `kit.rs` is of the Sorceress's: another Soldier's chain on a dummy
//! (the Sword, the Backcut on its recovery, the Downcut and its heave), the Shield Bash,
//! Mighty Strike with its heave and its front meeting the floor, its knockdown's fall and
//! getting up, Break Armor and its marks, Illusion Slash's whistle and its wave through the
//! dummy, the Fists and the Hook pressed in their recovery; a musketeer's shot and his
//! reload; a Shield Wall raised, a blade and a heavy blow blocked on it, the guard broken; the
//! own Soldier's Sword, his Shield Wall raised and a blow blocked on it. Every beat by the
//! bundle's own sets (his rows name them); its WAV is pinned by its hash.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec3;
use gm_core::build::{Build, Sheet};
use gm_core::sim::{Action, anim, test_content};
use gm_core::tick::TickRate;
use gm_core::vocab::Status;
use gm_net::client::Track;
use gm_net::quant;
use gm_net::snapshot::{EntityState, SpawnInfo, flags};

use super::cues::{Blow, OwnNow, Struck};
use super::{Listener, Sound};

const HZ: f32 = 64.0;
const FPS: f32 = 60.0;
const DELAY: f32 = 8.0;
const FRAMES: u64 = 700;

fn id(key: &str) -> u16 {
    test_content::pack(TickRate::COMBAT)
        .find(key)
        .expect("in the test pack")
        + 1
}

fn body(id: u32, pos: Vec3, stance: u8, acting: u16, status: u32) -> EntityState {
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
        flags: flags::ALIVE | flags::ON_GROUND,
        status,
    }
}

fn bolt(id: u32, owner: u32, pos: Vec3, dir: Vec3) -> EntityState {
    EntityState {
        id,
        spawn: SpawnInfo::Projectile {
            owner,
            def: 0,
            input_tick: 0,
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

/// The Soldier who strikes the dummy, the dummy, the Shield Wall's bearer, the musketeer.
const SOLDIER: u32 = 3;
const DUMMY: u32 = 4;
const BEARER: u32 = 5;
const GUNNER: u32 = 6;
const AT: Vec3 = Vec3::new(140.0, 90.0, 24.0);
const DUMMY_AT: Vec3 = Vec3::new(200.0, 90.0, 24.0);
const BEARER_AT: Vec3 = Vec3::new(200.0, -60.0, 24.0);
/// (Within his reload's reach, 400 units; his shot is heard to 4,096.)
const GUNNER_AT: Vec3 = Vec3::new(-180.0, 180.0, 24.0);

/// The Soldier's blows, in order: its row, its wind-up's first tick, its swing's first tick,
/// its recovery's last tick; the zone's word of its hit on that swing's tick, on whom, how
/// much a guard took of it (0: none).
const BLOWS: [(&str, u32, u32, u32, u32, u32); 11] = [
    ("sword", 20, 30, 40, DUMMY, 0),
    // The Backcut pressed on the Sword's recovery: its bite 0.27 s after the Sword's.
    ("sword_2", 41, 47, 60, DUMMY, 0),
    // The Downcut: its heave from its wind-up's first tick to its strike.
    ("sword_3", 61, 77, 100, DUMMY, 0),
    ("shield_bash", 120, 130, 145, DUMMY, 0),
    // Mighty Strike: its heave, its front on the floor 0.10 s after the strike; the dummy
    // knocked down.
    ("overhead", 160, 184, 220, DUMMY, 0),
    ("break_armor", 300, 310, 330, DUMMY, 0),
    // The Fists, and the Hook pressed in their recovery: its bite 0.25 s after.
    ("fists", 380, 386, 395, DUMMY, 0),
    ("fists_2", 396, 402, 410, DUMMY, 0),
    // On the Shield Wall: a blade, then a heavy blow; the guard broken after.
    ("sword", 460, 470, 480, BEARER, 4),
    ("overhead", 496, 520, 540, BEARER, 6),
    ("knife", 600, 606, 615, DUMMY, 0),
];

/// Illusion Slash's cast: its first tick (its wave let go `cast` ticks later).
const ILLUSION_AT: u32 = 340;

fn tracks(cast: u32) -> BTreeMap<u32, Track> {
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
    let illusion = id("illusion_slash");
    let knocked = 1u32 << Status::Knockdown.index();
    let marked = (1u32 << Status::Expose.index()) | (1u32 << Status::Weaken.index());
    for k in 0..=660u32 {
        let blow =
            BLOWS
                .iter()
                .find(|b| (b.1..=b.3).contains(&k))
                .map(|&(key, _, swing, _, _, _)| {
                    let stance = match k {
                        _ if k < swing => anim::WINDUP,
                        _ if k < swing + 3 => anim::SWING,
                        _ => anim::RECOVER,
                    };
                    (stance, id(key))
                });
        let (stance, acting) = match k {
            _ if (ILLUSION_AT..ILLUSION_AT + cast).contains(&k) => (anim::CAST, illusion),
            _ => blow.unwrap_or((anim::IDLE, 0)),
        };
        put(k, body(SOLDIER, AT, stance, acting, 0));
        let status = match k {
            185..290 => knocked,
            311..520 => marked,
            _ => 0,
        };
        put(k, body(DUMMY, DUMMY_AT, anim::IDLE, 0, status));
        let guard = match k {
            450..560 => anim::GUARD,
            560..600 => anim::STAGGER,
            _ => anim::IDLE,
        };
        put(k, body(BEARER, BEARER_AT, guard, 0, 0));
        let (gun, musket) = match k {
            430 => (anim::CAST, id("musket")),
            440..=630 => (anim::RELOAD, 0),
            _ => (anim::IDLE, 0),
        };
        put(k, body(GUNNER, GUNNER_AT, gun, musket, 0));
    }
    // Illusion Slash's wave, through the dummy, on into the yard.
    let from = AT + Vec3::new(16.0, 0.0, 16.0);
    for k in ILLUSION_AT + cast..ILLUSION_AT + cast + 24 {
        let flown = (k - ILLUSION_AT - cast) as f32 * 18.75;
        put(k, bolt(41, SOLDIER, from + Vec3::X * flown, Vec3::X));
    }
    // The musket's ball: its first sample is not heard again (the shot was its cast).
    let ball = GUNNER_AT + Vec3::new(20.0, 0.0, 16.0);
    for k in 431..434u32 {
        let dir = (DUMMY_AT - GUNNER_AT).normalize();
        put(
            k,
            bolt(42, GUNNER, ball + dir * 300.0 * (k - 431) as f32, dir),
        );
    }
    for (gone, tick) in [(41, ILLUSION_AT + cast + 24), (42, 434)] {
        t.get_mut(&gone).expect("a track").removed_at = Some(tick);
    }
    t
}

/// The own Soldier's kit: the Sword, the Shield Bash, the Shield Wall, Mighty Strike,
/// Illusion Slash, Break Armor.
fn his_kit() -> Sheet {
    let pack = test_content::pack(TickRate::COMBAT);
    let find = |key: &str| pack.find(key).expect("in the test pack");
    let build = Build {
        primary: find("sword"),
        secondary: find("shield_bash"),
        guard: Some(find("shield_wall")),
        actives: vec![
            find("overhead"),
            find("illusion_slash"),
            find("break_armor"),
        ],
        ..test_content::phase2_build(&pack)
    };
    Sheet::new(build, &pack, 0)
}

/// The scene heard: the WAV's bytes and the trace's lines.
pub(crate) fn scene() -> (Vec<u8>, String) {
    let dir = std::env::temp_dir().join(format!("gm-soldier-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (wav, trace) = (dir.join("soldier.wav"), dir.join("soldier.tsv"));
    let mut sound = Sound::new(70, true, Some(wav.clone()));
    sound.trace_into(&trace).unwrap();
    sound.set_rate(1.0 / HZ);
    let pack = test_content::pack(TickRate::COMBAT);
    sound.scene.book = super::sets::Book::shipped(Some(&pack));
    let sheet = his_kit();
    sound.kit(&sheet.kit);
    let cast = sound
        .scene
        .book
        .cast_ticks(super::sets::Of::Pack(id("illusion_slash")));
    let tracks = tracks(cast);
    let world = |from: Vec3, to: Vec3| from.x < 600.0 && to.x >= 600.0;
    let listener = Listener {
        pos: Vec3::new(0.0, 0.0, 46.0),
        yaw: 0.0,
    };
    let frame_dt = 1.0 / FPS;
    // The zone's words of the hits, each shown on the first frame whose render tick has
    // reached its stamp (the tick before its swing's: a word comes just before its tick's
    // snapshot), the striker's strike drawn by then: the blows', the wave's on the dummy,
    // the ball's.
    let mut words: Vec<(u32, u32, u32, u32)> = BLOWS
        .iter()
        .map(|&(_, _, swing, _, on, absorbed)| (swing - 1, on, SOLDIER, absorbed))
        .collect();
    words.push((ILLUSION_AT + cast + 3, DUMMY, SOLDIER, 0));
    words.push((431, DUMMY, GUNNER, 0));
    let mut said = vec![false; words.len()];
    let mut strike_at = None;
    for frame in 0..FRAMES {
        let now = frame as f32 * frame_dt;
        sound.frame_begins(frame, now as f64);
        let tick = (now * HZ) as u32 + 10;
        // (The whole render tick, as `fight.rs` has it since RAF1's F1.)
        let t = (now * HZ - DELAY).floor() as u32;
        sound.off_hands([(BEARER, Some("shield")), (DUMMY, None)].into_iter());
        for (i, &(stamp, on, by, absorbed)) in words.iter().enumerate() {
            if !said[i] && t >= stamp {
                said[i] = true;
                let at = if on == BEARER { BEARER_AT } else { DUMMY_AT };
                sound.struck(Struck::Body {
                    id: on,
                    by,
                    at: at + Vec3::Z * 8.0,
                    tick: stamp,
                    blow: Blow {
                        amount: if absorbed > 0 { 1 } else { 6 },
                        absorbed,
                        ..Blow::HIT
                    },
                });
            }
        }
        // (The newest snapshot's tick: the render delay on.)
        sound.feed(&tracks, (t, t + DELAY as u32), &world);
        let mut actions: Vec<(u32, Action)> = Vec::new();
        let mut anims: Vec<(u32, u8)> = Vec::new();
        match frame {
            // The own Sword, its strike ten ticks on.
            560 => {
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
            620 => anims.push((tick, anim::GUARD)),
            _ => {}
        }
        // The own Shield Wall, raised from frame 610, a blade's blow blocked on it.
        let guarding = (610..680).contains(&frame);
        if frame == 640 {
            sound.struck(Struck::Own {
                tick: tick - 20,
                by: SOLDIER,
                blow: Blow {
                    amount: 1,
                    absorbed: 4,
                    ..Blow::HIT
                },
            });
        }
        let me = OwnNow {
            id: 1,
            pos: Vec3::new(0.0, 0.0, 24.0),
            on_ground: true,
            travel: 0.0,
            health: 100,
            alive: true,
        };
        sound.own(now, me, &anims, &actions);
        sound.own_hands(guarding, false, tick);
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

fn hash(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// FEEL.md 9 (AP6b): his kit's scene sounds as it was pinned: every beat by his sets. Its
/// WAV and trace are kept where `GM_KIT_OUT` says (by hand, to listen and to check).
#[test]
fn the_soldier_s_scene_sounds_as_pinned() {
    let (wav, trace) = scene();
    if let Ok(dir) = std::env::var("GM_KIT_OUT") {
        let dir = std::path::Path::new(&dir);
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(dir.join("soldier-scene.wav"), &wav).unwrap();
        std::fs::write(dir.join("soldier-scene.trace.tsv"), &trace).unwrap();
    }
    let lines: Vec<Vec<&str>> = trace
        .lines()
        .skip(1)
        .map(|l| l.split('\t').collect())
        .collect();
    for f in &lines {
        println!("  {} {} {} {} {}", f[0], f[4], f[5], f[6], f[14]);
    }
    let voices = lines.iter().filter(|f| f[4] != "stop").count();
    let stops = lines.iter().filter(|f| f[4] == "stop").count();
    println!(
        "soldier scene: {} bytes, {voices} voices, {stops} stopped, hash 0x{:016x}",
        wav.len(),
        hash(&wav)
    );
    let patches = |rule: &str| -> Vec<&str> {
        lines
            .iter()
            .filter(|f| f[4] == rule)
            .map(|f| f[5])
            .collect()
    };
    // What each rule made, by his sets: the blows' bites by their kind (the chain's three, the
    // Shield Bash's planks, Mighty Strike's, Break Armor's crack, the wave's, the Fists' and the
    // Hook's, the ball's, the knife's); the wind-ups' heaves, the strikes, Mighty Strike's
    // front on the floor, the whistle, the shot and its reload; the knockdown's fall and its
    // getting up, Weakened's mark, Exposed's end; the Shield Wall raised, a blade and a heavy
    // blow blocked, the guard broken; the own Sword, Shield Wall and a blow blocked on it.
    assert_eq!(
        patches("word-hit"),
        [
            "slash_hit",
            "slash_hit",
            "slash_hit",
            "blunt_hit",
            "blunt_hit",
            "shield_wood",
            "slash_hit",
            "blunt_hit",
            "slash_hit",
            "crack",
            "slash_hit",
            "blunt_hit",
            "blunt_hit",
            "pierce_hit",
            "slash_hit"
        ]
    );
    assert_eq!(
        patches("stance"),
        [
            "slash_swing",
            "slash_swing",
            "dash",
            "slash_swing",
            "blunt_swing",
            "blunt_swing",
            "dash",
            "slash_swing",
            "blunt_swing",
            "land",
            "slash_swing",
            "blunt_swing",
            "launch",
            "blunt_swing",
            "blunt_swing",
            "gunshot",
            "slash_swing",
            "dash",
            "slash_swing",
            "blunt_swing",
            "land",
            "stagger",
            "slash_swing"
        ]
    );
    assert_eq!(
        patches("reload"),
        ["click", "dash", "ram", "ram", "ram", "click", "click"]
    );
    assert_eq!(
        patches("status"),
        ["land", "blunt_hit", "dash", "boon_end", "boon_land"]
    );
    assert_eq!(patches("bolt-made"), ["slash_swing", "launch"]);
    assert_eq!(patches("bolt-gone"), ["slash_hit", "pierce_hit"]);
    assert_eq!(
        patches("guard"),
        ["blunt_swing", "shield_iron", "blunt_hit"]
    );
    assert_eq!(
        patches("word-blocked"),
        [
            "shield_wood",
            "shield_iron",
            "blunt_hit",
            "shield_wood",
            "shield_iron"
        ]
    );
    assert_eq!(patches("own-strike"), ["slash_swing"]);
    assert_eq!(patches("own-guard"), ["blunt_swing"]);
    assert_eq!(patches("word-own-blocked"), ["shield_wood", "shield_iron"]);
    // The heaves stopped at their strikes, the whistle at its release.
    assert_eq!(patches("stop"), ["dash", "dash", "launch", "dash"]);
    assert_eq!((wav.len(), voices, stops), (1_029_044, 66, 4));
    // (Pinned again for review T5's ceiling: a dump at the master's `FULL`, 0.9, then 0.8;
    // it was 0x5745_3fb2_738a_08ad, then 0x6adc_ebb0_6ffa_af2c.)
    assert_eq!(
        hash(&wav),
        0x6a1b_607d_d46b_3239,
        "the Soldier's scene sounds otherwise"
    );
}
