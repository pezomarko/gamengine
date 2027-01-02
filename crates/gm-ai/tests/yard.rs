//! The Yard's Sparring Master (START.md 5): how long he lasts against a new character of
//! every body in every control style, played as a beginner plays, and what that costs it.

mod common;

use std::sync::OnceLock;

use common::content;
use glam::Vec3;
use gm_ai::director::{
    CreatureSpawn, Director, DirectorEvent, EncounterState, Lesson, Missed, Turned,
};
use gm_ai::fighter::{Engage, Fighter, angles_to};
use gm_ai::kit::{KitPlan, Use};
use gm_ai::sense::{Body, Senses};
use gm_ai::view::ZoneView;
use gm_core::build::{Build, ContentPack, Sheet, Worn, locked};
use gm_core::collide::BoxWorld;
use gm_core::matrix::Aspects;
use gm_core::rng::Rng;
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent, anim, buttons, tick_delta};
use gm_core::tick::Tick;
use gm_core::trial::{Failure, Round};
use gm_core::vocab::{EntityId, Guard, Mode};

const MASTER: Vec3 = Vec3::new(0.0, 0.0, 24.0);
/// The bodies of bodies.toml, by key.
const BODIES: [&str; 8] = [
    "brute",
    "veteran",
    "soldier",
    "huntress",
    "sorceress",
    "elder",
    "whelp",
    "thief",
];
const STYLES: [Mode; 3] = [Mode::Action, Mode::Rpg, Mode::Fps];

/// A new character of `body` who plays `mode`, before the Yard: its suggested points and
/// element, the weapon the hub puts in its hands for that style (`gm-hub/src/hands.rs`: its
/// own when the style holds it, else the starter's firearm).
fn newcomer(pack: &ContentPack, body: &str, mode: Mode) -> (Build, Worn) {
    let index = pack.body(body).expect(body);
    let def = &pack.bodies[index as usize];
    let aspects = def.element.map_or(Aspects::NONE, Aspects::one);
    let build = Build::of_body(pack, index, mode, def.suggested, aspects, Vec::new()).unwrap();
    static LOOKS: OnceLock<gm_content::looks::Looks> = OnceLock::new();
    let looks = LOOKS.get_or_init(|| {
        let dir = std::path::Path::new(common::CONTENT);
        gm_content::looks::Looks::load_dir(dir).expect("looks")
    });
    let hands = |weapon: &str, off: &str| {
        let mut six: [String; 6] = Default::default();
        (six[0], six[1]) = (weapon.to_string(), off.to_string());
        gm_content::worn::worn_of(looks, pack, &build, &six)
    };
    let own = hands(&def.start.weapon, &def.start.off);
    let held = own
        .primary
        .is_some_and(|p| mode.holds(&pack.abilities[p as usize]));
    let mut worn = if held {
        own
    } else {
        hands(&pack.start.fps_weapon, "")
    };
    worn.locked = locked::SECOND | locked::SPELL;
    (build, worn)
}

/// How a beginner plays the lesson.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Manner {
    /// Does what is asked: strikes, then tries to turn a blow, then uses the skill.
    Learns,
    /// Strikes and does nothing else, whatever he says.
    Strikes,
    /// Never strikes: a guard raised at him, and nothing but guarding until the skill is asked.
    Guards,
}

/// Somebody who plays for the first time: walks up (or stands and shoots), strikes when the
/// weapon is ready and a moment has passed, and minds what is shown only when told to.
struct Novice {
    id: EntityId,
    rng: Rng,
    plan: KitPlan,
    manner: Manner,
    asks: Round,
    next: Tick,
    /// This shot's error in degrees: one in four goes wide.
    error: f32,
    /// The wind-up that is on: since when it is seen, and how long after that the hands move.
    seen: Option<(Tick, Tick)>,
}

impl Novice {
    fn new(id: EntityId, sheet: &Sheet, manner: Manner, seed: u64) -> Novice {
        Novice {
            id,
            rng: Rng::new(seed),
            plan: KitPlan::of(&sheet.kit),
            manner,
            asks: Round::Strike,
            next: 0,
            error: 0.0,
            seen: None,
        }
    }

    fn think(&mut self, s: &Senses<'_>, foe: &Body) -> Input {
        let (yaw, pitch) = angles_to(s.eye(), foe.centre());
        let mut input = Input {
            yaw,
            pitch,
            target: foe.id,
            ..Input::default()
        };
        let round = match self.manner {
            Manner::Strikes => Round::Strike,
            Manner::Guards if self.asks == Round::Strike => Round::Turn,
            _ => self.asks,
        };
        let guards = s.sheet.kit.guard_verb().is_some();
        let far = s.dist(foe) - foe.radius();
        let shoots = self.plan.shoots();
        let near = match round {
            Round::Strike if shoots => 220.0,
            Round::Strike => self.plan.reach() * 0.8,
            // Told to turn a blow it stands before him.
            _ => 60.0,
        };
        if far > near {
            input.forward = 1.0;
        }
        match round {
            Round::Strike => self.strike(s, &mut input, far <= near.max(1.0) + 8.0, shoots),
            Round::Turn => self.turn(s, &mut input, foe, guards),
            Round::Skill => {
                let free = s.me.script.is_none() && s.me.buttons_prev == 0;
                input.ability = u8::from(free && s.tick.is_multiple_of(16));
            }
        }
        input
    }

