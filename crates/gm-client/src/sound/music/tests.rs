//! The music's player: the same samples as the reference render, nothing allocated in the
//! callback, the block's cost, and every rule of MUSIC.md 7 to 10 on a scripted run.

use super::*;
use crate::sound::mixer::{Command, Mixer, Queue, hold_all};
use crate::sound::synth::{Cue, render_all};

pub(crate) fn set() -> &'static Set {
    load(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets"
    )))
    .expect("the set is committed")
}

fn n(name: &str) -> u8 {
    Set::index(name).unwrap()
}

/// A player at `rate` with the set and a music gain of 1.
fn player(rate: u32) -> Player {
    let mut p = Player::new(rate);
    p.apply(Order::Set(SetRef(set())));
    p.apply(Order::Gain(1.0));
    p
}

fn valley() -> Order {
    Order::Place {
        piece: Some(n("valley")),
        round: Some(n("danger-6")),
    }
}

/// Render `secs` seconds in blocks of `frames`.
fn run(p: &mut Player, secs: f64, frames: usize) -> Vec<f32> {
    let rate = p.conductor.rate;
    let total = (secs * f64::from(rate)) as usize;
    let mut out = vec![0.0f32; 2 * total];
    for part in out.chunks_mut(2 * frames) {
        p.render(part);
    }
    out
}

fn said(p: &mut Player) -> Vec<(i64, Said)> {
    std::iter::from_fn(|| p.conductor.log.take()).collect()
}

fn secs(p: &Player, s: f64) -> i64 {
    (s * f64::from(p.conductor.rate)).round() as i64
}

/// MUSIC.md 7.1 and 3: the place's piece played by the player, its tick 0 at the reading
/// ahead, is the reference render (`render::render`, what `gm-tools music render` writes) to
/// the bit, whatever the lengths of the blocks it is asked for.
#[test]
fn the_player_plays_a_piece_as_the_reference_render_does() {
    let set = set();
    let valley = &set.streams[usize::from(n("valley"))];
    let o = gm_model::music::render::Options {
        rate: 22_050,
        pre_secs: 3_308.0 / 22_050.0,
        ..Default::default()
    };
    let want = gm_model::music::render::render(valley, None, &set.bank, &o).unwrap();
    for frames in [512, 441, 1_000] {
        let mut p = player(22_050);
        p.apply(valley_order());
        let got = run(&mut p, 40.0, frames);
        let differ = got
            .iter()
            .zip(&want.samples)
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(differ, 0, "blocks of {frames}: {differ} samples differ");
        assert!(got.iter().any(|s| s.abs() > 0.05), "it plays");
    }
}

fn valley_order() -> Order {
    valley()
}

/// SOUND.md 4 and MUSIC.md 6.1: with the music at its fullest (the valley with its choir and
/// the round, a trial's sting over it) and every game voice busy, the callback allocates
/// nothing; and what its block costs, 32 game voices and the music's.
#[test]
fn the_callback_allocates_nothing_with_the_music_playing_and_its_block_is_measured() {
    let mut m = Mixer::new(std::sync::Arc::new(hold_all(&render_all())), 44_100);
    let q = Queue::default();
    let mut out = vec![0.0f32; 2 * 512];
    for o in [
        Order::Set(SetRef(set())),
        Order::Gain(0.49),
        valley(),
        Order::Holy(true),
        Order::Danger(true),
    ] {
        q.send(Command::Music(o));
    }
    m.render(&q, &mut out);
    // The same 32 game voices without the music: the music's cost is the difference.
    let mut alone = Mixer::new(std::sync::Arc::new(hold_all(&render_all())), 44_100);
    let (mut most, mut full, mut busy, mut game) = (0, (0u32, 0.0f64), (0u32, 0.0f64), 0.0f64);
    // The whole valley (183 s): the round in, a sting at 100 s, every game voice kept busy.
    let blocks = 15_800;
    for b in 0..blocks {
        let cue = Command::Cue {
            cue: Cue::Death,
            left: 0.3,
            right: 0.3,
            pitch: 1.0,
            id: 0,
        };
        q.send(cue);
        if b == 8_613 {
            q.send(Command::Music(Order::Sting(TRIAL)));
        }
        let began = web_time::Instant::now();
        assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
        let took = began.elapsed().as_secs_f64() * 1e6;
        let sounding = m.music.sounding();
        most = most.max(sounding);
        if sounding >= 29 {
            full = (full.0 + 1, full.1 + took);
        }
        if sounding >= 20 {
            busy = (busy.0 + 1, busy.1 + took);
        }
        assert!(out.iter().all(|s| s.is_finite() && s.abs() < 1.0));
        alone.apply(cue);
        let began = web_time::Instant::now();
        alone.render_block(&mut out);
        game += began.elapsed().as_secs_f64() * 1e6;
    }
    let mean = |(n, us): (u32, f64)| us / f64::from(n.max(1));
    println!(
        "music block (this build, 44.1 kHz): {:.1} us per 512-frame block with 32 game voices and 29 to {most} of the music's ({} blocks), {:.1} with 20 or more ({} blocks); the 32 game voices alone {:.1}",
        mean(full),
        full.0,
        mean(busy),
        busy.0,
        game / f64::from(blocks)
    );
    assert!(most >= 29, "the fullest moment has 29 voices: {most}");
    assert_eq!(m.music.conductor.waits.dropped, 0);
}

/// MUSIC.md 7.2, 7.3: the loop twice, its close, a rest of `rest` bars, and again from tick 0;
/// the reader's ends at the render's samples.
#[test]
fn a_piece_plays_twice_closes_rests_and_begins_again() {
    let mut p = player(22_050);
    p.apply(valley());
    let set = set();
    let valley = &set.streams[usize::from(n("valley"))];
    let o = gm_model::music::render::Options {
        rate: 22_050,
        pre_secs: 3_308.0 / 22_050.0,
        ..Default::default()
    };
    let end = gm_model::music::render::render(valley, None, &set.bank, &o)
        .unwrap()
        .end
        .unwrap();
    let rest = 60.0 * f64::from(valley.rest_bars) * f64::from(valley.units_per_bar)
        / f64::from(valley.tempo);
    let _ = run(&mut p, end as f64 / 22_050.0 + rest + 1.0, 512);
    let said = said(&mut p);
    let rests: Vec<i64> = said
        .iter()
        .filter_map(|(at, s)| matches!(s, Said::Rests(_)).then_some(*at))
        .collect();
    assert_eq!(rests, [end]);
    let again = said
        .iter()
        .find_map(|(at, s)| matches!(s, Said::Again(_)).then_some(*at))
        .expect("it begins again");
    assert!(
        ((again - end) as f64 / 22_050.0 - rest).abs() < 1e-3,
        "{again} {end} {rest}"
    );
    // Nothing of the round and no choir while it rests.
    let voices_in_rest = said
        .iter()
        .filter(|(at, s)| matches!(s, Said::Voice { .. }) && *at > end + 22_050 && *at < again)
        .count();
    assert_eq!(voices_in_rest, 0);
}

