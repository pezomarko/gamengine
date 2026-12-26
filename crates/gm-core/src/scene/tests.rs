use glam::Vec3;

use super::*;
use crate::collide::BoxWorld;
use crate::trace::CollisionWorld;

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 0.01
}

fn mark(x: f32, y: f32, face: Face) -> Mark {
    Mark { at: [x, y], face }
}

/// A rank of five before the anchor and a file of three behind each.
fn rank() -> MarkSet {
    MarkSet {
        name: String::new(),
        marks: [0.0, -40.0, 40.0, -80.0, 80.0]
            .map(|y| mark(56.0, y, Face::Degrees(180.0)))
            .to_vec(),
        squad: vec![[-40.0, 0.0], [-80.0, 0.0], [-120.0, 0.0]],
    }
}

fn row(beats: Vec<Beat>) -> SceneDef {
    SceneDef {
        key: "row".into(),
        sets: vec![rank()],
        points: vec![("above".into(), [0.0, 0.0, 46.0])],
        beats,
        ..SceneDef::default()
    }
}

fn pose(at: f32, who: Role, stance: u8, secs: f32) -> Beat {
    Beat {
        at,
        kind: BeatKind::Pose {
            who,
            stance,
            clip: String::new(),
            secs,
        },
    }
}

#[test]
fn a_frame_has_its_front_ahead_and_its_left_to_the_left() {
    let f = Frame::new(Vec3::new(100.0, 200.0, 8.0), 90.0, 1.0);
    assert!(close(f.at([10.0, 0.0, 0.0]), Vec3::new(100.0, 210.0, 8.0)));
    assert!(close(f.at([0.0, 10.0, 4.0]), Vec3::new(90.0, 200.0, 12.0)));
    let twice = Frame::new(Vec3::ZERO, 0.0, 2.0);
    assert!(close(
        twice.at([10.0, 5.0, 1.0]),
        Vec3::new(20.0, 10.0, 2.0)
    ));
    // A post: at the thing, on the floor of the point before it, looking to that point.
    let post = Frame::of_post(Vec3::new(0.0, 408.0, 44.0), Vec3::new(0.0, 368.0, 0.0));
    assert!(close(post.origin(), Vec3::new(0.0, 408.0, 0.0)));
    assert!((post.yaw - -90.0).abs() < 0.01, "{}", post.yaw);
    assert!(close(post.at([40.0, 0.0, 0.0]), Vec3::new(0.0, 368.0, 0.0)));
}