    fn strike(&mut self, s: &Senses<'_>, input: &mut Input, in_reach: bool, shoots: bool) {
        if shoots {
            input.yaw += self.error;
        }
        let ready = s.sheet.kit.primary.is_some_and(|p| s.ready(p)) && s.me.script.is_none();
        if !ready {
            // The next press comes a moment after the hand is free again: 0.1 to 0.5 s.
            self.next = s
                .tick
                .wrapping_add(s.ticks(100) + self.rng.below(s.ticks(400)));
        } else if in_reach
            && tick_delta(s.tick, self.next) >= 0
            && s.me.buttons_prev & buttons::PRIMARY == 0
        {
            input.buttons |= buttons::PRIMARY;
            self.error = if self.rng.below(4) == 0 { 8.0 } else { 0.0 };
        }
    }

    /// A shield is raised 0.25 to 0.7 s after the wind-up is seen and held; a parry is pressed
    /// 0.3 to 0.9 s after it (the blow lands at 0.7, the window is 0.15 long); without a guard
    /// it runs back.
    fn turn(&mut self, s: &Senses<'_>, input: &mut Input, foe: &Body, guards: bool) {
        let coming = matches!(foe.anim, anim::WINDUP | anim::SWING);
        if !coming {
            self.seen = None;
            // (Who only guards dares him first: the guard up before him.)
            if self.manner == Manner::Guards && guards && s.dist(foe) < 100.0 {
                let parry = matches!(s.sheet.kit.guard_verb(), Some(Guard::Parry(_)));
                let dares = foe.health == Some(1000) && (!parry || s.tick.is_multiple_of(128));
                input.buttons |= if dares { buttons::GUARD } else { 0 };
            }
            return;
        }
        let parry = matches!(s.sheet.kit.guard_verb(), Some(Guard::Parry(_)));
        let (least, spread) = if parry { (300, 600) } else { (250, 450) };
        let (since, wait) = *self.seen.get_or_insert_with(|| {
            let wait = s.ticks(least) + self.rng.below(s.ticks(spread));
            (s.tick, wait)
        });
        if tick_delta(s.tick, since) < wait as i32 {
            return;
        }
        if !guards {
            input.forward = -1.0;
        } else if !parry
            || s.me.buttons_prev & buttons::GUARD == 0 && tick_delta(s.tick, since) == wait as i32
        {
            input.buttons |= buttons::GUARD;
        }
    }
}

/// The Yard on open ground: masters at their posts, and whoever comes.
struct Ring {
    pack: ContentPack,
    world: BoxWorld,
    zone: Zone,
    director: Director,
    view: ZoneView,
    /// What the masters said: to whom, and what.
    said: Vec<(EntityId, Lesson)>,
    verdicts: Vec<(EntityId, String, Result<(), Failure>)>,
    /// Who landed a blow on whom, and what it took.
    hits: Vec<(EntityId, EntityId, i32)>,
    cleared: u32,
}

impl Ring {
    fn new(pack: &ContentPack, posts: &[(&str, Vec3)], seed: u64) -> Ring {
        let world = BoxWorld::floor();
        let spawn = Spawn {
            origin: Vec3::new(-300.0, 0.0, 24.0),
            yaw: 0.0,
            team: 1,
        };
        let mut zone = Zone::new(common::RATE, seed, vec![spawn], pack.clone());
        let post = |(encounter, origin): &(&str, Vec3)| CreatureSpawn {
            creature: match *encounter {
                "range" => "dummy".into(),
                _ => "yard_master".into(),
            },
            encounter: encounter.to_string(),
            origin: *origin,
            yaw: 180.0,
        };
        let posts: Vec<CreatureSpawn> = posts.iter().map(post).collect();
        let mut director = Director::new(&mut zone, &world, "town", &[MASTER], &posts, seed);
        director.events.clear();
        Ring {
            pack: pack.clone(),
            world,
            zone,
            director,
            view: ZoneView::default(),
            said: Vec::new(),
            verdicts: Vec::new(),
            hits: Vec::new(),
            cleared: 0,
        }
    }

    /// A new character of `body`, `mode`, at `x` on the line before the first master, its first
    /// blow behind it (`arrived`) or not.
    fn join(&mut self, (body, mode): (&str, Mode), x: f32, arrived: bool) -> (EntityId, Sheet) {
        let (build, worn) = newcomer(&self.pack, body, mode);
        let sheet = Sheet::wearing(build, worn.clone(), &self.pack, 1);
        let at = Vec3::new(x, 0.0, 24.0);
        let me = self.zone.add_body(sheet.clone(), at, 0.0, Driver::Mind);
        self.zone.set_worn(me, worn);
        let shot = (self.pack.start.fps_ammo.clone(), 300, None);
        self.zone.set_stacks(me, &[shot], &[]);
        let passed: &[String] = if arrived { &["arrival".into()] } else { &[] };
        self.director.set_passed(me, passed);
        (me, sheet)
    }

    fn master(&self, encounter: &str) -> EntityId {
        self.director.creatures_of(&self.zone, encounter)[0].0
    }

