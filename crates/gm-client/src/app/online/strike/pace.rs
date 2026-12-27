//! The client at a zone's pace (GM.md 2, `Pace`): a zone of the game's own
//! (`gm_core::sim::Zone`) stepped by the wall at 1.0, at 0.7, and from the one to the other
//! and back in one session, its snapshots and its word of the pace on the wire, and this
//! client's frame as `App::online_frame` runs it: the frame's seconds of the game from the
//! `GameClock`, a tick's by the wall from `tick_secs`. A client that is `deaf` to the pace is
//! run beside it, so that each check is seen to fail where the pace is not taken.

use super::*;
use crate::app::pace::{GameClock, Paces, tick_secs};
use gm_core::sim::{Player, Zone};

const OTHER_ID: u32 = 2;
/// When the own body lets its bolt go, when the other body and the own one press their
/// blows, and how long a scene of them lasts: seconds of the wall.
const SHOT_AT: f32 = 1.0;
const OTHER_AT: f32 = 1.4;
const OWN_AT: f32 = 3.0;
const FIGHT_SECS: f32 = 5.0;

/// The frame rates the scenes are drawn at. (100 at 0.7 are the strike test's 144 a second of
/// the game: drawn finer, the made-up blow's first frame turns by less than the degree that
/// `past_strike` asks for, at 1.0 as at 0.7.)
const RATES: [f32; 3] = [30.0, 60.0, 100.0];

const EVEN: Paces = Paces(&[(0.0, 1.0)]);
const SLOW: Paces = Paces(&[(0.0, 0.7)]);

/// What the hands do in a scene.
#[derive(Clone, Copy, PartialEq)]
enum Hands {
    /// The own body runs, strafes and turns, all the time.
    Runs,
    /// It stands and shoots, then strikes; the other body strikes between.
    Fights,
}

/// What a scene came to.
#[derive(Debug, Default)]
struct Seen {
    corrections: u64,
    /// The zone's: the own frames its queue had no room for, and the ticks it had none.
    dropped: u64,
    starved: u64,
    /// The fastest the own body was drawn to go (a frame's way over its seconds of the
    /// game), over the fastest it went in a tick.
    leap: f32,
    /// How far the own bolt was drawn from the zone's own one, least and most, and the
    /// frames both were in the air.
    apart: (f32, f32),
    flown: u32,
    /// Another's blow and the own one: the frame the tick shown (the tick predicted) reached
    /// the zone's contact tick, and the frame the clip passed its strike.
    other: (Option<usize>, Option<usize>),
    own: (Option<usize>, Option<usize>),
    /// The own blow's first active tick, in the own frames' count: as predicted, and the
    /// frames the zone ran in the tick it came to it (two at once when it catches up).
    contact: (Option<u32>, Option<(u32, u32)>),
}

/// The own record and block as the zone server writes them (`session.rs`).
fn own_words(p: &Player) -> (EntityState, OwnState) {
    let mut f = flags::ALIVE;
    for (on, flag) in [
        (p.mover.mv.on_ground, flags::ON_GROUND),
        (p.mover.mv.jump_held, flags::JUMP_HELD),
        (p.mover.script.is_some(), flags::SCRIPT),
        (p.mover.commanding(p.last_input_tick), flags::COMMANDING),
    ] {
        f |= if on { flag } else { 0 };
    }
    let record = EntityState {
        vel: Some(quant::quantize_vel3(p.mover.mv.velocity.to_array())),
        health: Some(p.health.max(0) as u16),
        flags: f,
        ..body_of(p, 1)
    };
    let own = OwnState {
        stamina: p.mover.stamina.round() as u16,
        focus: p.mover.focus.round() as u16,
        bar: p.mover.bar,
        ..OwnState::default()
    };
    (record, own)
}

fn body_of(p: &Player, team: u8) -> EntityState {
    EntityState {
        pos: quant::quantize_pos3(p.mover.mv.origin.to_array()),
        yaw: quant::yaw_to_wire(p.mover.yaw),
        pitch: quant::pitch_to_wire(p.mover.pitch),
        ..record(p.id, team, 0.0, p.anim, p.acting)
    }
}

