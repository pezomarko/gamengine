//! The air's tests (SOUND.md 3.3, 4): the air voices' lines and reading, the bed as the
//! composer's model reckons it, the things and their one-shots that yield, nothing allocated
//! in the callback, and what a block costs with the air.

use super::*;
use crate::sound::mixer::{Command, Mixer, Queue, hold_all};
use crate::sound::synth::{Cue, render_all};

fn held() -> Vec<Vec<i16>> {
    hold_all(&render_all())
}

fn told(slot: u8, patch: Option<Cue>, pitch: f32, left: f32, right: f32, phase: f32) -> Told {
    Told {
        slot,
        patch,
        pitch,
        left,
        right,
        phase,
    }
}

const HERE: Listener = Listener {
    pos: Vec3::ZERO,
    yaw: 0.0,
};

/// AIR.md 9.1: a patch new to a voice begins at its phase with its gains at nothing and its
/// pitch at once; each value then moves in a straight line that arrives 0.1 s later; a later
/// value starts a new line from where it is; told nothing, it goes out over the line and is
/// empty.
#[test]
fn an_air_voice_moves_in_straight_lines_and_goes_out() {
    let p = held();
    let mut v = Voices::new(22_050);
    let mut out = vec![0.0_f32; 2 * 1_000];
    v.apply(told(3, Some(Cue::Wind), 1.5, 1.0, 0.5, 0.5), &p);
    let s = v.slots[3];
    assert_eq!(s.patch, Some(Cue::Wind));
    assert_eq!(
        s.now,
        [1.5, 0.0, 0.0],
        "its pitch at once, its gains at nothing"
    );
    assert_eq!(s.cursor, 0.5 * p[Cue::Wind as usize].len() as f32);
    // 2,205 samples to arrive: after 1,000 the gains are 1,000/2,205 of the way.
    v.render(&p, &mut out);
    let s = v.slots[3];
    assert!((s.now[1] - 1_000.0 / 2_205.0).abs() < 1e-4, "{:?}", s.now);
    assert!((s.now[2] - 0.5 * 1_000.0 / 2_205.0).abs() < 1e-4);
    // A new value halfway: a new line from where it is, arriving 0.1 s on.
    v.apply(told(3, Some(Cue::Wind), 1.0, 0.0, 1.0, 0.9), &p);
    let from = v.slots[3].now;
    assert_eq!(
        v.slots[3].cursor, s.cursor,
        "the same patch: its cursor stays"
    );
    let mut long = vec![0.0_f32; 2 * 2_204];
    v.render(&p, &mut long);
    let s = v.slots[3];
    assert!((s.now[0] - (from[0] + (1.0 - from[0]) * 2_204.0 / 2_205.0)).abs() < 1e-4);
    let mut one = vec![0.0_f32; 2];
    v.render(&p, &mut one);
    assert_eq!(v.slots[3].now, [1.0, 0.0, 1.0], "arrived exactly");
    // Told nothing: out over the line, then empty.
    v.apply(told(3, None, 1.0, 0.0, 0.0, 0.0), &p);
    v.render(&p, &mut out);
    assert_eq!(v.sounding(), 1, "still going out");
    v.render(&p, &mut long);
    assert_eq!(v.sounding(), 0, "gone");
    // A cue's patch is no loop: an air voice will not hold it.
    v.apply(told(0, Some(Cue::Anvil), 1.0, 1.0, 1.0, 0.0), &p);
    assert_eq!(v.sounding(), 0);
}

