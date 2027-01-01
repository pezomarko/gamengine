//! A body's time is the zone's (PROTOCOL.md 4, 7.1; the director, 2026-12-28: "cooldown on
//! browser only counts down while focus is on that tab, that means cooldown is client only?
//! could be exploited?"). The clock of a body is the number of its frame, and until that day
//! the zone took any number above the last: a client that jumped its numbers skipped a
//! cooldown, a cast and a status, and one that sent nothing stood still in time. Here: no
//! numbers buy time, and a silent body lives on.

use glam::Vec3;

use super::tests::{
    REST_Z, active, arena_with, duel, hits, input, kit_index, run, stomping_ironclad, tick,
};
use super::*;
use crate::collide::BoxWorld;
use crate::sim::test_content;
use crate::tick::TickRate;
use crate::vocab::{EntityId, Status};

const RATE: TickRate = TickRate::COMBAT;
/// The slack (PROTOCOL.md 4): what the bucket holds, in ticks.
const SLACK: i32 = CREDIT_BURST as i32;

/// What a client does with its frames' numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sends {
    /// One new number a tick.
    Honest,
    /// One number this far past the next, then one new number a tick behind it, as fast
    /// as the zone's queue takes them (a jumper that outran the queue would only lose its
    /// own frames).
    Jump(u32),
    /// Ten new numbers a tick: the queue overflows and its oldest go.
    Flood,
    /// One new number a tick, with the three before it, newest first and each twice.
    Shuffled,
}

/// A client's frames as it numbers them.
struct Sender {
    id: EntityId,
    sends: Sends,
    next: u32,
    jumped: bool,
}

impl Sender {
    fn new(zone: &Zone, id: EntityId, sends: Sends) -> Sender {
        let p = zone.player(id).unwrap();
        Sender {
            id,
            sends,
            next: p.last_input_tick + p.queued_frames() as u32 + 1,
            jumped: false,
        }
    }

    /// One tick's datagrams: `frame` says what the frame of a number holds.
    fn send(&mut self, zone: &mut Zone, frame: impl Fn(u32) -> Input) {
        let id = self.id;
        match self.sends {
            Sends::Honest => zone.queue_input(id, self.next, frame(self.next), 0),
            Sends::Jump(far) => {
                if !self.jumped {
                    self.jumped = true;
                    self.next += far;
                    zone.queue_input(id, self.next - 1, frame(self.next - 1), 0);
                }
                let clock = zone.player(id).unwrap().last_input_tick;
                if tick_delta(self.next, clock) > MAX_QUEUED_FRAMES as i32 - 2 {
                    return;
                }
                zone.queue_input(id, self.next, frame(self.next), 0);
            }
            Sends::Flood => {
                for t in self.next..self.next + 10 {
                    zone.queue_input(id, t, frame(t), 0);
                }
                self.next += 9;
            }
            Sends::Shuffled => {
                for t in (self.next.saturating_sub(3)..=self.next).rev() {
                    zone.queue_input(id, t, frame(t), 0);
                    zone.queue_input(id, t, frame(t), 0);
                }
            }
        }
        self.next += 1;
    }
}

/// The ironclad with a stomp (a cooldown of six seconds, its pulse 400 ms after the press,
/// a Slow of six seconds on whom it strikes) and a blade a hundred units before it.
fn stomp_duel() -> (BoxWorld, Zone, EntityId, EntityId) {
    let pack = test_content::pack(RATE);
    let (world, zone, ids) = arena_with(vec![
        (stomping_ironclad(&pack), Vec3::new(0.0, 0.0, REST_Z), 0.0),
        (
            pack.build("blade").unwrap().clone(),
            Vec3::new(100.0, 0.0, REST_Z),
            180.0,
        ),
    ]);
    (world, zone, ids[0], ids[1])
}

/// A frame that presses the stomp on every second number, so that every pair is a press.
fn pressing(t: u32) -> Input {
    input(
        0.0,
        0.0,
        if t.is_multiple_of(2) {
            buttons::SECONDARY
        } else {
            0
        },
    )
}