fn snapshot_of(zone: &Zone) -> Vec<u8> {
    let me = zone.player(OWN_ID).expect("in the zone");
    let (record, own) = own_words(me);
    let mut s = Snapshot::new(zone.tick);
    s.last_input_tick = me.last_input_tick;
    s.own = own;
    s.entities = vec![record, body_of(zone.player(OTHER_ID).expect("there"), 2)];
    s.entities
        .extend(zone.projectiles().iter().map(|b| EntityState {
            id: b.id,
            spawn: SpawnInfo::Projectile {
                owner: b.owner,
                def: b.ability as u32,
                input_tick: b.input_tick,
            },
            pos: quant::quantize_pos3(b.pos.to_array()),
            vel: None,
            health: None,
            flags: flags::ALIVE,
            ..body_of(me, 0)
        }));
    s.normalize(None);
    s.encode(None)
}

/// A swing that is under way for `(0.0..0.1)` seconds of a press at `at`.
fn pressed(now: f32, at: f32) -> bool {
    (at..at + 0.1).contains(&now)
}

/// The zone's side of a scene: its wall clock steps it as often as its pace says.
struct ZoneSide {
    zone: Zone,
    next: f32,
    told: f32,
    /// What is on its way to it, and to the client: when it comes.
    inbox: Vec<(f32, gm_net::input::InputDatagram)>,
    snapshots: Vec<(f32, Vec<u8>)>,
    paces: Vec<(f32, f32)>,
    other_tick: u32,
    other_strike: Option<u32>,
    own_strike: Option<(u32, u32)>,
}

impl ZoneSide {
    fn step(&mut self, world: &BoxWorld, paces: Paces, hands: Hands) {
        let (now, dt) = (self.next, self.zone.rate.dt());
        let pace = paces.at(now);
        self.next += dt / pace;
        if pace != self.told {
            self.told = pace;
            self.paces.push((now + LATENCY, pace));
        }
        let due = self.inbox.iter().take_while(|(at, _)| *at <= now).count();
        for (_, d) in self.inbox.drain(..due) {
            for (tick, frame) in d.frames() {
                self.zone
                    .queue_input(OWN_ID, tick, frame.to_sim(), d.view_tick);
            }
        }
        self.other_tick += 1;
        let press = hands == Hands::Fights && pressed(now, OTHER_AT);
        let input = Input {
            buttons: if press { buttons::PRIMARY } else { 0 },
            yaw: 180.0,
            ..Input::default()
        };
        self.zone.queue_input(OTHER_ID, self.other_tick, input, 0);
        let ran = |zone: &Zone| zone.player(OWN_ID).map_or(0, |p| p.last_input_tick);
        let before = ran(&self.zone);
        self.zone.step(world);
        self.zone.events.clear();
        let swings = |id| (self.zone.player(id)).filter(|p| p.anim == anim::SWING);
        if swings(OTHER_ID).is_some() {
            self.other_strike.get_or_insert(self.zone.tick);
        }
        if swings(OWN_ID).is_some() {
            self.own_strike.get_or_insert((before + 1, ran(&self.zone)));
        }
        self.snapshots
            .push((now + LATENCY, snapshot_of(&self.zone)));
    }
}

/// The own hands at `now` of the wall (a held key and a turning mouse know no pace).
fn own_input(hands: Hands, now: f32) -> Input {
    let button = |at, button| if pressed(now, at) { button } else { 0 };
    match hands {
        Hands::Runs => Input {
            forward: 1.0,
            side: [0.0, 1.0, 0.0, -1.0][(now / 0.6) as usize % 4],
            yaw: (now * 140.0).rem_euclid(360.0),
            ..Input::default()
        },
        Hands::Fights => Input {
            buttons: button(SHOT_AT, buttons::SECONDARY) | button(OWN_AT, buttons::PRIMARY),
            pitch: -30.0,
            ..Input::default()
        },
    }
}

/// The drawn bodies' clips and the own bolt of a scene.
struct Pictures {
    set: ClipSet,
    animators: [Animator; 2],
    effects: Effects,
    strike: Option<u32>,
}

