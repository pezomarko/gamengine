use std::path::Path;

use glam::Vec3;
use gm_core::build::{Build, ContentPack, Sheet, Slot, script_duration};
use gm_core::collide::{Aabb, BoxWorld, Composite};
use gm_core::matrix::Aspects;
use gm_core::sim::{Company, Driver, Input, Mover, Nearby, Zone, step_mover, yaw_toward};
use gm_core::tick::TickRate;
use gm_core::trace::CollisionWorld;
use gm_core::vocab::{Ability, Mode, Origin, Verb};

use super::{Act, Body, Hands, Rpg, RpgFrame, Word};
use crate::teach::How;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
pub(super) const CAMERA: f32 = 10.0;
const FACES: f32 = 130.0;
pub(super) const KEY: Act = Act::Active(1);

pub(super) struct Alone<'w> {
    world: &'w dyn CollisionWorld,
    pub zone: Zone,
    pack: ContentPack,
    pub me: u32,
    pub rpg: Rpg,
    pub hands: Hands,
    friends: Vec<u32>,
    pub words: Vec<Word>,
    tick: u32,
    yaw: f32,
    pub astray: f32,
}

fn content(rate: TickRate) -> ContentPack {
    gm_content::load_dir(Path::new(CONTENT), rate).expect("the content")
}

fn on_a_bar(pack: &ContentPack) -> Vec<(String, Ability)> {
    let all = pack.abilities.iter();
    all.filter(|d| d.slot != Slot::Guard && Mode::Rpg.holds(d))
        .map(|d| (d.key.clone(), d.ability.clone()))
        .collect()
}

/// The keys of the skills that lay an area at a point and can have it clicked.
pub(super) fn laid_by_a_click() -> Vec<String> {
    let aims = |ab: &Ability| {
        (ab.steps.iter()).any(
            |s| matches!(&s.verb, Verb::AreaEffect(a) if matches!(a.origin, Origin::Aim { .. })),
        )
    };
    let all = on_a_bar(&content(TickRate::TOWN)).into_iter();
    all.filter(|(_, ab)| aims(ab) && matches!(How::of(ab), How::Place | How::Side))
        .map(|(key, _)| key)
        .collect()
}

fn soldier(pack: &ContentPack, skill: &str, team: u8) -> Sheet {
    let body = pack.body("soldier").expect("the soldier");
    let points = pack.bodies[body as usize].suggested;
    let build = Build::of_body(pack, body, Mode::Rpg, points, Aspects::NONE, Vec::new())
        .expect("a soldier's build");
    let mut sheet = Sheet::new(build, pack, team);
    let slot = sheet.kit.actives[0].expect("a first skill") as usize;
    let ability = &pack.abilities[pack.find(skill).expect(skill) as usize].ability;
    sheet.kit.durations[slot] = script_duration(ability);
    sheet.kit.abilities[slot] = ability.clone();
    sheet
}