/// MUSIC.md 7.5 and 7.6: the same piece at another place goes on; another piece begins at once
/// and the old one fades over 3 s by a quarter turn of `cos`, its voices then freed.
#[test]
fn another_place_fades_the_old_piece_and_the_same_piece_goes_on() {
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 10.0, 512);
    // The town names the valley's piece too: nothing begins.
    p.apply(Order::Place {
        piece: Some(n("valley")),
        round: Some(n("danger-6")),
    });
    let _ = run(&mut p, 1.0, 512);
    assert_eq!(
        said(&mut p)
            .iter()
            .filter(|(_, s)| matches!(s, Said::Began(_)))
            .count(),
        1
    );
    let now = p.now();
    p.apply(Order::Place {
        piece: Some(n("dungeon")),
        round: Some(n("danger-8")),
    });
    // Slot 0 was the valley: its base at the quarter turn's half, a second and a half on.
    let half = p.conductor.gain(0, now + secs(&p, 1.5));
    assert!(
        (half - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-3,
        "{half}"
    );
    let _ = run(&mut p, 3.2, 512);
    assert_eq!(p.conductor.gain(0, p.conductor.pos), 0.0);
    let said = said(&mut p);
    assert!(
        said.contains(&(now, Said::Stopped(n("valley")))),
        "{said:?}"
    );
    // (The next begins after the fade and the breath: the border's test below.)
    assert!(said.contains(&(now + secs(&p, 5.0), Said::Began(n("dungeon")))));
    // The valley's voices are freed.
    assert!(
        p.pool.voices_tagged(0b111) == 0,
        "the old piece's voices are freed"
    );
}

fn city() -> Order {
    Order::Place {
        piece: Some(n("city")),
        round: Some(n("danger-8")),
    }
}

/// The largest step from one sample to the next in `out` (both ears).
fn largest_step(out: &[f32]) -> f32 {
    out.chunks_exact(2)
        .zip(out.chunks_exact(2).skip(1))
        .map(|(a, b)| (b[0] - a[0]).abs().max((b[1] - a[1]).abs()))
        .fold(0.0, f32::max)
}

/// MUSIC.md 7.6, a land's border walked: the piece that is left fades over 3 s without a
/// step, the air is alone for 2 s, and the next place's piece begins at its first tick;
/// the two never sound over each other. A place with no piece to leave begins at once, a
/// place with no piece begins nothing, and a zone left forgets the wait.
#[test]
fn a_border_walked_fades_the_piece_then_a_breath_then_the_next_begins() {
    let mut p = player(22_050);
    p.apply(valley());
    let before = run(&mut p, 10.0, 512);
    let _ = said(&mut p);
    let now = p.now();
    p.apply(city());
    let fade = run(&mut p, 3.0, 512);
    let breath = run(&mut p, 1.9, 512);
    let after = run(&mut p, 3.0, 512);
    let heard = said(&mut p);
    let begins = now + secs(&p, 5.0);
    assert!(heard.contains(&(now, Said::Stopped(n("valley")))));
    assert!(heard.contains(&(begins, Said::Began(n("city")))));
    let voices: Vec<(i64, u8)> = heard
        .iter()
        .filter_map(|(at, s)| match s {
            Said::Voice { stream, .. } => Some((*at, *stream)),
            _ => None,
        })
        .collect();
    assert!(
        voices.iter().all(|&(at, s)| s == n("city") && at >= begins),
        "{voices:?}"
    );
    assert!(voices.iter().any(|&(at, _)| at == begins), "{voices:?}");
    // No step where the piece is left: the fade only lowers what was sounding.
    let last = &before[before.len() - 2 * 22_050 * 3..];
    assert!(
        largest_step(&fade) <= largest_step(last),
        "{} {}",
        largest_step(&fade),
        largest_step(last)
    );
    let joint = [&before[before.len() - 2..], &fade[..2]].concat();
    assert!(largest_step(&joint) <= largest_step(last));
    // The breath is the air's alone, and then the City's piece sounds.
    assert!(breath.iter().all(|s| *s == 0.0), "the breath is not silent");
    assert!(after.iter().any(|s| s.abs() > 0.01));

    // Back over the line within the wait: the piece never begun is not heard, and the
    // valley's begins again from its first tick after its own wait.
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 10.0, 512);
    p.apply(city());
    let _ = run(&mut p, 1.0, 512);
    let _ = said(&mut p);
    let back = p.now();
    p.apply(valley());
    let _ = run(&mut p, 6.0, 512);
    let heard = said(&mut p);
    assert!(heard.contains(&(back + secs(&p, 5.0), Said::Began(n("valley")))));
    assert!(
        !heard
            .iter()
            .any(|(_, s)| matches!(s, Said::Voice { stream, .. } if *stream == n("city"))),
        "{heard:?}"
    );

    // Into a zone with no piece nothing begins; out of it, the wait over, the next begins
    // at once.
    let none = Order::Place {
        piece: None,
        round: Some(n("danger-8")),
    };
    p.apply(none);
    let _ = run(&mut p, 6.0, 512);
    let heard = said(&mut p);
    assert!(!heard.iter().any(|(_, s)| matches!(s, Said::Began(_))));
    assert!(p.pool.voices_tagged(u32::MAX) == 0, "the air alone");
    let now = p.now();
    p.apply(city());
    assert!(said(&mut p).contains(&(now + p.conductor.ahead, Said::Began(n("city")))));

    // A zone left (7.7) forgets the wait: the next welcome's piece begins at once.
    p.apply(valley());
    p.apply(Order::Quiet);
    let _ = said(&mut p);
    let now = p.now();
    p.apply(valley());
    assert!(said(&mut p).contains(&(now + p.conductor.ahead, Said::Began(n("valley")))));
}

/// A small land of the test's own: the valley in the west with its piece, its round and a
/// church, the City in the east with its own, and hills in the north that name no music.
fn small_land() -> (Vec<gm_land::regions::Zone>, Vec<gm_bsp::Entity>) {
    let zone = |key: &str, x: i32, y: i32, air: &[(&str, &str)]| gm_land::regions::Zone {
        key: key.to_string(),
        outline: vec![[x, y], [x + 4096, y], [x + 4096, y + 4096], [x, y + 4096]],
        air: air
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    };
    let zones = vec![
        zone(
            "monastery_valley",
            0,
            0,
            &[
                ("gm_ambience", "vale"),
                ("gm_music", "valley"),
                ("gm_danger", "danger-6 D2 A2 C2"),
            ],
        ),
        zone(
            "city",
            4096,
            0,
            &[
                ("gm_ambience", "murmur,wind"),
                ("gm_music", "city"),
                ("gm_danger", "danger-8 G2 D2 F2"),
            ],
        ),
        zone("high_moor", 0, 4096, &[("gm_ambience", "wind")]),
        zone(
            "quarry_hills",
            4096,
            4096,
            &[
                ("gm_ambience", "wind"),
                ("gm_music", "quarry"),
                ("gm_danger", "danger-8 A2 E2 G2"),
            ],
        ),
        zone(
            "lake_country",
            8192,
            0,
            &[
                ("gm_ambience", "wind"),
                ("gm_music", "lake"),
                ("gm_danger", "danger-6 F2 C2 D2"),
            ],
        ),
    ];
    let places = gm_bsp::entity::parse_entities(
        r#"{ "classname" "gm_area" "key" "church" "origin" "1024 1024 128" "size" "512 256 256" "music" "holy" }
           { "classname" "gm_area" "key" "green" "origin" "3000 1024 128" "size" "512 512 256" }"#,
    )
    .expect("the places");
    (zones, places)
}

