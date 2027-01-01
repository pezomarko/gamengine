//! A newcomer on its journey (START.md 5): the bot as somebody who has just made a character.
//! In the town it strikes a dummy, tries the rack, goes to a sparring master nobody fights
//! and beats him; in a dungeon it leads the lent squad through the posts (`raid::Raid`) and
//! then walks to the altar and asks for the rite (come back to the town with the Warden felled,
//! it asks at the altar there). It knows what a client knows, and it keeps
//! what it was told of every stage (`JourneyReport`): `scripts/check-journey.sh` reads that.
//!
//! What the zone refuses at the practice ground is written down and walked past. At the altar
//! it asks for the card, again in a moment when the altar refuses (as somebody would who came
//! from the fight too fast), and binds with the weapon in hand.
//!
//! On a land (docs/WORLD.md 16, "The journey on land") it plays the same steps on the land's
//! places and walks the land's tiles as the zone's minds do; told where to go next
//! (`--travel-to`), it walks to that zone's door, the land's `gm_travel`, and asks there.

use std::collections::HashMap;

use glam::Vec3;
use gm_ai::nav::Nav;
use gm_ai::nav::tiles::{EDGE_COST, TiledNav};
use gm_ai::{Body, Engage, Fighter, KitPlan, LandGrid, NavGrid, Senses, Use};
use gm_bsp::Entity;
use gm_core::build::{Build, ContentPack, opens};
use gm_core::sim::Input;
use gm_core::trace::CollisionWorld;
use gm_core::trial::Round;
use gm_core::vocab::EntityId;
use gm_net::client::{ClientState, RenderEntity};
use gm_net::control::{
    BodyKind, FromClient, FromZone, Lesson, PracticeAsk, PracticeState, RITE, RiteCard, Turned,
    WARDEN, Wash,
};
use gm_net::snapshot::SpawnInfo;
use tracing::info;

use crate::raid::{Raid, flood, frame_of};
use crate::tester::{Tester, word_of};
use crate::world::{World, land_grid};

/// The trial of the Yard, and the encounters its masters are posted as (`yard#2`: the same).
const YARD: &str = "yard";
/// Somebody else this near a master's post is fighting him.
const TAKEN: f32 = 240.0;
/// Where a kit that shoots stands against a master: out of his arm till he has come.
const RANGE: f32 = 190.0;
/// The zone's answer to an ask is waited for this long, then the step is given up.
const ANSWER_S: u32 = 6;
/// A rack that lends nothing is asked this often, a second apart (the zone takes four asks a
/// second and drops the rest unread), and only by a body that stands: the zone's copy of a
/// body still running in can be a step short of the rack's reach.
const RACK_ASKS: u8 = 5;
const STANDS: f32 = 24.0;
/// The bind's answer: the zone itself waits ten seconds for the hub's before it says that it
/// is late (`FromZone::RiteLate`), and then the wait begins again.
const BIND_S: u32 = 15;
/// The altar is asked for its card this often at most, this far apart, when it refuses
/// (a blow dealt or taken within ten seconds is "not during a fight").
const ALTAR_ASKS: u8 = 6;
const AGAIN_S: u32 = 3;
/// The hub's word on a pass is waited for this long after the zone's.
const BOOKS_S: u32 = 8;
/// How near a door's middle it walks before it asks: well inside a `gm_travel`'s reach (96).
const AT_THE_DOOR: f32 = 40.0;
/// On land a goal farther than this is walked along a long way planned once (`LongWay`),
/// toward a point [`AHEAD`] nodes on, which the fighter's own navigator reaches.
const FAR: f32 = 2048.0;
const AHEAD: usize = 10;
/// The most nodes the long way's one search expands: the Yard to the Dungeon's door is a way
/// of about 1,100 nodes found within a second and a quarter, most of it the tiles' builds.
pub const LONG_EXPANSIONS: usize = 2_000_000;
/// Off its long way by this much, it plans it again from where it stands.
const OFF_THE_WAY: f32 = 512.0;

/// A way across a land, planned once for a far goal (docs/WORLD.md 16): its nodes, and the
/// first of them not yet passed.
#[derive(Clone, Debug, Default)]
struct LongWay {
    to: Vec3,
    points: Vec<Vec3>,
    next: usize,
    /// The tick it was planned at (a way that is not found is not sought again for a few
    /// seconds), and the point it last walked toward.
    planned: u32,
    last: Vec3,
    /// How many searches for this goal in a row found no way: each waits twice as long as
    /// the last before the next ([`again_after`]; review RV8, finding 9).
    misses: u32,
}

/// The seconds a goal whose last `misses` searches found no way waits before it is sought
/// again: [`AGAIN_S`], doubled at each miss, at most 32 times as long. (A way that cannot be
/// found was searched in full, two million nodes, every three seconds, in which the bot sent
/// no frame.)
fn again_after(misses: u32) -> u32 {
    AGAIN_S << misses.min(5)
}

/// Toward what point on the way to the far `goal` a newcomer on land walks from `at`: along
/// its long way, planned when the goal is new and again when it has strayed from it (no more
/// than every [`AGAIN_S`] seconds).
fn walk_long(
    long: &mut Option<LongWay>,
    nav: &TiledNav,
    at: Vec3,
    goal: Vec3,
    tick: u32,
    hz: u32,
) -> Vec3 {
    if let Some(l) = long.as_mut().filter(|l| (l.to - goal).length() < 64.0) {
        if let Some(p) = l.toward(at) {
            l.last = p;
            return p;
        }
        if tick.saturating_sub(l.planned) < again_after(l.misses) * hz {
            return l.last;
        }
    }
    let missed = long
        .as_ref()
        .filter(|l| (l.to - goal).length() < 64.0 && l.points.is_empty())
        .map_or(0, |l| l.misses + 1);
    let started = std::time::Instant::now();
    let (found, expanded) = nav.path_between_counted(at, goal, LONG_EXPANSIONS);
    let ms = started.elapsed().as_secs_f64() * 1000.0;
    let points = match found {
        gm_ai::nav::Search::Way(points) => points,
        other => {
            info!(?at, ?goal, expanded, ms, "no long way: {other:?}");
            Vec::new()
        }
    };
    if !points.is_empty() {
        info!(
            from = format_args!("{:.0},{:.0},{:.0}", at.x, at.y, at.z),
            to = format_args!("{:.0},{:.0},{:.0}", goal.x, goal.y, goal.z),
            nodes = points.len(),
            expanded,
            ms = format_args!("{ms:.0}"),
            "a long way"
        );
    }
    let misses = if points.is_empty() { missed } else { 0 };
    let mut way = LongWay {
        to: goal,
        points,
        next: 0,
        planned: tick,
        last: goal,
        misses,
    };
    way.last = way.toward(at).unwrap_or(goal);
    let p = way.last;
    *long = Some(way);
    p
}