    fn step(&mut self, inputs: &[(EntityId, Input)]) {
        for (id, input) in inputs {
            self.zone.drive(*id, *input);
        }
        self.director.pre_step(&mut self.zone, &self.world);
        self.zone.step(&self.world);
        let events: Vec<ZoneEvent> = self.zone.events.drain(..).collect();
        for e in &events {
            if let ZoneEvent::Hit {
                attacker,
                target,
                amount,
                ..
            } = *e
            {
                self.hits.push((attacker, target, amount));
            }
        }
        self.director
            .post_step(&mut self.zone, &self.world, &events);
        for e in self.director.events.drain(..) {
            match e {
                DirectorEvent::Encounter {
                    state: EncounterState::Cleared { .. },
                    ..
                } => self.cleared += 1,
                DirectorEvent::Teaches { human, lesson, .. } => self.said.push((human, lesson)),
                DirectorEvent::Trial {
                    human,
                    key,
                    verdict,
                    ..
                } => self.verdicts.push((human, key, verdict)),
                _ => {}
            }
        }
    }

    /// `ms` with `id` pressing `buttons`, looking at where the first master is posted.
    fn hold(&mut self, id: EntityId, buttons: u16, ms: u32) {
        for _ in 0..common::RATE.ms_to_ticks(ms) {
            let at = self.zone.player(id).unwrap().mover.mv.origin;
            let (yaw, _) = angles_to(at, MASTER);
            let input = Input {
                buttons,
                yaw,
                ..Input::default()
            };
            self.step(&[(id, input)]);
        }
    }

    /// What `novice` does this frame about the master `him`; nothing once he is not to be fought.
    fn play(&mut self, novice: &mut Novice, him: EntityId) -> Input {
        let kind = |id: EntityId| (id == him).then_some(0);
        self.view.refresh(&self.zone, &kind);
        let nav = &self.director.nav;
        let s = self.view.senses(&self.zone, novice.id, &self.world, nav);
        let s = s.expect("the novice is here");
        let foe = s.body(him).copied().filter(|b| b.alive);
        let input = foe.map_or_else(Input::default, |foe| novice.think(&s, &foe));
        if let Some(foe) = foe.filter(|_| std::env::var("GM_VERBOSE").is_ok()) {
            println!(
                "{:6} {:?} far {:.0} fwd {} btn {:b} abil {} guard {:?} script {} | anim {} hp {:?}",
                self.zone.tick,
                novice.asks,
                s.dist(&foe),
                input.forward,
                input.buttons,
                input.ability,
                s.me.guard,
                s.me.script.is_some(),
                foe.anim,
                foe.health,
            );
        }
        input
    }

    /// What was said to `id`, in order.
    fn heard(&self, id: EntityId) -> Vec<Lesson> {
        let own = self.said.iter().filter(|(who, _)| *who == id);
        own.map(|(_, lesson)| *lesson).collect()
    }

    fn struck(&self, by: EntityId, on: EntityId) -> usize {
        let own = self.hits.iter().filter(|(a, t, _)| (*a, *t) == (by, on));
        own.count()
    }
}

/// One fight with the master.
#[derive(Clone, Debug, Default)]
struct Bout {
    /// Seconds from the first blow to his yielding (to his fall, before 2026-12-25); `None`: he
    /// stood when the time ran out.
    secs: Option<f32>,
    /// When each round's thing was asked for, in seconds from the first blow.
    asked: Vec<(Round, f32)>,
    /// The least health it had, and its whole health.
    low: i32,
    whole: i32,
    /// His blows that were shown, and those that landed.
    shown: u32,
    landed: usize,
    /// What the own blows took of him, all together.
    dealt: i32,
}

fn bout(pack: &ContentPack, who: (&str, Mode), manner: Manner, seed: u64, max_secs: u32) -> Bout {
    let mut ring = Ring::new(pack, &[("yard", MASTER)], seed);
    let (me, sheet) = ring.join(who, -300.0, true);
    let him = ring.master("yard");
    let mut novice = Novice::new(me, &sheet, manner, seed ^ 0x90f1ce);
    let whole = ring.zone.player(me).unwrap().max_health();
    let mut out = Bout {
        low: whole,
        whole,
        ..Bout::default()
    };
    let (mut first, mut winding) = (None, false);
    let hz = common::RATE.hz();
    for t in 0..max_secs * hz {
        let up = ring.zone.player(him).unwrap().anim == anim::WINDUP;
        out.shown += u32::from(up && !winding);
        winding = up;
        let input = ring.play(&mut novice, him);
        let before = ring.said.len();
        ring.step(&[(me, input)]);
        if first.is_none() && (ring.struck(me, him) > 0 || !ring.said.is_empty()) {
            first = Some(t);
        }
        let since = |first: Option<u32>| (t - first.unwrap_or(t)) as f32 / hz as f32;
        for (_, lesson) in &ring.said[before..] {
            if let Lesson::Asks { round, .. } = lesson {
                out.asked.push((*round, since(first)));
                novice.asks = *round;
            }
        }
        out.low = out.low.min(ring.zone.player(me).unwrap().health);
        if ring.cleared > 0 {
            out.secs = Some(since(first));
            break;
        }
    }
    out.landed = ring.struck(him, me);
    out.dealt = ring.hits.iter().filter(|h| h.0 == me).map(|h| h.2).sum();
    out
}