/// MUSIC.md 11 on the land: a zone names its music as a map does (`gm_music`, `gm_danger`
/// among its air's keys, the land's `gm_area`s with `music "holy"`), the frame tells it
/// when the body is in another zone than the last, and the player makes the border (7.6).
#[test]
fn a_land_s_zone_names_its_music_as_a_map_does() {
    let (zones, places) = small_land();
    let read = |key: &'static str| {
        let (zones, places) = (&zones, &places);
        move || {
            (
                crate::land::zone_music(zones, key),
                gm_bsp::music::holy_places_in(places),
            )
        }
    };
    let (mut music, mut m, q) = frame_side();
    let heard = |m: &mut Mixer| -> Vec<(i64, Said)> {
        std::iter::from_fn(|| m.music.conductor.log.take())
            .filter(|(_, s)| !matches!(s, Said::Voice { .. }))
            .collect()
    };
    // The welcome names the land: nothing goes by that name.
    music.zone("first", None);
    play(&mut m, &q, 0.5);
    assert!(m.music.conductor.current.is_none());
    // The body is in the valley: its piece begins at once.
    music.land_zone("monastery_valley", read("monastery_valley"));
    play(&mut m, &q, 2.0);
    assert!(matches!(heard(&mut m)[..], [(_, Said::Began(s))] if s == n("valley")));
    // Every frame says the zone again: nothing is read and nothing told.
    music.land_zone("monastery_valley", || panic!("read again"));
    // In the church the choir is in (8.1); the Green is no holy place.
    music.frame(glam::Vec3::new(3000.0, 1024.0, 128.0), false, true);
    play(&mut m, &q, 0.1);
    assert!(heard(&mut m).is_empty());
    music.frame(glam::Vec3::new(1024.0, 1024.0, 128.0), false, true);
    play(&mut m, &q, 0.1);
    assert!(matches!(heard(&mut m)[..], [(_, Said::HolyIn)]));
    music.frame(glam::Vec3::new(3000.0, 1024.0, 128.0), false, true);
    play(&mut m, &q, 0.1);
    // Over the line into the City: the valley's stops, the City's begins five seconds on.
    music.land_zone("city", read("city"));
    play(&mut m, &q, 0.1);
    let said = heard(&mut m);
    let stopped = said
        .iter()
        .find_map(|(at, s)| (*s == Said::Stopped(n("valley"))).then_some(*at))
        .expect("the valley's piece stops");
    assert!(
        said.contains(&(stopped + 5 * 22_050, Said::Began(n("city")))),
        "{said:?}"
    );
    assert_eq!(
        m.music.conductor.place,
        (Some(n("city")), Some(n("danger-8")))
    );
    // Onto the moor, which names no music: the City's stops and nothing begins.
    play(&mut m, &q, 8.0);
    let _ = heard(&mut m);
    music.land_zone("high_moor", read("high_moor"));
    play(&mut m, &q, 6.0);
    assert!(matches!(heard(&mut m)[..], [(_, Said::Stopped(s))] if s == n("city")));
    assert_eq!(m.music.conductor.place, (None, None));
    // A zone that is none of the land's (outside every outline) has none either.
    assert_eq!(
        crate::land::zone_music(&zones, "first"),
        gm_bsp::MapMusic::default()
    );
    // The zone left and joined again: the zone is said anew.
    music.quiet();
    q.send(Command::Quiet);
    music.zone("first", None);
    music.land_zone("high_moor", read("high_moor"));
    music.land_zone("monastery_valley", read("monastery_valley"));
    play(&mut m, &q, 0.5);
    assert!(matches!(heard(&mut m)[..], [(_, Said::Began(s))] if s == n("valley")));
}

/// MUSIC.md 17: the two lands between the valley and the City have their pieces. Each is a
/// piece of the set with the round of its own metre (Quarry Hills in four, Lake Country in
/// six); a walk from the valley through the hills into the City is three pieces, each five
/// seconds after the one before stopped (7.6); and a fight by the lake brings the round in
/// six in over its piece.
#[test]
fn the_two_lands_between_have_their_pieces() {
    let set = set();
    for (piece, round, notes) in [
        ("quarry", "danger-8", [45, 40, 43]),
        ("lake", "danger-6", [41, 36, 38]),
    ] {
        let s = &set.streams[usize::from(n(piece))];
        assert_eq!(s.kind, StreamKind::Piece, "{piece}");
        assert_eq!(s.danger, Some(notes), "{piece}");
        assert_eq!(set.round_for(n(piece)), Some(n(round)), "{piece}");
    }
    let (zones, places) = small_land();
    let read = |key: &'static str| {
        let (zones, places) = (&zones, &places);
        move || {
            (
                crate::land::zone_music(zones, key),
                gm_bsp::music::holy_places_in(places),
            )
        }
    };
    let (mut music, mut m, q) = frame_side();
    let heard = |m: &mut Mixer| -> Vec<(i64, Said)> {
        std::iter::from_fn(|| m.music.conductor.log.take())
            .filter(|(_, s)| !matches!(s, Said::Voice { .. }))
            .collect()
    };
    let five = 5 * 22_050;
    let stopped = |said: &[(i64, Said)], piece: &str| {
        said.iter()
            .find_map(|(at, s)| (*s == Said::Stopped(n(piece))).then_some(*at))
            .unwrap_or_else(|| panic!("{piece} stops: {said:?}"))
    };
    music.zone("first", None);
    music.land_zone("monastery_valley", read("monastery_valley"));
    play(&mut m, &q, 8.0);
    assert!(matches!(heard(&mut m)[..], [(_, Said::Began(s))] if s == n("valley")));
    // Over the West Pass: the valley's stops, the hills' begins five seconds on.
    music.land_zone("quarry_hills", read("quarry_hills"));
    play(&mut m, &q, 8.0);
    let said = heard(&mut m);
    let at = stopped(&said, "valley");
    assert!(
        said.contains(&(at + five, Said::Began(n("quarry")))),
        "{said:?}"
    );
    assert_eq!(
        m.music.conductor.place,
        (Some(n("quarry")), Some(n("danger-8")))
    );
    // Through the North Gate: the hills' stops, the City's begins five seconds on.
    music.land_zone("city", read("city"));
    play(&mut m, &q, 8.0);
    let said = heard(&mut m);
    let at = stopped(&said, "quarry");
    assert!(
        said.contains(&(at + five, Said::Began(n("city")))),
        "{said:?}"
    );
    // Out of the East Gate to the lake, and a fight there: the round in six comes in.
    music.land_zone("lake_country", read("lake_country"));
    play(&mut m, &q, 8.0);
    let said = heard(&mut m);
    let at = stopped(&said, "city");
    assert!(
        said.contains(&(at + five, Said::Began(n("lake")))),
        "{said:?}"
    );
    assert_eq!(
        m.music.conductor.place,
        (Some(n("lake")), Some(n("danger-6")))
    );
    music.frame(glam::Vec3::ZERO, true, true);
    play(&mut m, &q, 3.0);
    let said = heard(&mut m);
    assert!(
        said.iter().any(|(_, s)| *s == Said::RoundIn),
        "the lake's round comes in: {said:?}"
    );
}

