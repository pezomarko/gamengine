//! The offline harness (COMPANIONS.md 14, step 1): a commander driven by the raider brain,
//! its squad and a map's creatures, run straight through `gm_core::sim::Zone` and the
//! director. No network, no clock: five minutes of fighting take a fraction of a second.
#![allow(dead_code)]

pub mod rooms;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use glam::Vec3;
use gm_ai::director::{CompanionSpec, CreatureSpawn, Director, DirectorEvent, EncounterState};
use gm_ai::nav::Nav;
use gm_ai::nav::tiles::{EDGE_COST, Land, TiledNav, Tiles};
use gm_ai::view::ZoneView;
use gm_ai::{BodyKind, Doing, Mate, Raider, Request, encounter_base, objectives};
use gm_core::build::{Build, ContentPack, Sheet, Worn, locked};
use gm_core::fixture::{FixtureIs, FixtureWorld, Fixtures, Motion, chest};
use gm_core::sim::{Driver, Input, Spawn, Zone, ZoneEvent};
use gm_core::tick::TickRate;
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::trial::Standing;
use gm_core::vocab::EntityId;

pub const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
pub const MAPS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/maps/built");
pub const RATE: TickRate = TickRate::COMBAT;

/// The game's content; `GM_CONTENT_DIR`: another directory's, to measure other numbers by.
pub fn content() -> ContentPack {
    let dir = std::env::var("GM_CONTENT_DIR").unwrap_or_else(|_| CONTENT.into());
    gm_content::load_dir(Path::new(&dir), RATE).expect("content")
}

#[derive(Clone, Debug, Default)]
pub struct Outcome {
    /// Ticks of the commander's companions, all of them; in his body; in a fight; and in a
    /// fight between him and his eye. And how often one ran into him, and he into one.
    pub courtesy: [u32; 6],
    /// The humans, the commander first.
    pub humans: Vec<EntityId>,
    /// Parties on the ledger of the last encounter while it was engaged, at most.
    pub parties: usize,
    /// The fixtures opened, in order, by their keys, with the second each was pressed at.
    pub opened: Vec<(String, f32)>,
    /// Encounters cleared, in order, with the seconds each took.
    pub cleared: Vec<(String, u32)>,
    pub resets: u32,
    /// Items the commander used up (the bystander's kits).
    pub kits_used: u32,
    pub party_deaths: u32,
    /// Hits by the party on the party.
    pub friendly_hits: u32,
    pub squad_on_commander: u32,
    pub loot: Vec<(EntityId, Vec<String>, u32)>,
    pub trials: Vec<(String, bool, String)>,
    /// The same by whom it was of; one who was not in the fight at all failed for that.
    pub verdicts: Vec<(EntityId, String, bool, String)>,
    /// What the ledger said of the commander at each trial judged, by the trial's key.
    pub standings: Vec<(String, Standing)>,
    /// What it says of the commander in the last fight, when that was still on at the end.
    pub unfinished: Option<Standing>,
    /// What it said of the commander in the last fight each time that fight was lost (the
    /// encounter reset), a quarter of a second before at the most.
    pub lost: Vec<Standing>,
    /// Health the boss of the last objective had left.
    pub boss_health: i32,
    /// Simulated seconds until the raider was done, or the time ran out.
    pub secs: f32,
    pub orders: u32,
    /// The raider cleared every objective.
    pub done: bool,
    /// Leaders that called the raid done while the last post's creature lived, with the
    /// second it happened at: a raider that walks off in the middle of the last fight.
    pub left_early: Vec<(EntityId, f32)>,
    /// Per mille of the party's damage dealt under the leader's orders in the last kill.
    pub command: u32,
    /// Minds run (companions and creatures) and the mean time they took per tick, all of
    /// them together.
    pub minds: usize,
    pub minds_us: f64,
    pub ticks: u32,
}

impl Outcome {
    pub fn cleared_in(&self, encounter: &str) -> Option<u32> {
        self.cleared
            .iter()
            .find(|(n, _)| n == encounter)
            .map(|(_, s)| *s)
    }

    pub fn passed(&self, trial: &str) -> bool {
        self.trials.iter().any(|(k, ok, _)| k == trial && *ok)
    }
}

