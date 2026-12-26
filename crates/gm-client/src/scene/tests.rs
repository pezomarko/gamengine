//! The player at a time (docs/SCENES.md 8.3): what it shows is a function of the row,
//! what the zone said and the time; and the rite's row gives the rite's act's numbers.

use glam::Vec3;
use gm_core::collide::BoxWorld;
use gm_core::scene::{
    About, Beat, BeatKind, Face, Frame, Fx, FxKind, Ink, Mark, MarkSet, Others, Part, Place, Role,
    SceneDef, Seat, Shot, Spot, Start, Thing, WordStyle,
};
use gm_core::sim::anim;
use gm_core::trace::Hull;

use super::*;

fn beat(at: f32, kind: BeatKind) -> Beat {
    Beat { at, kind }
}

fn named(n: u8) -> Place {
    Place::at(Spot::Named(n))
}

fn hands() -> Place {
    Place::at(Spot::Hands(Role::Opener))
}

/// The rite as docs/SCENES.md 3.5 has it: `act.rs`'s times, places and sizes. Its anchor
/// is the altar's stone, its front the side one stands at; he kneels 64 before it.
pub(super) fn rite() -> SceneDef {
    let shot = Shot {
        stands: vec![
            [58.0, 62.0],
            [-58.0, 62.0],
            [86.0, 58.0],
            [-86.0, 58.0],
            [28.0, 88.0],
            [-28.0, 88.0],
            [112.0, 64.0],
            [-112.0, 64.0],
        ],
        look: named(2),
        see: vec![named(0)],
        back: 0.0,
        behind: Role::Opener,
        off: 136.0,
        draw: 0.74,
        zoom: [1.15, 1.30],
        secs: 3.0,
        own_eyes: true,
    };
    let fx = |kind, at: Place, size, secs| Fx {
        kind,
        at,
        to: hands(),
        ink: Ink::Element,
        size,
        secs,
        rise: 0.85,
        fall: 0.7,
        count: 22,
        each: 0.87,
    };
    SceneDef {
        key: "rite".into(),
        about: About::Post,
        lasts: 3.0,
        sets: vec![MarkSet {
            name: String::new(),
            marks: vec![
                Mark {
                    at: [64.0, 0.0],
                    face: Face::Anchor,
                },
                Mark {
                    at: [100.0, -62.0],
                    face: Face::Anchor,
                },
            ],
            squad: vec![[-40.0, -20.0], [-40.0, 20.0], [-78.0, 0.0]],
        }],
        points: vec![
            ("stone".into(), [0.0, 0.0, 44.0]),
            ("light".into(), [0.0, 0.0, 38.0]),
            // 45% of the way from him to the stone, 27 over the floor.
            ("look".into(), [35.2, 0.0, 27.0]),
        ],
        beats: vec![
            beat(0.0, BeatKind::Shot(shot)),
            beat(
                0.1,
                BeatKind::Pose {
                    who: Role::Opener,
                    stance: anim::KNEEL,
                    clip: String::new(),
                    secs: 2.4,
                },
            ),
            beat(0.25, BeatKind::Fx(fx(FxKind::Fires, named(0), 46.0, 3.1))),
            beat(0.25, BeatKind::Fx(fx(FxKind::Glow, named(1), 15.0, 3.1))),
            beat(0.30, BeatKind::Fx(fx(FxKind::Sparks, named(0), 0.0, 1.9))),
            beat(1.1, BeatKind::Fx(fx(FxKind::Flash, hands(), 22.0, 0.9))),
            beat(
                1.1,
                BeatKind::Cue {
                    cue: "chime".into(),
                    from: Place::at(Spot::Body(Role::Opener)),
                },
            ),
            beat(
                1.1,
                BeatKind::Words {
                    key: "{0}".into(),
                    style: WordStyle::Name,
                    secs: 1.9,
                    high: gm_core::scene::WORDS_HIGH,
                },
            ),
            beat(3.0, BeatKind::Gift),
        ],
        ..SceneDef::default()
    }
}

/// An altar at the far wall of a room (the act's own test room): the stone at (0, 40),
/// its front to the south.
fn room() -> (BoxWorld, Frame) {
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(-400.0, 60.0, 0.0), Vec3::new(400.0, 90.0, 300.0));
    world.push(Vec3::new(-24.0, 28.0, 0.0), Vec3::new(24.0, 60.0, 40.0));
    let frame = Frame::of_post(Vec3::new(0.0, 40.0, 0.0), Vec3::new(0.0, 0.0, 0.0));
    (world, frame)
}