fn idle(_: u32) -> Input {
    input(0.0, 0.0, 0)
}

/// The zone's ticks from the stomp's first use to its second, by a client that sends its
/// frames as `sends` says from the first use on; `None` if there is none in twice its
/// cooldown.
fn second_use_after(sends: Sends) -> Option<i32> {
    let (world, mut zone, a, _) = stomp_duel();
    let slot = kit_index(&zone, a, "stomp") as usize;
    let ready = |zone: &Zone| zone.player(a).unwrap().mover.cooldowns[slot];
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 4);
    let was = ready(&zone);
    let mut honest = Sender::new(&zone, a, Sends::Honest);
    let mut first = None;
    for _ in 0..8 {
        honest.send(&mut zone, pressing);
        zone.step(&world);
        if ready(&zone) != was {
            first = Some(zone.tick);
            break;
        }
    }
    let first = first.expect("the stomp is used");
    let held = ready(&zone);
    let mut cheat = Sender::new(&zone, a, sends);
    let whole = RATE.ms_to_ticks(6000);
    for _ in 0..2 * whole {
        cheat.send(&mut zone, pressing);
        zone.step(&world);
        if ready(&zone) != held {
            return Some(tick_delta(zone.tick, first));
        }
    }
    None
}

/// Requirement 1: the second use of an ability never comes sooner than its cooldown less
/// the slack, in the zone's ticks, whatever the client sends.
#[test]
fn no_frame_numbers_bring_a_cooldowns_end_before_the_zones_time() {
    let whole = RATE.ms_to_ticks(6000) as i32;
    let honest = second_use_after(Sends::Honest).expect("an honest second use");
    assert!((whole..=whole + 4).contains(&honest), "{honest}");
    // A jump over the whole cooldown: the numbers between are lived, a credit each.
    let jumped = second_use_after(Sends::Jump(whole as u32)).expect("it still plays");
    assert!(jumped >= whole - SLACK, "jumped: {jumped} of {whole}");
    assert!(
        jumped <= whole + 4,
        "and its body is not held back: {jumped}"
    );
    // A flood: the queue's oldest go, and their numbers are lived all the same.
    if let Some(flooded) = second_use_after(Sends::Flood) {
        assert!(flooded >= whole - SLACK, "flooded: {flooded} of {whole}");
    }
    let shuffled = second_use_after(Sends::Shuffled).expect("every frame is kept");
    assert!(
        (whole - SLACK..=whole + 4).contains(&shuffled),
        "{shuffled}"
    );
}

/// Requirement 1, a cast's steps: the stomp's pulse comes 400 ms after its press in the
/// zone's ticks, less the slack at most.
#[test]
fn no_frame_numbers_bring_a_casts_step_before_the_zones_time() {
    let windup = RATE.ms_to_ticks(400) as i32;
    let pulse_after = |sends: Sends| {
        let (world, mut zone, a, _) = stomp_duel();
        run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 4);
        let mut honest = Sender::new(&zone, a, Sends::Honest);
        let mut pressed = None;
        for _ in 0..8 {
            honest.send(&mut zone, pressing);
            zone.step(&world);
            if zone.player(a).unwrap().mover.script.is_some() {
                pressed = Some(zone.tick);
                break;
            }
        }
        let pressed = pressed.expect("the cast begins");
        let mut cheat = Sender::new(&zone, a, sends);
        for _ in 0..4 * windup {
            cheat.send(&mut zone, idle);
            zone.step(&world);
            if hits(&zone, HitKind::Area) > 0 {
                return Some(tick_delta(zone.tick, pressed));
            }
        }
        None
    };
    let honest = pulse_after(Sends::Honest).expect("the pulse");
    assert!((windup - 1..=windup + 1).contains(&honest), "{honest}");
    for sends in [Sends::Jump(windup as u32), Sends::Flood, Sends::Shuffled] {
        if let Some(after) = pulse_after(sends) {
            assert!(after >= windup - SLACK, "{sends:?}: {after} of {windup}");
        }
    }
    assert!(pulse_after(Sends::Jump(windup as u32)).is_some());
}