#[test]
fn the_marks_go_to_the_players_then_to_companions_and_the_rest_stand_behind() {
    let set = rank();
    let seats = |players: &[(EntityId, Vec<EntityId>)]| -> Vec<Option<(u8, u8)>> {
        seating(&set, players, &|_, _| true)
            .into_iter()
            .map(|s| s.2)
            .collect()
    };
    // One player and the three the dungeon lends him: four marks, nobody behind anybody.
    let one = [(1, vec![11, 12, 13])];
    assert_eq!(
        seats(&one),
        [Some((0, 0)), Some((1, 0)), Some((2, 0)), Some((3, 0))]
    );
    let parts: Vec<Part> = seating(&set, &one, &|_, _| true)
        .into_iter()
        .map(|s| s.1)
        .collect();
    assert_eq!(
        parts,
        [
            Part::Opener,
            Part::Companion,
            Part::Companion,
            Part::Companion
        ]
    );
    // Five players and fifteen companions on five marks: each squad behind its own.
    let five: Vec<(EntityId, Vec<EntityId>)> = (1..=5)
        .map(|p| (p, vec![p * 10 + 1, p * 10 + 2, p * 10 + 3]))
        .collect();
    let all = seats(&five);
    assert_eq!(all.len(), 20);
    assert_eq!(&all[..5], [0, 1, 2, 3, 4].map(|m| Some((m, 0))));
    assert_eq!(&all[5..8], [Some((0, 1)), Some((0, 2)), Some((0, 3))]);
    assert_eq!(all[19], Some((4, 3)));
    // Two players, one squad, on a set of sixteen: the marks first.
    let mut wide = rank();
    wide.marks = (0..16)
        .map(|n| {
            mark(
                56.0 + 40.0 * (n / 5) as f32,
                40.0 * (n % 5) as f32,
                Face::Anchor,
            )
        })
        .collect();
    let two = [(1, vec![]), (2, vec![21, 22, 23])];
    let got: Vec<Option<(u8, u8)>> = seating(&wide, &two, &|_, _| true)
        .into_iter()
        .map(|s| s.2)
        .collect();
    assert_eq!(
        got,
        [
            Some((0, 0)),
            Some((1, 0)),
            Some((2, 0)),
            Some((3, 0)),
            Some((4, 0))
        ]
    );
    // A set without squad places: a companion no mark is left for is not seated; nor is a
    // sixth player on five marks.
    let mut bare = rank();
    bare.squad.clear();
    let got = seating(&bare, &five, &|_, _| true);
    assert!(got[5..].iter().all(|s| s.2.is_none()));
    let six: Vec<(EntityId, Vec<EntityId>)> = (1..=6).map(|p| (p, vec![])).collect();
    assert_eq!(seating(&set, &six, &|_, _| true)[5].2, None);
    // A mark that cannot be stood on here is passed over: the next takes its body. With
    // mark 1 in a wall and the first place behind mark 0 taken, the one player's three
    // stand on marks 2, 3 and 4.
    let free = |mark: u8, slot: u8| !(mark == 1 || (mark == 0 && slot == 1));
    let got: Vec<Option<(u8, u8)>> = seating(&set, &one, &free)
        .into_iter()
        .map(|s| s.2)
        .collect();
    assert_eq!(
        got,
        [Some((0, 0)), Some((2, 0)), Some((3, 0)), Some((4, 0))]
    );
    // Five players then have four marks: the fifth keeps his place, and his squad with
    // him; the first's squad stands behind him on the two places left there.
    let got: Vec<Option<(u8, u8)>> = seating(&set, &five, &free)
        .into_iter()
        .map(|s| s.2)
        .collect();
    assert_eq!(
        &got[..5],
        [Some((0, 0)), Some((2, 0)), Some((3, 0)), Some((4, 0)), None]
    );
    assert_eq!(&got[5..8], [Some((0, 2)), Some((0, 3)), None]);
    assert!(got[17..].iter().all(Option::is_none));
}

#[test]
fn a_seat_is_a_place_of_the_frame_and_a_facing() {
    let def = row(Vec::new());
    let mut set = rank();
    set.marks[1].face = Face::Anchor;
    set.marks[2].face = Face::On;
    let frame = Frame::new(Vec3::new(1000.0, 0.0, -64.0), 180.0, 1.0);
    // The frame looks along -X: mark 0 stands 56 that way and faces back at the anchor.
    let (at, yaw) = def.seat(&set, &frame, 0, 0).unwrap();
    assert!(close(at, Vec3::new(944.0, 0.0, -64.0)));
    assert!((yaw - 360.0).abs() < 0.01 || yaw.abs() < 0.01, "{yaw}");
    // His first companion stands 40 behind him: further from the anchor.
    let (behind, same) = def.seat(&set, &frame, 0, 1).unwrap();
    assert!(close(behind, Vec3::new(904.0, 0.0, -64.0)) && same == yaw);
    // `anchor` looks at the anchor from wherever the mark is, `on` the frame's way.
    let (at, yaw) = def.seat(&set, &frame, 1, 0).unwrap();
    assert!((yaw - yaw_toward(at, frame.origin())).abs() < 0.01);
    assert_eq!(def.seat(&set, &frame, 2, 0).unwrap().1, 180.0);
    assert_eq!(def.seat(&set, &frame, 9, 0), None);
    assert_eq!(def.seat(&set, &frame, 0, 4), None);
}