/// What a zone says of `row` at `frame` with so many players in its cast, each on his
/// mark, the hull's middle 24 over the floor.
pub(super) fn start_of(row: &SceneDef, frame: Frame, players: usize) -> Start {
    let set = row.set_at(0);
    let cast = (0..players.min(set.marks.len()))
        .map(|n| {
            let (at, yaw) = row.seat(set, &frame, n as u8, 0).expect("a mark");
            Seat {
                id: 10 + n as u32,
                part: if n == 0 { Part::Opener } else { Part::Player },
                mark: n as u8,
                slot: 0,
                at: (at - Vec3::Z * Hull::Player.mins().z).into(),
                yaw,
            }
        })
        .collect();
    Start {
        id: 1,
        row: 0,
        t0: 1000,
        frame,
        cast,
        words: vec!["Break Armor".into()],
        ink: 1,
        ..Start::default()
    }
}

fn playing(players: usize) -> (BoxWorld, Playing) {
    let (world, frame) = room();
    let row = rite();
    let start = start_of(&row, frame, players);
    let mut playing = Playing::new(&row, start, &|_| None, &[]);
    playing.choose(-row.lead, &world, &[]);
    (world, playing)
}

#[test]
fn the_dark_is_whole_at_the_staging_and_the_eye_changes_under_it() {
    let (_, p) = playing(1);
    // The lead: the dark comes down over the watcher's own view.
    let lead = p.picture(-0.2);
    assert!(lead.view.is_none() && lead.dark > 0.0 && lead.dark < 1.0);
    assert_eq!(p.picture(-0.25).dark, 0.0);
    let first = p.picture(0.0);
    assert!(first.view.is_some() && first.dark == 1.0);
    assert_eq!(p.picture(0.5).dark, 0.0);
    assert_eq!(p.picture(3.0).dark, 1.0);
    assert!(!p.over(2.99) && p.over(3.0));
    // Its time is the tick the world is shown at, less the staging's.
    assert_eq!(p.time(1000.0, 20), 0.0);
    assert_eq!(p.time(995.0, 20), -0.25);
    assert!((p.time(1000.0 + 96.0, 64) - 1.5).abs() < 1e-6);
}

#[test]
fn the_rite_s_row_gives_the_act_s_numbers() {
    let (world, p) = playing(1);
    let man = Vec3::from(p.start.cast[0].at);
    assert!((man - Vec3::new(0.0, -24.0, 24.0)).length() < 1e-3, "{man}");
    // The act of main a45ea720 (`act.rs`, gone with the rite on scenes), in its own
    // arithmetic at the same place: it looked 45% of the way from the man to the stone,
    // 27 over the floor; its eye stood 58 degrees round from straight behind him, 136 off
    // that point and 62 over the floor, where the walls let it (here they do); it drew in
    // to 74% of that, slow at both ends, and the lens closed from 1.15 to 1.30.
    let stone = Vec3::new(0.0, 40.0, 44.0);
    let mut at = man + (stone - man).truncate().extend(0.0) * 0.45;
    at.z = 27.0;
    let facing = gm_core::sim::yaw_toward(man, stone);
    let (ahead, _) = gm_core::movement::yaw_vectors(facing + 180.0 + 58.0);
    let mut from = at + ahead * 136.0;
    from.z = 62.0;
    assert!(
        world
            .trace(Hull::Point, man + Vec3::Z * 12.0, from)
            .fraction
            >= 1.0
    );
    let to = at + (from - at) * 0.74;
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    for step in 0..=60 {
        let t = step as f32 * 0.05;
        let view = p.picture(t).view.expect("the scene's eye");
        let eye = from.lerp(to, ease(t / 3.0));
        let d = (at - eye).normalize();
        let (yaw, pitch) = (d.y.atan2(d.x).to_degrees(), -d.z.asin().to_degrees());
        assert!((view.eye - eye).length() < 0.01, "the eye at {t}");
        assert!((view.yaw - yaw).abs() < 0.01 && (view.pitch - pitch).abs() < 0.01);
        let lens = 1.15 + 0.15 * ease(t / 3.0);
        assert!((view.zoom - lens).abs() < 1e-4, "the lens at {t}");
    }
    // The dark: 0.22 s out of it and 0.22 s into it.
    for step in 0..=300 {
        let t = step as f32 * 0.01;
        let veil = (1.0 - t / 0.22).max(1.0 - (3.0 - t) / 0.22).clamp(0.0, 1.0);
        assert!((p.picture(t).dark - veil).abs() < 1e-4, "the dark at {t}");
    }
    // The name comes as the act named it, and stands to the end.
    assert!(p.picture(1.09).words.is_empty());
    let said = &p.picture(1.1).words[0];
    assert_eq!(
        (said.text.as_str(), said.style),
        ("Break Armor", WordStyle::Name)
    );
    assert!(said.to_the_end);
    assert_eq!(p.picture(2.99).words.len(), 1);
    // He kneels and is up again before the game is his.
    let stance = |t: f32| p.posed(10, t).expect("the opener").0;
    assert_eq!(
        [stance(0.05), stance(0.1), stance(2.49)],
        [anim::IDLE, anim::KNEEL, anim::KNEEL]
    );
    assert_eq!([stance(2.5), stance(3.0)], [anim::IDLE, anim::IDLE]);
}