/// MUSIC.md 8.2 and 10.4: engaged, the round comes in on the piece's first bar line at least
/// the reading ahead away, at full level, the piece 3 dB down over half a second from it;
/// cleared, the round goes to nothing over two bars and the piece comes back up.
#[test]
fn the_round_comes_in_on_a_bar_line_and_goes_out_over_two_bars() {
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 12.3, 512);
    let now = p.now();
    p.apply(Order::Danger(true));
    let line = said(&mut p)
        .iter()
        .find_map(|(at, s)| (*s == Said::RoundIn).then_some(*at))
        .expect("the round comes in");
    assert!(line >= now + p.conductor.ahead, "{line} {now}");
    // On a bar line of the valley: 6 units of 48 ticks at 144 units a minute, 2.5 s a bar,
    // counted from its first tick.
    let bar = 22_050.0 * 2.5;
    let from_tick0 = (line - p.conductor.ahead) as f64;
    assert!(
        (from_tick0 / bar - (from_tick0 / bar).round()).abs() < 1e-4,
        "{from_tick0}"
    );
    assert_eq!(p.conductor.gain(2, line), 1.0);
    assert_eq!(p.conductor.gain(0, line), 1.0);
    let down = p.conductor.gain(0, line + secs(&p, 0.5));
    assert!((down - 10f32.powf(-3.0 / 20.0)).abs() < 1e-4, "{down}");
    let _ = run(&mut p, 6.0, 512);
    assert!(
        said(&mut p)
            .iter()
            .any(|(_, s)| matches!(s, Said::Voice { bus: 2, .. }))
    );
    let cleared = p.now();
    p.apply(Order::Danger(false));
    let two_bars = (2.0 * bar).round() as i64;
    let g = p.conductor.gain(2, cleared + two_bars / 2);
    assert!((g - 0.5).abs() < 1e-3, "half way out: {g}");
    assert_eq!(p.conductor.gain(2, cleared + two_bars + 1), 0.0);
    assert_eq!(p.conductor.gain(0, cleared + two_bars + 1), 1.0);
    // Its notes go on through the two bars and none start after.
    let _ = run(&mut p, 8.0, 512);
    let round: Vec<i64> = said(&mut p)
        .iter()
        .filter_map(|(at, s)| matches!(s, Said::Voice { bus: 2, .. }).then_some(*at))
        .collect();
    assert!(round.iter().any(|&at| at > cleared + p.conductor.ahead));
    assert!(
        round.iter().all(|&at| at < cleared + two_bars + 22_050 / 4),
        "{round:?}"
    );
}

/// MUSIC.md 7.4: engaged during the rest, the rest ends and the piece begins again at once,
/// the round with it.
#[test]
fn an_encounter_during_the_rest_begins_the_piece_again() {
    let mut p = player(22_050);
    p.apply(valley());
    let set = set();
    let valley = &set.streams[usize::from(n("valley"))];
    let o = gm_model::music::render::Options {
        rate: 22_050,
        pre_secs: 3_308.0 / 22_050.0,
        ..Default::default()
    };
    let end = gm_model::music::render::render(valley, None, &set.bank, &o)
        .unwrap()
        .end
        .unwrap();
    let _ = run(&mut p, end as f64 / 22_050.0 + 20.0, 512);
    let now = p.now();
    let _ = said(&mut p);
    p.apply(Order::Danger(true));
    let said = said(&mut p);
    let began = said
        .iter()
        .find_map(|(at, s)| (*s == Said::Began(n("valley"))).then_some(*at))
        .expect("it begins again");
    assert_eq!(began, now + p.conductor.ahead);
    assert!(said.contains(&(began, Said::RoundIn)), "{said:?}");
}

/// MUSIC.md 9 and 10.4: `unlock` takes everything else 9 dB down over 0.1 s, until its stream
/// has ended, and back up over a second; `death` fades everything over 2 s, and nothing begins
/// until the body stands again, when the place's piece begins from its first tick.
#[test]
fn a_sting_ducks_the_piece_and_a_death_silences_it_until_the_body_stands() {
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 5.0, 512);
    let now = p.now();
    p.apply(Order::Sting(UNLOCK));
    let at = now + p.conductor.ahead;
    let ducked = p.conductor.gain(0, at + secs(&p, 0.1));
    assert!((ducked - 10f32.powf(-9.0 / 20.0)).abs() < 1e-4, "{ducked}");
    assert_eq!(p.conductor.gain(STING, at), 1.0);
    let _ = run(&mut p, 6.0, 512);
    let end = said(&mut p)
        .iter()
        .find_map(|(at, s)| (*s == Said::Began(UNLOCK)).then_some(*at))
        .unwrap();
    assert_eq!(end, at);
    // 3.2 s at its tempo; back up a second after.
    let back = p.conductor.gain(0, at + secs(&p, 3.2) + secs(&p, 1.0) + 2);
    assert!((back - 1.0).abs() < 1e-6, "{back}");
    let died = p.now();
    p.apply(Order::Died);
    let g = p.conductor.gain(0, died + secs(&p, 1.0));
    assert!(
        (g - 0.5).abs() < 1e-3,
        "a second into the death's fade: {g}"
    );
    let _ = run(&mut p, 10.0, 512);
    assert_eq!(p.conductor.gain(0, p.conductor.pos), 0.0);
    let after: Vec<Said> = said(&mut p).into_iter().map(|(_, s)| s).collect();
    assert!(after.contains(&Said::Began(DEATH)));
    assert!(
        !after.contains(&Said::Began(n("valley"))),
        "nothing begins while dead"
    );
    p.apply(Order::Place {
        piece: Some(n("city")),
        round: Some(n("danger-8")),
    });
    let _ = run(&mut p, 1.0, 512);
    assert!(
        !said(&mut p)
            .iter()
            .any(|(_, s)| *s == Said::Began(n("city")))
    );
    // A trial's sting while the body lies dead is not played (9).
    p.apply(Order::Sting(TRIAL));
    let _ = run(&mut p, 1.0, 512);
    assert!(!said(&mut p).iter().any(|(_, s)| *s == Said::Began(TRIAL)));
    p.apply(Order::Stands);
    let _ = run(&mut p, 1.0, 512);
    assert!(
        said(&mut p)
            .iter()
            .any(|(_, s)| *s == Said::Began(n("city")))
    );
}

/// MUSIC.md 8.1: in a holy place the choir comes in over 2 s, its held notes already begun
/// started at once from their first sample; out, it goes over 2 s and its voices are freed.
#[test]
fn the_choir_comes_in_with_its_notes_already_begun() {
    let mut p = player(22_050);
    p.apply(valley());
    // The choir's first notes are in the valley's loop: past its first pass's beginning.
    let _ = run(&mut p, 40.0, 512);
    let _ = said(&mut p);
    let now = p.now();
    p.apply(Order::Holy(true));
    let g = p.conductor.gain(1, now + secs(&p, 1.0));
    assert!((g - 0.5).abs() < 1e-3, "{g}");
    let _ = run(&mut p, 0.1, 512);
    let caught: Vec<i64> = said(&mut p)
        .iter()
        .filter_map(|(at, s)| matches!(s, Said::Voice { bus: 1, .. }).then_some(*at))
        .collect();
    assert!(!caught.is_empty() && caught[0] == now, "{caught:?}");
    let _ = run(&mut p, 10.0, 512);
    let out = p.now();
    p.apply(Order::Holy(false));
    let _ = run(&mut p, 2.1, 512);
    assert_eq!(p.conductor.gain(1, out + secs(&p, 2.0)), 0.0);
    assert_eq!(
        p.pool.voices_tagged(1 << 1),
        0,
        "the choir's voices are freed"
    );
}

/// MUSIC.md 7.7: a zone left, everything fades over a second and nothing reads on; the next
/// place's piece begins at its first tick. A round alone (8.2) plays only while engaged.
#[test]
fn a_zone_left_fades_everything_and_a_round_alone_plays_while_engaged() {
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 3.0, 512);
    let _ = said(&mut p);
    let now = p.now();
    p.apply(Order::Quiet);
    assert!((p.conductor.gain(0, now + secs(&p, 0.5)) - 0.5).abs() < 1e-3);
    let _ = run(&mut p, 1.2, 512);
    assert_eq!(p.sounding(), 0);
    let _ = said(&mut p);
    p.apply(Order::Place {
        piece: None,
        round: Some(n("danger-8")),
    });
    let _ = run(&mut p, 2.0, 512);
    assert!(
        !said(&mut p)
            .iter()
            .any(|(_, s)| matches!(s, Said::Voice { .. }))
    );
    p.apply(Order::Danger(true));
    let _ = run(&mut p, 5.0, 512);
    let said = said(&mut p);
    assert!(said.iter().any(|(_, s)| *s == Said::Began(n("danger-8"))));
    assert!(said.iter().any(|(_, s)| matches!(s, Said::Voice { .. })));
}