pub struct Setup<'a> {
    pub world: &'a dyn CollisionWorld,
    /// The map's doors and chests (START.md 5, "Doors"); none: a map without them.
    pub fixtures: &'a [gm_bsp::FixturePost],
    /// The map's name: trials name the map they belong to.
    pub map: &'a str,
    pub spawn: Vec3,
    pub yaw: f32,
    pub posts: Vec<CreatureSpawn>,
    pub squad: &'a [&'a str],
    /// A preset's name; or `body:<key>`, a new character of that body as the journey
    /// brings it to the dungeon (`starter`).
    pub commander: &'a str,
    /// The commander joins the fight itself instead of leading from the back.
    pub fights: bool,
    /// The commander walks into the fight and does nothing there (`Raider::stands`).
    pub stands: bool,
    /// A manner of taking part without attacking (`gm_ai::Manner`); `Leads` for none.
    pub manner: gm_ai::Manner,
    pub seed: u64,
    pub max_secs: u32,
    /// Override the health of the last post's creature (tuning runs).
    pub boss_health: Option<i32>,
    /// Change the content before the zone is made (tuning runs).
    pub tune: Option<&'a dyn Fn(&mut ContentPack)>,
    /// The raider sends its tanks to a second creature (its default).
    pub split: bool,
    pub verbose: bool,
    /// A second human with a squad of its own (PARTY.md 2).
    pub ally: Option<Ally<'a>>,
    /// The map's shrines (`gm_shrine`).
    pub shrines: Vec<Vec3>,
    /// The commander gives no orders, as a player (`Raider::silent`).
    pub silent: bool,
    /// It looks on for this long at every post it meets (`Raider::late_ms`).
    pub late_ms: u32,
    /// A land instead of a map (docs/WORLD.md 7): the director on its tiles, as a zone on
    /// land runs it, and the commander walking tiles of its own, as a bot does.
    pub land: Option<OnLand>,
    /// A new character (`body:<key>`) that has walked the whole journey and been bound at
    /// the altar: every cell of its bar open, its Essence in the weapon in its hand (its
    /// Signature woken), and the second one too (W6 4.8, the valley's fights).
    pub bound: bool,
    /// Bandages on the first cell of each new character's item bar (`kit`, each heals 30), drunk
    /// when hurt by one with no squad (`Raider::stays`); 0: none.
    pub kits: u32,
}

/// A land the harness plays on: its tiles' side and its world.
#[derive(Clone, Copy)]
pub struct OnLand {
    pub side: u32,
    pub world: &'static gm_land::LandWorld,
}

/// How long a raider that was told "your mate is not at the door" waits for him before it
/// presses again and goes on without him (`gm_ai::raider::DOOR_AGAIN_MS`, a little under it).
const DOOR_AGAIN_S: f32 = 7.5;

/// A second human: its build, its squad, and whether it is of the first one's party.
#[derive(Clone, Copy)]
pub struct Ally<'a> {
    pub commander: &'a str,
    pub squad: &'a [&'a str],
    pub party: bool,
    /// The zone knows that neither of the two has passed a stage of the dungeon, as a hub
    /// tells it: each one's squad waits for its commander there (COMPANIONS.md 9.2).
    pub new: bool,
}

/// The cells the journey has opened for a character that passed `passed` (the hub's rule,
/// `gm_hub::ladder::locked_by`, for the stages a run walks in their order).
fn locked_after(pack: &ContentPack, passed: &[String]) -> u8 {
    let cells = locked::SECOND | locked::SPELL;
    pack.stages
        .iter()
        .filter(|s| passed.contains(&s.trial))
        .fold(cells, |bits, s| bits & !s.opens)
}