#[test]
fn a_mate_in_the_line_or_a_wall_moves_the_eye_and_a_cupboard_has_none() {
    let (world, open) = playing(1);
    assert_eq!(open.stand_of(0), Some(Some(0)));
    // A stranger who plants himself before the eye counts as a mate does.
    let eye = open.picture(0.0).view.unwrap().eye;
    let man = Vec3::from(open.start.cast[0].at);
    let mut moved = open.clone();
    moved.eyes.clear();
    moved.choose(0.0, &world, &[(eye + man) * 0.5]);
    assert_ne!(
        moved.stand_of(0),
        Some(Some(0)),
        "a stranger stands in the line"
    );
    // A cupboard: no stand sees him, and the shot is seen from the own eyes.
    let mut cupboard = BoxWorld::floor();
    for (lo, hi) in [
        (Vec3::new(-90.0, -44.0, 0.0), Vec3::new(-20.0, -4.0, 90.0)),
        (Vec3::new(20.0, -44.0, 0.0), Vec3::new(90.0, -4.0, 90.0)),
        (Vec3::new(-90.0, -114.0, 0.0), Vec3::new(90.0, -44.0, 90.0)),
        (Vec3::new(-90.0, -4.0, 0.0), Vec3::new(90.0, 66.0, 90.0)),
        (Vec3::new(-90.0, -114.0, 60.0), Vec3::new(90.0, 66.0, 90.0)),
    ] {
        cupboard.push(lo, hi);
    }
    let mut shut = open.clone();
    shut.eyes.clear();
    shut.choose(0.0, &cupboard, &[]);
    assert_eq!(shut.stand_of(0), Some(None));
    let picture = shut.picture(1.5);
    assert!(picture.view.is_none() && picture.bars == 1.0 && picture.words.len() == 1);
}

#[test]
fn a_cue_is_played_once_at_any_pace_and_never_one_that_is_behind() {
    for fps in [20.0_f32, 240.0] {
        let (_, mut p) = playing(1);
        let mut heard = Vec::new();
        let frames = (3.5 * fps) as usize;
        for frame in 0..frames {
            let t = -0.25 + frame as f32 / fps;
            heard.extend(p.cues(t).into_iter().map(|(cue, _)| (cue, t)));
        }
        assert_eq!(heard.len(), 1, "at {fps} frames a second: {heard:?}");
        let (cue, at) = &heard[0];
        assert!(cue == "chime" && (1.1..1.1 + 1.0 / fps + 1e-3).contains(at));
    }
    // Asked for the middle first (a client that arrives in it): nothing of what is behind.
    let (_, mut p) = playing(1);
    assert!(p.cues(2.0).is_empty() && p.cues(2.1).is_empty());
    // A stall of a second: a cue that old is not played any more.
    let (_, mut p) = playing(1);
    assert!(p.cues(1.0).is_empty() && p.cues(2.0).is_empty());
    // Where it sounds: at the opener.
    let (_, mut p) = playing(1);
    p.cues(1.0);
    let at = p.cues(1.2)[0].1;
    assert_eq!(at, Vec3::from(p.start.cast[0].at));
}