/// MUSIC.md 10.2: with the "No music" box ticked nothing is read and what sounded fades;
/// unticked, the place's piece begins at its first tick.
#[test]
fn the_no_music_box_reads_nothing_and_unticked_the_piece_begins() {
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 3.0, 512);
    p.apply(Order::Off(true));
    let _ = run(&mut p, 0.5, 512);
    let _ = said(&mut p);
    let _ = run(&mut p, 5.0, 512);
    assert_eq!(p.sounding(), 0);
    assert!(
        said(&mut p).is_empty(),
        "nothing is read while it is ticked"
    );
    p.apply(Order::Sting(UNLOCK));
    p.apply(Order::Place {
        piece: Some(n("city")),
        round: None,
    });
    let _ = run(&mut p, 1.0, 512);
    assert!(
        said(&mut p).is_empty(),
        "no sting, no piece while it is ticked"
    );
    let now = p.now();
    p.apply(Order::Off(false));
    let _ = run(&mut p, 1.0, 512);
    assert!(said(&mut p).contains(&(now + p.conductor.ahead, Said::Began(n("city")))));
}

/// RA4-G (a note: a stream nobody builds). MUSIC.md 2.1 refuses "a loop that is not a
/// stretch of the stream"; `Stream::read` takes a loop of no ticks (its start its end, not
/// 0). Engaged, the reader of such a piece goes round its empty loop for ever without its
/// time moving (`Reader::end_of_stretch`), and `Conductor::read_slot` reads on until a
/// happening lies past its horizon: it would never return (natively the device's callback,
/// in a browser the frame). Shown on the reader alone: a hundred thousand happenings, all
/// on one sample.
#[test]
fn ra4_g_a_loop_of_no_ticks_is_refused() {
    let mut bytes = b"GMS2".to_vec();
    bytes.extend([0, 48, 6]); // a piece, 48 ticks a unit, 6 units a bar
    bytes.extend(144u16.to_le_bytes());
    bytes.extend([0, 0, 0, 0, 1, 1]); // gain, no danger notes, plays 1, rest 1
    for _ in 0..3 {
        bytes.extend([0xa0, 0x02]); // length 288, the loop 288 to 288
    }
    bytes.extend([1, 0, 0, 0, 0]); // one track: the harp, base
    bytes.extend([1, 0, 0, 60, 48, 64]); // one note at tick 0
    let read = Stream::read(&bytes);
    if let Ok(s) = &read {
        let mut r = Reader::new(s, 22_050, 0.0);
        r.set_danger(true, 0);
        let at: Vec<i64> = std::iter::from_fn(|| r.next())
            .take(100_000)
            .map(|h| h.at())
            .collect();
        println!(
            "RA4-G: the reader took the stream; engaged, its happenings 1,000 to 100,000 lie on the samples {} to {}",
            at[1_000..].iter().min().unwrap(),
            at[1_000..].iter().max().unwrap()
        );
    }
    assert!(read.is_err(), "a loop of no ticks is read as a piece");
}

// ---------------------------------------------------------------------------------------
// RA4 (review, 2026-12-25): tests that show faults. Each failed on 5c19d987 and passes with its cure.
// ---------------------------------------------------------------------------------------

/// RA4-A. MUSIC.md 8.2, 13.3: a round alone is "its own level" (the reference render of
/// `danger-8` alone). The player lays the round over itself (`Conductor::reader` asks
/// `Set::round_for` for the round of a stream that is itself the round), so every note is
/// started twice on the same sample.
#[test]
fn ra4_a_round_alone_starts_every_note_once() {
    let mut p = player(22_050);
    p.apply(Order::Place {
        piece: None,
        round: Some(n("danger-8")),
    });
    p.apply(Order::Danger(true));
    let got = run(&mut p, 20.0, 512);
    let voices: Vec<(i64, u8, u32)> = said(&mut p)
        .iter()
        .filter_map(|(at, s)| match s {
            Said::Voice { note, ratio, .. } => Some((*at, *note, ratio.to_bits())),
            _ => None,
        })
        .collect();
    let mut twice = 0;
    for (i, v) in voices.iter().enumerate() {
        if voices[..i].contains(v) {
            twice += 1;
        }
    }
    // The reference: the round alone on its own clock, as `gm-tools music render danger-8`.
    let set = set();
    let round = &set.streams[usize::from(n("danger-8"))];
    let o = gm_model::music::render::Options {
        rate: 22_050,
        pre_secs: 3_308.0 / 22_050.0,
        passes: Some(8),
        ..Default::default()
    };
    let want = gm_model::music::render::render(round, None, &set.bank, &o).unwrap();
    let peak = |x: &[f32]| x.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    let k = (15.0 * 22_050.0) as usize * 2;
    println!(
        "RA4-A: {} voices in 20 s, {twice} of them a second voice of the same note on the same sample; peak {:.4} against the reference render's {:.4}",
        voices.len(),
        peak(&got[..k]),
        peak(&want.samples[..k])
    );
    assert_eq!(twice, 0, "every note of the round alone is started twice");
}

/// RA4-E. MUSIC.md 10.4: "a gain that moves is ramped inside the block". Two ways a bus's
/// gain steps from one sample to the next instead: an encounter engaged again while its
/// round still goes out (`round_in` draws the new ramp from the bar line to come, and until
/// that line the bus holds what the old ramp would have had there); and a piece on its way
/// out given a second, sooner way out (`stop_slot`: an `Out` begins at 1 whatever the first
/// had come to).
#[test]
fn ra4_e_a_gain_never_steps() {
    // The round going out (two bars, 5 s), the yard engaged again a second later.
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 12.3, 512);
    p.apply(Order::Danger(true));
    let _ = run(&mut p, 10.0, 512);
    p.apply(Order::Danger(false));
    let _ = run(&mut p, 1.0, 512);
    let now = p.now();
    let (round_before, base_before) = (p.conductor.gain(2, now), p.conductor.gain(0, now));
    p.apply(Order::Danger(true));
    let (round_after, base_after) = (p.conductor.gain(2, now), p.conductor.gain(0, now));
    let line = std::iter::from_fn(|| p.conductor.log.take())
        .filter_map(|(at, s)| (s == Said::RoundIn).then_some(at))
        .last()
        .unwrap();
    let sounding_at_order = (p.pool.voices_tagged(1 << 2), p.pool.voices_tagged(0b011));
    let _ = run(&mut p, (line - now) as f64 / 22_050.0, 512);
    let at_line = (
        p.conductor.gain(2, line - 1),
        p.conductor.gain(2, line),
        p.pool.voices_tagged(1 << 2),
    );
    println!(
        "RA4-E: engaged again 1 s into the round's way out: at that sample the round's bus goes from {round_before:.4} to {round_after:.4} ({} of its voices sounding) and the piece's from {base_before:.4} to {base_after:.4} ({} of its voices sounding); at the bar line {:.2} s later the round's bus goes from {:.4} to {:.4} in one sample, {} of its voices sounding",
        sounding_at_order.0,
        sounding_at_order.1,
        (line - now) as f64 / 22_050.0,
        at_line.0,
        at_line.1,
        at_line.2
    );

    // The old piece on its way out (3 s) and the zone left 1.9 s later (1 s).
    let mut q = player(22_050);
    q.apply(valley());
    let _ = run(&mut q, 10.0, 512);
    q.apply(Order::Place {
        piece: Some(n("dungeon")),
        round: None,
    });
    let _ = run(&mut q, 1.9, 512);
    let now = q.now();
    let before = q.conductor.gain(0, now);
    let sounding = q.pool.voices_tagged(0b111);
    q.apply(Order::Quiet);
    let after = q.conductor.gain(0, now);
    println!(
        "RA4-E: the valley 1.9 s into its way out, the zone left: its bus goes from {before:.4} to {after:.4} at that sample, {sounding} of its voices sounding"
    );
    assert!(
        (round_before - round_after).abs() < 0.01 && (at_line.0 - at_line.1).abs() < 0.01,
        "the round's bus steps"
    );
    assert!(
        (before - after).abs() < 0.01,
        "the old piece's bus steps up"
    );
}