impl LongWay {
    /// The point it walks toward from `at`: [`AHEAD`] nodes past the nearest of the next
    /// sixty-four; `None` when it is off the way.
    fn toward(&mut self, at: Vec3) -> Option<Vec3> {
        let last = self.points.len().checked_sub(1)?;
        let far = |p: &Vec3| (*p - at).truncate().length();
        let (k, d) = (self.next..=last.min(self.next + 64))
            .map(|k| (k, far(&self.points[k])))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        if d > OFF_THE_WAY {
            return None;
        }
        self.next = k;
        Some(self.points[(k + AHEAD).min(last)])
    }
}

/// One stage of the journey, as the zone told it.
#[derive(Clone, Debug, Default)]
pub struct StageLine {
    pub stage: String,
    pub passed: bool,
    /// Seconds of the fight, and when it was told (seconds in this zone).
    pub secs: u32,
    pub at: f32,
    /// Verdicts heard: the last of them is the pass, if there was one.
    pub tries: u32,
    /// Its own part per mille and the last blow, where the zone tells them.
    pub own: Option<u16>,
    pub last_blow: Option<bool>,
    /// Whether the pass asked for the wash, and had it (`control::Wash`).
    pub wash: Option<Wash>,
    /// The cells the next reading had open that the last had locked (bits of `opens`).
    pub opened: u8,
    /// What the zone said it opened: the cell and the ability in it.
    pub unlocked: Vec<String>,
    /// Silver, kits, and whether the shot was filled.
    pub paid: Option<(u32, u8, bool)>,
    /// The hub has the pass (the journey's reading names it).
    pub booked: bool,
    /// Why it did not pass, the last time it did not.
    pub why: String,
}

/// An ask that is answered in words until its package is built.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Asked {
    #[default]
    No,
    Refused(String),
    Done,
}

/// What a newcomer's time in one zone came to.
#[derive(Clone, Debug, Default)]
pub struct JourneyReport {
    pub map: String,
    /// Where it first stood, and how far that is from the nearest first spawn of the map.
    pub arrived: Vec3,
    pub from_first: Option<f32>,
    /// Seconds from the join to its first blow on a creature.
    pub blow_s: Option<f32>,
    pub stages: Vec<StageLine>,
    /// What the Yard's teacher asked for, in order, how its blow was turned, and whether he
    /// yielded (START.md 5); and the blows creatures landed on it in the town before anybody
    /// had taken it for a pupil: nobody in the Yard strikes first.
    pub rounds: Vec<&'static str>,
    pub turned: Option<Turned>,
    pub yielded: bool,
    pub struck_first: u32,
    pub practice: Asked,
    /// The weapon the rack lent, and the cells still locked with it in hand.
    pub lent: String,
    pub locked_there: Option<u8>,
    pub rite: Asked,
    /// The altar's card, and the form the bind woke.
    pub card: Option<RiteCard>,
    pub form: Option<String>,
    pub bound: bool,
    /// Whether it was bound in the reading that first had the Warden's trial, and whether it
    /// was ever told it is bound without having asked an altar for it: nothing but the
    /// player's own act binds (START.md 3.2).
    pub warden_bound: Option<bool>,
    pub bound_unasked: bool,
    /// The build it came with and the one it left with (`tester::word_of`), and what one that
    /// tries things out changed of it, or why it could not.
    pub came_as: String,
    pub left_as: String,
    pub changed: Vec<String>,
    pub not_changed: String,
    /// The stages whose creatures were called back for itself (START.md 5, "In order").
    pub called_back: Vec<String>,
    pub passed: Vec<String>,
    pub deaths: u32,
    /// The dungeon's clock (START.md 5, "Doors"): the seconds left as it was first told, and
    /// how many of them were left when the rite was done.
    pub clock: Option<u32>,
    pub bound_left: Option<u32>,
    /// Everything this map had for it is done, and what it was at when it ended.
    pub done: bool,
    pub doing: &'static str,
}

/// The names of `bits` of `opens`, or `-`.
fn cells(bits: u8) -> String {
    let named = [
        (opens::SECOND, "second"),
        (opens::SPELL, "spell"),
        (opens::SIGNATURE, "signature"),
        (opens::ARENA, "arena"),
    ];
    list(
        named
            .iter()
            .filter(|(b, _)| bits & b != 0)
            .map(|(_, n)| n.to_string()),
    )
}

fn list(items: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = items.collect();
    if all.is_empty() {
        "-".into()
    } else {
        all.join(",")
    }
}

/// A sentence as one word of a report line.
fn word(s: &str) -> String {
    if s.is_empty() {
        "-".into()
    } else {
        s.replace(char::is_whitespace, "_")
    }
}

fn or_dash<T: std::fmt::Display>(v: Option<T>) -> String {
    v.map_or_else(|| "-".into(), |v| v.to_string())
}

impl Asked {
    fn line(&self) -> String {
        match self {
            Asked::No => "no".into(),
            Asked::Refused(why) => format!("refused:{}", word(why)),
            Asked::Done => "done".into(),
        }
    }
}

impl JourneyReport {
    /// The report in lines of `key=value`, for `scripts/check-journey.sh`.
    pub fn lines(&self, name: &str) -> Vec<String> {
        let who = word(name);
        let mut out = vec![format!(
            "journey {who}: map={} done={} doing={} from_first={} blow_s={} deaths={} practice={} lent={} locked_there={} rite={} ready={} form={} bound={} passed=[{}]",
            self.map,
            self.done,
            self.doing,
            or_dash(self.from_first.map(|d| d.round())),
            or_dash(self.blow_s.map(|s| format!("{s:.1}"))),
            self.deaths,
            self.practice.line(),
            word(&self.lent),
            self.locked_there.map_or_else(|| "?".into(), cells),
            self.rite.line(),
            or_dash(self.card.as_ref().map(|c| c.ready)),
            or_dash(self.form.as_ref()),
            self.bound,
            self.passed.join(","),
        )];
        out.push(format!(
            "build {who}: came_as={} left_as={} changed={} not_changed={} warden_bound={} bound_unasked={} called_back=[{}]",
            word(&self.came_as),
            word(&self.left_as),
            list(self.changed.iter().cloned()),
            word(&self.not_changed),
            or_dash(self.warden_bound),
            self.bound_unasked,
            self.called_back.join(","),
        ));
        out.push(format!(
            "clock {who}: closes_in={} bound_left={}",
            or_dash(self.clock),
            or_dash(self.bound_left),
        ));
        out.push(format!(
            "lesson {who}: rounds={} turned={} yielded={} struck_first={}",
            list(self.rounds.iter().map(|r| r.to_string())),
            or_dash(self.turned.map(|t| format!("{t:?}").to_lowercase())),
            self.yielded,
            self.struck_first,
        ));
        out.extend(self.stages.iter().map(|s| {
            format!(
                "stage {who} {}: passed={} secs={} at={:.0} tries={} own={} last_blow={} wash={} opened={} unlocked={} coin={} kits={} shot={} booked={} why={}",
                s.stage,
                s.passed,
                s.secs,
                s.at,
                s.tries,
                or_dash(s.own),
                or_dash(s.last_blow),
                or_dash(s.wash.map(|w| format!("{w:?}").to_lowercase())),
                cells(s.opened),
                list(s.unlocked.iter().map(|u| word(u))),
                or_dash(s.paid.map(|p| p.0)),
                or_dash(s.paid.map(|p| p.1)),
                or_dash(s.paid.map(|p| p.2)),
                s.booked,
                word(&s.why),
            )
        }));
        out
    }
}