/// Requirement 1, a status: the stomp's Slow lasts its six seconds of the zone's ticks on
/// a body whose client jumps or floods its numbers, less the slack at most.
#[test]
fn no_frame_numbers_shed_a_status_before_the_zones_time() {
    let whole = RATE.ms_to_ticks(6000) as i32;
    let slow_for = |sends: Sends| -> Option<i32> {
        let (world, mut zone, a, b) = stomp_duel();
        let still = input(180.0, 0.0, 0);
        tick(
            &mut zone,
            &world,
            &[(a, input(0.0, 0.0, buttons::SECONDARY)), (b, still)],
            0,
        );
        let slowed = |zone: &Zone| zone.player(b).unwrap().mover.statuses.has(Status::Slow);
        let mut since = None;
        for _ in 0..40 {
            tick(&mut zone, &world, &[(a, input(0.0, 0.0, 0)), (b, still)], 0);
            if slowed(&zone) {
                since = Some(zone.tick);
                break;
            }
        }
        let since = since.expect("the stomp slows it");
        let mut cheat = Sender::new(&zone, b, sends);
        for _ in 0..2 * whole {
            cheat.send(&mut zone, |_| still);
            zone.step(&world);
            if !slowed(&zone) {
                return Some(tick_delta(zone.tick, since));
            }
        }
        None
    };
    // (As long as it lasts on an honest body: the six seconds and what the body's own
    // numbers add to them.)
    let honest = slow_for(Sends::Honest).expect("it runs out");
    assert!(honest >= whole - 1, "{honest}");
    for sends in [Sends::Jump(whole as u32), Sends::Flood, Sends::Shuffled] {
        if let Some(lasted) = slow_for(sends) {
            assert!(lasted >= honest - SLACK, "{sends:?}: {lasted} of {honest}");
        }
    }
    assert!(slow_for(Sends::Jump(whole as u32)).is_some());
}

/// Requirement 2 (and WEB.md 3.3's hidden tab): a client that stops in the middle of a dash
/// and a leap. After the silence the zone lives its ticks: the dash's untouchable moment
/// ends, it falls to its ground, its cooldown passes, and it can be hit; with the client's
/// next frame it is the client's again.
#[test]
fn a_silent_body_lives_on_in_the_zones_time() {
    let (world, mut zone, a, b) = duel(0.0, 48.0);
    let dash = kit_index(&zone, a, "dash") as usize;
    let still = input(180.0, 0.0, 0);
    let frames = [(a, input(0.0, 0.0, 0)), (b, still)];
    run(&mut zone, &world, &frames, 2);
    tick(
        &mut zone,
        &world,
        &[(a, active(0.0, 0.0, 1)), (b, still)],
        0,
    );
    run(&mut zone, &world, &frames, 1);
    let p = zone.player(a).unwrap();
    assert!(p.mover.invulnerable(p.last_input_tick), "in its dash");
    let began = (zone.tick, p.last_input_tick);
    // (As if it had leapt as well.)
    zone.player_mut(a).unwrap().mover.mv.origin.z += 200.0;
    // From here the other alone plays, for five seconds: it goes to where the body is and
    // strikes, a blow every second.
    for i in 0..5 * 64 {
        let swing = if i % 64 == 0 { buttons::PRIMARY } else { 0 };
        let (from, to) = (zone.player(b).unwrap(), zone.player(a).unwrap());
        let way = (to.mover.mv.origin - from.mover.mv.origin).truncate();
        let yaw = way.y.atan2(way.x).to_degrees();
        let on = if way.length() > 44.0 { 1.0 } else { 0.0 };
        tick(&mut zone, &world, &[(b, input(yaw, on, swing))], 0);
    }
    assert!(hits(&zone, HitKind::Melee) > 0, "it can be hit");
    let p = zone.player(a).unwrap();
    let lived = tick_delta(p.last_input_tick, began.1);
    let passed = tick_delta(zone.tick, began.0);
    assert!(
        (passed - SLACK - 1..=passed).contains(&lived),
        "its clock went on with the zone's: {lived} of {passed}"
    );
    assert!(p.idle_frames as i32 >= passed - SLACK - 2, "idle frames");
    assert!(!p.mover.invulnerable(p.last_input_tick));
    assert!(p.mover.mv.on_ground, "it fell to its ground");
    assert!((p.mover.mv.origin.z - REST_Z).abs() < 1.0);
    assert!(
        tick_delta(p.last_input_tick, p.mover.cooldowns[dash]) >= 0,
        "the dash is ready again"
    );
    let was = p.mover.mv.origin;
    run(
        &mut zone,
        &world,
        &[(a, input(0.0, 1.0, 0)), (b, still)],
        40,
    );
    let is = zone.player(a).unwrap().mover.mv.origin;
    assert!(
        (is - was).length() > 20.0,
        "and walks when its client is back"
    );
}