/// The gain of the place's piece's `base` bus now.
fn base_gain(p: &Player) -> f32 {
    let c = p.conductor.current.expect("a piece plays");
    p.conductor.gain(Conductor::bus(c, 0), p.now())
}

/// RA4-B. MUSIC.md 9, 10.4: an `unlock` or a `trial` takes everything else 9 dB down "until
/// the sting's stream has ended" and gives it back over a second. The giving back hangs on
/// the sting's reader reaching its end (`read_sting`); a reader that is dropped before it (the
/// own body dies: `sting(DEATH)`; a zone left or the "No music" box: `quiet`) never gives it
/// back, and the next piece plays 9 dB down until some later `unlock` or `trial` has ended.
#[test]
fn ra4_b_a_sting_cut_short_gives_the_piece_back() {
    // The own body dies two seconds into a trial's sting (6.4 s), and stands again.
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 5.0, 512);
    p.apply(Order::Sting(TRIAL));
    let _ = run(&mut p, 2.0, 512);
    p.apply(Order::Died);
    let _ = run(&mut p, 5.0, 512);
    p.apply(Order::Stands);
    let _ = run(&mut p, 60.0, 512);
    let died = base_gain(&p);

    // A zone left one second into an unlock's sting (3.2 s); the next zone's welcome.
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 5.0, 512);
    p.apply(Order::Sting(UNLOCK));
    let _ = run(&mut p, 1.0, 512);
    p.apply(Order::Quiet);
    p.apply(Order::Place {
        piece: Some(n("dungeon")),
        round: None,
    });
    let _ = run(&mut p, 60.0, 512);
    let left = base_gain(&p);

    // The "No music" box ticked during an unlock's sting, and unticked.
    let mut p = player(22_050);
    p.apply(valley());
    let _ = run(&mut p, 5.0, 512);
    p.apply(Order::Sting(UNLOCK));
    let _ = run(&mut p, 1.0, 512);
    p.apply(Order::Off(true));
    let _ = run(&mut p, 5.0, 512);
    p.apply(Order::Off(false));
    let _ = run(&mut p, 60.0, 512);
    let boxed = base_gain(&p);

    println!(
        "RA4-B: the piece's gain a minute later: after a death in a trial's sting {died:.4}, after a zone left in an unlock's sting {left:.4}, after the box in an unlock's sting {boxed:.4} (1 is full; 0.3548 is 9 dB down)"
    );
    assert!(
        died == 1.0 && left == 1.0 && boxed == 1.0,
        "the duck is not let go: {died} {left} {boxed}"
    );
}

/// The frame's side of the music and a mixer that is given the music's orders and nothing
/// else: what `music_web.rs` gives its conductor in a browser (`Music::send` there is
/// `WebMusic::apply`; the mixer's `Command::Quiet`, which natively carries `Order::Quiet`
/// to the player, goes to `web::Audio::apply`, whose `Quiet` arm (web.rs 261 to 278) knows
/// nothing of the music).
fn frame_side() -> (Music, Mixer, Queue) {
    let q = Queue::default();
    let mut music = Music::new(q.clone());
    music.start(
        std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets")),
        70,
        false,
    );
    let m = Mixer::new(std::sync::Arc::new(hold_all(&render_all())), 22_050);
    (music, m, q)
}

fn play(m: &mut Mixer, q: &Queue, secs: f64) {
    let mut out = vec![0.0f32; 2 * 512];
    for _ in 0..(secs * 22_050.0 / 512.0) as usize {
        m.render(q, &mut out);
    }
}

fn round_voices(m: &mut Mixer) -> usize {
    std::iter::from_fn(|| m.music.conductor.log.take())
        .filter(|(_, s)| matches!(s, Said::Voice { bus, .. } if bus % 3 == 2 && *bus != STING))
        .count()
}

/// RA4-C. MUSIC.md 7.7, 8.2, 9, 11 in a browser: a zone left tells the browser's conductor
/// nothing (`Order::Quiet` is made in one place, the native mixer's `Command::Quiet` arm), while
/// the frame's side forgets what it had told (`Music::quiet`: `danger = false`, `alive =
/// None`). Left in a fight: the conductor stays engaged, the frame never says "cleared", and
/// the round plays over the next zone's piece with no fight, for ever. Left while dead: the
/// conductor stays dead and nothing plays until the next death and rising.
#[test]
fn ra4_c_in_a_browser_a_zone_left_in_a_fight_keeps_the_round_and_a_death_keeps_the_silence() {
    let eye = glam::Vec3::ZERO;
    // In the town, in a fight; then to the dungeon through a gate (`take_travel`, then the
    // welcome: `Sound::quiet`, `Music::zone`).
    let (mut music, mut m, q) = frame_side();
    music.zone("town", None);
    music.frame(eye, false, true);
    play(&mut m, &q, 5.0);
    music.frame(eye, true, true);
    play(&mut m, &q, 10.0);
    music.quiet(); // (and a `Command::Quiet` the browser's music never sees)
    music.zone("dungeon", None);
    for _ in 0..600 {
        music.frame(eye, false, true);
        play(&mut m, &q, 0.1);
    }
    let _ = round_voices(&mut m);
    for _ in 0..600 {
        music.frame(eye, false, true);
        play(&mut m, &q, 0.1);
    }
    let round = round_voices(&mut m);
    let engaged = m.music.conductor.engaged;

    // In the town, dead; back to the characters before the body stands (`leave_zone`), and
    // into the town again.
    let (mut music, mut m, q) = frame_side();
    music.title(true);
    music.title(false);
    music.zone("town", None);
    music.frame(eye, false, true);
    play(&mut m, &q, 5.0);
    music.frame(eye, false, false);
    play(&mut m, &q, 1.0);
    music.quiet();
    music.title(true);
    play(&mut m, &q, 10.0);
    let title_plays = m.music.conductor.current.is_some();
    music.zone("town", None);
    music.title(false);
    for _ in 0..600 {
        music.frame(eye, false, true);
        play(&mut m, &q, 0.1);
    }
    let dead = m.music.conductor.dead;
    let plays = m.music.conductor.current.is_some();
    println!(
        "RA4-C: two minutes after the fight's zone was left: the conductor engaged = {engaged}, {round} voices of the round in the second minute; after a zone left while dead: the title plays = {title_plays}, a minute into the town again the conductor dead = {dead}, a piece plays = {plays}"
    );
    assert!(
        !engaged && round == 0,
        "the round never leaves: {round} of its voices"
    );
    assert!(title_plays && !dead && plays, "the music stays silent");
}