/// One line of the table: many fights of one body in one style.
fn row(pack: &ContentPack, who: (&str, Mode), manner: Manner, seeds: u32, max_secs: u32) -> String {
    let (_, worn) = newcomer(pack, who.0, who.1);
    let weapon = worn
        .primary
        .map_or("bare", |p| &pack.abilities[p as usize].key);
    let runs: Vec<Bout> = (0..seeds)
        .map(|seed| bout(pack, who, manner, u64::from(seed) + 1, max_secs))
        .collect();
    let mut secs: Vec<f32> = runs.iter().filter_map(|r| r.secs).collect();
    secs.sort_by(f32::total_cmp);
    let mut low: Vec<i32> = runs.iter().map(|r| r.low).collect();
    low.sort_unstable();
    let of = |v: &[f32], part: f32| {
        let at = (v.len().max(1) - 1) as f32 * part;
        v.get(at.round() as usize).copied().unwrap_or(f32::NAN)
    };
    let mean = |f: &dyn Fn(&Bout) -> f32| runs.iter().map(f).sum::<f32>() / runs.len() as f32;
    let round = |i: usize| {
        let mut at: Vec<f32> = runs
            .iter()
            .filter_map(|r| r.asked.get(i).map(|a| a.1))
            .collect();
        at.sort_by(f32::total_cmp);
        of(&at, 0.5)
    };
    format!(
        "{:9} {:6} {weapon:10} | {:5.1} {:5.1} {:5.1} | {:3} {:3} of {:3} | {:4.1} {:4.1} {:4.1} | {:5.1} {:5.1} | {} of {seeds} stood",
        who.0,
        format!("{:?}", who.1),
        of(&secs, 0.0),
        of(&secs, 0.5),
        of(&secs, 1.0),
        low[0],
        low[low.len() / 2],
        runs[0].whole,
        mean(&|r| r.shown as f32),
        mean(&|r| r.landed as f32),
        mean(&|r| r.dealt as f32 / r.secs.unwrap_or(max_secs as f32).max(1.0)),
        round(1),
        round(2),
        runs.iter().filter(|r| r.secs.is_none()).count(),
    )
}

/// The table of START.md 5: `cargo test -p gm-ai --test yard -- --ignored --nocapture table`
/// (`GM_SEEDS`, 16; `GM_MANNER`: `strikes` or `guards`; `GM_CONTENT`: another tree's content, to
/// measure what was before; `GM_HEALTH`: another health of the master's).
#[test]
#[ignore = "a measure, not a check: prints the table of eight bodies in three styles"]
fn table_of_the_master() {
    let var = |name: &str| std::env::var(name).ok();
    let number = |name: &str| var(name).and_then(|v| v.parse::<u32>().ok());
    let mut pack = var("GM_CONTENT").map_or_else(content, |dir| {
        gm_content::load_dir(std::path::Path::new(&dir), common::RATE).expect("content")
    });
    if let Some(health) = number("GM_HEALTH") {
        let (index, _) = pack.creature("yard_master").unwrap();
        pack.creatures[index as usize].health = health as u16;
    }
    let manner = match var("GM_MANNER").as_deref() {
        Some("strikes") => Manner::Strikes,
        Some("guards") => Manner::Guards,
        _ => Manner::Learns,
    };
    println!(
        "{manner:?}: body style weapon | secs min median max | least health min median of whole | \
         blows shown, landed, dealt a second | 2nd round, 3rd round at"
    );
    let only = var("GM_BODIES");
    let wanted = |body: &&str| {
        only.as_ref()
            .is_none_or(|o| o.split(',').any(|b| b == *body))
    };
    for body in BODIES.into_iter().filter(wanted) {
        for mode in STYLES {
            let secs = number("GM_MAX_SECS").unwrap_or(120);
            println!(
                "T {}",
                row(
                    &pack,
                    (body, mode),
                    manner,
                    number("GM_SEEDS").unwrap_or(16),
                    secs
                )
            );
        }
    }
}

// ---------- the rules ----------

const BRUTE: (&str, Mode) = ("brute", Mode::Action);
const SOLDIER: (&str, Mode) = ("soldier", Mode::Action);

/// Nobody in the Yard strikes first (A-9, A-24, C-9, C-17): not at who walks up and stands in
/// his face, not at who comes back, not at who beat him.
#[test]
fn a_master_strikes_nobody_first() {
    let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
    let him = ring.master("yard");
    let (me, _) = ring.join(SOLDIER, -50.0, true);
    ring.hold(me, 0, 20_000);
    assert_eq!(ring.struck(him, me), 0, "he struck first");
    // One blow, and he fights.
    ring.hold(me, buttons::PRIMARY, 200);
    ring.hold(me, 0, 6_000);
    assert!(ring.struck(him, me) > 0, "struck, he does not strike back");
    // The character leaves the zone and is back in his face before he has forgotten it.
    ring.director.human_left(&mut ring.zone, me);
    ring.zone.remove_player(me);
    let (again, _) = ring.join(SOLDIER, -50.0, true);
    ring.hold(again, 0, 20_000);
    assert_eq!(
        ring.struck(him, again),
        0,
        "he struck first at who came back"
    );
}