/// Requirement 2: a cast begun before the silence ends in it, and what was done to a silent
/// body runs out.
#[test]
fn a_silent_bodys_cast_ends_and_what_was_done_to_it_runs_out() {
    let (world, mut zone, a, b) = stomp_duel();
    let still = input(180.0, 0.0, 0);
    let frames = [(a, input(0.0, 0.0, 0)), (b, still)];
    run(&mut zone, &world, &frames, 4);
    tick(
        &mut zone,
        &world,
        &[(a, input(0.0, 0.0, buttons::SECONDARY)), (b, still)],
        0,
    );
    run(&mut zone, &world, &frames, 2);
    assert!(zone.player(a).unwrap().mover.script.is_some(), "casting");
    // Both fall silent.
    for _ in 0..128 {
        zone.step(&world);
    }
    assert_eq!(hits(&zone, HitKind::Area), 1, "the pulse came");
    assert!(zone.player(a).unwrap().mover.script.is_none());
    assert!(zone.player(b).unwrap().mover.statuses.has(Status::Slow));
    for _ in 0..RATE.ms_to_ticks(6000) {
        zone.step(&world);
    }
    assert!(
        !zone.player(b).unwrap().mover.statuses.has(Status::Slow),
        "the Slow ran out on a silent body"
    );
}

/// A client that sends a frame every seventh tick does not slow its body's time to a
/// seventh (a blessing would last seven times as long): the zone lives what it leaves out.
#[test]
fn a_slow_sender_does_not_slow_its_bodys_time() {
    let (world, mut zone, a, _) = stomp_duel();
    run(&mut zone, &world, &[(a, input(0.0, 0.0, 0))], 4);
    let from = zone.player(a).unwrap().last_input_tick;
    for i in 0..640 {
        if i % 7 == 0 {
            let p = zone.player(a).unwrap();
            let t = p.last_input_tick + p.queued_frames() as u32 + 1;
            zone.queue_input(a, t, input(0.0, 0.0, 0), 0);
        }
        zone.step(&world);
    }
    let lived = tick_delta(zone.player(a).unwrap().last_input_tick, from);
    assert!(lived >= 640 - 2 * SLACK, "{lived} of 640");
}

mod ledger {
    use super::*;

    fn alone() -> (BoxWorld, Zone, EntityId) {
        let (world, zone, a, _) = stomp_duel();
        (world, zone, a)
    }

    /// No number is skipped: one the client is past (lost on the way) is lived with an
    /// idle frame, in its turn.
    #[test]
    fn a_number_the_client_is_past_is_lived_idle_and_none_is_skipped() {
        let (world, mut zone, a) = alone();
        let walk = input(0.0, 1.0, 0);
        let mut seen = vec![0];
        for t in (1..=5).chain(7..=14) {
            zone.queue_input(a, t, walk, 0);
            let before = zone.player(a).unwrap().last_input_tick;
            zone.step(&world);
            let after = zone.player(a).unwrap().last_input_tick;
            seen.extend(before + 1..=after);
        }
        let p = zone.player(a).unwrap();
        assert_eq!(seen, (0..=13).collect::<Vec<_>>(), "in order, none twice");
        assert_eq!((p.idle_frames, p.executed_frames), (1, 12));
        assert_eq!(p.queued_frames(), 1, "one in reserve, as ever");
    }