/// AIR.md 9.1: a voice reads its loop as the mixer reads loops: a step of its patch's rate
/// over the output's times its pitch, the straight line between two neighbours, the last
/// joined to the first.
#[test]
fn an_air_voice_reads_its_loop_at_its_rate_round_and_round() {
    let p = held();
    for (cue, rate, pitch) in [
        (Cue::Wind, 44_100, 1.0_f32),
        (Cue::Murmur, 22_050, 1.03),
        (Cue::Leaves, 48_000, 0.62),
    ] {
        let mut v = Voices::new(rate);
        v.apply(told(0, Some(cue), pitch, 1.0, 0.0, 0.0), &p);
        // Let the gains arrive, then the voice holds still.
        let mut warm = vec![0.0_f32; 2 * rate as usize / 10];
        v.render(&p, &mut warm);
        let mut cursor = v.slots[0].cursor;
        let samples = &p[cue as usize];
        let n = samples.len();
        let step = RATE as f32 / rate as f32 / f32::from(cue.patch().div) * pitch;
        // Three times round the loop.
        let frames = (3.0 * n as f32 / step) as usize;
        let mut out = vec![0.0_f32; 2 * frames];
        v.render(&p, &mut out);
        for f in 0..frames {
            let i = cursor as usize;
            let j = if i + 1 == n { 0 } else { i + 1 };
            let frac = cursor - i as f32;
            let want = (f32::from(samples[i]) * (1.0 - frac) + f32::from(samples[j]) * frac)
                * (1.0 / 32_767.0);
            assert_eq!(out[2 * f], want, "{} at {f}", cue.name());
            assert_eq!(out[2 * f + 1], 0.0);
            cursor += step;
            if cursor >= n as f32 {
                cursor -= n as f32;
            }
        }
    }
}

/// The bed's numbers (AIR.md 9.2, 9.3) for the voices of one loop, as the composer's model
/// reckons them (`airmix.py`, `Director.bed`), from the kinds where the listener stands.
fn want(row: usize, here: &[(&str, f32)], t: f64) -> Option<(f64, f64)> {
    let (mut p, mut lp, mut sw) = (0.0, 0.0, 0.0);
    for (name, w) in here {
        let k = &KIND[table::kind_named(name).unwrap()];
        if let Some([g, pitch, swing]) = k.beds[row] {
            let q = f64::from(*w) * f64::from(g).powi(2);
            p += q;
            lp += q * f64::from(pitch).ln();
            sw += q * f64::from(swing);
        }
    }
    if p == 0.0 {
        return None;
    }
    let bed = &BED[row];
    let g = table::gust(t - f64::from(bed.lag));
    let swing = sw / p;
    Some((
        p.sqrt() * 10_f64.powf(swing * g / 20.0),
        (lp / p).exp() * 2_f64.powf(f64::from(bed.bend) * swing * g),
    ))
}

/// What the frame told each air voice, by slot.
fn tolds(air: &Air) -> Vec<Told> {
    air.out
        .iter()
        .filter_map(|c| match c {
            Command::Air(t) => Some(*t),
            _ => None,
        })
        .collect()
}

/// AIR.md 9.2 and 9.3: the bed of today's town map (`murmur,wind`, each whole), of a crossing
/// halfway between a valley and a wood, and of the dungeon, voice by voice, as the model.
#[test]
fn the_bed_is_the_composer_s_model_of_it() {
    for (said, here) in [
        ("murmur,wind", vec![("murmur", 1.0), ("wind", 1.0)]),
        ("drone", vec![("drone", 1.0)]),
        ("vale", vec![("vale", 1.0)]),
        ("moor", vec![("moor", 1.0)]),
    ] {
        let mut air = Air::new(false);
        air.named(said);
        let mut t = 0.0;
        for frame in 0..600 {
            let dt = 1.0 / 60.0;
            air.frame(dt, HERE, 32);
            t += f64::from(dt);
            if frame % 97 != 0 {
                continue;
            }
            let told = &air.told;
            let mut voices = 0;
            for (row, bed) in BED.iter().enumerate() {
                let Some((gain, pitch)) = want(row, &here, t) else {
                    continue;
                };
                for (v, [l, r, f, ph]) in bed.voices.iter().enumerate() {
                    let s = air
                        .holds
                        .iter()
                        .position(|h| *h == Some(Key::Bed(row as u8, v as u8)))
                        .expect("a held voice");
                    let got = told[s].expect("told");
                    assert_eq!(got.patch, Some(bed.patch));
                    assert!((f64::from(got.left) - gain * f64::from(*l)).abs() < 1e-6);
                    assert!((f64::from(got.right) - gain * f64::from(*r)).abs() < 1e-6);
                    assert!((f64::from(got.pitch) - pitch * f64::from(*f)).abs() < 1e-5);
                    assert_eq!(got.phase, *ph);
                    voices += 1;
                }
            }
            let held = air.holds.iter().filter(|h| h.is_some()).count();
            assert_eq!(held, voices, "{said}");
        }
    }
    // A crossing: the kinds and weights the place gives (AIR.md 5), not a kind's row.
    let mut air = Air::new(false);
    air.kinds = vec![
        (table::kind_named("vale").unwrap(), 0.5),
        (table::kind_named("wood").unwrap(), 0.5),
    ];
    air.frame(0.5, HERE, 32);
    let here = [("vale", 0.5), ("wood", 0.5)];
    let (gain, pitch) = want(0, &here, 0.5).unwrap();
    let s = air
        .holds
        .iter()
        .position(|h| *h == Some(Key::Bed(0, 0)))
        .unwrap();
    let t = air.told[s].unwrap();
    assert!((f64::from(t.left) - gain * 0.988).abs() < 1e-6);
    assert!((f64::from(t.pitch) - pitch).abs() < 1e-5);
    // The wind shared by both holds its level through the crossing: its power is the mean.
    let (one, _) = want(0, &[("vale", 1.0)], 0.5).unwrap();
    let (other, _) = want(0, &[("wood", 1.0)], 0.5).unwrap();
    assert!(gain < one.max(other) && gain > one.min(other));
}

