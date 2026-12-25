//! Review RA3 (2026-12-25) of "the first kit is heard": tests that show its findings. Each
//! `ra3_k*` test fails on a35e4b3c and says in its message what it found (REVIEW.md names
//! them); `ra3_what_a_frame_pays_with_sixteen_casting` is a measurement, by hand. Scenes are
//! heard by the committed bundle's own sets (her rows name them), as `kit.rs` hears its scene.

use glam::Vec3;
use gm_core::build::{Build, Sheet};
use gm_core::sim::{Action, anim, test_content};
use gm_core::tick::TickRate;
use gm_model::sound::Beat;

use super::cues::{Blow, Heard, Kind, OwnCast, OwnNow, Rule, Sample, Scene, Struck};
use super::sets::{Book, Of};
use super::synth::Cue;

fn id(key: &str) -> u16 {
    test_content::pack(TickRate::COMBAT)
        .find(key)
        .expect("in the test pack")
        + 1
}

/// The own Sorceress's kit, as `kit.rs` has it.
fn her_kit(rate: TickRate) -> Sheet {
    let pack = test_content::pack(rate);
    let find = |key: &str| pack.find(key).expect("in the test pack");
    let build = Build {
        primary: find("firebolt"),
        secondary: find("flame_burst"),
        guard: Some(find("parry")),
        actives: vec![find("haste"), find("fireball"), find("seal_of_silence")],
        ..test_content::phase2_build(&pack)
    };
    Sheet::new(build, &pack, 0)
}

fn slot(sheet: &Sheet, key: &str) -> u8 {
    let id = id(key);
    sheet
        .kit
        .abilities
        .iter()
        .position(|a| a.id.0 == id)
        .expect("in her kit") as u8
}

/// A scene that hears by the committed bundle's sets, at `rate`, the own body her kit.
fn scene(rate: TickRate) -> (Scene, Sheet) {
    let pack = test_content::pack(rate);
    let mut s = Scene::new(rate.dt());
    s.book = Book::shipped(Some(&pack));
    let sheet = her_kit(rate);
    s.book.kit(&sheet.kit);
    (s, sheet)
}

fn body(id: u32, tick: u32, pos: Vec3, stance: u8, acting: u16) -> Sample {
    Sample {
        id,
        kind: Kind::Body,
        tick,
        pos,
        anim: stance,
        on_ground: true,
        owner: 0,
        harmful: false,
        dir: Vec3::ZERO,
        shot: 0,
        acting: if anim::acts(stance) { acting } else { 0 },
        def: 0,
        status: 0,
        radius: 0.0,
        acted: 0,
    }
}

fn bolt(id: u32, tick: u32, owner: u32, pos: Vec3, dir: Vec3, shot: u32) -> Sample {
    Sample {
        kind: Kind::Projectile,
        owner,
        harmful: true,
        dir,
        shot,
        ..body(id, tick, pos, 0, 0)
    }
}

fn area(id: u32, tick: u32, owner: u32, pos: Vec3) -> Sample {
    Sample {
        kind: Kind::Area,
        owner,
        harmful: true,
        // (Its largest extent, as the wire says it since the cure of M2: a Fireball's sphere.)
        radius: 96.0,
        ..body(id, tick, pos, 0, 0)
    }
}