/// What it is at. `since`: the tick the step (or its last ask) began.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Strike a dummy.
    Blow,
    /// Walk to the rack; then ask for the open kit, for its weapon, and out again.
    Rack,
    Begin(u32),
    Take(u32),
    /// The weapon is lent, and it changes its build with it in hand (`tester`).
    Change,
    /// The weapon is lent: a second for the kit to come, then the end is asked for.
    Lent(u32),
    End(u32),
    Master,
    /// The zone said passed: the hub's word is still out.
    Books(u32),
    /// The dungeon's posts, with the squad.
    Raid,
    Altar,
    Card(u32),
    /// The altar refused the card (a blow too lately, another ask in the way): it
    /// asks again in a moment, as a person presses the key again.
    Again(u32),
    Bind(u32),
    /// On land: the walk to the door of where it was told to go next.
    Door,
    Done,
}

impl Step {
    fn name(self) -> &'static str {
        match self {
            Step::Door => "door",
            Step::Blow => "first_blow",
            Step::Rack | Step::Begin(_) | Step::Take(_) | Step::Lent(_) | Step::End(_) => "rack",
            Step::Change => "change",
            Step::Master => "master",
            Step::Books(_) => "books",
            Step::Raid => "raid",
            Step::Altar | Step::Card(_) | Step::Again(_) | Step::Bind(_) => "altar",
            Step::Done => "done",
        }
    }
}

/// The grid a newcomer walks: a map's, flooded whole, or a land's tiles, built as a way asks.
enum Ways {
    Grid(NavGrid),
    Land(Box<LandGrid>),
}

pub struct Newcomer {
    step: Step,
    nav: Option<Ways>,
    /// On land: the door of the zone it was told to go to next (a `gm_travel`'s middle), which
    /// it walks to when this land has nothing left for it.
    pub door: Option<Vec3>,
    /// On land: the long way to a far goal, and when it last said how far along it is.
    long: Option<LongWay>,
    said_at: u32,
    fighter: Option<Fighter>,
    /// The kit the fighter's plan was made of, by its abilities.
    kit: Vec<u16>,
    seed: u64,
    raid: Option<Raid>,
    /// It does not leave a dungeon whose clock runs (`Behaviour::Home`): it is taken home.
    pub stays: bool,
    /// The tick at which the dungeon closes.
    closes: Option<u32>,
    /// It tries things out at the rack ("test, then commit").
    pub tester: Option<Tester>,
    kinds: HashMap<EntityId, BodyKind>,
    dummies: Vec<Vec3>,
    masters: Vec<Vec3>,
    first_spawns: Vec<Vec3>,
    rack: Option<Vec3>,
    altar: Option<Vec3>,
    /// How often it has asked the altar for the card.
    asked: u8,
    /// How often the rack had nothing for it.
    empty: u8,
    /// Not before this tick is the rack asked again.
    rack_at: u32,
    /// The master's post it is on its way to or fighting at.
    post: Option<Vec3>,
    /// The master who teaches it, and what his round asks for (START.md 5).
    teacher: Option<(EntityId, Round)>,
    /// Whom it last exchanged a blow with, and when.
    fighting: Option<(EntityId, u32)>,
    /// The cells its kit has locked, as last told.
    locked: u8,
    /// `(trial, stage)` of the pack.
    stages: Vec<(String, String)>,
    /// Its answers for the zone, sent with the next frame.
    say: Vec<FromClient>,
    tick: u32,
    hz: u32,
    arrived: bool,
    /// It has been told once where it stands: what changes after that happened here.
    told: bool,
    pub report: JourneyReport,
}

impl Newcomer {
    /// A newcomer on a map, or on a land (`World::Land`): the same steps on its places.
    pub fn new(
        world: &World,
        map: &str,
        pack: &ContentPack,
        locked: u8,
        seed: u64,
        hz: u32,
    ) -> Newcomer {
        let bsp = world.map();
        let places: &[Entity] = match world {
            World::Map(bsp) => &bsp.entities,
            World::Land(land) => land.world.places(),
        };
        let posts = gm_bsp::creature_posts_in(places);
        let of = |name: &str| -> Vec<Vec3> {
            posts
                .iter()
                .filter(|p| p.encounter.split('#').next() == Some(name))
                .map(|p| p.origin)
                .collect()
        };
        let goals = gm_bsp::areas::goals_in(places);
        let goal = |key: &str| goals.iter().find(|g| g.key == key).map(|g| g.origin);
        let masters: Vec<Vec3> = posts
            .iter()
            .filter(|p| {
                let named = gm_ai::post_name(pack, map, &p.creature, &p.encounter);
                gm_ai::encounter_base(&named) == YARD
            })
            .map(|p| p.origin)
            .collect();
        // (A dungeon's raid is a map's: a land with no master has nothing for a newcomer but
        // its door and its altar.)
        let raids = masters.is_empty() && bsp.is_some();
        let walks = !raids || goal(RITE).is_some() || world.land().is_some();
        let nav = match world {
            World::Map(bsp) => walks.then(|| Ways::Grid(flood(bsp, &pack.fixtures))),
            World::Land(land) => Some(Ways::Land(Box::new(land_grid(land)))),
        };
        Newcomer {
            step: if raids { Step::Raid } else { Step::Blow },
            nav,
            door: None,
            long: None,
            said_at: 0,
            fighter: None,
            kit: Vec::new(),
            seed,
            // (As a newcomer plays: he has no key to order his squad with.)
            raid: bsp.filter(|_| raids).map(|bsp| {
                let mut raid = Raid::new(bsp, &pack.fixtures, seed);
                raid.silent = true;
                raid
            }),
            stays: false,
            closes: None,
            tester: None,
            kinds: HashMap::new(),
            dummies: of("dummy"),
            masters,
            first_spawns: places
                .iter()
                .filter(|e| e.classname() == "gm_spawn" && e.f32("first").unwrap_or(0.0) != 0.0)
                .filter_map(|e| e.origin())
                .collect(),
            // (On land the rack itself, the `gm_rack` nearest its goal: the valley's goal stands
            // 144 units off its rack, beyond the 120 a rack reaches; the Town's stands 64 off.)
            rack: match world {
                World::Map(_) => goal("rack"),
                World::Land(_) => goal("rack").map(|g| {
                    nearest(&gm_bsp::points_in(places, "gm_rack"), g)
                        .filter(|r| (*r - g).truncate().length() < 512.0)
                        .unwrap_or(g)
                }),
            },
            altar: goal(RITE),
            asked: 0,
            empty: 0,
            rack_at: 0,
            post: None,
            teacher: None,
            fighting: None,
            locked,
            stages: pack
                .stages
                .iter()
                .map(|s| (s.trial.clone(), s.key.clone()))
                .collect(),
            say: Vec::new(),
            tick: 0,
            hz: hz.max(1),
            arrived: false,
            told: false,
            report: JourneyReport {
                map: map.into(),
                ..JourneyReport::default()
            },
        }
    }