#[test]
fn a_role_s_stance_is_its_last_pose_until_that_runs_out() {
    let def = row(vec![
        pose(0.1, Role::Opener, anim::KNEEL, 2.4),
        pose(1.0, Role::Squads, anim::GUARD, 0.0),
        pose(2.0, Role::All, anim::USE, 0.5),
    ]);
    let at = |part, t| def.stance(part, t);
    assert_eq!(at(Part::Opener, 0.0), anim::IDLE);
    assert_eq!(at(Part::Opener, 0.1), anim::KNEEL);
    assert_eq!(at(Part::Opener, 1.9), anim::KNEEL);
    assert_eq!(at(Part::Opener, 2.2), anim::USE);
    // The later pose ran out: he stands, the first one is not taken up again.
    assert_eq!(at(Part::Opener, 2.6), anim::IDLE);
    assert_eq!(at(Part::Player, 1.5), anim::IDLE);
    assert_eq!(at(Part::Companion, 1.5), anim::GUARD);
    assert_eq!(at(Part::Companion, 2.9), anim::IDLE);
    // Before the staging and at the end everybody stands.
    assert_eq!(at(Part::Opener, -0.1), anim::IDLE);
    assert_eq!(at(Part::Companion, def.lasts), anim::IDLE);
    assert_eq!(def.stance_of_anchor(2.2), anim::USE);
    assert_eq!(def.stance_of_anchor(1.5), anim::IDLE);
}

fn start_of(def: &SceneDef, frame: Frame, parts: &[Part]) -> Start {
    let set = def.set_at(0);
    let cast = parts.iter().enumerate().map(|(n, part)| {
        let (at, yaw) = def.seat(set, &frame, n as u8, 0).unwrap();
        Seat {
            id: 100 + n as u32,
            part: *part,
            mark: n as u8,
            slot: 0,
            at: (at + Vec3::Z * 24.0).into(),
            yaw,
        }
    });
    Start {
        frame,
        cast: cast.collect(),
        ..Start::default()
    }
}

#[test]
fn a_body_is_where_its_seat_is_and_turns_where_a_beat_turns_its_role() {
    let face = |at: f32, who, to: Place, on| Beat {
        at,
        kind: BeatKind::Face { who, to, on },
    };
    let def = row(vec![
        face(1.0, Role::Others, Place::at(Spot::Named(0)), false),
        face(2.0, Role::All, Place::default(), true),
    ]);
    let frame = Frame::new(Vec3::ZERO, 90.0, 1.0);
    let start = start_of(&def, frame, &[Part::Opener, Part::Player]);
    let none = |_: &str| None;
    let (opener, other) = (&start.cast[0], &start.cast[1]);
    assert_eq!(
        def.place_at(&start, opener, 1.5, &none),
        (Vec3::from(opener.at), opener.yaw)
    );
    let (at, yaw) = def.place_at(&start, other, 1.5, &none);
    assert_eq!(at, Vec3::from(other.at));
    assert!((yaw - yaw_toward(at, Vec3::new(0.0, 0.0, 46.0))).abs() < 0.01);
    assert_eq!(def.place_at(&start, other, 0.5, &none).1, other.yaw);
    assert_eq!(def.place_at(&start, opener, 2.0, &none).1, 90.0);
    assert_eq!(def.place_at(&start, other, 2.5, &none).1, 90.0);
}

#[test]
fn the_places_a_beat_names() {
    let def = row(Vec::new());
    let frame = Frame::new(Vec3::new(0.0, 0.0, 10.0), 0.0, 1.0);
    let start = start_of(&def, frame, &[Part::Opener, Part::Player, Part::Companion]);
    let of = |name: &str| (name == "keyhole").then_some([12.0, 0.0, 12.0]);
    let at = |place: Place| def.place(&start, &place, &of);
    assert_eq!(at(Place::at(Spot::Anchor)), Vec3::new(0.0, 0.0, 10.0));
    assert_eq!(
        at(Place::at(Spot::Of("keyhole".into()))),
        Vec3::new(12.0, 0.0, 22.0)
    );
    assert_eq!(at(Place::at(Spot::Of("nothing".into()))), frame.origin());
    assert_eq!(at(Place::at(Spot::Named(0))), Vec3::new(0.0, 0.0, 56.0));
    let opener = Vec3::from(start.cast[0].at);
    assert_eq!(at(Place::at(Spot::Body(Role::Opener))), opener);
    assert_eq!(
        at(Place::at(Spot::Hands(Role::Opener))),
        opener + Vec3::Z * 2.0
    );
    assert_eq!(
        at(Place::at(Spot::Head(Role::Squads))),
        Vec3::from(start.cast[2].at) + Vec3::Z * 32.0
    );
    let mid = Place {
        a: Spot::Body(Role::Opener),
        b: Spot::Anchor,
        share: 0.5,
    };
    assert!(close(at(mid), (opener + frame.origin()) * 0.5));
    // A role nobody has is the anchor, a body's height over its floor.
    let alone = start_of(&def, frame, &[Part::Opener]);
    let body = def.place(&alone, &Place::at(Spot::Body(Role::Others)), &of);
    assert_eq!(body, Vec3::new(0.0, 0.0, 34.0));
}