#[test]
fn the_light_is_drawn_from_its_beat_on_and_in_the_opener_s_element() {
    let (_, p) = playing(1);
    let eye = Vec3::new(100.0, -100.0, 60.0);
    let drawn = |t: f32| {
        let mut mesh = FxMesh::default();
        p.light(&mut mesh, t, eye);
        mesh
    };
    assert!(drawn(0.2).verts.is_empty());
    let whole = drawn(1.2);
    assert!(
        whole.verts.len() > 300,
        "fires, a glow, threads and a flash"
    );
    // Water's blue: every vertex is the ink or the ink paled.
    let blue = crate::avatars::ASPECT_COLOURS[1];
    assert!(whole.verts.iter().all(|v| v.color[2] >= blue[2] - 1e-3));
    // Without a fire of the map near it: two candles on the stone.
    assert_eq!(p.fires[0].1.len(), 2);
    assert!(p.fires[0].1.iter().all(|c| c.z == 52.0));
}

/// A chest's key (docs/SCENES.md 3.4): it rises out of the chest turning, hangs, and
/// goes to the opener's hands.
fn chest() -> SceneDef {
    let thing = |from: Place, to: Place, secs, spin, size, stays| Thing {
        model: String::new(),
        from,
        to,
        secs,
        arc: 0.0,
        up: [90.0, 90.0],
        spin,
        roll: 0.0,
        size,
        stays,
    };
    SceneDef {
        key: "chest".into(),
        lasts: 4.4,
        others: Others::Hidden,
        sets: vec![MarkSet {
            name: String::new(),
            marks: vec![Mark {
                at: [48.0, 0.0],
                face: Face::Anchor,
            }],
            squad: vec![[-40.0, -20.0], [-40.0, 20.0], [-78.0, 0.0]],
        }],
        points: vec![("above".into(), [0.0, 0.0, 50.0])],
        beats: vec![
            beat(
                1.2,
                BeatKind::Thing(thing(
                    Place::at(Spot::Anchor),
                    named(0),
                    0.7,
                    180.0,
                    [0.6, 1.8],
                    true,
                )),
            ),
            beat(
                2.15,
                BeatKind::Thing(Thing {
                    arc: 16.0,
                    ..thing(named(0), hands(), 0.65, 360.0, [1.8, 0.9], false)
                }),
            ),
        ],
        ..SceneDef::default()
    }
}

#[test]
fn a_thing_rises_hangs_flies_and_is_gone_and_goes_on_from_where_it_was() {
    let row = chest();
    let frame = Frame::new(Vec3::new(200.0, 0.0, 0.0), 0.0, 1.0);
    let mut start = start_of(&row, frame, 1);
    start.thing = "key_brass".into();
    let p = Playing::new(&row, start, &|_| None, &[]);
    assert_eq!(p.models(), ["key_brass"]);
    let at = |t: f32| {
        let things = p.picture(t).things;
        assert!(things.len() <= 1);
        things.into_iter().next()
    };
    assert!(at(1.19).is_none(), "not before its beat");
    let rising = at(1.55).expect("rising");
    let (size, turn, place) = rising.at.to_scale_rotation_translation();
    assert!(place.z > 10.0 && place.z < 40.0 && (place.x - 200.0).abs() < 1e-3);
    assert!((size.x - 1.2).abs() < 1e-3 && rising.model == "key_brass");
    // Upright: its +X points up, whatever its turn about the world's up.
    assert!((turn * Vec3::X).z > 0.999);
    // It hangs where it came to, still, between its two beats.
    let (hang_a, hang_b) = (at(1.95).unwrap(), at(2.1).unwrap());
    assert_eq!(hang_a, hang_b);
    assert!((hang_a.at.translation.z - 50.0).abs() < 1e-3 && hang_a.size == 1.8);
    // Half a turn in 0.7 s at 180 a second is 126 degrees: the flight goes on from there.
    let yaw_of = |thing: &ThingNow| {
        let (_, turn, _) = thing.at.to_scale_rotation_translation();
        let z = turn * Vec3::Z;
        // (Upright, its own +Z lies level and turns with it.)
        z.y.atan2(z.x).to_degrees()
    };
    let turned = (yaw_of(&at(2.16).unwrap()) - yaw_of(&hang_a)).rem_euclid(360.0);
    assert!(turned < 10.0, "no jump as the second beat begins: {turned}");
    // In flight: over the straight line, towards his hands, smaller.
    let flying = at(2.475).unwrap();
    let hands = p.place(&hands());
    let straight = Vec3::new(200.0, 0.0, 50.0).lerp(hands, 0.5);
    assert!((flying.at.translation.z - straight.z - 16.0).abs() < 0.01);
    assert!(flying.size < 1.8 && flying.size > 0.9);
    assert!(at(2.81).is_none(), "gone when it has arrived");
}