    /// The Yard and nothing else (`Behaviour::Yard`): it walks past the rack.
    pub fn pass_the_rack(&mut self) {
        self.rack = None;
    }

    /// On land, the door it walks to when the land has nothing left for it: the `gm_travel`
    /// into `zone` (docs/WORLD.md 16). On a map it asks to travel from where it stands, as
    /// before.
    pub fn walk_to_door(&mut self, world: &World, zone: &str) {
        let Some(land) = world.land() else {
            return;
        };
        self.door = gm_bsp::marks::travels_in(land.world.places())
            .into_iter()
            .find(|t| t.to == zone)
            .map(|t| t.origin);
    }

    /// What follows when this place has nothing more for it: its door, if it walks to one.
    fn onward(&self) -> Step {
        if self.door.is_some() {
            Step::Door
        } else {
            Step::Done
        }
    }

    /// Everything this map had for it is behind it.
    pub fn done(&self) -> bool {
        self.step == Step::Done
    }

    /// It has nothing left to do here, and goes by itself.
    pub fn leaves(&self) -> bool {
        self.done() && !(self.stays && self.closes.is_some())
    }

    /// `FromZone::Closing`.
    fn on_closing(&mut self, left: Option<u32>) {
        self.closes = left.map(|ms| self.tick + ms / 1000 * self.hz);
        if let Some(ms) = left {
            self.report.clock.get_or_insert(ms.div_ceil(1000));
        }
    }

    /// The report as it stands.
    pub fn finish(mut self) -> JourneyReport {
        self.report.done = self.done();
        self.report.doing = self.step.name();
        self.report
    }

    fn secs(&self) -> f32 {
        self.tick as f32 / self.hz as f32
    }

    fn waited(&self, since: u32, secs: u32) -> bool {
        self.tick.saturating_sub(since) >= secs * self.hz
    }

    fn line(&mut self, stage: &str) -> &mut StageLine {
        let i = match self.report.stages.iter().position(|s| s.stage == stage) {
            Some(i) => i,
            None => {
                self.report.stages.push(StageLine {
                    stage: stage.into(),
                    ..StageLine::default()
                });
                self.report.stages.len() - 1
            }
        };
        &mut self.report.stages[i]
    }

    fn stage_of(&self, trial: &str) -> Option<String> {
        self.stages
            .iter()
            .find(|(t, _)| t == trial)
            .map(|(_, s)| s.clone())
    }

    fn booked(&self, trial: &str) -> bool {
        self.report.passed.iter().any(|t| t == trial)
    }

    /// Every control message of the zone, before the bot's own books have it. `me`: the
    /// own body.
    pub fn hear(&mut self, msg: &FromZone, me: EntityId, pack: &ContentPack) {
        match msg {
            FromZone::Roster(players) => {
                self.kinds = players.iter().map(|p| (p.id, p.kind)).collect();
                self.tell_raid();
            }
            FromZone::PlayerInfo { id, kind, .. } => {
                self.kinds.insert(*id, *kind);
                self.tell_raid();
            }
            FromZone::PlayerLeft(id) => {
                self.kinds.remove(id);
                self.tell_raid();
            }
            FromZone::Squad(entries) => {
                if let Some(raid) = self.raid.as_mut() {
                    raid.squad.clone_from(entries);
                }
            }
            FromZone::Killed { victim, .. } if *victim == me => self.report.deaths += 1,
            FromZone::Hit {
                attacker, target, ..
            } => self.on_hit(*attacker, *target, me),
            FromZone::Trial {
                key,
                passed,
                detail,
                secs,
                ..
            } => self.on_verdict(key, *passed, detail, *secs),
            FromZone::TrialResult(r) => {
                if let Some(stage) = self.stage_of(&r.key) {
                    let line = self.line(&stage);
                    // A stage passed before keeps what its pass was.
                    if r.first || !r.passed || line.own.is_none() {
                        line.own = Some(r.own_part);
                        line.last_blow = Some(r.last_blow);
                        line.wash = Some(r.wash);
                        line.paid = Some((r.reward.coin, r.reward.kits, r.reward.ammo));
                    }
                }
            }
            FromZone::Unlocked {
                stage,
                cell,
                ability,
            } => {
                let what = ability
                    .and_then(|a| pack.abilities.get(a as usize))
                    .map_or("nothing", |a| a.key.as_str());
                let said = format!("{}:{what}", cells(*cell));
                self.line(stage).unlocked.push(said);
            }
            FromZone::Journey(journey) => self.on_journey(&journey.passed, journey.bound),
            FromZone::Worn(worn) => self.on_locked(worn.locked),
            FromZone::RespecResult(answer) => {
                if let Some(tester) = self.tester.as_mut() {
                    tester.hear(answer);
                }
            }
            FromZone::Closing(left) => self.on_closing(*left),
            FromZone::Returning(Some(back)) if back.who.is_empty() => {
                if !self.report.called_back.contains(&back.stage) {
                    self.report.called_back.push(back.stage.clone());
                }
            }
            FromZone::Teaches { by, lesson } => self.on_lesson(*by, *lesson),
            FromZone::Practice(answer) => self.on_practice(answer),
            FromZone::Rite(answer) => self.on_card(answer),
            FromZone::RiteLate if matches!(self.step, Step::Bind(_)) => {
                self.step = Step::Bind(self.tick);
            }
            FromZone::Bound { form } => {
                self.report.form = form
                    .and_then(|f| pack.abilities.get(f as usize))
                    .map(|a| a.key.clone());
                self.report.rite = Asked::Done;
                let left = |at: u32| at.saturating_sub(self.tick) / self.hz;
                self.report.bound_left = self.closes.map(left);
                self.step = Step::Books(self.tick);
            }
            _ => {}
        }
    }