#[test]
fn seconds_are_the_first_tick_at_or_after_them_at_any_rate() {
    assert_eq!(ticks(0.25, TickRate::TOWN), 5);
    assert_eq!(ticks(0.25, TickRate::COMBAT), 16);
    assert_eq!(ticks(0.0, TickRate::TOWN), 0);
    assert_eq!(ticks(0.05, TickRate::TOWN), 1);
    assert_eq!(ticks(0.06, TickRate::TOWN), 2);
    assert_eq!(ticks(3.0, TickRate::COMBAT), 192);
    // The zone's beats of a row fire in the same order at both rates.
    let def = row(vec![
        pose(0.0, Role::Opener, anim::USE, 0.0),
        Beat {
            at: 0.6,
            kind: BeatKind::State {
                state: "open".into(),
                secs: 0.9,
                ease: Ease::Back,
            },
        },
        Beat {
            at: 0.61,
            kind: BeatKind::Dark { secs: 0.3 },
        },
        Beat {
            at: 2.8,
            kind: BeatKind::Gift,
        },
    ]);
    let order = |rate| -> Vec<(usize, u32)> {
        def.zone_beats()
            .map(|(n, b)| (n, ticks(b.at, rate)))
            .collect()
    };
    let (slow, fast) = (order(TickRate::TOWN), order(TickRate::COMBAT));
    assert_eq!(slow.iter().map(|b| b.0).collect::<Vec<_>>(), [0, 1, 3]);
    assert_eq!(fast.iter().map(|b| b.0).collect::<Vec<_>>(), [0, 1, 3]);
    assert!(slow.windows(2).all(|w| w[0].1 <= w[1].1) && fast.windows(2).all(|w| w[0].1 <= w[1].1));
}

#[test]
fn the_staging_and_the_cut_back_are_made_in_the_dark() {
    let def = row(vec![Beat {
        at: 1.0,
        kind: BeatKind::Dark { secs: 0.4 },
    }]);
    let is = |t: f32, dark: f32| {
        assert!(
            (def.dark(t) - dark).abs() < 1e-4,
            "at {t}: {} is not {dark}",
            def.dark(t)
        );
    };
    is(-def.lead, 0.0);
    is(-def.lead * 0.5, 0.5);
    is(0.0, 1.0);
    is(def.opens, 0.0);
    is(0.8, 0.0);
    // The dip is whole in its middle.
    is(1.2, 1.0);
    is(1.4, 0.0);
    is(def.lasts - def.closes, 0.0);
    is(def.lasts, 1.0);
    assert_eq!(def.bars_in(-def.lead), 0.0);
    assert_eq!(def.bars_in(0.0), 0.0);
    assert_eq!(def.bars_in(1.0), 1.0);
}

/// The act's eye (`gm-client/src/act.rs` on main `a45ea720`), as a shot.
fn the_acts_shot() -> Shot {
    Shot {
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
        off: 136.0,
        draw: 0.74,
        zoom: [1.15, 1.30],
        secs: 3.0,
        ..Shot::default()
    }
}