/// Today's names still play (SOUND.md 3.3): a map that names `wind`, `murmur` or `drone`, or
/// says nothing (by its name), sounds as a place of that kind; `none` and an unknown kind are
/// silent.
#[test]
fn today_s_names_are_kinds_and_a_map_s_name_says_its_kind() {
    let kinds = |air: &Air| -> Vec<&str> { air.kinds.iter().map(|k| KIND[k.0].name).collect() };
    let mut air = Air::new(false);
    for (map, want) in [
        ("town", vec!["murmur", "wind"]),
        ("assets/maps/built/dungeon.bsp", vec!["drone"]),
        ("arena", vec!["wind"]),
        ("test_room", vec!["wind"]),
        ("", vec![]),
    ] {
        air.by_name(map);
        assert_eq!(kinds(&air), want, "{map}");
    }
    air.named("none");
    assert!(air.kinds.is_empty());
    air.named("market, no_such_kind");
    assert_eq!(kinds(&air), ["market"]);
    air.frame(0.016, HERE, 32);
    assert!(!air.out.is_empty());
    // A dump without the air tells the mixer nothing.
    let mut off = Air::new(true);
    off.named("murmur,wind");
    off.frame(0.016, HERE, 32);
    assert!(off.out.is_empty());
}

/// AIR.md 9.4: a voice let go goes out over its line and is not taken again until it is quiet;
/// a want that finds no voice waits; the bed is told first.
#[test]
fn a_voice_let_go_is_taken_again_only_once_quiet() {
    let mut air = Air::new(false);
    air.named("moor");
    air.frame(0.016, HERE, 32);
    let moor: Vec<usize> = (0..SLOTS).filter(|&s| air.holds[s].is_some()).collect();
    assert_eq!(moor.len(), 7, "wind 2, leaves 3, howl 2");
    // To the dungeon's drone: the moor's seven go out, the drone takes another voice.
    air.named("drone");
    air.frame(0.016, HERE, 32);
    let out = tolds(&air);
    assert_eq!(out.iter().filter(|t| t.patch.is_none()).count(), 7);
    let drone = (0..SLOTS)
        .find(|&s| air.holds[s] == Some(Key::Bed(3, 0)))
        .unwrap();
    assert!(!moor.contains(&drone), "a voice going out is not taken");
    // And back at once: the moor's loops take voices that are quiet, not those going out.
    air.named("moor");
    air.frame(0.016, HERE, 32);
    let back: Vec<usize> = (0..SLOTS).filter(|&s| air.holds[s].is_some()).collect();
    assert_eq!(back.len(), 7);
    assert!(
        back.iter().all(|s| !moor.contains(s) && *s != drone),
        "voices going out are not taken: {back:?}"
    );
    // A tenth of a second and more on, every voice let go is free again.
    for _ in 0..10 {
        air.frame(0.016, HERE, 32);
    }
    assert!((0..SLOTS).all(|s| air.holds[s].is_some() || air.clock >= air.free_at[s]));
}