    /// The raid it leads in a dungeon.
    pub fn raid_mut(&mut self) -> Option<&mut Raid> {
        self.raid.as_mut()
    }

    fn tell_raid(&mut self) {
        if let Some(raid) = self.raid.as_mut() {
            raid.kinds.clone_from(&self.kinds);
        }
    }

    fn is_creature(&self, id: EntityId) -> bool {
        matches!(self.kinds.get(&id), Some(BodyKind::Creature { .. }))
    }

    fn on_hit(&mut self, attacker: EntityId, target: EntityId, me: EntityId) {
        let other = if attacker == me { target } else { attacker };
        if attacker == target || (attacker != me && target != me) || !self.is_creature(other) {
            return;
        }
        if target == me && self.raid.is_none() && self.report.rounds.is_empty() {
            self.report.struck_first += 1;
        }
        self.fighting = Some((other, self.tick));
        if attacker == me && self.report.blow_s.is_none() {
            self.report.blow_s = Some(self.secs());
            if self.step == Step::Blow {
                // (A blow on a dummy claims no master.)
                self.fighting = None;
                self.step = if self.rack.is_some() {
                    Step::Rack
                } else {
                    Step::Master
                };
            }
        }
    }

    fn on_verdict(&mut self, trial: &str, passed: bool, detail: &str, secs: u32) {
        let Some(stage) = self.stage_of(trial) else {
            return;
        };
        let (at, booked) = (self.secs(), self.booked(trial));
        let line = self.line(&stage);
        // The first pass is what is kept (the books may have been faster than the verdict).
        if line.passed && line.tries > 0 {
            return;
        }
        line.booked |= booked;
        line.tries += 1;
        (line.passed, line.secs, line.at) = (passed, secs, at);
        if !passed {
            line.why = detail.into();
        } else if trial == YARD && self.step == Step::Master {
            self.step = Step::Books(self.tick);
        }
    }

    /// What a master said: whose pupil it is, and what he wants now.
    fn on_lesson(&mut self, by: EntityId, lesson: Lesson) {
        self.report.yielded |= lesson == Lesson::Yields;
        let (asks, name) = match lesson {
            Lesson::Early | Lesson::Late => {
                if let Some(fighter) = self.fighter.as_mut() {
                    fighter.minds(lesson == Lesson::Late);
                }
                return;
            }
            Lesson::Strike { .. } => (Round::Strike, "strike"),
            Lesson::Turn => (Round::Turn, "turn"),
            Lesson::Skill { after } => {
                self.report.turned = Some(after);
                (Round::Skill, "skill")
            }
            Lesson::Yields | Lesson::BreaksOff => {
                self.teacher = None;
                return;
            }
            _ => return,
        };
        self.report.rounds.push(name);
        self.teacher = Some((by, asks));
    }

    /// One that comes back to the town goes on where it stands: past the Yard there is
    /// nothing left here but, with the Warden felled, the altar under the bell.
    fn pick_up(&mut self) {
        if self.raid.is_some() || !self.booked(YARD) {
            return;
        }
        if self.tester.is_some() {
            self.step = Step::Change;
            return;
        }
        let asks = self.booked(WARDEN) && !self.report.bound && self.altar.is_some();
        self.step = if asks { Step::Altar } else { self.onward() };
    }

    fn on_journey(&mut self, passed: &[String], bound: bool) {
        let before = std::mem::replace(&mut self.report.passed, passed.to_vec());
        self.report.bound = bound;
        if self.told {
            let news = passed.iter().any(|t| t == WARDEN) && !before.iter().any(|t| t == WARDEN);
            if news {
                self.report.warden_bound = Some(bound);
            }
            // (`Bound` is told before the reading that says it.)
            self.report.bound_unasked |= bound && self.report.rite != Asked::Done;
        }
        if !std::mem::replace(&mut self.told, true) {
            self.pick_up();
            return;
        }
        for trial in passed.iter().filter(|t| !before.contains(t)) {
            if let Some(stage) = self.stage_of(trial) {
                let at = self.secs();
                let line = self.line(&stage);
                line.booked = true;
                // An act has no verdict: the books are its pass.
                if !line.passed {
                    (line.passed, line.at) = (true, at);
                }
            }
        }
    }

    /// The kit's locks as the zone last read them: what fell since is what the last stage
    /// booked opened. (In the practice ground every lock is off, and nothing was earned.)
    fn on_locked(&mut self, locked: u8) {
        if matches!(
            self.step,
            Step::Begin(_) | Step::Take(_) | Step::Change | Step::Lent(_)
        ) {
            self.report.locked_there = Some(locked);
            return;
        }
        if matches!(self.step, Step::End(_)) {
            return;
        }
        let opened = self.locked & !locked;
        self.locked = locked;
        if opened != 0
            && let Some(line) = self.report.stages.iter_mut().rfind(|s| s.booked)
        {
            line.opened |= opened;
        }
    }

    fn on_practice(&mut self, answer: &Result<Option<PracticeState>, String>) {
        match (self.step, answer) {
            (
                Step::Begin(_) | Step::Take(_) | Step::Change | Step::Lent(_) | Step::End(_),
                Err(why),
            ) => {
                self.report.practice = Asked::Refused(why.clone());
                self.step = Step::Master;
            }
            (Step::Begin(_), Ok(Some(state))) => match state.rack.first() {
                Some(weapon) => {
                    self.say.push(FromClient::Practice(PracticeAsk::Take {
                        weapon: weapon.clone(),
                        off: String::new(),
                    }));
                    self.step = Step::Take(self.tick);
                }
                // The zone has it a step short of the rack still, where nothing is lent. It
                // practises already, and a fight fought so proves nothing: ended, and asked again.
                None => {
                    self.say.push(FromClient::Practice(PracticeAsk::End));
                    self.empty += 1;
                    self.rack_at = self.tick + self.hz;
                    self.step = if self.empty < RACK_ASKS {
                        Step::Rack
                    } else {
                        self.report.practice = Asked::Refused("the rack lends nothing".into());
                        Step::Master
                    };
                }
            },
            (Step::Take(_), Ok(Some(state))) if !state.weapon.is_empty() => {
                self.report.lent.clone_from(&state.weapon);
                self.step = match self.tester {
                    Some(_) => Step::Change,
                    None => Step::Lent(self.tick),
                };
            }
            (Step::End(_), Ok(None)) => {
                self.report.practice = Asked::Done;
                self.step = Step::Master;
            }
            _ => {}
        }
    }