/// RA4-F. MUSIC.md 11: "the front screens are up: the piece `title`". A join that fails
/// (the zone does not answer, its connection ends before the body stands in it, its map is
/// not this client's) goes back to the characters through `leave_zone`, whose
/// `Sound::quiet` fades the music and forgets what was told; the screens were up all the
/// while, so `Music::title(true)` sees no change and tells nothing: the front screens stay
/// silent until a zone has been entered and left.
#[test]
fn ra4_f_the_title_plays_again_after_a_join_that_failed() {
    let (mut music, mut m, q) = frame_side();
    music.title(true);
    play(&mut m, &q, 10.0);
    assert!(m.music.conductor.current.is_some(), "the title plays");
    // `leave_zone` after a join that never got its welcome: `Sound::quiet` natively.
    music.quiet();
    q.send(Command::Quiet);
    for _ in 0..100 {
        music.title(true); // every frame, `scene_frame`
        play(&mut m, &q, 0.1);
    }
    assert!(
        m.music.conductor.current.is_some(),
        "the front screens are silent after a join that failed"
    );
}

/// What `Graph::block` of `music_web.rs` (206 to 248) does with the conductor, without the
/// nodes: the voices it starts in this block, each by the audio clock at `spec.start.max(pos)`
/// (`Graph::voice`, 271, and `start_with_when`, 343): its nominal start and the sample it is
/// started at.
fn web_block(c: &mut Conductor) -> Vec<(i64, i64)> {
    let (pos, end) = (c.pos, c.pos + BLOCK as i64);
    let _ = c.step();
    let mut started = Vec::new();
    while let Some(mut w) = c.waits.pop_due(end - 1) {
        if c.in_time(&mut w.spec) {
            started.push((w.spec.start, w.spec.start.max(pos)));
        }
    }
    c.end_block();
    started
}

/// `Graph::run` (194 to 204) at the audio clock's sample `clock`: a frame of the page.
fn web_frame(c: &mut Conductor, clock: i64) -> Vec<(i64, i64)> {
    let until = clock + (0.1 * f64::from(c.rate)) as i64;
    // (As `Graph::run` with the cure: what is over is not started.)
    c.late_before = until - (0.1 * f64::from(c.rate)) as i64;
    if until - c.pos > 64 * BLOCK as i64 {
        let gap = until - c.pos;
        c.pos += gap / BLOCK as i64 * BLOCK as i64;
    }
    let mut started = Vec::new();
    while c.pos < until {
        started.extend(web_block(c));
    }
    started
}

/// `WebMusic::apply` (75 to 85).
fn web_apply(c: &mut Conductor, o: Order) {
    c.now = c.pos;
    c.apply(o);
}

/// RA4-D. MUSIC.md 3.1, 7.1, 15.1 in a browser: the conductor runs on the frame. When no
/// frame comes for a while (the tab in the background: no frames, the audio clock runs on;
/// the join of a zone, when `online_frame` returns before `hear` and nothing calls
/// `Sound::end_frame`; a slow frame), `Graph::run` moves the conductor's clock on, but the
/// readers stand where they stood: the next block reads every note of the gap, the queue
/// keeps the first 64 of them, and every one is started at once at the frame's sample.
#[test]
fn ra4_d_in_a_browser_the_notes_of_a_sleep_all_start_at_once() {
    let rate = 48_000u32;
    let fresh = || {
        let mut c = Conductor::new(rate);
        web_apply(&mut c, Order::Set(SetRef(set())));
        web_apply(&mut c, Order::Gain(0.49));
        c
    };
    let frame = i64::from(rate) / 60;
    let late = |v: &[(i64, i64)]| v.iter().filter(|(nominal, at)| at > nominal).count();
    let most_at_once = |v: &[(i64, i64)]| {
        v.iter()
            .map(|(_, at)| v.iter().filter(|(_, b)| b == at).count())
            .max()
            .unwrap_or(0)
    };

    // The tab in the background for thirty seconds, a minute into the valley.
    let mut c = fresh();
    web_apply(&mut c, valley());
    web_apply(&mut c, Order::Holy(true));
    let mut clock = 0;
    let mut before = Vec::new();
    while clock < 60 * i64::from(rate) {
        before.extend(web_frame(&mut c, clock));
        clock += frame;
    }
    let dropped_before = c.waits.dropped;
    clock += 30 * i64::from(rate);
    let woke = web_frame(&mut c, clock);
    println!(
        "RA4-D: a minute of frames at 60 a second: {} voices, {} late, at most {} on one sample, {} dropped. The frame after 30 s in the background: {} voices started, {} of them late (by up to {:.1} s), {} on one sample, {} more found the queue full",
        before.len(),
        late(&before),
        most_at_once(&before),
        dropped_before,
        woke.len(),
        late(&woke),
        woke.iter().map(|(n, at)| at - n).max().unwrap_or(0) as f64 / f64::from(rate),
        most_at_once(&woke),
        c.waits.dropped - dropped_before
    );

    // The join of a zone: the title plays; no frame's sound for four seconds while the zone
    // is joined (the welcome comes in them and names the town); then the body stands there.
    let mut c = fresh();
    web_apply(
        &mut c,
        Order::Place {
            piece: Some(n("title")),
            round: None,
        },
    );
    let mut clock = 0;
    while clock < 10 * i64::from(rate) {
        let _ = web_frame(&mut c, clock);
        clock += frame;
    }
    let _ = std::iter::from_fn(|| c.log.take()).count();
    web_apply(&mut c, valley()); // the welcome's `Music::zone`, as the join begins
    let began = std::iter::from_fn(|| c.log.take())
        .find_map(|(at, s)| (s == Said::Began(n("valley"))).then_some(at))
        .unwrap();
    clock += 4 * i64::from(rate);
    let joined = web_frame(&mut c, clock);
    println!(
        "RA4-D: the first frame in the zone after a join of 4 s: the valley's first tick was {:.2} s before the frame's sample; {} voices started, {} of them on one sample, the latest by {:.2} s",
        (clock - began) as f64 / f64::from(rate),
        joined.len(),
        most_at_once(&joined),
        joined.iter().map(|(n, at)| at - n).max().unwrap_or(0) as f64 / f64::from(rate)
    );

    // One slow frame of 0.4 s, a minute into the valley.
    let mut c = fresh();
    web_apply(&mut c, valley());
    web_apply(&mut c, Order::Holy(true));
    let mut clock = 0;
    while clock < 60 * i64::from(rate) {
        let _ = web_frame(&mut c, clock);
        clock += frame;
    }
    clock += (0.4 * f64::from(rate)) as i64;
    let slow = web_frame(&mut c, clock);
    println!(
        "RA4-D: the frame after one slow frame of 0.4 s: {} voices, {} of them asked to start before the audio clock's present (the browser starts those at once), the latest by {:.0} ms",
        slow.len(),
        slow.iter().filter(|(_, at)| *at < clock).count(),
        slow.iter()
            .map(|(_, at)| clock - at)
            .max()
            .unwrap_or(0)
            .max(0) as f64
            * 1000.0
            / f64::from(rate)
    );
    assert!(
        most_at_once(&woke) <= 8 && late(&woke) == 0,
        "the notes of the sleep start at once"
    );
    assert!(
        most_at_once(&joined) <= 8,
        "the valley's first bars start at once"
    );
}