/// He stands two steps before an altar at the far wall of a room: the act's own test room.
fn at_the_altar() -> (BoxWorld, Vec3, Vec3, Vec3) {
    let mut world = BoxWorld::floor();
    world.push(Vec3::new(-400.0, 60.0, 0.0), Vec3::new(400.0, 90.0, 300.0));
    world.push(Vec3::new(-24.0, 28.0, 0.0), Vec3::new(24.0, 60.0, 40.0));
    let man = Vec3::new(0.0, -40.0, 24.0);
    let stone = Vec3::new(0.0, 40.0, 44.0);
    let mut look = man + (stone - man).truncate().extend(0.0) * 0.45;
    look.z = 27.0;
    (world, man, stone, look)
}

fn eye_of(world: &BoxWorld, bodies: &[Vec3]) -> Option<Eye> {
    let (_, man, stone, look) = at_the_altar();
    // (He faces the stone, along +Y: straight behind him is -Y.)
    let back = 270.0;
    let see = [stone + Vec3::Z * 10.0];
    stand(
        world,
        &the_acts_shot(),
        (look, man, back),
        0.0,
        &see,
        bodies,
    )
}

#[test]
fn the_eye_sees_the_man_and_the_thing_and_draws_in() {
    let (world, man, stone, look) = at_the_altar();
    let eye = eye_of(&world, &[]).unwrap();
    assert_eq!(eye.stand, 0);
    assert_eq!(eye.look, look);
    assert!((eye.to - look).length() < (eye.from - look).length() * 0.8);
    let shot = the_acts_shot();
    for t in 0..=30 {
        let (at, yaw, pitch, zoom) = eye.at(&shot, t as f32 * 0.1);
        assert!(world.trace(Hull::Point, at, man).fraction >= 1.0);
        let look = crate::sim::view_dir(yaw, pitch);
        for seen in [man, stone] {
            assert!((seen - at).normalize().dot(look) > 35f32.to_radians().cos());
        }
        assert!((1.15..=1.30).contains(&zoom));
    }
}

#[test]
fn a_wall_at_his_side_or_a_mate_in_the_line_moves_the_eye() {
    let (world, man, ..) = at_the_altar();
    let open = eye_of(&world, &[]).unwrap();
    let mate = (open.from + man) * 0.5;
    let other = eye_of(&world, &[mate]).unwrap();
    assert_ne!(open.stand, other.stand, "a mate stands in the line");
    // A mate in every line: the eye is hidden wherever it stands, and takes the first all
    // the same rather than nothing.
    let shot = the_acts_shot();
    let mates: Vec<Vec3> = (0..shot.stands.len())
        .filter_map(|n| {
            let mut one = shot.clone();
            one.stands = vec![shot.stands[n]];
            let (_, man, stone, look) = at_the_altar();
            let see = [stone + Vec3::Z * 10.0];
            let eye = stand(&world, &one, (look, man, 270.0), 0.0, &see, &[])?;
            Some((eye.from + man) * 0.5)
        })
        .collect();
    assert_eq!(eye_of(&world, &mates).unwrap().stand, 0);
    // The wall closes on the side the eye would stand at.
    let (mut walled, ..) = at_the_altar();
    let side = open.from.x.signum() * 40.0;
    walled.push(
        Vec3::new(side.min(side * 2.0), -400.0, 0.0),
        Vec3::new(side.max(side * 2.0), 60.0, 300.0),
    );
    let moved = eye_of(&walled, &[]).unwrap();
    assert!(moved.from.x.signum() != open.from.x.signum() || moved.from.x.abs() < 40.0);
}

#[test]
fn in_a_cupboard_there_is_no_eye() {
    let mut world = BoxWorld::floor();
    for (lo, hi) in [
        (Vec3::new(-90.0, -20.0, 0.0), Vec3::new(-20.0, 20.0, 90.0)),
        (Vec3::new(20.0, -20.0, 0.0), Vec3::new(90.0, 20.0, 90.0)),
        (Vec3::new(-90.0, -90.0, 0.0), Vec3::new(90.0, -20.0, 90.0)),
        (Vec3::new(-90.0, 20.0, 0.0), Vec3::new(90.0, 90.0, 90.0)),
        (Vec3::new(-90.0, -90.0, 60.0), Vec3::new(90.0, 90.0, 90.0)),
    ] {
        world.push(lo, hi);
    }
    let man = Vec3::new(0.0, 0.0, 24.0);
    let look = Vec3::new(0.0, 10.0, 27.0);
    assert_eq!(
        stand(&world, &the_acts_shot(), (look, man, 270.0), 0.0, &[], &[]),
        None
    );
}