    fn on_card(&mut self, answer: &Result<RiteCard, String>) {
        match answer {
            Err(why) => {
                self.report.rite = Asked::Refused(why.clone());
                // A card that is refused is asked for again, a few times (the fight
                // with the Warden is ten seconds behind it at most); a bind that is
                // refused is written down.
                self.step = match self.step {
                    Step::Card(_) if self.asked < ALTAR_ASKS => Step::Again(self.tick),
                    Step::Card(_) | Step::Bind(_) => Step::Done,
                    other => other,
                };
            }
            Ok(card) => {
                self.report.card = Some(card.clone());
                if !matches!(self.step, Step::Card(_)) {
                    return;
                }
                if card.bound || !card.ready {
                    self.report.rite = Asked::Refused("the card is not ready".into());
                    self.step = Step::Done;
                    return;
                }
                // The weapon in hand, as the card offers it first; else any that takes a form.
                let form = card.forms.iter().find(|f| f.in_hand);
                let item = form.or(card.forms.first()).map(|f| f.item);
                self.say.push(FromClient::Bind { item });
                self.step = Step::Bind(self.tick);
            }
        }
    }

    /// One frame: the input, and what it has to say to the zone.
    pub fn think(
        &mut self,
        client: &ClientState,
        others: &[RenderEntity],
        world: &World,
        pack: &ContentPack,
        team: u8,
    ) -> (Input, Vec<FromClient>) {
        self.tick += 1;
        let still = Input {
            yaw: client.mover.yaw,
            pitch: client.mover.pitch,
            ..Input::default()
        };
        if !client.own_alive || client.newest_tick == 0 {
            return (still, std::mem::take(&mut self.say));
        }
        if !self.arrived {
            self.arrived = true;
            let at = client.mover.mv.origin;
            self.report.arrived = at;
            self.report.from_first = self
                .first_spawns
                .iter()
                .map(|s| (*s - at).truncate().length())
                .min_by(f32::total_cmp);
        }
        self.testing(&client.sheet.build, pack);
        self.waiting();
        if self.step == Step::Raid
            && let (Some(raid), Some(map)) = (self.raid.as_mut(), world.map())
        {
            let (input, order) = raid.think(client, others, map, pack, team);
            if raid.done() {
                self.step = Step::Books(self.tick);
            }
            self.say.extend(order);
            return (input, std::mem::take(&mut self.say));
        }
        let input = self.act(client, others, world.collision(), pack, team);
        (input.unwrap_or(still), std::mem::take(&mut self.say))
    }

    /// The build it wears, as the report has it, and the changes of one who tries things out.
    fn testing(&mut self, wears: &Build, pack: &ContentPack) {
        if self.tick.is_multiple_of(self.hz / 4) {
            self.report.left_as = word_of(wears);
        }
        let (Step::Change, Some(tester)) = (self.step, self.tester.as_mut()) else {
            return;
        };
        self.say
            .extend(tester.think(self.tick, self.hz, wears, pack));
        if tester.done() {
            self.report.changed = tester.changed().iter().map(|c| c.to_string()).collect();
            self.report.not_changed = tester.failed.clone().unwrap_or_default();
            // (One that came back past the Yard tried it where it stood, with no rack.)
            self.step = if self.report.lent.is_empty() {
                Step::Done
            } else {
                Step::Lent(self.tick)
            };
        }
    }

    /// The steps that wait for an answer or for the hub.
    fn waiting(&mut self) {
        let nobody = || Asked::Refused("no answer".into());
        match self.step {
            Step::Begin(since) | Step::Take(since) | Step::End(since)
                if self.waited(since, ANSWER_S) =>
            {
                self.report.practice = nobody();
                self.step = Step::Master;
            }
            Step::Lent(since) if self.waited(since, 1) => {
                self.say.push(FromClient::Practice(PracticeAsk::End));
                self.step = Step::End(self.tick);
            }
            Step::Card(since) if self.waited(since, ANSWER_S) => {
                self.report.rite = nobody();
                self.step = Step::Done;
            }
            Step::Bind(since) if self.waited(since, BIND_S) => {
                self.report.rite = nobody();
                self.step = Step::Done;
            }
            Step::Again(since) if self.waited(since, AGAIN_S) => self.step = Step::Altar,
            Step::Books(since) => {
                let told = self.report.stages.iter().all(|s| s.booked || !s.passed);
                // (Two seconds at least: a kill's loot and the kit the pass opened are
                // still on their way.)
                if (told && self.waited(since, 2)) || self.waited(since, BOOKS_S) {
                    let asks = self.report.rite == Asked::No
                        && self.raid.is_some()
                        && self.altar.is_some()
                        && (self.booked(WARDEN) || self.report.bound);
                    self.step = if asks { Step::Altar } else { self.onward() };
                }
            }
            _ => {}
        }
    }