#[test]
fn a_master_strikes_his_pupil_among_the_dummies() {
    let here = MASTER - Vec3::X * 50.0;
    let dummies = [Vec3::Y, -Vec3::X, -Vec3::Y].map(|way| ("range", here + way * 38.0));
    let posts = [&[("yard", MASTER)], &dummies[..]].concat();
    let mut ring = Ring::new(&content(), &posts, 1);
    let him = ring.master("yard");
    let (me, _) = ring.join(SOLDIER, -50.0, true);
    ring.hold(me, buttons::PRIMARY, 200);
    ring.hold(me, 0, 10_000);
    assert!(ring.struck(me, him) > 0, "the pupil's blow did not land");
    assert!(ring.struck(him, me) > 1, "he holds his blows back");
    assert!(ring.hits.iter().all(|h| h.0 != him || h.1 == me));
}

/// Every man of that name counts, whatever the map calls his post (A-8, C-8: the one by the
/// dummies was the encounter `spar`, and beating him was nothing).
#[test]
fn every_post_of_a_master_is_the_yard() {
    for post in ["yard", "yard#3", "spar"] {
        let mut ring = Ring::new(&content(), &[(post, MASTER)], 3);
        let (me, sheet) = ring.join(SOLDIER, -120.0, true);
        let name = if post == "spar" { "yard#spar" } else { post };
        let him = ring.master(name);
        let mut novice = Novice::new(me, &sheet, Manner::Learns, 5);
        for _ in 0..60 * common::RATE.hz() {
            let input = ring.play(&mut novice, him);
            ring.step(&[(me, input)]);
            if let Some((_, Lesson::Asks { round, .. })) = ring.said.last() {
                novice.asks = *round;
            }
            if ring.cleared > 0 {
                break;
            }
        }
        assert_eq!(ring.verdicts, [(me, "yard".to_string(), Ok(()))], "{post}");
        // Three rounds, each asked for once, in their order, and then he yields.
        let asks = |round, after| Lesson::Asks { round, after };
        let heard = ring.heard(me);
        let rounds: Vec<Lesson> = heard
            .iter()
            .copied()
            .filter(|l| !matches!(l, Lesson::Missed(_)))
            .collect();
        assert_eq!(
            rounds,
            [
                asks(Round::Strike, None),
                asks(Round::Turn, None),
                asks(Round::Skill, Some(Turned::Blocked)),
                Lesson::Yields
            ],
            "{post}"
        );
        assert!(ring.zone.player(him).unwrap().alive, "no blow kills him");
    }
}

/// Who only strikes does not pass, however hard (A-27, B-1), and is not killed for it.
#[test]
fn striking_alone_passes_nobody_and_kills_nobody() {
    let pack = content();
    for body in ["brute", "sorceress", "thief"] {
        let mode = if body == "sorceress" {
            Mode::Rpg
        } else {
            Mode::Action
        };
        let b = bout(&pack, (body, mode), Manner::Strikes, 7, 90);
        assert!(b.secs.is_none(), "{body} passed by striking alone: {b:?}");
        assert_eq!(b.asked.last().map(|a| a.0), Some(Round::Turn), "{body}");
        let floor = (b.whole as f32 * 0.3).floor() as i32;
        assert!(b.low >= floor, "{body}: {} of {}", b.low, b.whole);
    }
}

/// The owner's rule: a body made for guarding does not have to deal the damage. The Elder never
/// strikes: her guard raised at him begins the fight, and his blows she turns are the first
/// round's as well as the second's.
#[test]
fn an_elder_who_only_guards_passes_the_yard() {
    let pack = content();
    for seed in 1..=4 {
        let b = bout(&pack, ("elder", Mode::Rpg), Manner::Guards, seed, 120);
        assert!(b.secs.is_some(), "seed {seed}: {b:?}");
        assert_eq!(b.dealt, 0, "she struck him");
    }
}

#[test]
fn a_classic_guard_turns_his_blows_wherever_the_camera_looks() {
    for camera in [0.0, 90.0, 180.0, 270.0] {
        for picked in [true, false] {
            let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
            let him = ring.master("yard");
            let (build, worn) = newcomer(&ring.pack, "soldier", Mode::Rpg);
            let sheet = Sheet::wearing(build, worn.clone(), &ring.pack, 1);
            let at = Vec3::new(-50.0, 0.0, 24.0);
            let me = ring.zone.add_body(sheet, at, 0.0, Driver::Client);
            ring.zone.set_worn(me, worn);
            ring.director.set_passed(me, &["arrival".into()]);
            let guard = Input {
                buttons: buttons::GUARD,
                yaw: camera,
                target: if picked { him } else { 0 },
                ..Input::default()
            };
            let turned = Lesson::Asks {
                round: Round::Skill,
                after: Some(Turned::Blocked),
            };
            for t in 1..=30 * common::RATE.hz() {
                ring.zone.queue_input(me, t, guard, 0);
                ring.step(&[]);
                if ring.heard(me).contains(&turned) {
                    break;
                }
            }
            let heard = ring.heard(me);
            let missed = heard.iter().any(|l| matches!(l, Lesson::Missed(_)));
            assert!(!missed, "camera {camera}, picked {picked}: {heard:?}");
            assert!(
                heard.contains(&turned),
                "camera {camera}, picked {picked}: {heard:?}"
            );
        }
    }
}