#[test]
fn two_places_are_apart_when_an_axis_parts_their_boxes() {
    let mut def = row(Vec::new());
    assert_eq!(def.faults(), Vec::<String>::new());
    assert_eq!(def.places(def.set_at(0)).len(), 20);
    // 30 by 30 is 42 apart and stands in each other; 0 by 32 touches and does not.
    def.sets[0].marks[1] = mark(86.0, -30.0, Face::Anchor);
    assert!(
        def.faults()
            .iter()
            .any(|f| f.contains("stand in each other")),
        "{:?}",
        def.faults()
    );
    def.sets[0].marks[1] = mark(56.0, -32.0, Face::Anchor);
    def.sets[0].squad.clear();
    assert_eq!(def.faults(), Vec::<String>::new());
    // A scene that stages nobody needs no marks; one that seats a party needs five.
    def.sets[0].marks.truncate(4);
    assert!(def.faults().iter().any(|f| f.contains("marks: 4")));
    def.stage = Stage::None;
    def.squads = Squads::Stay;
    assert_eq!(def.faults(), Vec::<String>::new());
    // A table: a key twice, an `again` that names itself or another kind of scene.
    let (a, mut b) = (row(Vec::new()), row(Vec::new()));
    assert!(faults(&[a.clone(), b.clone()])[0].contains("twice"));
    b.key = "other".into();
    b.again = Some(1);
    assert!(faults(&[a.clone(), b.clone()])[0].contains("itself"));
    b.again = Some(0);
    b.about = About::Post;
    assert!(faults(&[a, b])[0].contains("something else"));
}

/// The eye of a row's shot, as the player, the bench and the map's check ask for it: the
/// act's own picture from the rite's frame (at the stone, looking to where he stands).
#[test]
fn a_row_s_eye_is_asked_through_one_function() {
    let (world, man, stone, look) = at_the_altar();
    let frame = Frame::of_post(stone, Vec3::new(0.0, 0.0, 0.0));
    assert!((frame.yaw - -90.0).abs() < 0.01);
    let mut shot = the_acts_shot();
    // (In the frame: 35 before the stone at 27, and the stone's top and 10.)
    shot.look = Place::at(Spot::Named(0));
    shot.see = vec![Place::at(Spot::Named(1))];
    let def = SceneDef {
        points: vec![
            ("look".into(), [44.0, 0.0, 27.0]),
            ("top".into(), [0.0, 0.0, 54.0]),
        ],
        beats: vec![Beat {
            at: 0.0,
            kind: BeatKind::Shot(shot.clone()),
        }],
        ..row(Vec::new())
    };
    let start = Start {
        frame,
        cast: vec![Seat {
            id: 1,
            part: Part::Opener,
            at: man.into(),
            yaw: 90.0,
            ..Seat::default()
        }],
        ..Start::default()
    };
    let none = |_: &str| None;
    assert!(close(def.place(&start, &shot.look, &none), look));
    let eye = def.eye(&start, &shot, &world, &[man], &none).unwrap();
    let acts = eye_of(&world, &[]).unwrap();
    assert_eq!(eye.stand, acts.stand, "the same stand as the act's");
    assert!(close(eye.from, acts.from) && close(eye.to, acts.to) && close(eye.look, acts.look));
    // A mate in the line moves it; the man himself is nobody in his own line.
    let mate = (eye.from + man) * 0.5;
    assert_ne!(
        def.eye(&start, &shot, &world, &[man, mate], &none)
            .unwrap()
            .stand,
        0
    );
    // The bars come from the staging on, not in the lead.
    assert_eq!(def.bars_in(-0.1), 0.0);
    assert!(def.bars_in(0.1) > 0.0 && def.bars_in(0.1) < 1.0);
}