    /// The steps that walk and fight.
    fn act(
        &mut self,
        client: &ClientState,
        others: &[RenderEntity],
        world: &dyn CollisionWorld,
        pack: &ContentPack,
        team: u8,
    ) -> Option<Input> {
        let me = client.my_id;
        let bodies = self.bodies(others);
        let at = client.mover.mv.origin;
        let goal = match self.step {
            Step::Blow => nearest(&self.dummies, at),
            Step::Master => self.free_master(&bodies, at, me),
            Step::Rack => self.rack,
            Step::Altar => self.altar,
            Step::Door => self.door,
            _ => None,
        }?;
        // Whoever stands at the post: the dummy or the master.
        let target = matches!(self.step, Step::Blow | Step::Master)
            .then(|| {
                let of_post = |b: &&Body| {
                    b.alive && b.creature.is_some() && self.home_of(b, pack) == Some(goal)
                };
                // (The master who teaches it is him wherever he has followed it to.)
                let own = self.teacher.filter(|_| self.step == Step::Master);
                let him = bodies.iter().find(|b| Some(b.id) == own.map(|(by, _)| by));
                him.or_else(|| {
                    bodies.iter().filter(of_post).min_by(|a, b| {
                        let far = |x: &Body| (x.pos - goal).length();
                        far(a).total_cmp(&far(b))
                    })
                })
            })
            .flatten();
        // (A land's tiles are walked at the land's cost of an edge, as its minds walk them.)
        let ways = self.nav.as_ref()?;
        let tiled = match ways {
            Ways::Land(land) => Some(TiledNav {
                tiles: land.tiles(),
                land: land.land(world),
                edges: EDGE_COST,
            }),
            Ways::Grid(_) => None,
        };
        let nav: &dyn Nav = match (ways, &tiled) {
            (Ways::Grid(grid), _) => grid,
            (_, Some(tiled)) => tiled,
            (Ways::Land(_), None) => return None,
        };
        // On land a far goal is walked along a way planned once, toward a point a few nodes
        // on (the fighter's navigator would plan the whole way again whenever it stood still).
        let toward = match &tiled {
            Some(tiled) if target.is_none() && (goal - at).truncate().length() > FAR => {
                let p = walk_long(&mut self.long, tiled, at, goal, self.tick, self.hz);
                if self.tick.saturating_sub(self.said_at) >= 10 * self.hz {
                    self.said_at = self.tick;
                    let along = self
                        .long
                        .as_ref()
                        .map_or((0, 0), |l| (l.next, l.points.len()));
                    info!(
                        at = format_args!("{:.0},{:.0},{:.0}", at.x, at.y, at.z),
                        left = format_args!("{:.0}", (goal - at).truncate().length()),
                        node = along.0,
                        of = along.1,
                        doing = self.step.name(),
                        "on the long way"
                    );
                }
                p
            }
            _ => goal,
        };
        let senses = Senses {
            tick: client.tick.wrapping_add(1),
            hz: client.rate.hz(),
            id: me,
            me: &client.mover,
            sheet: &client.sheet,
            health: client.own_health,
            team,
            party: me,
            bodies: &bodies,
            areas: &[],
            world,
            nav,
            pack,
        };
        let kit = &client.sheet.kit;
        let ids: Vec<u16> = kit.abilities.iter().map(|a| a.id.0).collect();
        let fighter = self
            .fighter
            .get_or_insert_with(|| Fighter::new(self.seed, KitPlan::of(kit), client.mover.yaw));
        if self.kit != ids {
            self.kit = ids;
            fighter.plan = KitPlan::of(kit);
        }
        if let Some(target) = target {
            let id = target.id;
            let shoots = matches!(fighter.plan.primary, Some((_, Use::Shot { .. })));
            let engage = Engage {
                lane: None,
                target,
                tether: None,
                within: &[],
                flank: self.step == Step::Master,
                range: if shoots { RANGE } else { 0.0 },
                artillery: None,
                ally: &|b| b.creature.is_none(),
                hostile: &|b| b.id == id,
            };
            if self.step != Step::Master {
                return Some(fighter.fight(&senses, &engage));
            }
            // (He asks for blows first: a master it has not struck yet is told nothing else.)
            let said = self.teacher.filter(|(by, _)| *by == id);
            let asks = said.map_or(Round::Strike, |(_, asks)| asks);
            return Some(fighter.learn(&senses, &engage, asks));
        }
        // Nobody there (he fell to somebody else and is on his way back): wait near.
        let arrive = match self.step {
            Step::Blow | Step::Master => 120.0,
            Step::Door => AT_THE_DOOR,
            // (On land it walks to the rack itself, whose solid it stands beside.)
            Step::Rack if matches!(self.nav, Some(Ways::Land(_))) => 80.0,
            _ => 32.0,
        };
        let (input, there) = fighter.go(&senses, toward, arrive);
        // (Only the goal itself is a place it has come to.)
        let there = there && toward == goal;
        if there && self.step == Step::Door {
            // (Asked from here by the bot, as a player's `E` at the door asks.)
            self.step = Step::Done;
        } else if there
            && self.step == Step::Rack
            && self.tick >= self.rack_at
            && client.mover.mv.velocity.truncate().length() < STANDS
        {
            self.say.push(FromClient::Practice(PracticeAsk::Begin));
            self.step = Step::Begin(self.tick);
        } else if there && self.step == Step::Altar {
            self.say.push(FromClient::Altar);
            self.asked += 1;
            self.step = Step::Card(self.tick);
        }
        Some(input)
    }

    /// The post a creature belongs to: the nearest of those its step is about, among all.
    fn home_of(&self, b: &Body, pack: &ContentPack) -> Option<Vec3> {
        let def = pack.creatures.get(b.creature? as usize)?;
        let posts = if def.still {
            &self.dummies
        } else {
            &self.masters
        };
        nearest(posts, b.pos).filter(|p| (*p - b.pos).truncate().length() < def.leash.max(64.0))
    }

    /// The nearest master nobody else is fighting; the one it fights is its own till he
    /// falls. Of two newcomers at one post the elder body stays.
    fn free_master(&mut self, bodies: &[Body], at: Vec3, me: EntityId) -> Option<Vec3> {
        let fresh = self
            .fighting
            .is_some_and(|(_, tick)| !self.waited(tick, 5) && self.post.is_some());
        if fresh {
            return self.post;
        }
        let near = |p: Vec3, q: Vec3| (p - q).truncate().length() < TAKEN;
        let free: Vec<Vec3> = self
            .masters
            .iter()
            .copied()
            .filter(|post| {
                !bodies.iter().any(|b| {
                    b.alive
                        && matches!(self.kinds.get(&b.id), Some(BodyKind::Human))
                        && near(b.pos, *post)
                        && (b.id < me || !near(at, *post))
                })
            })
            .collect();
        self.post = nearest(&free, at).or_else(|| nearest(&self.masters, at));
        self.post
    }

    /// The bodies it is shown, as a mind reads them.
    fn bodies(&self, others: &[RenderEntity]) -> Vec<Body> {
        others
            .iter()
            .filter_map(|e| {
                let SpawnInfo::Player { frame, team, .. } = e.spawn else {
                    return None;
                };
                let creature = match self.kinds.get(&e.id) {
                    Some(BodyKind::Creature { def }) => Some(*def),
                    _ => None,
                };
                Some(Body {
                    id: e.id,
                    pos: e.pos,
                    vel: e.vel,
                    yaw: e.yaw,
                    frame: frame_of(frame),
                    team,
                    party: if creature.is_some() { 0 } else { e.id },
                    commander: 0,
                    alive: e.alive(),
                    anim: e.anim,
                    crouched: e.flags & gm_net::snapshot::flags::CROUCHED != 0,
                    status: e.status,
                    health: None,
                    creature,
                    stealth: f32::INFINITY,
                })
            })
            .collect()
    }
}

fn nearest(places: &[Vec3], at: Vec3) -> Option<Vec3> {
    places.iter().copied().min_by(|a, b| {
        let far = |p: &Vec3| (*p - at).truncate().length();
        far(a).total_cmp(&far(b))
    })
}

#[cfg(test)]
mod tests {
    /// Review RV8, finding 9: a goal with no way is sought again after a wait that doubles
    /// at each miss, up to 32 times the first.
    #[test]
    fn a_goal_with_no_way_waits_longer_at_each_miss() {
        let waits: Vec<u32> = (0..8).map(again_after).collect();
        assert_eq!(waits, [3, 6, 12, 24, 48, 96, 96, 96]);
    }

    use super::*;
    use gm_bsp::Bsp;
    use gm_core::build::locked;
    use gm_net::control::Journey;
    use std::path::Path;

    const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets");