/// RA4, a check that passes (what the maker's test leaves out): its orders `Set`, `Gain`,
/// `Place`, `Holy` and `Danger` are taken by a render outside `assert_no_alloc`, and no
/// change of place, death, rising, zone left, box, or layer going out is ever taken inside
/// one. Here every kind of order is taken by the callback under the allocator that panics,
/// at odd moments of 250 s of the valley, the dungeon, the round alone and the stings, with
/// buffers that do not end on the music's blocks.
#[test]
fn ra4_ok_every_order_taken_in_the_callback_allocates_nothing() {
    let mut m = Mixer::new(std::sync::Arc::new(hold_all(&render_all())), 44_100);
    let q = Queue::default();
    let mut out = vec![0.0f32; 2 * 441];
    let dungeon = Order::Place {
        piece: Some(n("dungeon")),
        round: None,
    };
    let alone = Order::Place {
        piece: None,
        round: Some(n("danger-8")),
    };
    let script: Vec<(usize, Order)> = vec![
        (0, Order::Set(SetRef(set()))),
        (0, Order::Gain(0.49)),
        (1, valley()),
        (300, Order::Holy(true)),
        (700, Order::Danger(true)),
        (1_500, Order::Sting(UNLOCK)),
        (1_600, Order::Sting(TRIAL)),
        (1_700, Order::Holy(false)),
        (1_750, Order::Holy(true)),
        (2_000, Order::Danger(false)),
        (2_100, Order::Danger(true)),
        (2_600, dungeon),
        (2_650, valley()),
        (2_700, dungeon),
        (2_750, valley()),
        (3_300, Order::Died),
        (3_700, Order::Stands),
        (4_300, Order::Off(true)),
        (4_500, Order::Off(false)),
        (5_000, Order::Quiet),
        (5_001, alone),
        (5_100, Order::Danger(true)),
        (6_000, Order::Danger(false)),
        (6_050, Order::Danger(true)),
        (6_100, Order::Danger(false)),
        (6_150, Order::Danger(true)),
        (6_200, Order::Danger(false)),
        (6_250, Order::Danger(true)),
        (7_000, Order::Quiet),
        (7_001, valley()),
        (7_500, Order::Gain(0.0)),
        (7_600, Order::Gain(1.0)),
    ];
    let (mut most, mut peak) = (0, 0.0f32);
    for b in 0..25_000 {
        for (_, o) in script.iter().filter(|(at, _)| *at == b) {
            q.send(Command::Music(*o));
        }
        assert_no_alloc::assert_no_alloc(|| m.render(&q, &mut out));
        most = most.max(m.music.sounding());
        peak = out.iter().fold(peak, |p, s| p.max(s.abs()));
        assert!(out.iter().all(|s| s.is_finite()));
    }
    println!(
        "RA4-ok: 25,000 buffers of 441 frames with every order taken inside the callback: no allocation; at most {most} of the music's voices; peak {peak:.3}; dropped {}",
        m.music.conductor.waits.dropped
    );
}

/// RA4, a check that passes: orders at random (every kind, at random moments, in buffers of
/// random lengths, at three rates) through a mixer under the allocator that panics, in a
/// build with overflow checks. Nothing panics, nothing allocates, every sample is finite and
/// under 1; and after a zone left and five seconds nothing sounds and no piece is held.
#[test]
fn ra4_ok_orders_at_random_never_panic_or_leak() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = move |n: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % n
    };
    let pieces = [n("title"), n("valley"), n("city"), n("dungeon")];
    let (mut orders, mut most, mut ducked) = (0u32, 0usize, 0u32);
    for run in 0..60 {
        let rate = [22_050, 44_100, 48_000][run % 3];
        let mut m = Mixer::new(std::sync::Arc::new(hold_all(&render_all())), rate);
        let q = Queue::default();
        q.send(Command::Music(Order::Set(SetRef(set()))));
        q.send(Command::Music(Order::Gain(0.49)));
        let mut out = vec![0.0f32; 2 * 4_096];
        for _ in 0..(if run % 2 == 0 { 1_500 } else { 6_000 }) {
            // An order every third buffer or so in one run, every sixtieth in the next
            // (pieces then reach their loops, closes and rests), sometimes several at once.
            while next(if run % 2 == 0 { 3 } else { 60 }) == 0 {
                let o = match next(13) {
                    0 | 1 => Order::Place {
                        piece: (next(5) > 0).then(|| pieces[next(4) as usize]),
                        round: (next(3) == 0)
                            .then(|| n(["danger-6", "danger-8"][next(2) as usize])),
                    },
                    2 => Order::Holy(next(2) == 0),
                    3 | 4 => Order::Danger(next(2) == 0),
                    5 => Order::Sting([UNLOCK, TRIAL][next(2) as usize]),
                    6 => Order::Died,
                    7 => Order::Stands,
                    8 => Order::Gain(next(101) as f32 / 100.0),
                    9 => Order::Off(next(2) == 0),
                    10 => Order::Quiet,
                    _ => Order::Danger(true),
                };
                q.send(if o == Order::Quiet {
                    Command::Quiet
                } else {
                    Command::Music(o)
                });
                orders += 1;
            }
            let frames = 1 + next(4_096) as usize;
            let part = &mut out[..2 * frames];
            assert_no_alloc::assert_no_alloc(|| m.render(&q, part));
            assert!(part.iter().all(|s| s.is_finite() && s.abs() < 1.0));
            most = most.max(m.music.sounding());
        }
        // Brought to rest (the body up, the box unticked, no fight, no holy place, the
        // valley the place) and given twelve seconds: the place's piece plays at its full
        // level with no round and no choir. (The stings' duck is left out here: M3.)
        for o in [
            Order::Stands,
            Order::Off(false),
            Order::Danger(false),
            Order::Holy(false),
            Order::Gain(1.0),
            valley(),
        ] {
            q.send(Command::Music(o));
        }
        for _ in 0..(12 * rate as usize / 4_096 + 2) {
            m.render(&q, &mut out);
        }
        {
            let c = &m.music.conductor;
            let now = m.music.now();
            let i = c
                .current
                .unwrap_or_else(|| panic!("run {run}: no piece at rest"));
            let slot = &c.slots[i];
            assert!(
                slot.stream == n("valley") && !slot.alone && slot.out.is_none(),
                "run {run}: the place's piece is not the valley"
            );
            assert_eq!(
                (
                    slot.duck.at(now),
                    slot.round.at(now),
                    slot.holy.at(now),
                    c.gain.at(now)
                ),
                (1.0, 0.0, 0.0, 1.0),
                "run {run}: a duck, a round or a choir is left"
            );
            assert!(!c.engaged && !c.dead && !c.off && !c.holy);
            assert_eq!(
                m.music.pool.voices_tagged(0b110 << (3 * i)),
                0,
                "run {run}: voices of the round or the choir sound at rest"
            );
            if c.sting_duck.at(now) != 1.0 {
                ducked += 1;
            }
        }
        // The zone left: then nothing is left behind.
        q.send(Command::Quiet);
        for _ in 0..(5 * rate as usize / 4_096 + 2) {
            m.render(&q, &mut out);
        }
        assert_eq!(
            m.music.sounding(),
            0,
            "run {run}: voices left after a zone left"
        );
        let c = &m.music.conductor;
        assert!(
            c.current.is_none() && c.slots.iter().all(|s| !s.used) && c.waits.is_empty(),
            "run {run}: a piece is held after a zone left"
        );
    }
    println!(
        "RA4-ok: {orders} orders at random in 60 runs of 1,500 and 6,000 buffers: no panic, no allocation, every sample finite and under 1; at most {most} of the music's voices; brought to rest, every run plays the valley at full level with no round and no choir, but in {ducked} of the 60 the stings' duck is still down (M3); nothing left 5 s after a zone left"
    );
}