/// A scene of `secs` seconds of the wall at `fps` frames a second, the first `phase` of a
/// frame in.
fn scene(
    rate: TickRate,
    paces: Paces,
    deaf: bool,
    hands: Hands,
    secs: f32,
    (fps, phase): (f32, f32),
) -> Seen {
    let world = BoxWorld::floor();
    let pack = test_content::pack(rate);
    let build = test_content::phase2_build(&pack);
    let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
    let up = Vec3::Z * 24.03125;
    assert_eq!(zone.add_player_at(build.clone(), 0, up, 0.0), OWN_ID);
    let there = Vec3::new(0.0, 300.0, 0.0) + up;
    assert_eq!(zone.add_player_at(build.clone(), 2, there, 180.0), OTHER_ID);
    zone.step(&world);
    let sheet = Sheet::new(build, &pack, 0);
    let mut c = ClientState::new(OWN_ID, rate, sheet);
    c.on_snapshot(&world, &snapshot_of(&zone))
        .expect("a snapshot");
    let dt = rate.dt();
    let mut side = ZoneSide {
        zone,
        next: dt / paces.at(0.0),
        told: paces.at(0.0),
        inbox: Vec::new(),
        snapshots: Vec::new(),
        paces: Vec::new(),
        other_tick: 0,
        other_strike: None,
        own_strike: None,
    };
    let mut pictures = Pictures {
        set: made_up_set(),
        animators: [Animator::new(anim::IDLE), Animator::new(anim::IDLE)],
        effects: Effects::shipped(),
        strike: None,
    };
    // (Whoever joins is told the pace before he is in it.)
    let mut pace = if deaf { 1.0 } else { side.told };
    let start = Instant::now();
    let mut clock = GameClock::new(start);
    let mut shown = gm_net::client::Shown::default();
    let (mut accumulator, mut arrived) = (0.0f32, 0.0f32);
    let mut origins = (c.mover.mv.origin, c.mover.mv.origin);
    let mut drawn: Option<Vec3> = None;
    let mut fastest = 0.0f32;
    let mut seen = Seen {
        apart: (f32::INFINITY, 0.0),
        ..Seen::default()
    };
    let frame_dt = 1.0 / fps;
    for frame in 0.. {
        let now = (frame as f32 + phase) * frame_dt;
        if now > secs {
            break;
        }
        while side.next <= now {
            side.step(&world, paces, hands);
        }
        // `App::frame_begin`, then what came (`App::zone_events`).
        let game_dt = clock.frame(frame_dt, pace);
        let due = side.paces.iter().take_while(|p| p.0 <= now).count();
        for (_, told) in side.paces.drain(..due) {
            pace = if deaf { 1.0 } else { told };
        }
        let due = side.snapshots.iter().take_while(|s| s.0 <= now).count();
        for (_, bytes) in side.snapshots.drain(..due) {
            c.on_snapshot(&world, &bytes).expect("a snapshot");
            arrived = now;
        }
        // `App::predict`.
        accumulator += game_dt.min(0.25);
        let mut fired = None;
        let mut steps = 0;
        while accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            let datagram = c.local_tick(&world, own_input(hands, now));
            for a in &c.actions {
                match a {
                    Action::Fire { ability, step, .. } => fired = Some((*ability, *step, c.tick)),
                    Action::Swing { active_from, .. } => {
                        pictures.strike.get_or_insert(*active_from);
                    }
                    _ => {}
                }
            }
            side.inbox.push((now + LATENCY, datagram));
            origins = (origins.1, c.mover.mv.origin);
            fastest = fastest.max((origins.1 - origins.0).length() / dt);
            accumulator -= dt;
            steps += 1;
        }
        // `App::seen`.
        let extra = (now - arrived) / tick_secs(rate, pace);
        let at = shown.after(game_dt, c.wanted_tick(extra), c.newest_tick, rate);
        pictures.effects.begin(game_dt);
        let own = origins
            .0
            .lerp(origins.1, (accumulator / dt).clamp(0.0, 1.0));
        if let Some(was) = drawn.replace(own) {
            seen.leap = seen.leap.max((own - was).length() / game_dt);
        }
        if hands == Hands::Fights {
            pictures.bolt(&c, &world, &side.zone, &mut seen);
            let moment = (frame, now, at, game_dt);
            pictures.clips(&c, &pack, moment, side.other_strike, &mut seen);
            if let Some(shot) = fired {
                pictures.launch(&c, shot);
            }
        }
        pictures.effects.end();
        c.prune(at);
    }
    let me = side.zone.player(OWN_ID).expect("in the zone");
    seen.corrections = c.stats.corrections;
    seen.leap /= fastest.max(1.0);
    (seen.dropped, seen.starved) = (me.dropped_frames, me.starved_ticks);
    seen.contact = (pictures.strike, side.own_strike);
    seen
}