impl<'w> Alone<'w> {
    pub fn new(world: &'w dyn CollisionWorld, skill: &str) -> Alone<'w> {
        Alone::standing(world, skill, Vec3::new(0.0, 0.0, 24.0))
    }

    pub fn standing(world: &'w dyn CollisionWorld, skill: &str, at: Vec3) -> Alone<'w> {
        let rate = TickRate::TOWN;
        let pack = content(rate);
        let mut zone = Zone::new(rate, 7, Vec::new(), pack.clone());
        let sheet = soldier(&pack, skill, 1);
        let me = zone.add_body(sheet, at, CAMERA, Driver::Mind);
        let mut rpg = Rpg::new();
        rpg.only_keys(true);
        let hands = Hands {
            camera: CAMERA,
            faces: FACES,
            ..Hands::default()
        };
        let mut a = Alone {
            world,
            zone,
            pack,
            me,
            rpg,
            hands,
            friends: Vec::new(),
            words: Vec::new(),
            tick: 0,
            yaw: CAMERA,
            astray: 0.0,
        };
        a.fill();
        a
    }

    fn fill(&mut self) {
        let p = self.zone.player_mut(self.me).unwrap();
        (p.mover.stamina, p.mover.focus) = (1000.0, 1000.0);
    }

    pub fn foe(&mut self, x: f32, y: f32) -> u32 {
        let sheet = soldier(&self.pack, "dash", 2);
        let at = Vec3::new(x, y, 24.0);
        self.zone.add_body(sheet, at, 180.0, Driver::Mind)
    }

    pub fn friend(&mut self, x: f32, y: f32, left: f32) -> u32 {
        let sheet = soldier(&self.pack, "dash", 1);
        let whole = sheet.derived.health;
        let at = Vec3::new(x, y, 24.0);
        let id = self.zone.add_body(sheet, at, 180.0, Driver::Mind);
        self.zone.player_mut(id).unwrap().health = (whole as f32 * left) as i32;
        self.friends.push(id);
        self.rpg.own_side.push((id, left));
        id
    }

    fn bodies(&self) -> Vec<Body> {
        let others = self.zone.players().filter(|p| p.alive && p.id != self.me);
        others
            .map(|p| Body {
                id: p.id,
                origin: p.mover.mv.origin,
                frame: p.frame(),
                crouched: false,
                enemy: !self.friends.contains(&p.id),
                unhurt: false,
            })
            .collect()
    }

    pub fn at(&self) -> Vec3 {
        self.zone.player(self.me).unwrap().mover.mv.origin
    }

    pub fn begun(&self) -> bool {
        self.zone.player(self.me).unwrap().mover.script.is_some()
    }

    fn foreseen(&self, mut mover: Mover, sheet: &Sheet, input: &Input) -> Vec3 {
        let others = || self.zone.players().filter(|p| p.alive && p.id != self.me);
        let nearby: Vec<Nearby> = others()
            .map(|p| Nearby {
                id: p.id,
                centre: p.capsule().center(),
                bounds: p.mover.aabb(),
                velocity: Vec3::ZERO,
                team: p.team(),
                party: 0,
                unhurt: p.unhurt,
            })
            .collect();
        let solids: Vec<Aabb> = nearby.iter().map(|b| b.bounds).collect();
        let world = Composite {
            world: self.world,
            solids: &solids,
            own: Some(mover.aabb()),
            wards: &[],
        };
        let company = Company {
            bodies: &nearby,
            team: sheet.team,
            party: 0,
            camera_frames: true,
        };
        let (now, dt) = (self.zone.tick + 1, self.zone.rate.dt());
        let mut done = Vec::new();
        step_mover(
            &world, sheet, &mut mover, input, now, dt, company, &mut done,
        );
        mover.mv.origin
    }

    pub fn step(&mut self) -> RpgFrame {
        let hz = self.zone.rate.hz();
        let bodies = self.bodies();
        let p = self.zone.player(self.me).unwrap();
        let (mover, sheet) = (p.mover, p.sheet.clone());
        let eye = mover.eye();
        let aim = self.rpg.aim_from(eye).unwrap_or((CAMERA, 0.0));
        let f = self.rpg.frame(
            self.world, &sheet, &mover, &bodies, self.hands, aim.0, self.tick, hz,
        );
        let (yaw, pitch) = f.look.unwrap_or(aim);
        self.tick += 1;
        self.yaw = yaw;
        self.words.extend(f.word);
        let input = Input {
            buttons: f.buttons,
            yaw,
            pitch,
            forward: f.forward,
            side: f.side,
            ability: f.ability,
            target: f.target,
            ..Input::default()
        };
        let foreseen = self.foreseen(mover, &sheet, &input);
        self.zone.drive(self.me, input);
        self.zone.step(self.world);
        self.astray = self.astray.max((self.at() - foreseen).length());
        f
    }

    pub fn runs(&mut self, secs: f32) {
        for _ in 0..(secs * self.zone.rate.hz() as f32).ceil() as u32 {
            self.step();
        }
    }
}

pub(super) fn way(deg: f32) -> Vec3 {
    gm_core::movement::yaw_vectors(deg).0
}

pub(super) fn off(a: f32, b: f32) -> f32 {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
}

#[test]
fn with_the_keyboard_alone_no_key_of_the_bar_waits() {
    let floor = BoxWorld::floor();
    let keys = [((0.0, 0.0), FACES), ((0.0, -1.0), CAMERA + 90.0)];
    for (skill, _) in on_a_bar(&content(TickRate::TOWN)) {
        for (axes, faces) in keys {
            let mut a = Alone::new(&floor, &skill);
            a.runs(0.2);
            a.fill();
            (a.hands.axes, a.words) = (axes, Vec::new());
            a.rpg.key(KEY);
            let f = a.step();
            assert_eq!((a.rpg.cast, a.rpg.placed), (None, None), "{skill}");
            assert_eq!((f.ability, a.words.pop()), (1, None), "{skill}");
            assert!(off(a.yaw, faces) < 0.1, "{skill}: {} for {faces}", a.yaw);
            let p = a.zone.player(a.me).unwrap();
            let slot = p.sheet.kit.actives[0].unwrap() as usize;
            assert!(
                p.mover.cooldowns[slot] > a.zone.tick,
                "{skill} did not begin"
            );
        }
    }
}

#[test]
fn it_picks_whom_tab_would_and_strikes_them() {
    let floor = BoxWorld::floor();
    let mut a = Alone::new(&floor, "overhead");
    a.foe(0.0, 600.0);
    let near = a.foe(-300.0, 0.0);
    a.rpg.key(KEY);
    a.runs(4.0);
    assert_eq!(a.rpg.target, Some(near));
    let foe = a.zone.player(near).unwrap();
    assert!(
        foe.health < foe.sheet.derived.health,
        "walked up and struck"
    );
}

#[test]
fn what_carries_the_body_goes_where_the_keys_or_the_body_point() {
    let floor = BoxWorld::floor();
    for skill in ["dash", "leap", "blink"] {
        for picked in [false, true] {
            for (axes, goes) in [
                ((1.0, 0.0), CAMERA),
                ((-1.0, 0.0), CAMERA + 180.0),
                ((0.0, 1.0), CAMERA - 90.0),
                ((0.0, 0.0), FACES),
            ] {
                let mut a = Alone::new(&floor, skill);
                if picked {
                    let at = way(CAMERA + 45.0) * 60.0;
                    a.rpg.target = Some(a.foe(at.x, at.y));
                }
                a.runs(0.2);
                let from = a.at();
                a.hands.axes = axes;
                a.rpg.key(KEY);
                a.step();
                a.hands.axes = (0.0, 0.0);
                a.runs(0.3);
                let gone = a.at() - from;
                assert!(gone.truncate().length() > 50.0, "{skill} {axes:?}: {gone}");
                let to = yaw_toward(from, a.at());
                assert!(off(to, goes) < 3.0, "{skill} {axes:?}: {to} for {goes}");
            }
        }
    }
}

#[test]
fn what_is_aimed_at_a_place_lands_before_the_body() {
    let mut walled = BoxWorld::floor();
    let mid = way(FACES) * 200.0;
    let half = Vec3::new(40.0, 40.0, 0.0);
    walled.push(mid - half, mid + half + Vec3::Z * 300.0);
    let floor = BoxWorld::floor();
    for skill in ["quake", "sanctuary", "briar"] {
        for (world, near, far) in [(&floor, 300.0, 320.0), (&walled, 100.0, 170.0)] {
            let mut a = Alone::new(world, skill);
            a.rpg.key(KEY);
            let mut lands = None;
            for _ in 0..90 {
                a.step();
                lands = lands.or(a.zone.areas().first().map(|area| area.origin));
            }
            let at = lands.expect(skill);
            let ahead = at.dot(way(FACES));
            assert!((near..far).contains(&ahead), "{skill}: {at}, {ahead} ahead");
            let beside = at.truncate().perp_dot(way(FACES).truncate());
            assert!(beside.abs() < 3.0, "{skill}: beside, {at}");
            assert!(at.z.abs() < 1.0, "{skill}: on the ground, {at}");
            assert!(a.at().truncate().length() < 1.0, "{skill}: no step");
        }
    }
}

#[test]
fn a_heal_finds_the_most_hurt_and_leaves_the_enemy_picked() {
    let mut world = BoxWorld::floor();
    world.push(
        Vec3::new(-220.0, -100.0, 0.0),
        Vec3::new(-200.0, 100.0, 300.0),
    );
    let mut a = Alone::new(&world, "mend");
    let foe = a.foe(0.0, -200.0);
    a.friend(200.0, 0.0, 0.8);
    let most = a.friend(0.0, 200.0, 0.4);
    a.friend(-300.0, 0.0, 0.1);
    a.rpg.target = Some(foe);
    a.rpg.key(KEY);
    a.runs(1.5);
    let mended = |a: &Alone, id: u32| {
        let p = a.zone.player(id).unwrap();
        p.mover.statuses.mask() != 0
    };
    let who: Vec<u32> = a
        .friends
        .iter()
        .copied()
        .filter(|f| mended(&a, *f))
        .collect();
    assert_eq!(who, [most]);
    assert_eq!(a.rpg.target, Some(foe));
    assert!(!mended(&a, foe));
    // (Nobody hurt: it is his own.)
    let mut a = Alone::new(&world, "mend");
    let whole = a.friend(200.0, 0.0, 1.0);
    a.rpg.key(KEY);
    a.runs(1.5);
    assert!(mended(&a, a.me) && !mended(&a, whole));
}

#[test]
fn with_a_mouse_a_key_waits_for_its_click_and_an_order_ends_the_wait() {
    let floor = BoxWorld::floor();
    // (But for what goes off all round the body or on it, and what is brought down on the floor
    // before it, a gift and what takes the body somewhere, which wait for nobody: run_tests.rs.)
    let bar = on_a_bar(&content(TickRate::TOWN)).into_iter();
    let at_once = |how| {
        matches!(
            how,
            How::Round | How::Own | How::Down | How::Alone | How::Friend
        )
    };
    let waits = |(_, ab): &(String, Ability)| !at_once(How::of(ab));
    for (skill, _) in bar.filter(waits) {
        let mut a = Alone::new(&floor, &skill);
        a.rpg.only_keys(false);
        let foe = a.foe(300.0, 0.0);
        a.friend(0.0, 100.0, 0.3);
        a.rpg.key(KEY);
        for _ in 0..10 {
            let f = a.step();
            let nothing = (f.ability, f.forward, f.side, f.target, f.look, f.word);
            assert_eq!(nothing, (0, 0.0, 0.0, 0, None, None), "{skill}");
        }
        assert_eq!((a.rpg.cast, a.rpg.target), (Some(KEY), None), "{skill}");
        a.rpg.target = Some(foe);
        a.rpg.key(Act::Secondary);
        assert_eq!(a.rpg.act, Some((Act::Secondary, foe)), "{skill}");
        assert_eq!(a.rpg.cast, None, "{skill}: another order takes it away");
    }
}