/// First things first: before the first blow on a dummy he sends one there, and takes nothing.
#[test]
fn who_has_not_struck_a_dummy_is_sent_to_one() {
    let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
    let him = ring.master("yard");
    let (me, _) = ring.join(BRUTE, -50.0, false);
    for _ in 0..3 {
        ring.hold(me, buttons::PRIMARY, 100);
        ring.hold(me, 0, 1_400);
    }
    assert_eq!(
        ring.heard(me),
        [Lesson::NotYet],
        "said once, not at every blow"
    );
    assert_eq!((ring.struck(me, him), ring.struck(him, me)), (0, 0));
    ring.director.set_passed(me, &["arrival".into()]);
    ring.hold(me, buttons::PRIMARY, 100);
    ring.hold(me, 0, 1_000);
    let asks = Lesson::Asks {
        round: Round::Strike,
        after: None,
    };
    assert_eq!(ring.heard(me).last(), Some(&asks));
}

/// One pupil at a time: nobody else's blow does anything to him, and his touches nobody else.
#[test]
fn he_teaches_one_at_a_time() {
    let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
    let him = ring.master("yard");
    let (me, _) = ring.join(SOLDIER, -50.0, true);
    ring.hold(me, buttons::PRIMARY, 200);
    let (other, _) = ring.join(SOLDIER, 50.0, true);
    let struck = ring.struck(other, him);
    for _ in 0..4 {
        ring.hold(other, buttons::PRIMARY, 200);
        ring.hold(other, 0, 900);
    }
    assert_eq!(ring.struck(other, him), struck, "a stranger's blow landed");
    assert!(ring.heard(other).contains(&Lesson::Busy));
    assert_eq!(ring.struck(him, other), 0);
    assert!(ring.struck(him, me) > 0);
}

/// He breaks a fight off whose pupil does nothing, says so, and is whole again where he stands
/// (A-30: he walked away without a word).
#[test]
fn a_fight_that_is_left_is_broken_off_in_words() {
    let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
    let him = ring.master("yard");
    let (me, _) = ring.join(SOLDIER, -50.0, true);
    ring.hold(me, buttons::PRIMARY, 200);
    // (Nobody at the keys: his blows push the body about, and its view stands still.)
    let away = |ring: &mut Ring, secs: u32| {
        for _ in 0..secs * common::RATE.hz() {
            ring.step(&[(me, Input::default())]);
        }
    };
    away(&mut ring, 22);
    assert_eq!(ring.heard(me).last(), Some(&Lesson::BreaksOff));
    let p = ring.zone.player(him).unwrap();
    assert!(p.alive && p.health == p.max_health());
    let landed = ring.struck(him, me);
    away(&mut ring, 10);
    assert_eq!(ring.struck(him, me), landed, "he goes on striking");
}

/// He comes to whoever fights him, anywhere on his ground, and not a step off it; a blow from
/// outside does nothing.
#[test]
fn his_ground_is_the_yard() {
    let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
    let him = ring.master("yard");
    // Two areas that touch, and one that does not.
    let area = |x0: f32, x1: f32| {
        gm_core::collide::Aabb::new(Vec3::new(x0, -300.0, -8.0), Vec3::new(x1, 300.0, 200.0))
    };
    ring.director.set_grounds(&[
        area(-300.0, 300.0),
        area(-900.0, -300.0),
        area(-2000.0, -1100.0),
    ]);
    let huntress = ("huntress", Mode::Action);
    let (me, _) = ring.join(huntress, -700.0, true);
    for _ in 0..4 {
        ring.hold(me, buttons::PRIMARY, 200);
        ring.hold(me, 0, 1_500);
    }
    let far = |r: &Ring| {
        let at = |id| r.zone.player(id).unwrap().mover.mv.origin;
        (at(me) - at(him)).length()
    };
    assert!(ring.struck(me, him) > 0, "no arrow landed");
    assert!(far(&ring) < 120.0, "he stands {} units off", far(&ring));
    // She walks off his ground: he stays on it, and says that it is over.
    ring.zone.player_mut(me).unwrap().mover.mv.origin.x = -1000.0;
    ring.hold(me, 0, 6_000);
    assert_eq!(ring.heard(me).last(), Some(&Lesson::BreaksOff));
    let his = ring.zone.player(him).unwrap().mover.mv.origin.x;
    assert!(his > -900.0, "he followed her to {his}");
}