fn me() -> OwnNow {
    OwnNow {
        id: 1,
        pos: Vec3::new(0.0, 0.0, 24.0),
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

/// What a frame heard, as (rule, beat, patch, pitch).
fn said(h: &[Heard]) -> Vec<(Rule, u8, Cue, f32)> {
    h.iter()
        .filter(|h| !h.layer)
        .map(|h| (h.rule, h.beat, h.cue, h.pitch))
        .collect()
}

const CAUGHT: [(u32, f32, f32); 3] = [(4, 500.0, 0.0), (5, 540.0, 60.0), (6, 520.0, -70.0)];

/// K10. The zone tells a Fireball's blows on the tick its bolt lands: the bolt's own hit
/// and its area's blow on every body it harms (gm-core's
/// `ra3_a_fireball_s_area_strikes_on_the_tick_its_bolt_lands`: +0 Projectile, +0 Area, +0
/// Area; a body at the sphere's edge takes nothing and is told no blow), and the Burn it
/// lays pulses on the zone's clock after (here 16 ticks on, as in that test). `caught_by`
/// plays nothing for a word within two ticks of a bursting bolt's area ("the bolt's own
/// hit") and `caught` for one within 0.4 s. So of three bodies (4: the bolt's own; 5: 32
/// units off, harmed by the area; 6: 72 units off, at its edge, only set alight) her set's
/// `caught` ("each hit's word; the nearest three") is heard for none as the Fireball
/// bursts, and a quarter of a second later for the one body the area did not harm.
#[test]
fn ra3_k10_a_fireball_s_catch_is_silent_and_its_burn_s_pulse_is_the_catch() {
    let spots = [
        (4u32, 500.0f32, 0.0f32),
        (5, 520.0, 25.0),
        (6, 540.0, -60.0),
    ];
    let mut found = Vec::new();
    for own in [false, true] {
        let (mut s, sheet) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let fireball = id("fireball");
        let slot = slot(&sheet, "fireball");
        let by = if own { 1 } else { 3 };
        let her = Vec3::new(0.0, 0.0, 24.0);
        s.own(0.0, me(), &[], &[]);
        for (who, x, y) in spots {
            s.sample(body(who, 90, Vec3::new(x, y, 24.0), anim::IDLE, 0));
        }
        if !own {
            s.sample(body(3, 99, her, anim::IDLE, 0));
        }
        let lands = 168;
        let (mut at_landing, mut at_pulse) = (Vec::new(), Vec::new());
        for k in 100..=lands + 40 {
            if own {
                if k == 100 {
                    s.own_casts(&[(100, OwnCast::Began(slot))]);
                }
                let let_go = [(126, fire(slot))];
                let actions: &[(u32, Action)] = if k == 126 { &let_go } else { &[] };
                s.own(k as f32 / 64.0, me(), &[], actions);
                if k == lands {
                    s.landed((Vec3::new(484.0, 0.0, 40.0), 126));
                }
            } else {
                let cast = (100..=125).contains(&k);
                let stance = if cast { anim::CAST } else { anim::IDLE };
                s.sample(body(3, k, her, stance, fireball));
                if (126..lands).contains(&k) {
                    let x = 30.0 + (k - 126) as f32 * 900.0 / 64.0;
                    s.sample(bolt(41, k, 3, Vec3::new(x, 0.0, 40.0), Vec3::X, 0));
                }
            }
            for (who, x, y) in spots {
                s.sample(body(who, k, Vec3::new(x, y, 24.0), anim::IDLE, 0));
            }
            let word = |who: u32, tick: u32| {
                let (_, x, y) = spots[who as usize - 4];
                Struck::Body {
                    id: who,
                    by,
                    at: Vec3::new(x, y, 32.0),
                    tick,
                    blow: Blow::HIT,
                }
            };
            if k == lands {
                // As the zone tells them (the words come just before their tick's
                // snapshot): the bolt's hit on 4, the area's blows on 4 and on 5.
                for who in [4, 4, 5] {
                    s.struck(word(who, lands - 1));
                }
                if !own {
                    s.removed(41, &|_, _| false);
                }
                s.sample(area(50, lands, by, Vec3::new(484.0, 0.0, 40.0)));
            }
            if k == lands + 16 {
                // The Burn's first pulse, on all three.
                for who in [4, 5, 6] {
                    s.struck(word(who, lands + 15));
                }
            }
            let caught: Vec<u32> = s
                .take(o)
                .iter()
                .filter(|h| h.beat == Beat::Caught as u8)
                .map(|h| h.key)
                .collect();
            if k < lands + 8 {
                at_landing.extend(caught);
            } else {
                at_pulse.extend(caught);
            }
        }
        found.push((own, at_landing, at_pulse));
    }
    // How often, by when the zone's pulse falls after the landing (another's Fireball).
    let mut by_phase = [0u32; 4];
    for after in 1..=64u32 {
        let (mut s, _) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let her = Vec3::new(0.0, 0.0, 24.0);
        s.sample(body(3, 99, her, anim::IDLE, 0));
        let lands = 168;
        let mut heard: Vec<(bool, u32)> = Vec::new();
        for k in 100..=lands + 70 {
            let cast = (100..=125).contains(&k);
            let stance = if cast { anim::CAST } else { anim::IDLE };
            s.sample(body(3, k, her, stance, id("fireball")));
            for (who, x, y) in spots {
                s.sample(body(who, k, Vec3::new(x, y, 24.0), anim::IDLE, 0));
            }
            let word = |who: u32, tick: u32| {
                let (_, x, y) = spots[who as usize - 4];
                Struck::Body {
                    id: who,
                    by: 3,
                    at: Vec3::new(x, y, 32.0),
                    tick,
                    blow: Blow::HIT,
                }
            };
            if k == lands {
                for who in [4, 4, 5] {
                    s.struck(word(who, lands - 1));
                }
                s.sample(area(50, lands, 3, Vec3::new(484.0, 0.0, 40.0)));
            }
            if k == lands + after {
                for who in [4, 5, 6] {
                    s.struck(word(who, lands + after - 1));
                }
            }
            let h = s.take(o);
            heard.extend(
                h.iter()
                    .filter(|h| h.beat == Beat::Caught as u8)
                    .map(|h| (k < lands + after, h.key)),
            );
        }
        let at_landing = heard.iter().filter(|h| h.0).count();
        let harmed = heard.iter().filter(|h| !h.0 && h.1 != 6).count();
        let edge = heard.iter().filter(|h| !h.0 && h.1 == 6).count();
        by_phase[0] += (at_landing > 0) as u32;
        by_phase[1] += (harmed > 0) as u32;
        by_phase[2] += (edge > 0) as u32;
        by_phase[3] += (!heard.is_empty()) as u32;
    }
    let sweep = format!(
        "of the 64 ticks of a second the pulse can fall on after the landing: a `caught` as \
         it bursts in {}, at the pulse on a body the area harmed in {}, on the body at its \
         edge in {}, any `caught` at all in {}",
        by_phase[0], by_phase[1], by_phase[2], by_phase[3]
    );
    println!("{sweep}");
    for (own, at_landing, at_pulse) in &found {
        assert!(
            at_landing.contains(&5) && at_pulse.is_empty(),
            "{}: `caught` as the Fireball bursts on bodies {at_landing:?} (the area harmed 4 \
             and 5); a quarter of a second on, at its Burn's pulse, on bodies {at_pulse:?} \
             (6 is the one it did not harm); {sweep}",
            if *own {
                "the own Fireball"
            } else {
                "another's Fireball"
            }
        );
    }
}

/// K1, another body. SOUND.md 3: another body's area is heard by "what its owner last acted
/// ... read when its first sample is". Another Sorceress lets a Fireball go (900 u/s),
/// begins a Firebolt while it flies (cast 0.2 s, cooldown 1.2 s: how her kit is played), and
/// the Fireball bursts on a wall. By her set: the burst (`fire_impact` at 0.8 with the thump
/// under it) and the roar of its flight stopped there (`travel`'s `stop`). Heard instead:
/// the Firebolt's small `impact` (at 1.25, gain 0.55) where the Fireball burst, and the roar
/// not stopped.
#[test]
fn ra3_k1_another_s_fireball_bursts_as_the_firebolt_cast_while_it_flew() {
    let mut found = Vec::new();
    for firebolt_between in [false, true] {
        let (mut s, _) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let (fireball, firebolt) = (id("fireball"), id("firebolt"));
        let her = Vec3::new(0.0, 300.0, 24.0);
        let wall = |from: Vec3, to: Vec3| from.x < 600.0 && to.x >= 600.0;
        s.sample(body(3, 99, her, anim::IDLE, 0));
        let mut travel = 0;
        let mut heard = Vec::new();
        let mut stopped = Vec::new();
        for k in 100..=175u32 {
            let (stance, acting) = match k {
                100..=125 => (anim::CAST, fireball),
                130..=142 if firebolt_between => (anim::CAST, firebolt),
                _ => (anim::IDLE, 0),
            };
            s.sample(body(3, k, her, stance, acting));
            // Her Fireball: 900 u/s along +x, on the wall at x = 600 on tick 168.
            if (126..=167).contains(&k) {
                let x = 30.0 + (k - 126) as f32 * 900.0 / 64.0;
                s.sample(bolt(41, k, 3, Vec3::new(x, 300.0, 40.0), Vec3::X, 0));
            }
            // Her Firebolt, off the other way.
            if firebolt_between && (143..=175).contains(&k) {
                let y = 300.0 + 30.0 + (k - 143) as f32 * 1400.0 / 64.0;
                s.sample(bolt(42, k, 3, Vec3::new(0.0, y, 40.0), Vec3::Y, 0));
            }
            if k == 168 {
                s.removed(41, &wall);
                s.sample(area(50, 168, 3, Vec3::new(590.0, 300.0, 40.0)));
            }
            let h = s.take(o);
            if let Some(t) = h.iter().find(|h| h.beat == Beat::Travel as u8) {
                travel = t.voice;
            }
            if k >= 160 {
                heard.extend(
                    h.iter()
                        .filter(|h| !h.layer)
                        .map(|h| (h.rule, h.cue, h.pitch, h.gain)),
                );
            }
            stopped.extend(s.stops().into_iter().map(|(v, _)| v));
        }
        assert_ne!(
            travel, 0,
            "the Fireball's flight is a voice that can be stopped"
        );
        let burst: Vec<_> = heard
            .iter()
            .filter(|c| c.0 == Rule::AreaMade)
            .map(|c| (c.1, c.2, c.3))
            .collect();
        found.push((burst, stopped.contains(&travel)));
    }
    let fireball_s = (vec![(Cue::FireImpact, 0.8, 1.0)], true);
    assert_eq!(
        found[0], fireball_s,
        "alone: the Fireball's burst, its flight stopped"
    );
    assert_eq!(
        found[1], fireball_s,
        "a Firebolt begun while the Fireball flew: (the burst's patch, pitch and gain; the \
         flight's voice stopped)"
    );
}

/// K1, the own body. SOUND.md 3: a word of a hit is heard by "the own hand's last action".
/// The own Fireball is in the air; the own Firebolt is let go while it flies. What the
/// Fireball's area then does to bodies is looked up in the Firebolt's set, which has
/// neither `caught` nor `hit`. (The words here are stamped five ticks after the area, as
/// the Burn's pulse that is today's only `caught` of a Fireball is: K10. Once the area's
/// own blows are heard, this is what silences them.)
#[test]
fn ra3_k1_the_own_fireball_s_catch_is_heard_by_the_firebolt_let_go_while_it_flew() {
    let mut found = Vec::new();
    for firebolt_between in [false, true] {
        let (mut s, sheet) = scene(TickRate::COMBAT);
        let (fireball, firebolt) = (slot(&sheet, "fireball"), slot(&sheet, "firebolt"));
        let o = Vec3::ZERO;
        s.own(0.0, me(), &[], &[]);
        for (who, x, y) in CAUGHT {
            s.sample(body(who, 90, Vec3::new(x, y, 24.0), anim::IDLE, 0));
        }
        // The Fireball: cast from tick 100, let go on 126.
        s.own_casts(&[(100, OwnCast::Began(fireball))]);
        s.own(0.1, me(), &[], &[]);
        s.take(o);
        s.own(0.5, me(), &[], &[(126, fire(fireball))]);
        s.take(o);
        if firebolt_between {
            s.own_casts(&[(130, OwnCast::Began(firebolt))]);
            s.own(0.6, me(), &[], &[]);
            s.take(o);
            s.own(0.8, me(), &[], &[(143, fire(firebolt))]);
            s.take(o);
        }
        // The Fireball's drawn flight ends among the bodies (500 units: 0.56 s after 126).
        s.own(1.1, me(), &[], &[]);
        s.landed((Vec3::new(480.0, 0.0, 32.0), 126));
        let burst = said(&s.take(o));
        assert_eq!(
            burst,
            [(
                Rule::OwnBoltEnd,
                Beat::ImpactBody as u8,
                Cue::FireImpact,
                0.8
            )],
            "the burst is the Fireball's by its own shot, either way"
        );
        for (who, x, y) in CAUGHT {
            s.struck(Struck::Body {
                id: who,
                by: 1,
                at: Vec3::new(x, y, 32.0),
                tick: 169,
                blow: Blow::HIT,
            });
        }
        let mut caught = said(&s.take(o));
        s.sample(area(60, 164, 1, Vec3::new(480.0, 0.0, 0.0)));
        caught.extend(said(&s.take(o)));
        found.push(caught);
    }
    let n = |i: usize| {
        found[i]
            .iter()
            .filter(|c| c.1 == Beat::Caught as u8 && c.2 == Cue::FireImpact)
            .count()
    };
    assert_eq!(n(0), 3, "alone, three bodies caught: {:?}", found[0]);
    assert_eq!(
        n(1),
        3,
        "a Firebolt let go while the Fireball flew: the three are looked up in the \
         Firebolt's set and heard as {:?}",
        found[1]
    );
}

/// K2. `caught_by` takes for a body an area caught every word of a hit of that striker
/// within 0.4 s either side of her area's first sample (while what she last acted is a
/// catching row). A Burn pulses on the zone's clock, once a second on the tick whose
/// quarter-second count is 3 (`Zone::pulse_dots`, `now.is_multiple_of(dot_interval())`:
/// ticks 48, 112, 176, ... at 64 Hz), whenever the area lands. Here a body burns from an
/// earlier Firebolt of hers, 900 units away from her and behind her; she then casts Flame
/// Burst (a cone of 220 units ahead of her) at every phase of the zone's second. The burning
/// body is nowhere near the cone, and nobody is in it: no `caught` should be heard.
#[test]
fn ra3_k2_a_burn_s_pulse_near_an_area_s_landing_is_heard_as_a_body_caught() {
    let firebolt = id("firebolt");
    let her = Vec3::new(200.0, 0.0, 24.0);
    let burning = Vec3::new(-700.0, 0.0, 24.0);
    let mut lines = Vec::new();
    let mut total = 0;
    // Her Flame Burst (a cast of 13 ticks) and her Seal (26 ticks), each after a Firebolt.
    for key in ["flame_burst", "seal_of_silence"] {
        let area_s = id(key);
        let mut wrong = Vec::new();
        let mut apart = Vec::new();
        for phase in 0..64u32 {
            let (mut s, _) = scene(TickRate::COMBAT);
            let o = Vec3::ZERO;
            let cast = s.book.cast_ticks(Of::Pack(area_s));
            // Her area lands on this tick.
            let lands = 640 + phase;
            let mut caught = 0;
            for k in 500..=lands + 64 {
                let (stance, acting) = match k {
                    510..=522 => (anim::CAST, firebolt),
                    _ if (lands - cast..lands).contains(&k) => (anim::CAST, area_s),
                    _ => (anim::IDLE, 0),
                };
                // The zone's word of the Burn's pulse on the burning body: by her (the
                // Burn's source), on the pulse's tick, shown when the render tick reaches
                // its stamp.
                if k % 64 == 48 {
                    s.struck(Struck::Body {
                        id: 9,
                        by: 3,
                        at: burning + Vec3::Z * 8.0,
                        tick: k - 1,
                        blow: Blow::HIT,
                    });
                }
                s.sample(body(3, k, her, stance, acting));
                s.sample(body(9, k, burning, anim::IDLE, 0));
                if k == lands {
                    s.sample(area(50, k, 3, her + Vec3::X * 110.0));
                }
                let h = s.take(o);
                caught += h
                    .iter()
                    .filter(|h| h.beat == Beat::Caught as u8 && h.key == 9)
                    .count();
            }
            if caught > 0 {
                // The pulse nearest the landing, in ticks (negative: before it).
                let near = (0..4)
                    .map(|n| (lands as i32 / 64 - 1 + n) * 64 + 48 - lands as i32)
                    .min_by_key(|d| d.abs())
                    .unwrap();
                wrong.push(phase);
                apart.push(near);
            }
        }
        let (lo, hi) = (
            apart.iter().min().copied().unwrap_or(0),
            apart.iter().max().copied().unwrap_or(0),
        );
        total += wrong.len();
        lines.push(format!(
            "{key}: in {} of 64 phases of the zone's second (its pulse {lo} to {hi} ticks \
             from the area's landing)",
            wrong.len()
        ));
    }
    assert_eq!(
        total,
        0,
        "a body burning 900 units from her, outside her area, is heard as `caught` by it:\n{}",
        lines.join("\n")
    );
}

/// K2, the body the area did catch: its own Burn's first pulse, laid by this very area, comes
/// on the zone's clock too, 1 to 64 ticks after the landing. Between 0.3 s (the gap of a
/// body's hits) and 0.4 s (the window) it is a second `caught` of the same body.
#[test]
fn ra3_k2_a_caught_body_s_own_first_pulse_is_caught_again() {
    let flame = id("flame_burst");
    let her = Vec3::new(200.0, 0.0, 24.0);
    let dummy = Vec3::new(330.0, 0.0, 24.0);
    let mut twice = Vec::new();
    for phase in 0..64u32 {
        let (mut s, _) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let lands = 640 + phase;
        let mut caught = 0;
        for k in 600..=lands + 64 {
            let (stance, acting) = if (lands - 13..lands).contains(&k) {
                (anim::CAST, flame)
            } else {
                (anim::IDLE, 0)
            };
            // The area's blow on the dummy, then its Burn's pulses from the next quarter 3.
            let pulse = k > lands && k % 64 == 48;
            if k == lands || pulse {
                s.struck(Struck::Body {
                    id: 9,
                    by: 3,
                    at: dummy + Vec3::Z * 8.0,
                    tick: k - 1,
                    blow: Blow::HIT,
                });
            }
            s.sample(body(3, k, her, stance, acting));
            s.sample(body(9, k, dummy, anim::IDLE, 0));
            if k == lands {
                s.sample(area(50, k, 3, her + Vec3::X * 110.0));
            }
            let h = s.take(o);
            caught += h.iter().filter(|h| h.beat == Beat::Caught as u8).count();
        }
        assert!(caught >= 1, "phase {phase}: the catch itself is heard");
        if caught > 1 {
            twice.push(phase);
        }
    }
    assert!(
        twice.is_empty(),
        "in {} of 64 phases of the zone's second the one body her Flame Burst caught is heard \
         caught twice: phases {twice:?}",
        twice.len()
    );
}

/// K3. SOUND.md 3: another body's cast "cut likewise when its stance leaves the cast before
/// it could have let it go (its first `CAST` sample's tick and the cast's ticks, with a far
/// band's interval of slack)". With every tick sampled (the near band), for each of her casts
/// and each tick a blow could cut it on: is the cut heard? (`interrupt = "on_damage"`: any
/// blow on her cuts a Firebolt, a Fireball, a Seal, an Ember Flick.)
#[test]
fn ra3_k3_another_body_s_cast_cut_late_is_not_heard_as_cut() {
    let mut table = Vec::new();
    let mut unheard = 0;
    let mut cuts = 0;
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        let pack = test_content::pack(rate);
        for key in [
            "firebolt",
            "flame_burst",
            "fireball",
            "seal_of_silence",
            "fire_blow",
        ] {
            let acting = pack.find(key).unwrap() + 1;
            let book = Book::shipped(Some(&pack));
            let cast = book.cast_ticks(Of::Pack(acting));
            let mut heard_at = Vec::new();
            // Cut `c` ticks into the cast: its stance is `CAST` on ticks 100..100+c, and
            // staggered from 100+c.
            for c in 1..cast {
                let mut s = Scene::new(rate.dt());
                s.book = book.clone();
                let at = Vec3::new(300.0, 0.0, 24.0);
                s.sample(body(3, 99, at, anim::IDLE, 0));
                for k in 100..100 + c {
                    s.sample(body(3, k, at, anim::CAST, acting));
                }
                s.sample(body(3, 100 + c, at, anim::STAGGER, 0));
                let h = s.take(Vec3::ZERO);
                cuts += 1;
                if h.iter().any(|h| h.beat == Beat::Cut as u8) {
                    heard_at.push(c);
                } else {
                    unheard += 1;
                }
            }
            table.push(format!(
                "{} Hz {key}: cast {cast} ticks, a cut heard when it comes on tick {:?} of it \
                 ({} of {})",
                rate.hz(),
                heard_at,
                heard_at.len(),
                cast - 1
            ));
        }
    }
    for line in &table {
        println!("{line}");
    }
    assert_eq!(
        unheard,
        0,
        "{unheard} of {cuts} cuts of another body's cast are not heard as cut:\n{}",
        table.join("\n")
    );
}

/// K4. `sounds.toml`, the `parry` set: `hit = { patch = "hit", pitch = 1.00, gain = 0.80 }`,
/// "the riposte lands: the zone's word of its hit". No rule can play it: the own parry sets
/// no `acted` (`Action::ParryOpened`), another body's `PARRY` carries no `acting`, so the
/// riposte's word is heard by whatever was acted last. Here the own Sorceress let a Firebolt
/// go, then parried a blow; the riposte's word is looked up in the Firebolt's set: silence.
#[test]
fn ra3_k4_the_riposte_s_hit_is_never_the_parry_s() {
    let (mut s, sheet) = scene(TickRate::COMBAT);
    let o = Vec3::ZERO;
    let firebolt = slot(&sheet, "firebolt");
    s.own(0.0, me(), &[], &[]);
    s.sample(body(7, 90, Vec3::new(60.0, 0.0, 24.0), anim::IDLE, 0));
    s.own_casts(&[(100, OwnCast::Began(firebolt))]);
    s.own(0.2, me(), &[], &[(113, fire(firebolt))]);
    s.take(o);
    // Two seconds on: the parry opens, meets a blow, and its riposte lands on the striker.
    s.own(2.0, me(), &[], &[(240, Action::ParryOpened)]);
    s.take(o);
    s.struck(Struck::Parried);
    s.struck(Struck::Body {
        id: 7,
        by: 1,
        at: Vec3::new(60.0, 0.0, 32.0),
        tick: 245,
        blow: Blow::HIT,
    });
    let heard = s.take(o);
    let riposte: Vec<_> = heard
        .iter()
        .filter(|h| h.rule == Rule::WordHit)
        .map(|h| (h.cue, h.gain))
        .collect();
    assert_eq!(
        riposte,
        [(Cue::Hit, 0.8)],
        "the riposte's word, by the parry's set's `hit` line"
    );
}

/// K3, the other way: a cast that ran its course heard as cut. A caster in the far band (a
/// sample every six ticks at 64 Hz, beyond 1,536 units; hearing reaches 2,048) whose one
/// snapshot that first showed the cast was lost: the client's first `CAST` sample is six
/// ticks late (`ClientState::on_snapshot` puts a rest sample of the old stance where the lost
/// one was), the slack is spent, and the stance leaving the cast on its release reads as
/// "before it could have let it go". Every phase of the band's schedule against the cast.
/// (With its cure the bolt the cast lets go is listed as the zone lists a thing: every tick
/// from its first, the release's; a cast that ran its course always makes one.)
#[test]
fn ra3_k3_a_cast_that_ran_its_course_is_cut_when_its_first_sample_was_lost() {
    let pack = test_content::pack(TickRate::COMBAT);
    let mut lines = Vec::new();
    let mut wrong = 0;
    for key in ["firebolt", "fireball"] {
        let acting = pack.find(key).unwrap() + 1;
        let book = Book::shipped(Some(&pack));
        let cast = book.cast_ticks(Of::Pack(acting));
        let mut cut_at = Vec::new();
        // The cast runs on ticks 600..600+cast (its release on 600+cast); the band lists her
        // on ticks `phase + 6n`.
        for phase in 0..6u32 {
            let mut s = Scene::new(TickRate::COMBAT.dt());
            s.book = book.clone();
            let at = Vec3::new(1700.0, 0.0, 24.0);
            let stance = |k: u32| {
                if (600..600 + cast).contains(&k) {
                    anim::CAST
                } else {
                    anim::IDLE
                }
            };
            let listed: Vec<u32> = (0..40).map(|n| 540 + phase + 6 * n).collect();
            // The first listing that shows the cast is lost on its way.
            let lost = *listed.iter().find(|k| stance(**k) == anim::CAST).unwrap();
            let mut last = anim::IDLE;
            let mut heard = Vec::new();
            let mut bolt_from = 600 + cast;
            for &k in &listed {
                // Her bolt, from the release on, a sample every tick to this listing.
                while bolt_from <= k {
                    let flown = (bolt_from - 600 - cast) as f32 * 28.0;
                    let pos = at + Vec3::new(-flown, 0.0, 16.0);
                    s.sample(bolt(60, bolt_from, 3, pos, -Vec3::X, 0));
                    bolt_from += 1;
                }
                if k == lost {
                    continue;
                }
                let now = stance(k);
                if now != last {
                    // (The rest sample: the old stance where the band last listed her.)
                    s.sample(body(3, k - 6, at, last, acting));
                }
                s.sample(body(3, k, at, now, acting));
                last = now;
                heard.extend(s.take(Vec3::ZERO).iter().map(|h| h.beat));
            }
            if heard.contains(&(Beat::Cut as u8)) {
                cut_at.push(phase);
                wrong += 1;
            }
        }
        lines.push(format!(
            "{key} (cast {cast} ticks), the far band, its first sample of the cast lost: heard \
             as cut in {} of 6 phases of the band ({cut_at:?})",
            cut_at.len()
        ));
    }
    assert_eq!(
        wrong,
        0,
        "a cast that ran its course is heard as cut:\n{}",
        lines.join("\n")
    );
}

/// N5 (AP6b): a predicted own area the zone never made was kept (`own_areas`) and silenced a
/// later copy of that slot's area the prediction did not cast. A copy is waited for as long
/// as one can come (`OWN_AREA_SECS`): within it the copy is silent (heard as it was cast),
/// after it a copy is heard as it comes.
#[test]
fn ra3_n5_a_stale_own_area_silences_no_later_copy() {
    let (mut s, sheet) = scene(TickRate::COMBAT);
    let o = Vec3::ZERO;
    let flame = slot(&sheet, "flame_burst");
    let cast = |s: &mut Scene, now: f32, tick: u32| {
        let a = Action::Area {
            ability: flame,
            step: 0,
            target: 0,
        };
        s.own(now, me(), &[], &[(tick, a)]);
        s.take(o)
    };
    let copy = |s: &mut Scene, id: u32, tick: u32| {
        s.sample(Sample {
            def: flame as u32,
            ..area(id, tick, 1, Vec3::new(300.0, 0.0, 0.0))
        });
        s.take(o)
            .iter()
            .filter(|h| h.rule == Rule::AreaMade)
            .count()
    };
    s.own(0.0, me(), &[], &[]);
    // Cast, and its copy half a second on: heard once, as it was cast.
    assert!(!cast(&mut s, 0.2, 113).is_empty());
    s.own(0.7, me(), &[], &[]);
    assert_eq!(copy(&mut s, 70, 145), 0, "the copy of the area cast");
    // Cast, and the zone never makes it; five seconds on a copy the prediction did not cast.
    cast(&mut s, 1.0, 165);
    s.own(6.0, me(), &[], &[]);
    assert!(
        copy(&mut s, 71, 485) > 0,
        "a copy nothing waited for is heard"
    );
}

/// K5. `status/burn`'s `ends` (`fire_out` at 1.2, gain 0.4) has no `most`. A Fireball sets
/// up to eight bodies alight on one tick (`max_targets = 8`), a Flame Burst six; their Burns
/// end on one tick, eight seconds on: eight `fire_out` start in one frame, the frame's whole
/// eight (SOUND.md 3), and whatever else that frame would have started further off is not
/// heard. (Her designer gave the Burn's `pulse` a `most = 2` for the same reason.)
#[test]
fn ra3_k5_eight_burns_end_in_one_frame() {
    use gm_core::vocab::Status;
    let (mut s, _) = scene(TickRate::COMBAT);
    let burn = 1u32 << Status::Burn.index();
    for k in [100u32, 612] {
        for i in 0..8u32 {
            let at = Vec3::new(300.0 + 20.0 * i as f32, 0.0, 24.0);
            s.sample(Sample {
                status: if k == 100 { burn } else { 0 },
                ..body(10 + i, k, at, anim::IDLE, 0)
            });
        }
        // A swordsman 800 units off strikes in the frame the Burns end.
        let sword = id("sword");
        let far = Vec3::new(800.0, 0.0, 24.0);
        let stance = if k == 100 { anim::WINDUP } else { anim::SWING };
        s.sample(body(30, k, far, stance, sword));
    }
    let heard = s.take(Vec3::ZERO);
    let ends = heard.iter().filter(|h| h.beat == Beat::Ends as u8).count();
    let strike = heard
        .iter()
        .filter(|h| h.beat == Beat::Strike as u8)
        .count();
    assert!(
        ends <= 3 && strike == 1,
        "{ends} `fire_out` start in the one frame the Burns end in, and the blow struck in \
         that frame is heard {strike} times"
    );
}

/// What a frame pays (the brief's sixth point), by hand: `cargo test -p gm-client --release
/// --locked ra3_what_a_frame_pays -- --ignored --nocapture`. Sixteen Sorceresses in the near
/// band (a sample a tick at 64 Hz) cast Firebolt, Flame Burst and Fireball in turn for a
/// minute at 60 frames a second, their bolts and areas with them; the scene reads every
/// sample and the frame takes its cues. Said: the microseconds a frame, the share of it that
/// is `Book::parry` (asked once a body's sample, whatever its stance: `body_sample`), and
/// what the frame's eight let through.
#[test]
#[ignore = "a measurement, by hand"]
fn ra3_what_a_frame_pays_with_sixteen_casting() {
    use web_time::Instant;
    let (mut s, _) = scene(TickRate::COMBAT);
    let o = Vec3::ZERO;
    let kit = [id("firebolt"), id("flame_burst"), id("fireball")];
    let bodies = 16u32;
    let at = |i: u32| Vec3::new(100.0 + 25.0 * i as f32, 60.0 * (i % 4) as f32, 24.0);
    let (mut asked, mut started, mut samples) = (0usize, 0usize, 0u64);
    let mut tick = 100u32;
    let began = Instant::now();
    let frames = 3600u32;
    for frame in 0..frames {
        let until = 100 + (frame as f32 * 64.0 / 60.0) as u32;
        while tick <= until {
            for i in 0..bodies {
                // Each body's round: 96 ticks, its cast from tick 8*i of it.
                let t = (tick + 96 - 6 * i) % 96;
                let which = ((tick + 96 - 6 * i) / 96 + i) as usize % 3;
                let cast = s.book.cast_ticks(Of::Pack(kit[which]));
                let stance = if t < cast { anim::CAST } else { anim::IDLE };
                s.sample(body(10 + i, tick, at(i), stance, kit[which]));
                samples += 1;
                let (bolt_id, area_id) = (1000 + i, 2000 + i);
                if which != 1 && (cast..cast + 20).contains(&t) {
                    let flown = 30.0 + (t - cast) as f32 * 20.0;
                    let p = at(i) + Vec3::X * flown + Vec3::Z * 16.0;
                    s.sample(bolt(bolt_id, tick, 10 + i, p, Vec3::X, 0));
                    samples += 1;
                }
                if which != 1 && t == cast + 20 {
                    s.removed(bolt_id, &|_, _| true);
                }
                let lands = if which == 1 { cast } else { cast + 20 };
                if which != 0 && t == lands {
                    for n in 0..3u32 {
                        s.struck(Struck::Body {
                            id: 10 + (i + 1 + n) % bodies,
                            by: 10 + i,
                            at: at((i + 1 + n) % bodies),
                            tick: tick + 3,
                            blow: Blow::HIT,
                        });
                    }
                    s.sample(area(area_id, tick, 10 + i, at(i) + Vec3::X * 200.0));
                    samples += 1;
                }
                if which != 0 && t == lands + 7 {
                    s.removed(area_id, &|_, _| false);
                }
            }
            tick += 1;
        }
        asked += s.asked_this_frame();
        started += s.take(o).len();
        s.stops();
    }
    let us = began.elapsed().as_secs_f64() * 1e6 / frames as f64;
    let began = Instant::now();
    let mut n = 0u32;
    for _ in 0..samples {
        n += (std::hint::black_box(&s.book).parry() != Of::Unknown) as u32;
    }
    let parry_us = began.elapsed().as_secs_f64() * 1e6 / frames as f64;
    println!(
        "sixteen casting, 64 Hz, 60 fps, {frames} frames ({samples} samples): {us:.1} us a \
         frame for the scene, of which {parry_us:.1} us is `Book::parry` asked once a body's \
         sample ({n} answers); cues asked {asked}, started {started} (the frame's eight and \
         `most` let {:.0} % through)",
        100.0 * started as f64 / asked.max(1) as f64
    );
}

/// K7. Since 762edcfd the scene's gaps are doubles of a single `dt`: `tick as f64 * dt as
/// f64` against `HURT_GAP_SECS as f64`. At 20 Hz six ticks are then 0.300000004 s and the gap
/// 0.300000012: a second hit on a body exactly 0.3 s after the first, "no oftener than every
/// 0.3 s" (SOUND.md 3), is never heard at 20 Hz. On 9f4b85e5 (`tick as f32 * self.dt`,
/// `when - last < HURT_GAP_SECS`, repeated here) it was heard on some ticks and not on
/// others. A row without a set is heard by this rule too (the sword's `hit`).
#[test]
fn ra3_k7_a_hit_three_tenths_of_a_second_on_is_never_heard_at_20_hz() {
    let rate = TickRate::TOWN;
    let pack = test_content::pack(rate);
    let sword = pack.find("sword").unwrap() + 1;
    let at = Vec3::new(100.0, 0.0, 24.0);
    let (mut now, mut before) = (0, 0);
    let ticks = 2000u32;
    for t in 100..100 + ticks {
        let mut s = Scene::new(rate.dt());
        s.book = Book::shipped(Some(&pack));
        s.sample(body(5, t - 2, at, anim::WINDUP, sword));
        s.sample(body(5, t - 1, at, anim::SWING, sword));
        s.sample(body(9, t - 1, at, anim::IDLE, 0));
        let word = |tick: u32| Struck::Body {
            id: 9,
            by: 5,
            at,
            tick,
            blow: Blow::HIT,
        };
        s.struck(word(t));
        s.struck(word(t + 6));
        let hits = s
            .take(Vec3::ZERO)
            .iter()
            .filter(|h| h.beat == Beat::Hit as u8)
            .count();
        now += (hits == 2) as u32;
        // The same two words by the arithmetic of 9f4b85e5.
        let dt = rate.dt();
        let (first, second) = (t as f32 * dt, (t + 6) as f32 * dt);
        // (Heard when not under the gap: the two are finite, so `>=` says it.)
        before += (second - first >= 0.3_f32) as u32;
    }
    // (Cured: SOUND.md 3's "no oftener than every 0.3 s" hears a hit exactly 0.3 s on, on
    // every tick: the base heard it on some by the rounding of singles, the doubles of a
    // single's twentieth on none. The architect's "heard as before": heard.)
    println!("a second hit 6 ticks on, at 20 Hz: heard on {before} of {ticks} before, {now} now");
    assert_eq!(
        now, ticks,
        "of {ticks} ticks at 20 Hz, a second hit 6 ticks (0.3 s) after the first was heard on \
         {before} before this branch and is heard on {now} now"
    );
}

/// K1, the tight case. `read_tracks` reads every sample of one entity up to the render tick,
/// then the next entity's (by id: a body before the area it makes). A frame that reads two
/// ticks (every frame at 30 frames a second, one in fifteen at 60) reads the caster's next
/// tick before her area's first sample. She lets a Flame Burst go on tick 113 and begins a
/// Firebolt on 114, as a bot or a quick hand does; the cone's area is then heard by the
/// Firebolt: its small `impact` for the cone's `release`, its charge not stopped.
#[test]
fn ra3_k1_an_area_read_in_the_frame_of_its_maker_s_next_cast() {
    let mut found = Vec::new();
    for two_ticks_a_frame in [false, true] {
        let (mut s, _) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let (flame, firebolt) = (id("flame_burst"), id("firebolt"));
        let her = Vec3::new(200.0, 0.0, 24.0);
        s.sample(body(3, 99, her, anim::IDLE, 0));
        let mut charge = 0;
        for k in 100..113u32 {
            s.sample(body(3, k, her, anim::CAST, flame));
            let h = s.take(o);
            if let Some(c) = h.iter().find(|h| h.beat == Beat::Cast as u8) {
                charge = c.voice;
            }
        }
        // Tick 113: her stance leaves the cast and her area is there. Tick 114: her Firebolt.
        s.sample(body(3, 113, her, anim::IDLE, 0));
        if two_ticks_a_frame {
            s.sample(body(3, 114, her, anim::CAST, firebolt));
        }
        s.sample(area(50, 113, 3, her + Vec3::X * 110.0));
        let heard: Vec<_> = s
            .take(o)
            .iter()
            .filter(|h| h.rule == Rule::AreaMade && !h.layer)
            .map(|h| (h.beat, h.cue, h.pitch))
            .collect();
        let stopped = s.stops().iter().any(|(v, _)| *v == charge);
        found.push((heard, stopped));
    }
    let hers = (vec![(Beat::Release as u8, Cue::FireRelease, 0.9)], true);
    assert_eq!(
        found[0], hers,
        "a tick a frame: the cone's release, its charge stopped"
    );
    assert_eq!(
        found[1], hers,
        "two ticks in the frame, her Firebolt begun on the second: (the area's beat, patch \
         and pitch; the cone's charge stopped)"
    );
}

/// K11. A body's hits are heard "no oftener than every 0.3 s" (`HURT_GAP_SECS`): `struck`
/// writes the word's time down before it looks for the line (`hit_at.insert`), so a word
/// that plays nothing takes the gap all the same. Her sets have no `hit` line (a Firebolt's
/// hit is its `impact_body`; a Burn's pulse is silent until P12): a body burning from her
/// Firebolt is told a pulse a second, each silent, and a blow of anybody else that lands on
/// it within 0.3 s after one is not heard either. Before the branch the pulse was the `hit`
/// heard there. An axeman (a row without a set; the sword's names the Soldier's set since his
/// kit is heard, package AP6b) strikes the burning body at every tick of a second.
#[test]
fn ra3_k11_a_silent_word_takes_the_gap_of_a_blow_that_would_be_heard() {
    let (firebolt, axe) = (id("firebolt"), id("axe"));
    let her = Vec3::new(600.0, 0.0, 24.0);
    let dummy = Vec3::new(100.0, 0.0, 24.0);
    let mut unheard = Vec::new();
    for after in 0..64u32 {
        let (mut s, _) = scene(TickRate::COMBAT);
        let o = Vec3::ZERO;
        let mut hits = 0;
        // The axeman's blow lands `after` ticks after the Burn's pulse of tick 640.
        let lands = 640 + after;
        for k in 500..=720u32 {
            let cast = (510..=522).contains(&k);
            let stance = if cast { anim::CAST } else { anim::IDLE };
            s.sample(body(3, k, her, stance, firebolt));
            let blow = match k {
                _ if k + 10 >= lands && k < lands => anim::WINDUP,
                _ if k >= lands && k < lands + 4 => anim::SWING,
                _ => anim::IDLE,
            };
            s.sample(body(5, k, dummy + Vec3::X * 50.0, blow, axe));
            s.sample(body(9, k, dummy, anim::IDLE, 0));
            if k % 64 == 0 {
                // The Burn's pulse, by her.
                s.struck(Struck::Body {
                    id: 9,
                    by: 3,
                    at: dummy + Vec3::Z * 8.0,
                    tick: k - 1,
                    blow: Blow::HIT,
                });
            }
            if k == lands {
                s.struck(Struck::Body {
                    id: 9,
                    by: 5,
                    at: dummy + Vec3::Z * 8.0,
                    tick: k - 1,
                    blow: Blow::HIT,
                });
            }
            let h = s.take(o);
            hits += h
                .iter()
                .filter(|h| h.beat == Beat::Hit as u8 && h.cue == Cue::Hit)
                .count();
        }
        if hits == 0 {
            unheard.push(after);
        }
    }
    assert!(
        unheard.is_empty(),
        "an axe's blow on a body burning from her Firebolt is not heard to land when it \
         comes {:?} ticks after the Burn's (silent) pulse: {} of the 64 ticks of a second",
        unheard,
        unheard.len()
    );
}

/// K1, heard twice. The Fireball is a spell of the staff and of the wand
/// (`spell_of = ["staff", "wand"]`); the wand's own bolt is a row without a set. An own area
/// a bolt made names no ability on the wire and is taken for "the own body's last shot's"
/// (`area_of`): a wand's bolt let go while the own Fireball flies makes the zone's copy of
/// the Fireball's area the wand's, which names no set, so it is "heard as it comes"
/// (`own_copy`): the Fireball bursts where its drawn flight ends, and bursts again (the
/// verbs' `burst`) when the zone's copy of its area is read. SOUND.md 3: "A thing of it is
/// heard once: ... the zone's copy ... of an own bolt's area whose drawn flight ended, not
/// again".
#[test]
fn ra3_k1_the_own_fireball_bursts_twice_after_a_wand_s_bolt() {
    let rate = TickRate::COMBAT;
    let pack = test_content::pack(rate);
    let find = |key: &str| pack.find(key).expect("in the test pack");
    let build = Build {
        primary: find("wand"),
        actives: vec![find("fireball")],
        ..test_content::phase2_build(&pack)
    };
    let sheet = Sheet::new(build, &pack, 0);
    let (fireball, wand) = (slot(&sheet, "fireball"), slot(&sheet, "wand"));
    let mut found = Vec::new();
    for wand_between in [false, true] {
        let mut s = Scene::new(rate.dt());
        s.book = Book::shipped(Some(&pack));
        s.book.kit(&sheet.kit);
        let o = Vec3::ZERO;
        s.own(0.0, me(), &[], &[]);
        s.own_casts(&[(100, OwnCast::Began(fireball))]);
        s.own(0.5, me(), &[], &[(126, fire(fireball))]);
        s.take(o);
        if wand_between {
            s.own(0.7, me(), &[], &[(140, fire(wand))]);
            s.take(o);
        }
        // The Fireball's drawn flight ends on a wall 500 units off; then the zone's copy
        // of its area is read, a render delay later.
        s.own(1.1, me(), &[], &[]);
        s.landed((Vec3::new(500.0, 0.0, 40.0), 126));
        let mut bursts: Vec<(Rule, Cue)> = s
            .take(o)
            .iter()
            .filter(|h| !h.layer)
            .map(|h| (h.rule, h.cue))
            .collect();
        s.sample(area(60, 170, 1, Vec3::new(500.0, 0.0, 40.0)));
        bursts.extend(
            s.take(o)
                .iter()
                .filter(|h| !h.layer)
                .map(|h| (h.rule, h.cue)),
        );
        found.push(bursts);
    }
    let once = vec![(Rule::OwnBoltEnd, Cue::FireImpact)];
    assert_eq!(found[0], once, "alone: the Fireball bursts once");
    assert_eq!(
        found[1], once,
        "a wand's bolt let go while the Fireball flew: the burst, and then the zone's copy \
         of its area"
    );
}