/// AIR.md 6.8 and 9.4, 9.5: a fire within its hearing takes an air voice for its flutter and
/// pops; a forge strikes in bouts; both are silent beyond eight times their reach; their
/// one-shots start only while eight voices are free and two in a frame.
#[test]
fn a_fire_flutters_and_pops_and_a_forge_strikes_in_bouts() {
    let mut air = Air::new(false);
    air.named("town");
    let fire = Vec3::new(64.0, 0.0, 0.0); // 2 m ahead
    let forge = Vec3::new(0.0, 160.0, 0.0); // 5 m to the left
    air.place(&[fire], &[forge], Vec::new());
    let (mut pops, mut blows, mut most) = (0, Vec::new(), 0);
    let dt = 1.0 / 60.0;
    for f in 0..60 * 120 {
        air.frame(dt, HERE, 32);
        let mut this = 0;
        for c in &air.out {
            if let Command::AirCue {
                cue, left, right, ..
            } = c
            {
                this += 1;
                match cue {
                    Cue::Ember => pops += 1,
                    Cue::Anvil => {
                        blows.push(f as f64 * f64::from(dt));
                        assert!(left > right, "the forge is on the left");
                    }
                    other => panic!("{other:?}"),
                }
            }
        }
        most = most.max(this);
    }
    assert!(most <= CUES_A_FRAME);
    // Six pops a second, give or take.
    let rate = f64::from(pops) / 120.0;
    assert!((4.5..=7.5).contains(&rate), "{rate} pops a second");
    // Bouts of 3 to 6 blows 0.55 to 0.8 s apart, 4 to 14 s between bouts.
    let mut bouts = vec![1];
    for w in blows.windows(2) {
        let gap = w[1] - w[0];
        if gap < 1.0 {
            assert!((0.54..=0.82).contains(&gap), "{gap}");
            *bouts.last_mut().unwrap() += 1;
        } else {
            assert!((3.99..=14.05).contains(&gap), "{gap}");
            bouts.push(1);
        }
    }
    bouts.pop();
    assert!(bouts.len() >= 5, "{bouts:?}");
    assert!(bouts.iter().all(|b| (3..=6).contains(b)), "{bouts:?}");
    // The fire's flutter holds a voice: `leaves` at half speed, on the right of nothing (ahead).
    let flutter = (0..SLOTS)
        .find(|&s| air.holds[s] == Some(Key::Thing(0, 0)))
        .expect("the fire holds a voice");
    let t = air.told[flutter].unwrap();
    assert_eq!((t.patch, t.pitch), (Some(Cue::Leaves), 0.5));
    assert!((t.left - t.right).abs() < 1e-5);
    // Fewer than eight voices free: no one-shot at all.
    for _ in 0..600 {
        air.frame(dt, HERE, 7);
        assert!(!air.out.iter().any(|c| matches!(c, Command::AirCue { .. })));
    }
    // Far off (past eight times its reach): the fire lets its voice go, and nothing pops.
    let far = Listener {
        pos: Vec3::new(64.0 + 8.0 * 3.0 * 32.0 + 1.0, 0.0, 0.0),
        yaw: 0.0,
    };
    air.frame(dt, far, 32);
    assert!(!air.holds.contains(&Some(Key::Thing(0, 0))));
    assert!(
        air.out.iter().any(
            |c| matches!(c, Command::Air(t) if t.slot as usize == flutter && t.patch.is_none())
        )
    );
}