/// A guard that did not turn his blow is told why (A-23).
#[test]
fn a_failed_guard_is_told_why() {
    // A parry pressed as the wind-up begins is over long before the blow; one pressed right
    // after it is late. (The blow lands 0.7 s into the swing.)
    for (after_ms, why) in [(150, Missed::Early), (950, Missed::Late)] {
        let mut ring = Ring::new(&content(), &[("yard", MASTER)], 1);
        let him = ring.master("yard");
        let (me, _) = ring.join(BRUTE, -50.0, true);
        ring.hold(me, buttons::PRIMARY, 200);
        let mut began = None;
        for t in 0..8 * common::RATE.hz() {
            let shown = ring.zone.player(him).unwrap().anim == anim::WINDUP;
            if shown {
                began.get_or_insert(t);
            }
            let due = began.map(|b| b + common::RATE.ms_to_ticks(after_ms));
            let press = if due == Some(t) { buttons::GUARD } else { 0 };
            ring.hold(me, press, 15);
            if due.is_some_and(|d| t > d + 64) {
                break;
            }
        }
        assert!(
            ring.heard(me).contains(&Lesson::Missed(why)),
            "pressed {after_ms} ms into the swing: {:?}",
            ring.heard(me)
        );
    }
}

/// The gate's newcomer (`gm-bot`, `Fighter::learn`) does as it is told and passes, with every
/// body in every style and with a preset: of two who wait for each other's blow neither would.
#[test]
fn the_bot_that_learns_passes_the_yard() {
    let pack = content();
    let mut stood = Vec::new();
    let only = std::env::var("GM_BODIES").ok();
    for body in BODIES {
        if only.as_ref().is_some_and(|only| only != body) {
            continue;
        }
        for mode in STYLES {
            let (build, worn) = newcomer(&pack, body, mode);
            for seed in 1..=2 {
                match learns(&pack, build.clone(), worn.clone(), seed) {
                    Ok(secs) => println!("{body} {mode:?} {seed}: {secs:.1} s"),
                    Err(why) => stood.push(format!("{body} {mode:?} {seed}: {why}")),
                }
            }
        }
    }
    for preset in ["blade", "frostweaver", "ironclad"] {
        let build = pack.build(preset).unwrap().clone();
        for seed in 1..=2 {
            match learns(&pack, build.clone(), Worn::NONE, seed) {
                Ok(secs) => println!("{preset} {seed}: {secs:.1} s"),
                Err(why) => stood.push(format!("{preset} {seed}: {why}")),
            }
        }
    }
    assert!(stood.is_empty(), "{stood:#?}");
}

/// Whose parry comes too late for the way to the zone (a fifth of a second here) is told so and
/// presses earlier: the word teaches, and the gate's bot passes on a slow machine.
#[test]
fn who_is_told_late_parries_earlier() {
    let pack = content();
    for (body, mode) in [("huntress", Mode::Action), ("thief", Mode::Rpg)] {
        for seed in 1..=3 {
            let secs = learns_from_afar(&pack, newcomer(&pack, body, mode), seed, 13);
            assert!(secs.is_ok(), "{body} {seed}: {secs:?}");
        }
    }
}

/// One lesson of `Fighter::learn`'s, in seconds with the way to him; `Err`: what he had asked of it when 90 seconds were over.
fn learns(pack: &ContentPack, build: Build, worn: Worn, seed: u64) -> Result<f32, String> {
    learns_from_afar(pack, (build, worn), seed, 0)
}

/// The same with a way to the zone so many ticks long for the guard: it arrives that late. (The
/// rest is at once: a client knows its own hands before the zone does.)
fn learns_from_afar(
    pack: &ContentPack,
    (build, worn): (Build, Worn),
    seed: u64,
    way: usize,
) -> Result<f32, String> {
    let mut ring = Ring::new(pack, &[("yard", MASTER)], seed);
    let sheet = Sheet::wearing(build, worn.clone(), pack, 1);
    let at = Vec3::new(-300.0, 0.0, 24.0);
    let me = ring.zone.add_body(sheet.clone(), at, 0.0, Driver::Mind);
    ring.zone.set_worn(me, worn);
    let shot = (pack.start.fps_ammo.clone(), 300, None);
    ring.zone.set_stacks(me, &[shot], &[]);
    ring.director.set_passed(me, &["arrival".into()]);
    let him = ring.master("yard");
    let (def, _) = pack.creature("yard_master").unwrap();
    let plan = KitPlan::of(&sheet.kit);
    let shoots = matches!(plan.primary, Some((_, Use::Shot { .. })));
    let mut fighter = Fighter::new(seed, plan, 0.0);
    let mut asks = Round::Strike;
    let mut on_its_way = std::collections::VecDeque::new();
    for tick in 0..90 * common::RATE.hz() {
        let kind = |id: EntityId| (id == him).then_some(def);
        ring.view.refresh(&ring.zone, &kind);
        let nav = &ring.director.nav;
        let s = ring.view.senses(&ring.zone, me, &ring.world, nav).unwrap();
        let foe = *s.body(him).expect("he is here");
        let engage = Engage {
            target: &foe,
            tether: None,
            within: &[],
            lane: None,
            flank: true,
            range: if shoots { 190.0 } else { 0.0 },
            artillery: None,
            ally: &|b| b.creature.is_none(),
            hostile: &|b| b.id == him,
        };
        let mut input = fighter.learn(&s, &engage, asks);
        if std::env::var("GM_VERBOSE").is_ok() {
            println!(
                "{:6} {asks:?} at {:.0} far {:.0} fwd {:.1} side {:.1} yaw {:.0} btn {:b} guard {:?} script {} stam {:.0} | anim {} yaw {:.0} hp {:?}",
                ring.zone.tick,
                s.pos(),
                s.dist(&foe),
                input.forward,
                input.side,
                input.yaw,
                input.buttons,
                s.me.guard,
                s.me.script.is_some(),
                s.me.stamina,
                foe.anim,
                foe.yaw,
                foe.health,
            );
        }
        on_its_way.push_back(input.buttons & buttons::GUARD);
        let arrives = on_its_way.len() > way;
        let guard = arrives.then(|| on_its_way.pop_front()).flatten();
        input.buttons = input.buttons & !buttons::GUARD | guard.unwrap_or(0);
        let before = ring.said.len();
        ring.step(&[(me, input)]);
        for (_, lesson) in &ring.said[before..] {
            match lesson {
                Lesson::Asks { round, .. } => asks = *round,
                Lesson::Missed(why @ (Missed::Early | Missed::Late)) => {
                    fighter.minds(*why == Missed::Late)
                }
                _ => {}
            }
        }
        if ring.cleared > 0 {
            return Ok(tick as f32 / common::RATE.hz() as f32);
        }
    }
    let blows = ring.struck(me, him);
    Err(format!("{asks:?}, {blows} blows, {:?}", ring.heard(me)))
}