#[test]
fn while_one_watches_only_the_cast_and_living_creatures_are_drawn() {
    let (_, p) = playing(2);
    // (id, alive, a creature)
    assert!(p.shows(10, true, false) && p.shows(11, true, false));
    assert!(!p.shows(99, true, false), "a player of another party");
    assert!(!p.shows(98, false, true), "a creature's body");
    assert!(p.shows(97, true, true), "a living creature stays");
    let mut crowd = p.clone();
    crowd.row.others = Others::Shown;
    assert!(crowd.shows(99, true, false) && crowd.shows(98, false, true));
    // Where a body of the cast stands, and in what stance: the zone's own functions.
    let (stance, at, yaw) = p.posed(10, 1.0).unwrap();
    assert_eq!((stance, yaw), (anim::KNEEL, 90.0));
    assert!((at - Vec3::new(0.0, -24.0, 24.0)).length() < 1e-3, "{at}");
    assert_eq!(p.posed(11, 1.0).unwrap().0, anim::IDLE);
    assert!(p.posed(99, 1.0).is_none());
    // One of the cast whom no mark was left for keeps his own place: he is not drawn
    // where he would stand in the picture, near the anchor, and is drawn far from it.
    let mut kept = p.clone();
    kept.start.cast[1].mark = gm_core::scene::NO_MARK;
    kept.start.cast[1].at = [40.0, 0.0, 24.0];
    assert!(!kept.shows(11, true, false));
    kept.start.cast[1].at = [400.0, 0.0, 24.0];
    assert!(kept.shows(11, true, false));
}

#[test]
fn a_sentence_is_filled_with_the_starter_s_words_or_is_them() {
    let words = ["The Hall's key".to_string(), "2 silver".to_string()];
    // The name is the sentence: the starter's word itself.
    assert_eq!(sentence("{0}", &words), "The Hall's key");
    assert_eq!(sentence("{1}", &words), "2 silver");
    // A word nobody handed the scene, and a key the table does not have, say nothing.
    assert_eq!(sentence("{2}", &words), "");
    assert_eq!(sentence("scene.nowhere.name", &words), "");
    // One of a family of the table (WORDS.md: what content names by key) is the table's.
    let fire = gm_words::find("element", "fire", "name").expect("the element's name");
    assert_eq!(sentence("element.fire.name", &words), fire);
}

#[test]
fn every_row_of_the_pack_plays_from_its_lead_to_its_end() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    let pack = gm_content::load_dir(&dir, gm_core::tick::TickRate::COMBAT).expect("the content");
    let world = BoxWorld::floor();
    for row in &pack.scenes {
        let frame = Frame::new(Vec3::ZERO, 0.0, 1.0);
        for players in [1, 2, 5] {
            let start = start_of(row, frame, players);
            let mut p = Playing::new(row, start, &|_| None, &[]);
            let (mut cues, mut t) = (0, -row.lead);
            while t <= row.lasts + 0.5 {
                p.choose(t, &world, &[]);
                let picture = p.picture(t);
                assert!(
                    (0.0..=1.0).contains(&picture.dark),
                    "{}: dark at {t}",
                    row.key
                );
                if t < 0.0 {
                    assert!(picture.view.is_none(), "{}: an eye in the lead", row.key);
                }
                cues += p.cues(t).len();
                let mut mesh = FxMesh::default();
                p.light(&mut mesh, t, Vec3::new(100.0, 100.0, 60.0));
                t += 0.05;
            }
            let dark = |t: f32| p.picture(t).dark;
            assert!(dark(0.0) == 1.0 && dark(row.lasts) == 1.0, "{}", row.key);
            let in_row = row
                .beats
                .iter()
                .filter(|b| matches!(b.kind, BeatKind::Cue { .. }));
            assert_eq!(cues, in_row.count(), "{}: every cue once", row.key);
            // On an open floor every shot finds a stand.
            for (n, b) in row.beats.iter().enumerate() {
                if matches!(b.kind, BeatKind::Shot(_)) {
                    assert!(
                        matches!(p.stand_of(n), Some(Some(_))),
                        "{}: shot {n}",
                        row.key
                    );
                }
            }
        }
    }
}