impl Pictures {
    /// `App::own_bolts`, and how far the bolt drawn is from where the zone has its own now.
    fn bolt(&mut self, c: &ClientState, world: &BoxWorld, zone: &Zone, seen: &mut Seen) {
        if !self.effects.flying() {
            return;
        }
        heard_own_bolts(c, &mut self.effects, c.rate.dt(), &|_| true);
        self.effects.fly(world, &[]);
        let theirs = zone.projectiles().iter().find(|b| b.owner == OWN_ID);
        if let (Some(own), Some(theirs)) = (self.effects.own_bolt(), theirs) {
            let apart = (own - theirs.pos).length();
            seen.apart = (seen.apart.0.min(apart), seen.apart.1.max(apart));
            seen.flown += 1;
        }
    }

    /// `App::own_launches`, for a bolt along the body's look.
    fn launch(&mut self, c: &ClientState, (ability, step, tick): (u8, u8, u32)) {
        let ab = &c.sheet.kit.abilities[ability as usize];
        let gm_core::vocab::Verb::Projectile(p) = &ab.steps[step as usize].verb else {
            panic!("a bolt");
        };
        self.effects.launch(crate::fx::Shot {
            tick,
            from: c.mover.eye(),
            vel: gm_core::sim::view_dir(c.mover.yaw, c.mover.pitch) * p.speed,
            fall: gm_core::movement::MoveVars::QUAKE.gravity * p.gravity_scale,
            radius: p.radius,
            life: p.lifetime as f32 * c.rate.dt(),
            pierce: 0,
            ink: crate::fx::BOLT,
        });
    }

    /// Both bodies posed (`App::stage_scene`), and the frames their blows' marks fall on.
    fn clips(
        &mut self,
        c: &ClientState,
        pack: &ContentPack,
        (frame, now, at, game_dt): (usize, f32, f64, f32),
        other_strike: Option<u32>,
        seen: &mut Seen,
    ) {
        let dt = c.rate.dt();
        let others = c.others_at(at);
        let other = others.iter().find(|e| e.id == OTHER_ID);
        let acted = other
            .and_then(|e| pack.abilities.get((e.acting as usize).checked_sub(1)?))
            .map(|d| Act::of(&d.ability, dt));
        let own = own_script_of(c).map(|(ability, _)| Act::of(ability, dt));
        let stances = [
            (other.map_or(anim::IDLE, |e| e.anim), acted),
            (own_anim_of(c), own),
        ];
        let mut past = [false; 2];
        for ((animator, (stance, act)), past) in
            self.animators.iter_mut().zip(stances).zip(&mut past)
        {
            let motion = Motion {
                clips: Some(&self.set),
                hold: BLADE,
                act,
                ..Motion::NONE
            };
            let pose = animator.advance_motion(
                stance,
                false,
                game_dt,
                Vec3::ZERO,
                0.0,
                29.0,
                0.0,
                &motion,
            );
            *past = past_strike(&pose);
        }
        // (Before its press a body lands on the floor, or shoots: poses of no blow.)
        let own_strikes = |k: u32| gm_core::sim::tick_delta(c.tick, k) >= 0;
        mark(
            &mut seen.other.0,
            frame,
            other_strike.is_some_and(|k| at >= f64::from(k)),
        );
        mark(&mut seen.other.1, frame, past[0] && now >= OTHER_AT);
        mark(&mut seen.own.0, frame, self.strike.is_some_and(own_strikes));
        mark(&mut seen.own.1, frame, past[1] && now >= OWN_AT);
    }
}

/// Every rate, frame rate and phase a check is made at.
fn cases(mut each: impl FnMut(TickRate, (f32, f32), String)) {
    for rate in [TickRate::COMBAT, TickRate::TOWN] {
        for fps in RATES {
            for p in 0..3 {
                let which = format!("{} Hz, {fps} fps, phase {p}", rate.hz());
                each(rate, (fps, p as f32 / 3.0), which);
            }
        }
    }
}

