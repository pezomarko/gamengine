//! The air's tests (SOUND.md 3.3, 4): the air voices' lines and reading, the bed as the
//! composer's model reckons it, the things and their one-shots that yield, nothing allocated
//! in the callback, and what a block costs with the air.

use std::sync::Arc;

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
    assert_eq!(s.cursor, 0.5 * p[Cue::Wind as usize].len() as f64);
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
        let step =
            f64::from(RATE) / f64::from(rate) / f64::from(cue.patch().div) * f64::from(pitch);
        // Three times round the loop.
        let frames = (3.0 * n as f64 / step) as usize;
        let mut out = vec![0.0_f32; 2 * frames];
        v.render(&p, &mut out);
        for f in 0..frames {
            let i = cursor as usize;
            let j = if i + 1 == n { 0 } else { i + 1 };
            let frac = (cursor - i as f64) as f32;
            let want = (f32::from(samples[i]) * (1.0 - frac) + f32::from(samples[j]) * frac)
                * (1.0 / 32_767.0);
            assert_eq!(out[2 * f], want, "{} at {f}", cue.name());
            assert_eq!(out[2 * f + 1], 0.0);
            cursor += step;
            if cursor >= n as f64 {
                cursor -= n as f64;
            }
        }
    }
}

/// SOUND.md 4 (review RV3's F7): an air loop is read at its pitch at any device's rate. Ten
/// seconds of each loop at the two usual rates and four pitches: the voice's cursor is where
/// its step says, to a thousandth of a sample. (As a single it was not: past 32,768 samples
/// into a loop a single holds a 256th of a sample, each step was rounded to that, and at
/// 48,000 Hz a loop ran up to 5.9 cents off its pitch, 23 at a pitch of a half; a tone, the
/// drone, was then another note natively than in a browser, which reads by doubles.)
#[test]
fn an_air_loop_is_read_at_its_pitch_at_any_rate() {
    let p = held();
    let mut worst = (0.0_f64, String::new());
    for cue in Cue::ALL.into_iter().filter(|c| c.is_loop()) {
        let n = p[cue as usize].len() as f64;
        for rate in [44_100_u32, 48_000] {
            for pitch in [1.0_f32, 0.971, 1.03, 0.5] {
                let mut v = Voices::new(rate);
                v.apply(told(0, Some(cue), pitch, 1.0, 0.0, 0.0), &p);
                let frames = 10 * rate as usize;
                let mut out = vec![0.0_f32; 2 * frames];
                v.render(&p, &mut out);
                let step = f64::from(RATE) / f64::from(rate) / f64::from(cue.patch().div)
                    * f64::from(pitch);
                let want = (frames as f64 * step) % n;
                let got = v.slots[0].cursor;
                // (Either way round the join.)
                let off = (got - want).abs().min(n - (got - want).abs());
                if off > worst.0 {
                    worst = (off, format!("{} at {rate} Hz, pitch {pitch}", cue.name()));
                }
            }
        }
    }
    assert!(
        worst.0 < 1e-3,
        "after ten seconds an air loop is {:.3} samples from where its pitch puts it ({})",
        worst.0,
        worst.1
    );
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

/// AIR.md 9.2 and 9.3: the bed of a town, of two kinds each whole (`murmur,wind`), of a crossing
/// halfway between a valley and a wood, and of the dungeon, voice by voice, as the model: what
/// the frame wants of each voice is the model's, and what the voice was last told is that as
/// near as the telling's rule holds it (a hair, or a word younger than `TELL_SECS`).
#[test]
fn the_bed_is_the_composer_s_model_of_it() {
    for (said, here) in [
        ("town", vec![("town", 1.0)]),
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
                    let key = Key::Bed(row as u8, v as u8);
                    let (_, wanted) = air.wants.iter().find(|(k, _)| *k == key).expect("wanted");
                    assert_eq!(wanted.patch, Some(bed.patch));
                    assert!((f64::from(wanted.left) - gain * f64::from(*l)).abs() < 1e-6);
                    assert!((f64::from(wanted.right) - gain * f64::from(*r)).abs() < 1e-6);
                    assert!((f64::from(wanted.pitch) - pitch * f64::from(*f)).abs() < 1e-5);
                    let got = told[s].expect("told");
                    assert_eq!(got.patch, Some(bed.patch));
                    assert!(
                        !differs(&got, wanted) || air.clock - air.told_at[s] < TELL_SECS,
                        "{said}: told {got:?}, wanted {wanted:?}"
                    );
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
        ("town", vec!["town"]),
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

/// SOUND.md 3.2: the air's own volume is a gain of `(ambience / 100)^2` over the bed, the
/// things' loops and their one-shots alike, the same in every voice, and moves no pitch; at 0
/// nothing sounds: what was held goes out and nothing is told after it; turned up again the
/// air comes back. The built town, beside its fire.
#[test]
fn the_air_s_own_volume_is_over_all_of_it_and_nothing_at_zero() {
    let at = |fire| Listener {
        pos: fire,
        yaw: 0.0,
    };
    let (mut full, fire) = town();
    let (mut less, _) = town();
    less.set_volume(60);
    let (mut shots, mut loops) = (0, 0);
    for _ in 0..600 {
        full.frame(1.0 / 60.0, at(fire), 32);
        less.frame(1.0 / 60.0, at(fire), 32);
        assert_eq!(full.wants.len(), less.wants.len());
        for ((a, x), (b, y)) in full.wants.iter().zip(&less.wants) {
            assert_eq!((a, x.pitch), (b, y.pitch));
            assert!(
                (x.left * 0.36 - y.left).abs() < 1e-6 && (x.right * 0.36 - y.right).abs() < 1e-6
            );
            loops += 1;
        }
        for ((c, x, _), (d, y, _)) in shots_of(&full).into_iter().zip(shots_of(&less)) {
            assert_eq!(c, d);
            assert!((x * 0.36 - y).abs() < 1e-6, "{c:?}: {x} and {y}");
            shots += 1;
        }
    }
    assert!(loops > 0 && shots > 0, "{loops} loops, {shots} one-shots");
    less.set_volume(0);
    less.frame(1.0 / 60.0, at(fire), 32);
    assert!(!less.out.is_empty() && tolds(&less).iter().all(|t| t.patch.is_none()));
    for _ in 0..600 {
        less.frame(1.0 / 60.0, at(fire), 32);
        assert!(less.out.is_empty(), "{:?}", less.out);
    }
    less.set_volume(100);
    less.frame(1.0 / 60.0, at(fire), 32);
    assert!(tolds(&less).iter().any(|t| t.patch.is_some()));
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

/// SOUND.md 3.3 (since 2026-12-26, review RV3): a voice that holds its loop is told again only
/// when a value moved by more than a hair, and no sooner than `TELL_SECS` after its last word,
/// however many frames a second there are; its first word and its word to go out are said at
/// once. The town's bed under the gust at 250 frames a second, the listener turning.
#[test]
fn a_held_voice_is_told_by_the_hair_and_no_sooner_than_twenty_milliseconds() {
    let mut air = Air::new(false);
    air.named("murmur,wind");
    let (fps, secs) = (250.0_f32, 4.0_f32);
    let mut words = [0u32; SLOTS];
    let mut last = [f64::NEG_INFINITY; SLOTS];
    for frame in 0..(fps * secs) as u32 {
        let l = Listener {
            pos: Vec3::ZERO,
            yaw: frame as f32 / fps * std::f32::consts::FRAC_PI_2,
        };
        air.frame(1.0 / fps, l, 32);
        if frame == 0 {
            let held = air.holds.iter().filter(|h| h.is_some()).count();
            assert!(
                held > 0 && tolds(&air).len() == held,
                "a first word a voice"
            );
        }
        for t in tolds(&air) {
            let s = usize::from(t.slot);
            words[s] += 1;
            assert!(
                air.clock - last[s] >= TELL_SECS,
                "voice {s} told again after {:.4} s",
                air.clock - last[s]
            );
            last[s] = air.clock;
        }
        // What each voice was told is what is wanted of it, by the rule.
        for (key, wanted) in &air.wants {
            let s = air.holds.iter().position(|h| h == &Some(*key)).unwrap();
            let got = air.told[s].expect("told");
            assert!(!differs(&got, wanted) || air.clock - air.told_at[s] < TELL_SECS);
        }
    }
    let most = (f64::from(secs) / TELL_SECS) as u32 + 1;
    assert!(words.iter().all(|w| *w <= most), "{words:?}");
    // The gust moves the bed: it is told on, not once and never again.
    assert!(words.iter().any(|w| *w > 10), "{words:?}");
    // A place with no air: every voice is told to go out in that frame.
    let held = air.holds.iter().filter(|h| h.is_some()).count();
    air.named("none");
    air.frame(1.0 / fps, HERE, 32);
    let out = tolds(&air);
    assert_eq!(out.len(), held);
    assert!(out.iter().all(|t| t.patch.is_none()));
}

/// What a run of frames against a device's callbacks came to.
#[derive(Debug)]
struct Ran {
    /// Commands a frame the air sent, the mean.
    a_frame: f64,
    /// The most commands waiting when a callback came.
    most_waiting: usize,
    /// The markers (a cue a second): sent, lost from the queue's front, and the longest one
    /// waited from its frame to the callback that took it, milliseconds.
    sent: u32,
    lost: u32,
    worst_ms: f64,
    /// Every command the queue dropped.
    dropped: u64,
}

/// Frames at `fps` tell the air through the real queue for `secs` seconds (the listener
/// turning a quarter turn a second, as a person looks about), and a cue a second as a marker;
/// a device takes the queue every `period` frames at `rate` Hz (`Mixer::render`, as
/// `device::render_into` does: once a callback). The air's own one-shots are left out (they
/// would only add to it).
fn run(air: &mut Air, at: Vec3, fps: f64, (rate, period): (u32, usize), secs: f64) -> Ran {
    let patches = Arc::new(hold_all(&render_all()));
    let mut m = Mixer::new(patches, rate);
    let q = Queue::default();
    let mut out = vec![0.0_f32; 2 * period];
    let (frame_dt, block_dt) = (1.0 / fps, period as f64 / f64::from(rate));
    let (mut t_frame, mut t_block) = (0.0_f64, 0.0_f64);
    // The queue as a line of numbered commands: `head` is the number of the next to leave.
    let (mut sent_all, mut head, mut dropped) = (0u64, 0u64, 0u64);
    let mut markers: Vec<(u64, f64)> = Vec::new();
    let (mut sent, mut lost, mut worst_ms) = (0u32, 0u32, 0.0_f64);
    let (mut frames, mut air_cmds, mut most_waiting) = (0u64, 0u64, 0usize);
    let mut next_marker = 1.0;
    let send = |c: Command, sent_all: &mut u64, head: &mut u64, dropped: &mut u64| {
        let before = q.waiting();
        q.send(c);
        if q.waiting() == before {
            // (Full: the oldest went to make room.)
            *head += 1;
            *dropped += 1;
        }
        *sent_all += 1;
        *sent_all - 1
    };
    // (Five more seconds of callbacks after the last frame: what waits is taken.)
    while t_block < secs + 5.0 {
        if t_frame <= t_block && t_frame < secs {
            let l = Listener {
                pos: at,
                yaw: (t_frame * std::f64::consts::FRAC_PI_2) as f32,
            };
            air.frame(frame_dt as f32, l, 32);
            for i in 0..air.out.len() {
                let c = air.out[i];
                if matches!(c, Command::Air(_)) {
                    send(c, &mut sent_all, &mut head, &mut dropped);
                    air_cmds += 1;
                }
            }
            air.out.clear();
            air.log.clear();
            if t_frame >= next_marker {
                next_marker += 1.0;
                let n = send(
                    Command::Cue {
                        cue: Cue::Blip,
                        left: 0.0,
                        right: 0.0,
                        pitch: 1.0,
                        id: 0,
                    },
                    &mut sent_all,
                    &mut head,
                    &mut dropped,
                );
                markers.push((n, t_frame));
                sent += 1;
            }
            frames += 1;
            t_frame += frame_dt;
            continue;
        }
        let before = q.waiting();
        most_waiting = most_waiting.max(before);
        m.render(&q, &mut out);
        let taken = (before - q.waiting()) as u64;
        // The markers that left the line: dropped (their number under `head` already), or
        // taken by this callback.
        markers.retain(|&(n, at)| {
            if n < head {
                lost += 1;
                false
            } else if n < head + taken {
                worst_ms = worst_ms.max((t_block - at) * 1000.0);
                false
            } else {
                true
            }
        });
        head += taken;
        t_block += block_dt;
    }
    lost += markers.len() as u32;
    Ran {
        a_frame: air_cmds as f64 / frames as f64,
        most_waiting,
        sent,
        lost,
        worst_ms,
        dropped,
    }
}

/// The built town's air, heard from beside its first fire (where a person stands to warm
/// their hands): what the first owner's players hear today.
fn town() -> (Air, Vec3) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/maps/built/town.bsp"
    );
    let bsp = gm_bsp::Bsp::load(std::path::Path::new(path)).expect("the built town");
    let mut air = Air::new(false);
    air.by_name("town");
    air.place_map(&bsp);
    let fire = bsp
        .flames()
        .iter()
        .find(|f| f.size >= FIRE_SIZE)
        .map_or(Vec3::ZERO, |f| f.origin + Vec3::new(48.0, 0.0, 0.0));
    (air, fire)
}

#[test]
fn the_fires_of_a_piece_that_comes_later_join_the_maps() {
    let entities = |text: &str| gm_bsp::entity::parse_entities(text).unwrap();
    let came = entities(
        r#"{ "classname" "gm_flame" "origin" "0 0 32" "size" "2" }
        { "classname" "gm_flame" "origin" "9 0 32" }
        { "classname" "gm_prop" "origin" "5 0 0" "model" "barrel" }"#,
    );
    let (mut air, _) = town();
    let had: Vec<Vec3> = air.things.iter().map(|t| t.at).collect();
    air.join(&came);
    let has: Vec<Vec3> = air.things.iter().map(|t| t.at).collect();
    assert_eq!(has[..had.len()], had);
    assert_eq!(has[had.len()..], [Vec3::new(0.0, 0.0, 32.0)]);
}

/// The director, 2027-01-02: "all sounds play at the same time first, but later then is ok",
/// on a travel to the town. Every forge in hearing began its bout 0.2 to 1.5 s after the
/// arrival, every time. Arrived beside (a travel, a respawn: nobody listened the frame
/// before, or somewhere far), a forge's next bout is anywhere in its pause; walked up to, it
/// strikes soon, as it did.
#[test]
fn a_forge_does_not_begin_its_bout_because_somebody_arrived() {
    let at = |x: f32| Listener {
        pos: Vec3::new(x, 0.0, 0.0),
        yaw: 0.0,
    };
    let forge = Vec3::new(0.0, 160.0, 0.0);
    let first = |air: &mut Air, x: f32| {
        (1..60 * 20)
            .find(|_| {
                air.frame(1.0 / 60.0, at(x), 32);
                air.out.iter().any(|c| {
                    matches!(
                        c,
                        Command::AirCue {
                            cue: Cue::Anvil,
                            ..
                        }
                    )
                })
            })
            .map(|f| f as f32 / 60.0)
            .expect("it strikes within its longest pause")
    };
    let mut air = Air::new(false);
    let (mut travels, mut respawns, mut walks) = (Vec::new(), Vec::new(), Vec::new());
    for _ in 0..200 {
        air.quiet();
        air.named("town");
        air.place(&[], &[forge], Vec::new());
        air.frame_out(0.05);
        travels.push(first(&mut air, 0.0));
        air.frame(1.0 / 60.0, at(9_000.0), 32);
        respawns.push(first(&mut air, 0.0));
        // Out of hearing (80 m) and in again over its edge, a step a frame.
        air.frame(1.0 / 60.0, at(2_700.0), 32);
        air.frame(1.0 / 60.0, at(2_560.0), 32);
        walks.push(first(&mut air, 2_500.0));
    }
    let soon = |t: &[f32]| t.iter().filter(|&&s| s <= 1.6).count();
    assert_eq!(soon(&walks), 200, "walked up to");
    // A tenth of 0.2 to 14 s is within 1.6 s.
    for (how, t) in [("travel", &travels), ("respawn", &respawns)] {
        assert!(
            soon(t) <= 40,
            "{how}: {} of 200 struck at the arrival",
            soon(t)
        );
        assert!(t.iter().any(|&s| s > 10.0), "{how}: anywhere in the pause");
    }
}

/// SOUND.md 3.3: the things of a place sound "from where they stand" to the listener, and
/// while the own body is not in the zone (a join's frames, a travel's) nobody listens. Such
/// a frame handed the air a listener at the map's origin, and what stands about the origin
/// was heard through the screens: in the built town the forge, 803 units off, whose anvil
/// then stepped to its real level when the body came in (review RV3's F4). Three seconds
/// of such frames sound nothing; the frame the body is in, the air begins from nothing.
#[test]
fn no_air_is_heard_until_the_body_is_in_the_zone() {
    let (mut air, fire) = town();
    let (mut blows, mut loops) = (0, 0usize);
    for _ in 0..180 {
        air.frame_out(1.0 / 60.0);
        for c in &air.out {
            match c {
                Command::AirCue { .. } => blows += 1,
                Command::Air(t) if t.patch.is_some() => loops += 1,
                _ => {}
            }
        }
        assert!(air.log.is_empty(), "no `air-at` line without an ear");
    }
    assert_eq!(
        (blows, loops),
        (0, 0),
        "with no body in the zone the air played {blows} one-shots and told {loops} loops"
    );
    // The body is in: the bed and the fire beside it are told, each from nothing (a voice
    // told a patch it does not hold begins at no gain and goes to its own over its line).
    air.frame(
        1.0 / 60.0,
        Listener {
            pos: fire,
            yaw: 0.0,
        },
        32,
    );
    let told = air
        .out
        .iter()
        .filter(|c| matches!(c, Command::Air(t) if t.patch.is_some()))
        .count();
    assert!(told >= 3, "the bed and the fire begin: {told} voices told");
    // Out again (a travel): what was held is told to go out, and nothing else is said.
    air.frame_out(1.0 / 60.0);
    assert!(!air.out.is_empty());
    assert!(
        air.out
            .iter()
            .all(|c| matches!(c, Command::Air(t) if t.patch.is_none())),
        "{:?}",
        air.out
    );
}

/// A place of the country to come: the kind of air with the most bed voices, and four fires
/// about the listener (a camp).
fn camp() -> (Air, Vec3, &'static str) {
    let voices = |k: &table::Kind| -> usize {
        k.beds
            .iter()
            .zip(&BED)
            .filter(|(b, _)| b.is_some())
            .map(|(_, bed)| bed.voices.len())
            .sum()
    };
    let richest = KIND.iter().max_by_key(|k| voices(k)).expect("kinds");
    let mut air = Air::new(false);
    air.named(richest.name);
    let fires: Vec<Vec3> = (0..4)
        .map(|i| Vec3::new(100.0 + 60.0 * i as f32, 80.0 * (i as f32 - 1.5), 0.0))
        .collect();
    air.place(&fires, &[], Vec::new());
    (air, Vec3::ZERO, richest.name)
}

/// SOUND.md 4: "the frame thread never waits for the device, and the device never waits for
/// the frame" (the reviewer's test of review RV3, 2026-12-26, which failed before the two
/// cures: the callback took at most 64 commands a block, and the air told every bed voice
/// again every frame, so at the client's default 250 frames a second the queue never emptied
/// on a device with a long block: every cue was heard late by the time the full queue stood
/// for, and what the queue dropped from its front was lost for good, a `Stop`, a `Quiet`, the
/// mute's `Master`, the music's orders, an air voice's word to go out). On every device the
/// client opens, at every frame rate: a cue waits no longer than two of the device's blocks
/// and a frame, and nothing is dropped. Printed: the table of what waits and how long.
#[test]
fn the_air_s_words_never_outrun_the_device_s_callback() {
    println!(
        "place\tfps\tdevice\tair cmds/frame\tmost waiting\tmarkers lost\tworst wait ms\tdropped"
    );
    let devices: [(&str, (u32, usize)); 5] = [
        ("48k/512", (48_000, 512)),
        ("44.1k/1024", (44_100, 1_024)),
        ("48k/2048", (48_000, 2_048)),
        ("16k/512 (a headset in call mode)", (16_000, 512)),
        ("48k/4096", (48_000, 4_096)),
    ];
    let mut table = Vec::new();
    for fps in [60.0, 144.0, 250.0] {
        for (name, device) in devices {
            let (mut air, at) = town();
            let r = run(&mut air, at, fps, device, 20.0);
            println!(
                "town\t{fps}\t{name}\t{:.1}\t{}\t{}/{}\t{:.0}\t{}",
                r.a_frame, r.most_waiting, r.lost, r.sent, r.worst_ms, r.dropped
            );
            table.push(("town", fps, name, r));
            let (mut air, at, kind) = camp();
            let r = run(&mut air, at, fps, device, 20.0);
            println!(
                "camp ({kind})\t{fps}\t{name}\t{:.1}\t{}\t{}/{}\t{:.0}\t{}",
                r.a_frame, r.most_waiting, r.lost, r.sent, r.worst_ms, r.dropped
            );
            table.push(("camp", fps, name, r));
        }
    }
    let mut wrong = Vec::new();
    for (place, fps, name, r) in &table {
        let (rate, period) = devices.iter().find(|d| d.0 == *name).expect("device").1;
        let allowed = 2.0 * period as f64 / f64::from(rate) * 1000.0 + 1000.0 / fps + 1.0;
        if r.lost > 0 || r.dropped > 0 || r.worst_ms > allowed {
            wrong.push(format!(
                "{place} at {fps} fps on {name}: {} of {} markers lost, {} commands dropped, a cue waited {:.0} ms (two blocks and a frame: {allowed:.0} ms)",
                r.lost, r.sent, r.dropped, r.worst_ms
            ));
        }
        // The air's own part of the cure: no more words a second than its voices' fifty each.
        let a_second = r.a_frame * fps;
        if a_second > SLOTS as f64 / TELL_SECS {
            wrong.push(format!(
                "{place} at {fps} fps on {name}: the air said {a_second:.0} words a second"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "the queue falls behind:\n{}",
        wrong.join("\n")
    );
}

/// The valley's things that sound (`assets/land/valley/entities.map.txt`: the bell, the
/// mill's wheel and weir, the Spring's fall and the Narrows' fall), placed as a map's
/// `gm_sound`s are, with the reach and gain each says.
fn valley() -> (Air, Vec<gm_bsp::air::AirSound>) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/land/valley/entities.map.txt"
    );
    let text = std::fs::read_to_string(path).expect("the valley's places");
    let entities = gm_bsp::entity::parse_entities(&text).expect("they parse");
    let sounds = gm_bsp::air::air_in(&entities).sounds;
    let mut air = Air::new(false);
    air.named("vale");
    air.place(&[], &[], Vec::new());
    air.place_sounds(&sounds);
    (air, sounds)
}

/// The one-shots of a frame: `(patch, left, right)`.
fn shots_of(air: &Air) -> Vec<(Cue, f32, f32)> {
    air.out
        .iter()
        .filter_map(|c| match c {
            Command::AirCue {
                cue, left, right, ..
            } => Some((*cue, *left, *right)),
            _ => None,
        })
        .collect()
}

/// The loops a thing holds this frame: `(patch, pitch, left, right)`.
fn loops_of(air: &Air, thing: usize) -> Vec<(Cue, f32, f32, f32)> {
    (0..SLOTS)
        .filter(|&s| matches!(air.holds[s], Some(Key::Thing(i, _)) if usize::from(i) == thing))
        .filter_map(|s| air.told[s])
        .filter_map(|t| t.patch.map(|p| (p, t.pitch, t.left, t.right)))
        .collect()
}

/// SOUND.md 3.3 (since 2026-12-27): the valley's five `gm_sound`s are five things of the
/// table where they stand; each fall, heard from beside it, takes its three loops (the roar
/// and two of water) at its own gain, and beyond eight times its reach adds nothing; the
/// wheel's paddles are heard by the mill and not from 100 m off.
#[test]
fn the_valley_s_falls_wheel_and_bell_sound_where_they_stand() {
    let (mut air, sounds) = valley();
    let names: Vec<&str> = sounds.iter().map(|s| s.thing.as_str()).collect();
    assert_eq!(names, ["bell", "wheel", "falls", "falls", "falls"]);
    assert_eq!(air.things.len(), 5);
    let dt = 1.0 / 60.0;
    for (i, s) in sounds
        .iter()
        .enumerate()
        .filter(|(_, s)| s.thing == "falls")
    {
        let reach = s.reach.unwrap_or(16.0);
        let gain = s.gain.unwrap_or(1.0);
        // Two metres off, to the listener's left (the listener faces +x).
        let by = Listener {
            pos: s.at + Vec3::new(0.0, -64.0, 0.0),
            yaw: 0.0,
        };
        air.frame(dt, by, 32);
        let held = loops_of(&air, i);
        assert_eq!(held.len(), 3, "fall {i}: {held:?}");
        let near = reach / (reach + 2.0) * gain;
        let (_, pitch, left, right) = held[0];
        assert_eq!(pitch, 2.3, "the roar is the wind high");
        assert!(right < left * 0.2, "on the right: {left} {right}");
        let ear = (left * left + right * right).sqrt();
        assert!((ear - near * 0.3921).abs() < 1e-3, "{ear} {near}");
        // Past eight times its reach (and away from the others): nothing of it.
        let far = Listener {
            pos: s.at + Vec3::new(0.0, -(8.0 * reach * 32.0 + 64.0), 0.0),
            yaw: 0.0,
        };
        air.frame(dt, far, 32);
        assert!(loops_of(&air, i).is_empty(), "fall {i} beyond its hearing");
    }
    // At the mill (two metres from the wheel): its paddles come and its axle with them.
    let wheel = sounds[1].at;
    let mut paddles = 0;
    let mut creaks = 0;
    for _ in 0..60 * 10 {
        air.frame(
            dt,
            Listener {
                pos: wheel + Vec3::new(64.0, 0.0, 0.0),
                yaw: 0.0,
            },
            32,
        );
        for (cue, ..) in shots_of(&air) {
            match cue {
                Cue::Slosh => paddles += 1,
                Cue::Creak => creaks += 1,
                Cue::Bell => {}
                other => panic!("{other:?} at the mill"),
            }
        }
    }
    assert!((15..=17).contains(&paddles), "{paddles} paddles in 10 s");
    assert!((2..=3).contains(&creaks), "{creaks} creaks in 10 s");
    // 100 m from it (past 96 m), no paddle.
    for _ in 0..60 * 3 {
        air.frame(
            dt,
            Listener {
                pos: wheel + Vec3::new(3200.0, 0.0, 0.0),
                yaw: 0.0,
            },
            32,
        );
        assert!(
            !shots_of(&air)
                .iter()
                .any(|s| matches!(s.0, Cue::Slosh | Cue::Creak)),
            "a paddle from 100 m"
        );
    }
}

/// AIR.md 6.6: a paddle every 0.62 s give or take 4 %, the axle once a turn of eight 0.12 s
/// after the turn's first paddle; at most two one-shots a frame.
#[test]
fn a_wheel_turns_a_paddle_every_0_62_s_and_creaks_once_a_turn() {
    let mut air = Air::new(false);
    air.place(&[], &[], Vec::new());
    air.place_sounds(&[gm_bsp::air::AirSound {
        thing: "wheel".into(),
        at: Vec3::new(160.0, 0.0, 0.0),
        reach: None,
        gain: None,
        pitch: None,
        line: Vec::new(),
    }]);
    let dt = 1.0 / 60.0;
    let (mut paddles, mut creaks) = (Vec::new(), Vec::new());
    for f in 0..60 * 60 {
        air.frame(dt, HERE, 32);
        assert!(shots_of(&air).len() <= CUES_A_FRAME);
        for (cue, left, right) in shots_of(&air) {
            let t = f64::from(f) * f64::from(dt);
            assert!((left - right).abs() < 1e-4, "ahead");
            match cue {
                Cue::Slosh => paddles.push(t),
                Cue::Creak => creaks.push(t),
                other => panic!("{other:?}"),
            }
        }
    }
    for w in paddles.windows(2) {
        let gap = w[1] - w[0];
        assert!((0.58..=0.67).contains(&gap), "{gap}");
    }
    let mean = (paddles[paddles.len() - 1] - paddles[0]) / (paddles.len() - 1) as f64;
    assert!((0.6..=0.64).contains(&mean), "{mean}");
    assert_eq!(
        creaks.len(),
        paddles.len().div_ceil(8),
        "{} paddles",
        paddles.len()
    );
    for (k, c) in creaks.iter().enumerate() {
        let after = c - paddles[8 * k];
        assert!((0.1..=0.14).contains(&after), "{after}");
    }
}

/// SOUND.md 3.3, "When a bell rings": coming within its reach, after being outside it (and
/// the bell silent) for five minutes or more, three strokes 2.8 s apart, the first a second
/// later; back within it sooner, nothing; at every whole ten minutes of the world's clock
/// three strokes wherever it is heard, and none where it is not.
#[test]
fn a_bell_rings_on_coming_within_its_reach_and_by_the_world_s_clock() {
    let mut air = Air::new(false);
    air.place(&[], &[], Vec::new());
    let bell = Vec3::new(0.0, 0.0, 1000.0);
    air.place_sounds(&[gm_bsp::air::AirSound {
        thing: "bell".into(),
        at: bell,
        reach: Some(300.0),
        gain: None,
        pitch: None,
        line: Vec::new(),
    }]);
    let m = 32.0;
    let at = |metres: f32| Listener {
        pos: Vec3::new(metres * m, 0.0, 0.0),
        yaw: 0.0,
    };
    let dt = 1.0 / 50.0;
    // The world's clock 1,000 s after a whole ten minutes: no peal of the clock for 200 s.
    let start = 600.0 * 3_000_000.0 + 100.0;
    let mut strokes: Vec<f64> = Vec::new();
    let run = |air: &mut Air, l: Listener, secs: f64, strokes: &mut Vec<f64>| {
        let frames = (secs / f64::from(dt)).round() as usize;
        for _ in 0..frames {
            air.wall = start + air.clock;
            air.frame(dt, l, 32);
            for (cue, left, right) in shots_of(air) {
                assert_eq!(cue, Cue::Bell);
                assert!(left > 0.0 && right > 0.0);
                strokes.push(air.clock);
            }
        }
    };
    // Far off (1 km: heard, but outside its reach) for a minute: silent.
    run(&mut air, at(1000.0), 60.0, &mut strokes);
    assert!(strokes.is_empty(), "{strokes:?}");
    // In (200 m): three strokes, 1 s, 3.8 s and 6.6 s after.
    let came = air.clock;
    run(&mut air, at(200.0), 20.0, &mut strokes);
    let after: Vec<f64> = strokes.iter().map(|t| t - came).collect();
    assert_eq!(after.len(), 3, "{after:?}");
    for (k, a) in after.iter().enumerate() {
        let want = 1.0 + 2.8 * k as f64;
        // (Within the frames it takes to come in and to reach the time: 50 a second.)
        assert!((a - want).abs() <= 0.045, "stroke {k} at {a}, not {want}");
    }
    // Out for two minutes and back: nothing.
    strokes.clear();
    run(&mut air, at(400.0), 120.0, &mut strokes);
    run(&mut air, at(100.0), 10.0, &mut strokes);
    assert!(strokes.is_empty(), "{strokes:?}");
    // The clock's whole ten minutes (at 500 s of the world's 600): three strokes at once,
    // within its reach or not, while it is heard.
    let secs = 500.0 - air.clock - 2.0;
    run(&mut air, at(1500.0), secs, &mut strokes);
    assert!(strokes.is_empty());
    run(&mut air, at(1500.0), 10.0, &mut strokes);
    assert_eq!(strokes.len(), 3, "{strokes:?}");
    assert!((strokes[0] - 500.0).abs() <= 0.045, "{}", strokes[0]);
    assert!((strokes[2] - strokes[1] - 2.8).abs() <= 0.045);
    // Out of hearing (2.5 km, past eight times 300 m) at the next ten minutes: nothing; and
    // coming within its reach then, having been out of it for over five minutes, rings it.
    strokes.clear();
    let secs = 1100.0 - air.clock + 5.0;
    run(&mut air, at(2500.0), secs, &mut strokes);
    assert!(strokes.is_empty(), "{strokes:?}");
    let came = air.clock;
    run(&mut air, at(50.0), 10.0, &mut strokes);
    assert_eq!(strokes.len(), 3, "{strokes:?}");
    assert!((strokes[0] - came - 1.0).abs() <= 0.045);
}

/// SOUND.md 3.3 (since 2026-12-27): running water is heard from the loudest point of all the
/// lines that say it (one stream), from the stretches of the nine bins about the listener:
/// the same point a search of every stretch finds; louder where it runs faster; nothing
/// beyond eight times its reach of every line; still water says no line and is silent.
#[test]
fn running_water_is_heard_along_its_banks_from_its_loudest_point() {
    let mut air = Air::new(false);
    air.place(&[], &[], Vec::new());
    let line = |x0: f32, y0: f32, n: usize| -> Vec<[f32; 2]> {
        // A winding channel 4 m wide, a corner every 2 m along it, as a closed outline.
        let mid: Vec<[f32; 2]> = (0..n)
            .map(|k| {
                let x = x0 + 64.0 * k as f32;
                [x, y0 + 400.0 * (x / 1500.0).sin()]
            })
            .collect();
        let mut o: Vec<[f32; 2]> = mid.iter().map(|p| [p[0], p[1] - 64.0]).collect();
        o.extend(mid.iter().rev().map(|p| [p[0], p[1] + 64.0]));
        o
    };
    let fast = line(0.0, 0.0, 200);
    let slow = line(0.0, 6000.0, 200);
    let sound = |l: &Vec<[f32; 2]>, gain: f32| gm_bsp::air::AirSound {
        thing: "stream".into(),
        at: Vec3::new(l[0][0], l[0][1], 0.0),
        reach: None,
        gain: Some(gain),
        pitch: None,
        line: l.clone(),
    };
    air.place_sounds(&[sound(&fast, 1.0), sound(&slow, 0.63)]);
    assert_eq!(air.things.len(), 1, "one stream for all its lines");
    assert_eq!(air.lines.len(), 1);
    let segs: Vec<Seg> = air.lines[0].segs.clone();
    let mut rng = 0x1234_5678_u32;
    let mut draw = || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        (rng >> 8) as f32 / (1u32 << 24) as f32
    };
    let mut heard = 0;
    for _ in 0..400 {
        let from = Vec3::new(draw() * 13_000.0, draw() * 8000.0 - 1000.0, 50.0);
        let found = air.lines[0].loudest(from, 12.0);
        // Every stretch, the long way.
        let want = segs
            .iter()
            .map(|s| {
                let p = nearest(*s, from);
                (p, table::falloff(p.distance(from) / 32.0, 12.0) * s.gain)
            })
            .filter(|(_, g)| *g > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1));
        match (found, want) {
            (None, None) => {}
            (Some((p, _)), Some((q, _))) => {
                heard += 1;
                assert!(p.distance(q) < 1.0, "{from}: {p} against {q}");
            }
            other => panic!("{from}: {other:?}"),
        }
    }
    assert!(heard > 50, "{heard} of 400 points hear the water");
    // Ten metres from the fast bank and from the slow one: the slow is 4 dB under.
    let dt = 1.0 / 60.0;
    // (A held voice is told again no sooner than 20 ms after: a few frames.)
    let level = |air: &mut Air, pos: Vec3| -> f32 {
        for _ in 0..4 {
            air.frame(dt, Listener { pos, yaw: 0.0 }, 32);
        }
        loops_of(air, 0)
            .iter()
            .map(|(_, _, l, r)| l * l + r * r)
            .sum::<f32>()
            .sqrt()
    };
    let bank = |l: &Vec<[f32; 2]>| Vec3::new(l[100][0], l[100][1] - 320.0, 0.0);
    let f = level(&mut air, bank(&fast));
    let s = level(&mut air, bank(&slow));
    let db = 20.0 * (s / f).log10();
    assert!((-4.2..=-3.8).contains(&db), "{db} dB");
    // At 10 m: 12 / (12 + 10) of the stream's own, its two voices.
    let own = (0.4314_f32.powi(2) + 0.4336_f32.powi(2)).sqrt();
    assert!((f - own * 12.0 / 22.0).abs() < 0.02, "{f}");
    // 110 m from every line (past eight times 12 m): nothing.
    let away = Vec3::new(fast[100][0], -4000.0, 0.0);
    assert_eq!(level(&mut air, away), 0.0);
}

/// SOUND.md 3.3 (since 2026-12-27): an offline land says its zone's word every frame; the
/// same word again changes nothing, and after a zone is left (`quiet`) it places its kinds
/// again.
#[test]
fn the_same_word_again_changes_nothing_until_the_place_is_left() {
    let mut air = Air::new(false);
    air.named("vale");
    let vale = air.kinds.clone();
    assert_eq!(vale.len(), 1);
    air.named("vale");
    assert_eq!(air.kinds, vale);
    air.named("wood");
    assert_ne!(air.kinds, vale);
    air.quiet();
    assert!(air.kinds.is_empty());
    air.named("wood");
    assert_eq!(air.kinds.len(), 1, "placed again after the place was left");
}

/// By hand: what the air's frame costs walking along a stream of the country's size (about
/// 8,000 stretches, the valley's bed, two falls and a wheel near), against the same walk with
/// no water placed (SOUND.md 3.3: "nothing may show in the frame time").
/// `cargo test --release -p gm-client --bin gm-client a_frame_along_the_stream -- --ignored --nocapture`
#[test]
#[ignore = "a measure of time, by hand"]
fn a_frame_along_the_stream_costs_microseconds() {
    use web_time::Instant;
    let line = |x0: f32, y0: f32, n: usize| -> Vec<[f32; 2]> {
        let mid: Vec<[f32; 2]> = (0..n)
            .map(|k| {
                let x = x0 + 64.0 * k as f32;
                [x, y0 + 400.0 * (x / 1500.0).sin()]
            })
            .collect();
        let mut o: Vec<[f32; 2]> = mid.iter().map(|p| [p[0], p[1] - 64.0]).collect();
        o.extend(mid.iter().rev().map(|p| [p[0], p[1] + 64.0]));
        o
    };
    let sounds: Vec<gm_bsp::air::AirSound> = (0..20)
        .map(|k| {
            let l = line(0.0, 3000.0 * k as f32, 200);
            gm_bsp::air::AirSound {
                thing: "stream".into(),
                at: Vec3::new(l[0][0], l[0][1], 0.0),
                reach: None,
                gain: Some(0.8),
                pitch: None,
                line: l,
            }
        })
        .collect();
    let point = |thing: &str, x: f32| gm_bsp::air::AirSound {
        thing: thing.into(),
        at: Vec3::new(x, 300.0, 0.0),
        reach: None,
        gain: None,
        pitch: None,
        line: Vec::new(),
    };
    for with_water in [false, true] {
        let mut air = Air::new(false);
        air.named("vale");
        air.place(&[], &[], Vec::new());
        let mut placed = vec![
            point("falls", 2000.0),
            point("falls", 6000.0),
            point("wheel", 4000.0),
        ];
        if with_water {
            placed.extend(sounds.iter().cloned());
        }
        air.place_sounds(&placed);
        let frames = 20_000;
        let t = Instant::now();
        for f in 0..frames {
            // A runner along the bank, 10 m off: 6 m/s at 250 frames a second.
            let x = f as f32 * 0.77;
            let pos = Vec3::new(x, 400.0 * (x / 1500.0).sin() - 384.0, 50.0);
            air.frame(1.0 / 250.0, Listener { pos, yaw: 0.0 }, 32);
        }
        let us = t.elapsed().as_secs_f64() * 1e6 / f64::from(frames);
        println!(
            "water placed: {with_water}; {} stretches; {us:.2} us a frame",
            air.lines.iter().map(|l| l.segs.len()).sum::<usize>()
        );
    }
}

#[test]
fn every_zone_of_a_land_names_an_air_the_game_has() {
    let lands = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/land");
    let mut named = Vec::new();
    for land in ["valley", "pair", "six"] {
        let file = std::fs::read_to_string(format!("{lands}/{land}/params.toml")).expect(land);
        for line in file.lines() {
            let Some(names) = line.strip_prefix("gm_ambience = ") else {
                continue;
            };
            let names = names.split('"').nth(1).expect("a word in quotes");
            let mut air = Air::new(false);
            air.by_name("town");
            air.named(names);
            let kinds = air.here(HERE.pos);
            let said: Vec<&str> = kinds.iter().map(|(k, _)| KIND[*k].name).collect();
            assert_eq!(said.join(","), names, "{land}");
            named.push(format!("{land}: {names}"));
        }
    }
    assert_eq!(
        named[..3],
        ["valley: vale", "pair: wind", "pair: murmur,wind"]
    );
    assert_eq!(named.len(), 9);
}