/// A newcomer set down at `at`, past the arrival, its mind its own.
fn join_at(ring: &mut Ring, (body, mode): (&str, Mode), at: Vec3) -> EntityId {
    let (build, worn) = newcomer(&ring.pack, body, mode);
    let sheet = Sheet::wearing(build, worn.clone(), &ring.pack, 1);
    let me = ring.zone.add_body(sheet, at, 0.0, Driver::Mind);
    ring.zone.set_worn(me, worn);
    ring.director.set_passed(me, &["arrival".into()]);
    me
}

/// One blow of `id`'s aimed at `aim` (a press of 120 ms, then 1.4 s): how many of its hits
/// landed on `him`, and what he said to `id` meanwhile.
fn one_blow(ring: &mut Ring, id: EntityId, him: EntityId, aim: Vec3) -> (usize, Vec<Lesson>) {
    let (hits, said) = (ring.struck(id, him), ring.heard(id).len());
    for t in 0..common::RATE.ms_to_ticks(1500) {
        let at = ring.zone.player(id).unwrap().mover.mv.origin;
        let (yaw, _) = angles_to(at, aim);
        let input = Input {
            buttons: if t < common::RATE.ms_to_ticks(120) {
                buttons::PRIMARY
            } else {
                0
            },
            yaw,
            ..Input::default()
        };
        ring.step(&[(id, input)]);
    }
    (ring.struck(id, him) - hits, ring.heard(id)[said..].to_vec())
}

#[test]
fn a_master_who_knelt_on_his_post_stands_after_his_rest_and_takes_the_next_blow() {
    // TB-259 (2026-12-31): a ring's master who yielded within 24 u of his post knelt there for
    // his rest and stayed seated after it (a calm creature at home only idled, and a seat ends
    // on a press, a move or a knock), until a blow reached him; from the picture journey's
    // place before the post one did not. Here he kneels 15 u behind his post as he yields, the
    // pupil leaves 2 s later, his rest of 30 s goes by: he stands, and a newcomer's blow from
    // 60 u before the post lands and begins his trial.
    let pack = content();
    let hz = common::RATE.hz();
    for seed in 1..=3 {
        let mut ring = Ring::new(&pack, &[("yard", MASTER)], seed);
        let (me, sheet) = ring.join(("soldier", Mode::Action), -300.0, true);
        let him = ring.master("yard");
        let mut novice = Novice::new(me, &sheet, Manner::Learns, seed ^ 0x90f1ce);
        for _ in 0..120 * hz {
            let input = ring.play(&mut novice, him);
            let before = ring.said.len();
            ring.step(&[(me, input)]);
            for (_, lesson) in &ring.said[before..] {
                if let Lesson::Asks { round, .. } = lesson {
                    novice.asks = *round;
                }
            }
            if ring.cleared > 0 {
                break;
            }
        }
        assert!(ring.cleared > 0, "seed {seed}: the lesson was not cleared");
        let p = ring.zone.player_mut(him).unwrap();
        p.mover.mv.origin = MASTER + Vec3::new(15.0, 0.0, 0.0);
        p.mover.mv.velocity = Vec3::ZERO;
        ring.hold(me, 0, 2_000);
        ring.director.human_left(&mut ring.zone, me);
        ring.zone.remove_player(me);
        for _ in 0..40 * hz {
            ring.step(&[]);
        }
        let p = ring.zone.player(him).unwrap();
        assert!(
            !p.mover.seated(),
            "seed {seed}: still seated after his rest"
        );
        let new = join_at(
            &mut ring,
            ("soldier", Mode::Action),
            MASTER + Vec3::new(-60.0, 0.0, 0.0),
        );
        let (hits, said) = one_blow(&mut ring, new, him, MASTER);
        assert!(
            hits > 0,
            "seed {seed}: the blow from 60 u landed nothing ({said:?})"
        );
        assert!(
            said.iter().any(|l| matches!(l, Lesson::Asks { .. })),
            "seed {seed}: his trial did not begin ({said:?})"
        );
    }
}