/// The own body at 0.7, and through a change to 0.7 and back, is corrected no oftener over
/// ten seconds of running and turning than at 1.0, the zone's queue neither runs over nor
/// dry, and the body drawn goes no faster than it runs, the frames of the change among them.
#[test]
fn the_own_body_is_predicted_at_the_zone_s_pace() {
    const BACK: Paces = Paces(&[(0.0, 1.0), (3.3, 0.7), (6.7, 1.0)]);
    let run = |rate, paces, deaf, at| scene(rate, paces, deaf, Hands::Runs, 10.0, at);
    cases(|rate, at, which| {
        let even = run(rate, EVEN, false, at);
        for (name, paces) in [("at 0.7", SLOW), ("to 0.7 and back", BACK)] {
            let found = run(rate, paces, false, at);
            assert!(
                found.corrections <= even.corrections,
                "{which}, {name}: {found:?}, at 1.0 {even:?}"
            );
            assert_eq!(found.dropped, 0, "{which}, {name}");
            assert!(
                found.starved <= even.starved + 4,
                "{which}, {name}: {found:?}, at 1.0 {even:?}"
            );
            assert!(found.leap <= 1.01, "{which}, {name}: {found:?}");
        }
        let deaf = run(rate, SLOW, true, at);
        assert!(
            deaf.dropped > 10 && deaf.corrections > 10,
            "the check sees a client that ignores the pace: {which}, {deaf:?}"
        );
    });
}

/// The own bolt drawn from the hand stays as far from the zone's own as the wire put them
/// apart; and the clips' contact frames, another's and one's own, fall on the zone's contact
/// ticks: at 0.7, and with the pace changed in the bolt's flight and in the blows.
#[test]
fn bolts_and_blows_keep_the_zone_s_time() {
    const TURNS: Paces = Paces(&[(0.0, 1.0), (1.25, 0.7), (1.5, 1.0), (3.1, 0.7), (3.3, 1.0)]);
    let play = |rate, paces, deaf, at| scene(rate, paces, deaf, Hands::Fights, FIGHT_SECS, at);
    cases(|rate, at, which| {
        let speed = 1800.0;
        // The zone's bolt goes by whole ticks and the drawn one by frames, and it takes the
        // zone's line in its first tenths of a second: 1.0 has as much. And until the zone's
        // word of a change comes the client goes on at the pace before.
        let step = speed * (2.5 * rate.dt() + 1.0 / at.0);
        let word = speed * 0.3 * (LATENCY + 1.0 / at.0 + rate.dt());
        for (name, paces, room) in [
            ("at 1.0", EVEN, step),
            ("at 0.7", SLOW, step),
            ("turns", TURNS, step + word),
        ] {
            let found = play(rate, paces, false, at);
            let drift = found.apart.1 - found.apart.0;
            assert!(found.flown > 20, "{which}, {name}: {found:?}");
            assert!(drift <= room, "{which}, {name}: {drift} of {room}");
            for (who, (due, clip)) in [("another", found.other), ("own", found.own)] {
                assert!(
                    due.is_some() && due == clip,
                    "{which}, {name}, {who}: {found:?}"
                );
            }
            let (Some(own), Some((from, to))) = found.contact else {
                panic!("{which}, {name}: {found:?}");
            };
            assert!((from..=to).contains(&own), "{which}, {name}: {found:?}");
        }
        let deaf = play(rate, SLOW, true, at);
        let drift = deaf.apart.1 - deaf.apart.0;
        assert!(
            drift > 2.0 * step,
            "the check sees a client that ignores the pace: {which}, {drift} of {step}"
        );
    });
}

/// A word of the zone's is stamped by its own ticks: 100 ms by the wall are six of them at
/// 1.0 and four at 0.7, where six would be past the word's tick.
#[test]
fn a_word_s_stamp_counts_the_zone_s_ticks_at_its_pace() {
    let came = Instant::now();
    let before = came + std::time::Duration::from_millis(100);
    let stamp = |pace| {
        let tick = tick_secs(TickRate::COMBAT, pace);
        super::super::stamp_of((500, came), 500, (before, before), tick)
    };
    assert_eq!((stamp(1.0), stamp(0.7)), (506, 504));
}