    /// Requirement 4: a hiccup shorter than the silence is waited for, and its frames all
    /// run when they come, two a tick, as they always did.
    #[test]
    fn a_hiccup_shorter_than_the_silence_is_waited_for() {
        let (world, mut zone, a) = alone();
        let walk = input(0.0, 1.0, 0);
        let mut next = 1;
        for _ in 0..20 {
            zone.queue_input(a, next, walk, 0);
            next += 1;
            zone.step(&world);
        }
        let quiet = SILENCE_TICKS as u32 - 1;
        for _ in 0..quiet {
            zone.step(&world);
        }
        let p = zone.player(a).unwrap();
        assert_eq!((p.idle_frames, p.last_input_tick), (0, 19));
        assert_eq!(p.owed(), quiet as f32);
        // The frames of the hiccup, all at once, and then one a tick again.
        for _ in 0..=quiet {
            zone.queue_input(a, next, walk, 0);
            next += 1;
        }
        for _ in 0..20 {
            zone.step(&world);
            zone.queue_input(a, next, walk, 0);
            next += 1;
        }
        let p = zone.player(a).unwrap();
        assert_eq!(p.idle_frames, 0, "nothing was invented");
        assert_eq!(p.last_input_tick + p.queued_frames() as u32, next - 1);
        assert!(p.queued_frames() <= 3, "{}", p.queued_frames());
        assert!(p.owed() < 1.0, "caught up: {}", p.owed());
    }

    /// The margin the client is told (PROTOCOL.md 5, v60): 1 or more while its frames come
    /// in time, 0 or less once the zone has lived a number it had not brought.
    #[test]
    fn the_margin_says_whether_the_clients_frames_come_in_time() {
        let (world, mut zone, a) = alone();
        assert_eq!(zone.player(a).unwrap().input_margin(), 0, "before any");
        let walk = input(0.0, 1.0, 0);
        for t in 1..=30 {
            zone.queue_input(a, t, walk, 0);
            zone.step(&world);
            assert_eq!(zone.player(a).unwrap().input_margin(), 1, "at {t}");
        }
        for _ in 0..SILENCE_TICKS as u32 {
            zone.step(&world);
        }
        assert_eq!(zone.player(a).unwrap().input_margin(), 1, "waited for");
        zone.step(&world);
        assert_eq!(zone.player(a).unwrap().input_margin(), 0, "the reserve ran");
        // (A frame of the client's ran, which forgives a little of what is owed: one
        // more tick is waited before the zone's own.)
        zone.step(&world);
        assert_eq!(zone.player(a).unwrap().idle_frames, 0);
        zone.step(&world);
        zone.step(&world);
        let p = zone.player(a).unwrap();
        assert_eq!((p.input_margin(), p.idle_frames), (-2, 2));
        // A frame that comes for a number the zone has lived is not run, and is heard.
        zone.queue_input(a, 31, walk, 0);
        zone.step(&world);
        let p = zone.player(a).unwrap();
        assert_eq!((p.queued_frames(), p.executed_frames), (0, 30));
        assert_eq!((p.last_input_tick, p.input_margin()), (33, -2));
    }

    /// A body whose client has sent nothing yet is not begun: it stands as it was put, as a
    /// session's does while its page loads the map.
    #[test]
    fn a_body_whose_client_never_spoke_is_not_begun() {
        let (world, mut zone, a) = alone();
        for _ in 0..200 {
            zone.step(&world);
        }
        let p = zone.player(a).unwrap();
        assert_eq!((p.last_input_tick, p.idle_frames), (0, 0));
        // Its first frame, whatever its number, is where its clock begins.
        zone.queue_input(a, 5000, input(0.0, 0.0, 0), 0);
        zone.queue_input(a, 5001, input(0.0, 0.0, 0), 0);
        zone.step(&world);
        let p = zone.player(a).unwrap();
        assert_eq!((p.last_input_tick, p.idle_frames), (5000, 0));
    }
}