/// SOUND.md 4: with the air at its fullest (eleven voices of the bed and five of things), the
/// music at its fullest and every game voice busy, the callback allocates nothing; and what a
/// 512-frame block costs with 11 and with 16 air voices, beside 32 game voices and the music's.
#[test]
fn the_callback_allocates_nothing_with_the_air_and_its_block_is_measured() {
    use crate::sound::music::{Order, SetRef};
    let patches = std::sync::Arc::new(held());
    let mut out = vec![0.0f32; 2 * 512];
    // (cost of the block) with: air voices, the music or not.
    let mut rows = Vec::new();
    for (air_voices, music) in [
        (0, false),
        (11, false),
        (16, false),
        (0, true),
        (11, true),
        (16, true),
    ] {
        let mut m = Mixer::new(patches.clone(), 44_100);
        let q = Queue::default();
        if music {
            for o in [
                Order::Set(SetRef(crate::sound::music::tests::set())),
                Order::Gain(0.49),
                Order::Place {
                    piece: crate::sound::music::Set::index("valley"),
                    round: crate::sound::music::Set::index("danger-6"),
                },
                Order::Holy(true),
                Order::Danger(true),
            ] {
                q.send(Command::Music(o));
            }
        }
        // The bed's eleven (every bed loop at once) and five of things.
        let loops = [Cue::Wind, Cue::Leaves, Cue::Murmur, Cue::Drone, Cue::Howl];
        for s in 0..air_voices {
            let cue = loops[s % loops.len()];
            q.send(Command::Air(told(
                s as u8,
                Some(cue),
                0.9 + 0.01 * s as f32,
                0.1,
                0.1,
                0.1,
            )));
        }
        m.render(&q, &mut out);
        let (blocks, mut us, mut music_most) = (2_000, 0.0_f64, 0);
        for _ in 0..blocks {
            q.send(Command::Cue {
                cue: Cue::Death,
                left: 0.3,
                right: 0.3,
                pitch: 1.0,
                id: 0,
            });
            let began = web_time::Instant::now();
            assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
            us += began.elapsed().as_secs_f64() * 1e6;
            music_most = music_most.max(m.music.sounding());
            assert!(out.iter().all(|s| s.is_finite() && s.abs() < 1.0));
        }
        assert_eq!(m.air_sounding(), air_voices);
        rows.push(format!(
            "{air_voices} air voices{}: {:.1} us",
            if music {
                format!(" and the music (up to {music_most} of its voices)")
            } else {
                String::new()
            },
            us / f64::from(blocks)
        ));
    }
    println!(
        "air block (this build, 44.1 kHz, 512 frames, 32 game voices busy): {}",
        rows.join("; ")
    );
}

/// AIR.md 5.2: a place's box lays its air over what is under it by its depth inside it over
/// its band (to the nearest of its four sides: its floor and ceiling bound it and do not fade
/// it), the larger box first, a smaller one inside it over both; outside, the map's kinds.
#[test]
fn a_place_s_box_comes_in_over_its_depth() {
    let k = |n: &str| table::kind_named(n).unwrap();
    let mut air = Air::new(false);
    air.named("vale");
    let hall = room(
        "hall",
        Some(192.0),
        Vec3::new(-512.0, -256.0, -64.0),
        Vec3::new(512.0, 256.0, 192.0),
    )
    .unwrap();
    let court = room(
        "court",
        None,
        Vec3::new(-128.0, -128.0, -64.0),
        Vec3::new(128.0, 128.0, 192.0),
    )
    .unwrap();
    assert_eq!(court.band, AREA_BAND, "16 m when it says none");
    assert!(room("no_such_kind", None, Vec3::ZERO, Vec3::ONE).is_none());
    // Given the smaller first: the larger is laid down first all the same.
    air.place(&[], &[], vec![court, hall]);
    let near = |a: &[(usize, f32)], b: &[(usize, f32)]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.0 == y.0 && (x.1 - y.1).abs() < 1e-5)
    };
    let at = |x: f32, y: f32, z: f32| air.here(Vec3::new(x, y, z));
    assert!(
        near(&at(-600.0, 0.0, 0.0), &[(k("vale"), 1.0)]),
        "outside: the map's"
    );
    assert!(near(
        &at(-512.0 + 96.0, 0.0, 0.0),
        &[(k("vale"), 0.5), (k("hall"), 0.5)]
    ));
    // Near its floor, deep from its sides: the floor does not fade it.
    assert!(near(&at(-300.0, 0.0, -60.0), &[(k("hall"), 1.0)]));
    // In the court inside the hall: the court over the hall, by the court's own depth.
    assert!(near(
        &at(-128.0 + 64.0, 0.0, 0.0),
        &[(k("hall"), 0.875), (k("court"), 0.125)]
    ));
    // The weights of a crossing make the bed of 9.2: the wind of both, the drone of the hall's.
    air.frame(
        0.016,
        Listener {
            pos: Vec3::new(-416.0, 0.0, 0.0),
            yaw: 0.0,
        },
        32,
    );
    let rows: Vec<Key> = air.holds.iter().flatten().copied().collect();
    assert!(
        rows.contains(&Key::Bed(0, 0))
            && rows.contains(&Key::Bed(3, 0))
            && rows.contains(&Key::Bed(1, 2))
    );
}