/// A new character of the body `key` as it stands before the dungeon (START.md 3, 4, 5):
/// the body's own spread, its element, its control style, the weapon and the left hand it
/// was given, no armour; the Yard behind it (`passed`).
pub fn starter(pack: &ContentPack, key: &str, passed: &[String]) -> (Build, Worn) {
    let index = pack.body(key).expect(key);
    let body = &pack.bodies[index as usize];
    let aspects = body.element.map_or(
        gm_core::matrix::Aspects::NONE,
        gm_core::matrix::Aspects::one,
    );
    let build = Build::of_body(pack, index, body.mode, body.suggested, aspects, Vec::new())
        .expect("a body's build");
    build.validate(pack).expect("a new character's build");
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");
    let templates = [
        body.start.weapon.clone(),
        body.start.off.clone(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    ];
    let mut worn = gm_content::worn::worn_of(&looks, pack, &build, &templates);
    worn.locked = locked_after(pack, passed);
    (build, worn)
}

/// A new character of the body `key` bound at the altar after the whole journey (START.md 3,
/// SKILLS.md 4): as `starter` with every stage behind it, and the Essence in the weapon it was
/// given, in its hand: the form that weapon holds, its Signature.
pub fn bound_starter(pack: &ContentPack, key: &str) -> (Build, Worn, Vec<String>) {
    let passed: Vec<String> = pack.stages.iter().map(|s| s.trial.clone()).collect();
    let (build, mut worn) = starter(pack, key, &passed);
    let index = pack.body(key).expect(key);
    let body = &pack.bodies[index as usize];
    let looks = gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks");
    let templates = [
        body.start.weapon.clone(),
        body.start.off.clone(),
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    ];
    let model = looks
        .templates
        .iter()
        .find(|l| l.key == body.start.weapon)
        .and_then(|l| l.model.clone())
        .expect("the weapon's model");
    let form = gm_content::worn::form_for(&looks, &model)
        .expect("a form for the weapon")
        .to_string();
    gm_content::worn::essence_of(&mut worn, &looks, pack, &templates, &form, true);
    assert!(worn.signature.is_some(), "{key}: its Signature in hand");
    (build, worn, passed)
}

/// The journey's rooms on the map called `map`, as the zone tells the director of them; none
/// for a map that is not built.
pub fn rooms_of(map: &str, pack: &ContentPack) -> Vec<gm_bsp::Room> {
    static OF: Mutex<BTreeMap<String, Vec<gm_bsp::Room>>> = Mutex::new(BTreeMap::new());
    let mut of = OF.lock().unwrap();
    let rooms = of.entry(map.to_string()).or_insert_with(|| {
        let bsp = gm_bsp::Bsp::load(&Path::new(MAPS).join(format!("{map}.bsp")));
        bsp.map_or_else(|_| Vec::new(), |bsp| bsp.rooms(pack, map))
    });
    rooms.clone()
}

/// The director told of a map's rooms.
pub fn set_rooms(director: &mut Director, zone: &mut Zone, rooms: &[gm_bsp::Room]) {
    let of_it = rooms.iter().map(|r| gm_ai::Room {
        encounter: r.encounter.clone(),
        boxes: r.boxes.clone(),
    });
    director.set_rooms(zone, of_it.collect());
}

/// What the order says of a human that has passed `passed`, told to the director as the
/// zone tells it (gm-server `keep_order`).
pub fn set_order(
    director: &mut Director,
    zone: &mut Zone,
    rooms: &[gm_bsp::Room],
    human: EntityId,
    passed: &[String],
) {
    let pack = zone.content.clone();
    let shut = gm_bsp::shut_rooms(rooms, &pack, passed, false);
    let shut = shut.iter().fold(0, |bits, (room, _)| bits | 1 << room);
    let needs = gm_bsp::rooms::needed_room(rooms, &pack, passed);
    director.set_order(zone, human, shut, needs.map_or(0, |room| 1 << room));
}

/// The commander is a body the harness drives with the raider brain: it walks to each
/// encounter, takes the stance when a creature is in sight, orders the squad onto it and
/// keeps out of its sight.
pub fn play(setup: &Setup<'_>) -> Outcome {
    let Setup {
        world,
        squad,
        seed,
        max_secs,
        verbose,
        spawn,
        ..
    } = *setup;
    let mut pack = content();
    if let Some(tune) = setup.tune {
        tune(&mut pack);
    }
    let mut zone = Zone::new(
        RATE,
        seed,
        vec![Spawn {
            origin: spawn,
            yaw: setup.yaw,
            team: 1,
        }],
        pack.clone(),
    );
    // What a starter has passed so far: its first blow and, out of the town, the Yard;
    // then what this run passes (the cells its journey opens are opened as the hub's reading would).
    let mut passed: Vec<String> = vec!["arrival".into()];
    if setup.map != "town" {
        passed.push("yard".into());
    }
    let starter_body = setup.commander.strip_prefix("body:");
    let (build, worn) = match starter_body {
        Some(key) if setup.bound => {
            let (build, worn, all) = bound_starter(&pack, key);
            passed = all;
            (build, Some(worn))
        }
        Some(key) => {
            let (build, worn) = starter(&pack, key, &passed);
            (build, Some(worn))
        }
        None => (
            pack.build(setup.commander).expect(setup.commander).clone(),
            None,
        ),
    };
    let sheet = match &worn {
        Some(worn) => Sheet::wearing(build, worn.clone(), &pack, 1),
        None => Sheet::new(build, &pack, 1),
    };
    let commander = zone.add_body(sheet.clone(), spawn, setup.yaw, Driver::Mind);
    if let Some(worn) = &worn {
        zone.set_worn(commander, worn.clone());
    }
    // (The stacks are told whole: a firearm's or a bow's reserve, the stack its ability names,
    // is told with them as it stands.)
    let bandages = |zone: &mut Zone, id: EntityId| {
        if setup.kits == 0 {
            return;
        }
        let Some(p) = zone.player(id) else { return };
        let kit = &p.sheet.kit;
        let mut stacks = vec![("kit".to_string(), setup.kits, Some(30))];
        for (g, slot) in p.mover.guns.iter().zip([kit.primary, kit.secondary]) {
            if let Some(ammo) = slot.and_then(|i| kit.abilities[i as usize].ammo_stack()) {
                stacks.push((ammo.to_string(), u32::from(g.reserve), None));
            }
        }
        zone.set_stacks(id, &stacks, &[Some("kit".to_string())]);
    };
    bandages(&mut zone, commander);
    if setup.manner == gm_ai::Manner::Sips {
        // The bystander who drinks has a full stack of kits on its bar's first cell.
        // (items.toml `kit`: five to a stack, each heals 30.)
        zone.set_stacks(
            commander,
            &[("kit".to_string(), 5, Some(30))],
            &[Some("kit".to_string())],
        );
    }
    // The map's doors and chests, as the zone keeps them (gm-server `zone/fixtures.rs`): a
    // chest is ready when its room is cleared (at once where nobody guards it), `E` opens
    // it, and then the door its key is for. The ways are planned with every door open.
    let kinds = pack.fixtures.clone();
    let mut doors = Fixtures::new(gm_bsp::fixtures::placed(setup.fixtures, &kinds), &kinds);
    for i in 0..doors.len() {
        let fight = &doors.placed()[i].encounter;
        let guarded = setup
            .posts
            .iter()
            .any(|p| encounter_base(&p.encounter) == fight);
        if doors.is(i) == Some(FixtureIs::Chest) && !guarded {
            doors.set(i, chest::READY, Motion::NONE, 0);
        }
    }
    let (base, open) = (world, doors.solids_ways());
    let ways = FixtureWorld {
        base,
        solids: &open,
    };
    let world: &dyn CollisionWorld = &ways;
    let (mut pressed, mut won): (Vec<(EntityId, usize)>, Vec<String>) = (Vec::new(), Vec::new());
    // Who pressed first at which door while a mate was elsewhere, and when (the zone's one
    // wait at a door, `zone/fixtures.rs`; a bot presses again when its mate is in the room,
    // or after `DOOR_AGAIN_S`).
    let mut waited: Vec<(EntityId, usize, f32)> = Vec::new();
    let mut director = match setup.land {
        // As a zone on land: its tiles, seeded at the spawn and the posts, the posts' held.
        Some(on) => {
            let ground = move |x: f32, y: f32| on.world.ground_at(x, y).map(|g| g.height);
            let grid = gm_ai::LandGrid::new(on.side, vec![spawn], Box::new(ground))
                .expect("a land's tiles");
            Director::on_land(&mut zone, world, setup.map, grid, &setup.posts, seed)
        }
        None => Director::new(&mut zone, world, setup.map, &[spawn], &setup.posts, seed),
    };
    // On land the commanders walk tiles of their own, as a bot does (`gm-bot`'s
    // `world::land_grid`): the director's are its minds'.
    let own_tiles = setup
        .land
        .map(|on| Tiles::new(on.side).expect("a land's tiles"));
    let own_ground = |x: f32, y: f32| {
        setup
            .land
            .and_then(|on| on.world.ground_at(x, y))
            .map(|g| g.height)
    };
    let own_seeds = [spawn];
    let tiled = own_tiles
        .as_ref()
        .zip(setup.land)
        .map(|(tiles, on)| TiledNav {
            tiles,
            land: Land {
                world: on.world,
                ground: &own_ground,
                places: &own_seeds,
                roads: None,
            },
            edges: EDGE_COST,
        });
    // The measure of the holding rule tries other windows (COMPANIONS.md 11).
    let ms = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u32>().ok());
    if let (Some(gap), Some(sustain)) = (ms("GM_HOLD_GAP_MS"), ms("GM_HOLD_SUSTAIN_MS")) {
        director.hold_ms = (gap, sustain);
    }
    let rooms = rooms_of(setup.map, &pack);
    set_rooms(&mut director, &mut zone, &rooms);
    // (A new character's journey is known to the zone; a preset has none, unless both of
    // two people are to be new to the dungeon.)
    let both_new = setup.ally.is_some_and(|a| a.new);
    if worn.is_some() || both_new {
        director.set_passed(commander, &passed);
    }
    // (No room is shut to one body and nothing is called back, as in the zone of a map
    // with doors: START.md 5, "Doors". A pass counts in its turn alone, as the hub writes
    // it: below.)
    for (i, name) in squad.iter().enumerate() {
        let id = director.add_companion(
            &mut zone,
            world,
            commander,
            CompanionSpec {
                name: format!("{name}-{i}"),
                build: pack.build(name).expect(name).clone(),
                recruit: true,
                hire: None,
            },
        );
        assert!(id.is_some(), "{name} joins the squad");
    }
    let last = setup.posts.last().expect("a post");
    let boss = director.creatures_of(&zone, &last.encounter)[0].0;
    if let Some(h) = setup.boss_health {
        let w = zone.player_mut(boss).unwrap();
        w.sheet.derived.health = h;
        w.health = h;
    }
    let posts: Vec<(String, Vec3)> = setup
        .posts
        .iter()
        .map(|p| (p.encounter.clone(), p.origin))
        .collect();
    let nav: &dyn Nav = match &tiled {
        Some(t) => t,
        None => &director.nav,
    };
    let mut raider = Raider::new(
        seed ^ 0xc0de,
        &sheet,
        setup.yaw,
        objectives(nav, spawn, &posts),
    );
    raider.fights = setup.fights;
    raider.stands = setup.stands;
    raider.manner = setup.manner;
    raider.split = setup.split;
    raider.shrines = setup.shrines.clone();
    raider.silent = setup.silent;
    raider.careless = std::env::var("GM_CARELESS").is_ok();
    // Alone it fights on: there is nobody to hold the fight while it rests.
    raider.stays = squad.is_empty();
    raider.late_ms = setup.late_ms;
    let mut leaders = vec![(commander, raider)];
    if let Some(ally) = setup.ally {
        let (sheet, worn) = match ally.commander.strip_prefix("body:") {
            Some(key) if setup.bound => {
                let (build, worn, _) = bound_starter(&pack, key);
                (Sheet::wearing(build, worn.clone(), &pack, 1), Some(worn))
            }
            Some(key) => {
                let (build, worn) = starter(&pack, key, &passed);
                (Sheet::wearing(build, worn.clone(), &pack, 1), Some(worn))
            }
            None => {
                let build = pack.build(ally.commander).expect(ally.commander);
                (Sheet::new(build.clone(), &pack, 1), None)
            }
        };
        let at = zone.spot_near(world, spawn, Hull::Player);
        let second = zone.add_body(sheet.clone(), at, setup.yaw, Driver::Mind);
        if let Some(worn) = worn {
            zone.set_worn(second, worn);
        }
        bandages(&mut zone, second);
        for (i, name) in ally.squad.iter().enumerate() {
            let spec = CompanionSpec {
                name: format!("ally-{name}-{i}"),
                build: pack.build(name).expect(name).clone(),
                recruit: true,
                hire: None,
            };
            let id = director.add_companion(&mut zone, world, second, spec);
            assert!(id.is_some(), "{name} joins the second squad");
        }
        if ally.party {
            let party = zone.player(commander).unwrap().party;
            director.set_party(&mut zone, second, party);
        }
        let nav: &dyn Nav = match &tiled {
            Some(t) => t,
            None => &director.nav,
        };
        let mut raider = Raider::new(
            seed ^ 0xa11e,
            &sheet,
            setup.yaw,
            objectives(nav, spawn, &posts),
        );
        // Beside somebody who takes part without attacking, the second one fights.
        raider.fights = setup.fights || setup.manner != gm_ai::Manner::Leads;
        raider.stands = setup.stands;
        raider.split = setup.split;
        raider.silent = setup.silent;
        raider.stays = ally.squad.is_empty();
        if ally.new {
            raider.shrines = setup.shrines.clone();
            director.set_passed(second, &passed);
        } else if setup.bound {
            director.set_passed(second, &passed);
        }
        leaders.push((second, raider));
    }
    // What the second one has passed.
    let mut also_passed = passed.clone();
    let mut view = ZoneView::default();
    let mut out = Outcome {
        minds: director.minds(),
        humans: leaders.iter().map(|(id, _)| *id).collect(),
        ..Outcome::default()
    };
    let mut spent = Duration::ZERO;
    let hz = RATE.hz();
    let mut done_at: Option<u32> = None;
    let mut live: Option<Standing> = None;
    let mut in_him = std::collections::HashSet::new();
    for t in 0..max_secs * hz {
        let now = t as f32 / hz as f32;
        let kind = |id: EntityId| match director.kind_of(id) {
            BodyKind::Creature { def } => Some(def),
            _ => None,
        };
        view.refresh(&zone, &kind);
        // What is solid of the fixtures now is in everybody's world this tick.
        let walled = doors.world(base);
        let world: &dyn CollisionWorld = &walled;
        for (leader, raider) in leaders.iter_mut() {
            let leader = *leader;
            raider.errand = gm_ai::raider::errand(&doors, zone.tick);
            let alive = zone.player(leader).is_some_and(|p| p.alive);
            let input = if !alive {
                Input::default()
            } else {
                let mates: Vec<Mate> = director
                    .squad(leader)
                    .iter()
                    .enumerate()
                    .map(|(slot, m)| Mate {
                        id: m.id,
                        slot: slot as u8,
                        role: m.role(),
                        attacking: m.mind.attack_order(),
                    })
                    .collect();
                let nav: &dyn Nav = match &tiled {
                    Some(t) => t,
                    None => &director.nav,
                };
                let s = view.senses(&zone, leader, world, nav).unwrap();
                let (input, request) = raider.think(&s, &mates);
                match request {
                    Some(Request::Order { slots, order }) => {
                        let r = director.order_on(&zone, world, leader, slots, order, &|_| true);
                        if verbose {
                            println!("[{now:6.1}s] order of {leader} {order:?}: {r:?}");
                        }
                        if r.is_ok() {
                            out.orders += 1;
                        }
                    }
                    // What the zone does of a press at a shrine (gm-server zone/shrine.rs).
                    Some(Request::Wash) => {
                        let body = zone.player_mut(leader).expect("the leader");
                        let took = body.mover.statuses.cleanse();
                        let waited = director.washed(&mut zone, leader);
                        if verbose {
                            println!("[{now:6.1}s] {leader} washes: took {took}, waited {waited}");
                        }
                    }
                    Some(Request::Use(fixture)) => pressed.push((leader, fixture)),
                    None => {}
                }
                input
            };
            zone.drive(leader, input);
        }
        let t0 = Instant::now();
        director.pre_step(&mut zone, world);
        spent += t0.elapsed();
        zone.step(world);
        // How its squad minds him (COMPANIONS.md 4.1): in him, or in his picture in a fight.
        let him = zone
            .player(commander)
            .map(|p| (p.alive, p.mover.mv, p.mover.yaw));
        if let Some((true, mv, yaw)) = him {
            let at = mv.origin;
            for m in director.squad(commander).iter() {
                let Some(p) = zone.player(m.id).filter(|p| p.alive) else {
                    continue;
                };
                let off = p.mover.mv.origin - at;
                let (f, r) = gm_core::movement::yaw_vectors(yaw);
                let (ahead, right) = (off.dot(f), off.dot(r));
                let level = off.z.abs() < 48.0;
                let fights = matches!(m.mind.doing(), Doing::Fight(_) | Doing::Heal(_));
                out.courtesy[0] += 1;
                let inside = level && off.truncate().abs().max_element() < 30.0;
                out.courtesy[1] += inside as u32;
                if inside && in_him.insert(m.id) {
                    let to = off.truncate().normalize_or_zero();
                    let (its, his) = (p.mover.mv.velocity.truncate(), mv.velocity.truncate());
                    out.courtesy[if -its.dot(to) > his.dot(to) { 4 } else { 5 }] += 1;
                } else if !level || off.truncate().abs().max_element() > 40.0 {
                    in_him.remove(&m.id);
                }
                out.courtesy[2] += fights as u32;
                let seen = ahead < 0.0 && gm_ai::companion::in_the_way(ahead, right);
                out.courtesy[3] += (fights && level && seen) as u32;
            }
        }
        let events: Vec<ZoneEvent> = zone.events.drain(..).collect();
        for ev in &events {
            match ev {
                ZoneEvent::Hit {
                    attacker,
                    target,
                    amount,
                    kind,
                    ..
                } if attacker != target
                    && !matches!(director.kind_of(*attacker), BodyKind::Creature { .. })
                    && !matches!(director.kind_of(*target), BodyKind::Creature { .. }) =>
                {
                    out.friendly_hits += 1;
                    let by_the_squad = director.squad(commander).iter().any(|m| m.id == *attacker);
                    out.squad_on_commander += (*target == commander && by_the_squad) as u32;
                    if verbose {
                        println!(
                            "[{now:6.1}s] friendly fire: {attacker} hit {target} for {amount} ({kind:?})"
                        );
                    }
                }
                ZoneEvent::Hit {
                    attacker,
                    target,
                    amount,
                    kind,
                    absorbed,
                    ..
                } if verbose && std::env::var("GM_HITS").is_ok() => {
                    let hp = zone.player(*target).map_or(0, |p| p.health);
                    println!(
                        "[{now:6.1}s] {attacker} hit {target} for {amount} ({kind:?}, {absorbed} absorbed), {hp} left"
                    );
                }
                ZoneEvent::ItemUsed { id, .. } if *id == commander => out.kits_used += 1,
                ZoneEvent::Killed { victim, killer, .. } => {
                    let who = director.kind_of(*victim);
                    if !matches!(who, BodyKind::Creature { .. }) {
                        out.party_deaths += 1;
                    }
                    if verbose {
                        println!("[{now:6.1}s] {victim} ({who:?}) killed by {killer}");
                    }
                }
                _ => {}
            }
        }
        let t0 = Instant::now();
        director.post_step(&mut zone, world, &events);
        spent += t0.elapsed();
        if let Some(ledger) = director.ledger(&last.encounter) {
            out.parties = out.parties.max(ledger.parties().len());
            // The commander's standing in the last fight, as it goes (a fight that is
            // lost has no verdict: this is what the ledger said when it ended).
            if t % 16 == 0 {
                live = ledger.standing(commander, 0);
            }
        }
        let mut now_passed = false;
        for ev in director.events.drain(..) {
            match ev {
                DirectorEvent::Encounter { name, state, .. } => {
                    if verbose {
                        println!("[{now:6.1}s] encounter {name}: {state:?}");
                    }
                    match state {
                        EncounterState::Cleared { secs } => {
                            won.push(name.clone());
                            out.cleared.push((name, secs));
                        }
                        EncounterState::Reset => {
                            out.resets += 1;
                            if name == last.encounter {
                                out.lost.extend(live.take());
                            }
                        }
                        EncounterState::Engaged => {}
                    }
                }
                DirectorEvent::Loot { grants, .. } => {
                    for g in grants {
                        out.loot.push((g.human, g.items, g.coin));
                    }
                }
                DirectorEvent::Trial {
                    human,
                    key,
                    verdict,
                    standing,
                    ..
                } => {
                    let why = verdict
                        .as_ref()
                        .err()
                        .map_or(String::new(), |f| f.to_string());
                    if key == "warden_leader" {
                        out.command = standing.command;
                    }
                    if human == commander {
                        out.standings.push((key.clone(), standing));
                        if verdict.is_ok() && both_new && worn.is_none() {
                            passed.push(key.clone());
                            now_passed = true;
                        }
                        // A stage passed opens its cell, as the hub's reading would.
                        // (The books' order: a stage won before the one before it is refused.)
                        let stage = pack.stages.iter().position(|s| s.trial == key);
                        let early = stage.is_some_and(|i| pack.shut_by(i, &passed).is_some());
                        if verdict.is_ok()
                            && !early
                            && let Some(worn) = &worn
                            && !passed.contains(&key)
                        {
                            passed.push(key.clone());
                            now_passed = true;
                            let bits = locked_after(&pack, &passed);
                            if bits != zone.player(commander).map_or(bits, |p| p.worn.locked) {
                                zone.set_worn(
                                    commander,
                                    Worn {
                                        locked: bits,
                                        ..worn.clone()
                                    },
                                );
                            }
                        }
                    }
                    if human != commander && verdict.is_ok() && both_new {
                        also_passed.push(key.clone());
                        now_passed = true;
                    }
                    let absent = verdict.is_err() && !standing.there;
                    let reason = if absent {
                        "not there".into()
                    } else {
                        why.clone()
                    };
                    out.verdicts
                        .push((human, key.clone(), verdict.is_ok(), reason));
                    out.trials.push((key, verdict.is_ok(), why));
                }
                _ => {}
            }
        }
        if now_passed {
            director.set_passed(commander, &passed);
            if both_new {
                director.set_passed(leaders[1].0, &also_passed);
            }
        }
        if verbose && std::env::var("GM_POS").is_ok() && t % (hz / 2) == 0 {
            let line: Vec<String> = director
                .squad(commander)
                .iter()
                .map(|m| {
                    let p = zone.player(m.id).unwrap();
                    format!(
                        "{} ({:.0},{:.0}) hp {} {:?} anim {}",
                        m.role().name(),
                        p.mover.mv.origin.x,
                        p.mover.mv.origin.y,
                        p.health,
                        m.mind.order(),
                        p.anim
                    )
                })
                .collect();
            println!("[{now:6.1}s] {}", line.join(" | "));
        }
        if verbose && t % (hz * 10) == 0 {
            let hp = |id: EntityId| {
                zone.player(id)
                    .map_or(-1, |p| if p.alive { p.health } else { 0 })
            };
            let squad_hp: Vec<String> = director
                .squad(commander)
                .iter()
                .map(|m| format!("{}:{}", m.role().name(), hp(m.id)))
                .collect();
            let at = zone.player(commander).map(|p| p.mover.mv.origin.round());
            println!(
                "[{now:6.1}s] objective {} | boss {} | commander {} at {at:?} | {}",
                leaders[0].1.objective(),
                hp(boss),
                hp(commander),
                squad_hp.join(" ")
            );
        }
        // The fixtures: a room that was won makes its chest ready; a press opens a ready
        // chest, and a door the raid holds the key of, by the kind's own motion.
        for name in won.drain(..) {
            let chest = (0..doors.len()).find(|i| {
                doors.is(*i) == Some(FixtureIs::Chest)
                    && doors.placed()[*i].encounter == encounter_base(&name)
            });
            if let Some(chest) = chest {
                doors.set(chest, chest::READY, Motion::NONE, zone.tick);
            }
        }
        for (by, fixture) in pressed.drain(..) {
            let ready = match doors.is(fixture) {
                Some(FixtureIs::Chest) => doors.state(fixture) == Some(chest::READY),
                Some(FixtureIs::Door) => doors.key_held(fixture, zone.tick),
                None => false,
            };
            // A door waits once for a mate of the presser's party who is alive and not in
            // its room.
            let room = rooms
                .iter()
                .find(|r| r.place == doors.placed()[fixture].room);
            let inside = |id: EntityId| {
                let at = zone.player(id).map(|p| p.mover.mv.origin);
                at.zip(room)
                    .is_none_or(|(at, r)| r.boxes.iter().any(|b| b.contains(at)))
            };
            let party = zone.player(by).map(|p| p.party);
            let away = leaders.iter().any(|(mate, _)| {
                let body = zone.player(*mate).filter(|p| p.alive);
                *mate != by && body.is_some_and(|p| Some(p.party) == party) && !inside(*mate)
            });
            if ready && away && doors.is(fixture) == Some(FixtureIs::Door) {
                let first = waited
                    .iter()
                    .find(|(who, at, _)| (*who, *at) == (by, fixture));
                match first {
                    None => {
                        waited.push((by, fixture, now));
                        continue;
                    }
                    Some((_, _, since)) if now - since < DOOR_AGAIN_S => continue,
                    Some(_) => {}
                }
            }
            let (Some(is), true) = (doors.is(fixture), ready) else {
                continue;
            };
            let into = kinds.get(doors.placed()[fixture].kind);
            let into = into.and_then(|k| k.states.get(is.open() as usize));
            let motion = into.map_or(Motion::NONE, |s| Motion {
                ticks: (s.secs * hz as f32) as u16,
                ease: s.ease,
            });
            doors.set(fixture, is.open(), motion, zone.tick);
            out.opened.push((doors.placed()[fixture].key.clone(), now));
            // The door's scene (docs/SCENES.md): the presser's party, those of it who are
            // alive and in the door's room, and the squads they command, are put before the
            // sill, the people in a row and each one's squad behind him. So the next room's
            // fight begins for all of them together.
            if is == FixtureIs::Door {
                let cast: Vec<EntityId> = leaders
                    .iter()
                    .map(|(id, _)| *id)
                    .filter(|id| {
                        let body = zone.player(*id).filter(|p| p.alive);
                        body.is_some_and(|p| Some(p.party) == party) && inside(*id)
                    })
                    .collect();
                let (door, up) = (&doors.placed()[fixture], Vec3::Z * 24.0);
                for (row, id) in cast.iter().enumerate() {
                    let aside = (row as f32 - (cast.len() as f32 - 1.0) * 0.5) * 48.0;
                    zone.put_at(
                        *id,
                        door.to_map(Vec3::new(-48.0, aside, 0.0)) + up,
                        door.yaw,
                    );
                    let squad: Vec<EntityId> = director.squad(*id).iter().map(|m| m.id).collect();
                    for (behind, mate) in squad.into_iter().enumerate() {
                        let back = -96.0 - 40.0 * behind as f32;
                        let at = door.to_map(Vec3::new(back, aside, 0.0)) + up;
                        let walls = setup.world.trace(Hull::Player, at, at);
                        let lives = zone.player(mate).is_some_and(|p| p.alive);
                        if lives && !walls.start_solid {
                            zone.put_at(mate, at, door.yaw);
                        }
                    }
                }
            }
            if verbose {
                println!("[{now:6.1}s] {} opens", doors.placed()[fixture].key);
            }
        }
        doors.step(zone.tick);
        let boss_lives = zone.player(boss).is_some_and(|p| p.alive);
        for (leader, raider) in &leaders {
            if raider.done() && boss_lives && !out.left_early.iter().any(|(id, _)| id == leader) {
                out.left_early.push((*leader, now));
            }
        }
        out.secs = now;
        out.ticks = t + 1;
        // Done: every objective cleared. Run two seconds more so the loot and the trial
        // verdicts of the last kill are in.
        if leaders[0].1.done() && done_at.is_none() {
            done_at = Some(t);
            out.done = true;
        }
        if done_at.is_some_and(|d| t >= d + 2 * hz) {
            break;
        }
    }
    // The last fight not won when the time ran out: what the ledger says of the
    // commander in it now.
    out.unfinished = director
        .ledger(&last.encounter)
        .and_then(|l| l.standing(commander, 0));

    out.boss_health = zone.player(boss).map_or(0, |p| p.health);
    out.minds_us = spent.as_secs_f64() * 1e6 / out.ticks.max(1) as f64;
    out
}