    fn newcomer(map: &str) -> (Newcomer, ContentPack) {
        let assets = Path::new(ASSETS);
        let world = Bsp::load(&assets.join(format!("maps/built/{map}.bsp"))).expect("built");
        let world = World::Map(std::sync::Arc::new(world));
        let rate = gm_core::tick::TickRate::COMBAT;
        let pack = gm_content::load_dir(&assets.join("content"), rate).expect("content");
        let cells = locked::SECOND | locked::SPELL;
        (Newcomer::new(&world, map, &pack, cells, 1, 20), pack)
    }

    /// A newcomer on the court (`crate::court`, a land of the tests' own with the valley's
    /// keys), served as the zone `town`, as the first build is at the switch-over.
    fn newcomer_on_court(name: &str) -> (Newcomer, ContentPack, World) {
        let dir = crate::court::scratch(&format!("newcomer-{name}"));
        let land = crate::world::Land::new(crate::court::write(&dir).expect("the court"));
        let _ = std::fs::remove_dir_all(&dir);
        let world = World::Land(std::sync::Arc::new(land));
        let rate = gm_core::tick::TickRate::COMBAT;
        let pack = gm_content::load_dir(&Path::new(ASSETS).join("content"), rate).expect("content");
        let cells = locked::SECOND | locked::SPELL;
        (
            Newcomer::new(&world, "town", &pack, cells, 1, 20),
            pack,
            world,
        )
    }

    fn stands(n: &mut Newcomer, pack: &ContentPack, passed: &[&str]) {
        let journey = Journey {
            passed: passed.iter().map(|t| t.to_string()).collect(),
            bound: passed.contains(&RITE),
        };
        n.hear(&FromZone::Journey(journey), 7, pack);
    }

    #[test]
    fn it_goes_on_where_it_stands() {
        let six = ["arrival", YARD, "gate", "hall", "antechamber", WARDEN];
        let seven = [&six[..], &[RITE]].concat();
        for (passed, step) in [
            (&[][..], Step::Blow),
            (&six[..2], Step::Done),
            (&six[..], Step::Altar),
            (&seven[..], Step::Done),
        ] {
            let (mut n, pack) = newcomer("town");
            stands(&mut n, &pack, passed);
            assert_eq!(n.step, step, "{passed:?}");
            assert!(n.report.stages.is_empty(), "nothing of it happened here");
        }
        let (mut n, pack) = newcomer("dungeon");
        stands(&mut n, &pack, &six[..2]);
        assert_eq!(n.step, Step::Raid);
    }

    /// On a land (the switch-over's form of the test above): the same steps from the same
    /// readings, on the land's places; the rack it walks to is the rack itself, the altar the
    /// Rite's goal; told to go on to the Dungeon, it walks to its door when the land has
    /// nothing left for it.
    #[test]
    fn it_goes_on_where_it_stands_on_a_land() {
        let six = ["arrival", YARD, "gate", "hall", "antechamber", WARDEN];
        let seven = [&six[..], &[RITE]].concat();
        for (passed, step, onward) in [
            (&[][..], Step::Blow, Step::Blow),
            (&six[..2], Step::Done, Step::Door),
            (&six[..], Step::Altar, Step::Altar),
            (&seven[..], Step::Done, Step::Door),
        ] {
            let (mut n, pack, _) = newcomer_on_court("stands");
            stands(&mut n, &pack, passed);
            assert_eq!(n.step, step, "{passed:?}");
            assert!(n.report.stages.is_empty(), "nothing of it happened here");
            let (mut n, pack, world) = newcomer_on_court("onward");
            n.walk_to_door(&world, "dungeon");
            stands(&mut n, &pack, passed);
            assert_eq!(n.step, onward, "{passed:?}, told to go on to the Dungeon");
        }
        let (mut n, _, world) = newcomer_on_court("places");
        let on = |p: glam::Vec2| p.extend(0.0);
        let near = |a: Option<Vec3>, b: glam::Vec2| {
            a.is_some_and(|a| (a - on(b)).truncate().length() < 1.0)
        };
        assert!(near(n.rack, crate::court::RACK), "the rack: {:?}", n.rack);
        assert!(
            near(n.altar, crate::court::ALTAR - glam::Vec2::X * 48.0),
            "{:?}",
            n.altar
        );
        assert_eq!(
            (n.dummies.len(), n.masters.len(), n.first_spawns.len()),
            (3, 4, 2)
        );
        n.walk_to_door(&world, "dungeon");
        assert!(near(n.door, crate::court::DOOR), "the door: {:?}", n.door);
        assert!(
            matches!(n.nav, Some(Ways::Land(_))),
            "it walks the land's tiles"
        );
    }

    #[test]
    fn a_stage_is_what_was_told_of_it_in_whatever_order() {
        let (mut n, pack) = newcomer("town");
        stands(&mut n, &pack, &[]);
        stands(&mut n, &pack, &["arrival"]);
        n.step = Step::Master;
        stands(&mut n, &pack, &["arrival", YARD]);
        let verdict = |passed, secs| FromZone::Trial {
            key: YARD.into(),
            name: String::new(),
            passed,
            detail: "why not".into(),
            secs,
        };
        n.hear(&verdict(true, 12), 7, &pack);
        // A second fall of a master is no second pass.
        n.hear(&verdict(false, 40), 7, &pack);
        n.on_locked(locked::SPELL);
        let yard = n.report.stages.last().expect("the Yard");
        assert_eq!((yard.stage.as_str(), yard.secs, yard.tries), (YARD, 12, 1));
        assert!(yard.passed && yard.booked && yard.why.is_empty());
        assert_eq!(yard.opened, opens::SECOND);
        assert!(matches!(n.step, Step::Books(_)));
        let lines = n.finish().lines("Nova One");
        let yard = lines
            .iter()
            .find(|l| l.starts_with("stage Nova_One yard: "));
        let yard = yard.expect("the Yard's line");
        assert!(yard.contains(": passed=true secs=12 "), "{yard}");
        assert!(yard.contains(" opened=second "), "{yard}");
    }

    #[test]
    fn what_is_refused_is_written_down_and_walked_past() {
        let (mut n, _) = newcomer("town");
        n.step = Step::Begin(0);
        n.on_practice(&Err("Not right now.".into()));
        assert_eq!(n.step, Step::Master);
        // The altar is asked again, as a person would, and then no more.
        n.step = Step::Card(0);
        n.asked = 1;
        n.on_card(&Err("Not during a fight. Wait until it is over.".into()));
        assert!(matches!(n.step, Step::Again(_)));
        n.step = Step::Card(0);
        n.asked = ALTAR_ASKS;
        n.on_card(&Err("Walk up first.".into()));
        assert!(n.done());
        let line = &n.finish().lines("Nova")[0];
        assert!(line.contains(" practice=refused:Not_right_now. "));
        assert!(line.contains(" rite=refused:Walk_up_first. "));
    }
}