pub fn report(label: &str, o: &Outcome) {
    println!(
        "{label}: done {} after {:.1} s, cleared {:?}, resets {}, party deaths {}, friendly hits {}, orders {}, under orders {:.1}%, boss health left {}, loot {:?}, trials {:?}, {} minds at {:.1} us/tick",
        o.done,
        o.secs,
        o.cleared,
        o.resets,
        o.party_deaths,
        o.friendly_hits,
        o.orders,
        o.command as f32 / 10.0,
        o.boss_health,
        o.loot,
        o.trials,
        o.minds,
        o.minds_us
    );
}

/// A venomer's thorn in `who`, by the content's own row: one dose of what only a shrine takes off.
pub fn poison(zone: &mut Zone, who: EntityId, by: EntityId) {
    use gm_core::vocab::{Trigger, Verb};
    let pack = content();
    let thorn = pack.abilities.iter().find(|a| a.key == "venom_thorn");
    let venom = thorn.unwrap().ability.steps.iter().find_map(|step| {
        let Verb::Projectile(p) = &step.verb else {
            return None;
        };
        p.on_hit.iter().find_map(|t| match t {
            Trigger::Status(st) => Some(*st),
            _ => None,
        })
    });
    zone.apply_status(who, by, &venom.expect("the thorn's venom"));
}
