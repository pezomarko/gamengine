use super::*;
use gm_core::matrix::{Aspects, Element};
use gm_words::{W, find, num, say, w};

/// What the HUD shows of a zone this frame, in a player's words (LOOK.md 3): read from
/// the connection's state by `HudFacts::read`, drawn by pieces that know only this.
#[derive(Clone, Debug)]
pub(crate) struct HudFacts {
    /// The control style the keys' caps are of, and whose keys they are.
    pub style: gm_core::vocab::Mode,
    pub platform: Platform,
    pub own: Option<OwnFacts>,
    pub squad: Vec<MateFacts>,
    pub statuses: Vec<StatusFacts>,
    /// The bar's cells that are shown, in its order.
    pub cells: Vec<HotbarCell>,
    /// The cells a pass just opened (bits of `opens`): lit.
    pub fresh: u8,
    /// The tip of the cell under the pointer: its number in `cells`, and its lines.
    pub tip: Option<(usize, ui::TipLines)>,
    pub target: Option<TargetFacts>,
    pub tracker: Option<TrackerFacts>,
    pub goal: Option<GoalFacts>,
    /// What the Yard's teacher says, over his head.
    pub speech: Option<SpeechFacts>,
    /// The givers of questions with one not heard here (START.md 5): the entity and the place
    /// over its head. Each has the mark on his name, or alone over his head where his name is
    /// not drawn.
    pub asks: Vec<(u32, Vec3)>,
    pub gun: Option<GunFacts>,
    /// The sight of a style that aims with the middle of the frame.
    pub sight: Option<SightFacts>,
    /// The squad is being commanded: the line that says how.
    pub commanding: bool,
    /// A cast waits for its click.
    pub waits: Option<WaitFacts>,
}

impl Default for HudFacts {
    /// Nothing of a zone: what an offline look and a frame before the content have.
    fn default() -> HudFacts {
        HudFacts {
            style: gm_core::vocab::Mode::Action,
            platform: Platform::HERE,
            own: None,
            squad: Vec::new(),
            statuses: Vec::new(),
            cells: Vec::new(),
            fresh: 0,
            tip: None,
            target: None,
            tracker: None,
            goal: None,
            speech: None,
            asks: Vec::new(),
            gun: None,
            sight: None,
            commanding: false,
            waits: None,
        }
    }
}

/// The own body: the player's plate.
#[derive(Clone, Debug, Default)]
pub(crate) struct OwnFacts {
    pub name: String,
    /// The body's name (`Elder`); empty for a build without one.
    pub body: String,
    /// Whether the rite has bound the build; `None` where nothing says (a preset).
    pub bound: Option<bool>,
    /// Something of the practice ground's rack is in hand: said where the binding is.
    pub practice: bool,
    pub portrait: Option<String>,
    /// Health, stamina and mana: what there is and the whole.
    pub pools: [(f32, f32); 3],
}

/// How a companion or a party's member stands.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MateState {
    /// Alive and here: what it does now, in words (`fights the Warden`; none for a
    /// person, of whom the zone says nothing).
    Here(String),
    Down,
    Away,
}

/// One row under the own plate: a companion of the squad, or somebody of the party.
#[derive(Clone, Debug)]
pub(crate) struct MateFacts {
    /// The row's id (`hud.squad.1`, `hud.party.2`).
    pub id: Id,
    pub name: String,
    /// Its role in words (`Healer`); empty for a person.
    pub role: String,
    pub state: MateState,
    /// Its health as a part of the whole, when the wire carries both.
    pub health: Option<f32>,
    pub portrait: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct StatusFacts {
    pub key: &'static str,
    pub name: String,
    pub icon: Option<String>,
    pub harm: bool,
    /// How long it still lasts, as a player reads it (`6 s`).
    pub left: String,
    pub stacks: u8,
}

/// The one fought: a target the player chose, or a body the own hand hit or that hit
/// the own body a moment ago.
#[derive(Clone, Debug, Default)]
pub(crate) struct TargetFacts {
    pub name: String,
    /// Its health and the whole, when the frame knows both.
    pub health: Option<(f32, u16)>,
    pub portrait: Option<String>,
    /// Whose side it is on: the frame's colour and the bar's.
    pub side: BodySide,
    /// Of one that is no foe, what it is: what a townsman does, a person's body.
    pub line: Option<String>,
    /// Its elements, what hurts it more and what it shrugs off (the matrix's own word).
    pub elements: Vec<Element>,
    pub weak: Vec<Element>,
    pub shrugs: Vec<Element>,
    /// Every status on it, friend or foe, the harmful ones first (LOOK.md 3.4).
    pub statuses: Vec<OnTarget>,
}

/// A status on the one fought (LOOK.md 3.4): its picture, whether it harms, and the whole
/// seconds it still lasts where the own hand put it there (the zone sends that a body has
/// it, not for how long).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OnTarget {
    pub key: &'static str,
    pub name: String,
    pub icon: Option<String>,
    pub harm: bool,
    pub left: Option<u32>,
    /// What it does to who has it, in a few words.
    pub line: String,
}

impl OnTarget {
    /// What a pointer that rests on its indicator is told: its name, whether it helps or
    /// harms and for how long yet, and what it does.
    pub(crate) fn tip(&self) -> ui::TipLines {
        let mut what = w(match self.harm {
            true => W::StatuswordHarm,
            false => W::StatuswordBoon,
        })
        .to_string();
        if let Some(left) = self.left {
            let secs = num::secs(left * 1000);
            what.push_str(w(W::RulesJoin));
            what.push_str(&say(W::StatuswordLeft, &[("secs", secs.as_str().into())]));
        }
        let mut lines = vec![(self.name.clone(), ui::TEXT), (what, ui::FAINT)];
        if !self.line.is_empty() {
            lines.push((self.line.clone(), ui::TEXT));
        }
        lines
    }
}

/// The harmful statuses the moves of a kit put on whom they strike, each with the longest
/// any of them puts it there for, in ticks: what the own hand may have put on a body it hit.
pub(crate) fn kit_puts(kit: &gm_core::build::Kit) -> Vec<(gm_core::vocab::Status, u32)> {
    use gm_core::vocab::{ApplyStatus, Status, StatusTarget, Trigger, Verb};
    let mut out: Vec<(Status, u32)> = Vec::new();
    let mut put = |st: &ApplyStatus| {
        let never_kept = matches!(st.status, Status::Cleanse | Status::Dispel);
        if st.status.is_boon() || never_kept || st.target == StatusTarget::Actor {
            return;
        }
        match out.iter_mut().find(|(status, _)| *status == st.status) {
            Some((_, ticks)) => *ticks = (*ticks).max(st.duration),
            None => out.push((st.status, st.duration)),
        }
    };
    for ability in &kit.abilities {
        for step in &ability.steps {
            match &step.verb {
                Verb::ApplyStatus(st) => put(st),
                Verb::AreaEffect(area) => area.effects.iter().for_each(&mut put),
                Verb::Projectile(bolt) => {
                    for trigger in bolt.on_hit.iter().chain(&bolt.on_expire) {
                        match trigger {
                            Trigger::Status(st) => put(st),
                            Trigger::Area(area) => area.effects.iter().for_each(&mut put),
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Every status on the body `id`, whose mask the zone sent as `mask`, the harmful ones
/// first: each by the table's name and its line about another, with the time left of one
/// the own hand put there (`put`).
pub(crate) fn statuses_on(
    id: u32,
    mask: u32,
    put: &[(u32, gm_core::vocab::Status, web_time::Instant)],
    now: web_time::Instant,
    manifest: Option<&gm_model::manifest::Manifest>,
) -> Vec<OnTarget> {
    use gm_core::vocab::Status;
    let mut on: Vec<Status> = Status::ALL
        .into_iter()
        .filter(|status| mask & (1 << status.index()) != 0)
        .collect();
    on.sort_by_key(|status| status.is_boon());
    on.into_iter()
        .map(|status| {
            let key = status.name();
            let until = put.iter().find(|(on, s, _)| *on == id && *s == status);
            let left = until
                .and_then(|(.., until)| until.checked_duration_since(now))
                .map(|left| left.as_secs() as u32 + 1);
            OnTarget {
                key,
                name: find("status", key, "name").unwrap_or(key).to_string(),
                icon: manifest.and_then(|m| m.status_icon(key).map(str::to_string)),
                harm: !status.is_boon(),
                left: left.filter(|_| !status.lingers()),
                line: find("status", key, "foe").unwrap_or_default().to_string(),
            }
        })
        .collect()
}

/// The objective's paper: the stage, what to do, the own part of the trial under way,
/// what it earns, and where.
#[derive(Clone, Debug, Default)]
pub(crate) struct TrackerFacts {
    /// The stage's name (a fixed string of the table).
    pub title: String,
    /// Which stage of how many, counted from one.
    pub count: Option<(usize, usize)>,
    pub task: String,
    /// What stands in the way of it here and now, a line each (`OrderState::notes`).
    pub notes: Vec<String>,
    /// The keys the raid holds and has not used (START.md 5, "Doors").
    pub keys: Vec<KeyFacts>,
    /// Who asks the quest heard last and what it asks, while it is open (START.md 5), under
    /// the task.
    pub question: Option<(String, String)>,
    /// The own part in the fight that is on, in words; `None` between fights.
    pub share: Option<ShareFacts>,
    /// What the pass gives: the picture's key, its kind, and the line.
    pub earns: Option<(Option<String>, &'static str, String)>,
    /// Where to: the place's name, and how far in the engine's units (`None`: here).
    pub place: Option<(String, Option<f32>)>,
}

/// A key the raid holds: a chip in the tracker, lit as it lands and faint as it goes.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct KeyFacts {
    /// Its picture in the atlas, and its name.
    pub icon: String,
    pub name: String,
    /// How new it is, 1 to 0 over half a second; and how much of it is there still.
    pub fresh: f32,
    pub there: f32,
}

/// The own part in a stage's fight, as the tracker says it: a sentence of what counts for
/// this body until something does; then the part, and how much of it makes the fight its own;
/// then that it is enough so far, and that it is enough whatever comes (START.md 5).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ShareFacts {
    pub line: String,
    /// How far it is once it has done anything: the words, how full the bar is, and the mark on
    /// it that makes the fight its own.
    pub bar: Option<(String, f32, Option<f32>)>,
}

impl ShareFacts {
    pub(crate) fn of(part: &gm_net::control::TakingPart) -> ShareFacts {
        use gm_net::control::Wash;
        let mix = part.mix;
        let own = crate::words::own(part.part, part.need, &part.acts);
        let nothing = own.nothing();
        ShareFacts {
            line: match (own.enough(), part.wash) {
                (false, _) if nothing => gm_words::part::what_counts(part.role).to_string(),
                (false, _) => own.asks(),
                (true, Wash::Owed) => w(W::StagecardWash).to_string(),
                (true, _) if !own.for_good() => w(W::StagecardSoFar).to_string(),
                _ => own.counts([mix.fought, mix.guarded, mix.mended, mix.helped]),
            },
            bar: (!nothing).then(|| {
                let (words, full) = own.bar();
                let mark = own.by().is_none().then_some(f32::from(own.need) / 1000.0);
                (words, full, mark)
            }),
        }
    }
}

/// Where the tracker's objective is in this map.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GoalFacts {
    pub at: Vec3,
    pub name: String,
    /// How far from the own body, in the engine's units.
    pub dist: f32,
    pub here: bool,
}

impl GoalFacts {
    pub(crate) fn far(&self) -> Option<f32> {
        (!self.here).then_some(self.dist)
    }
}

/// The firearm in hand (MODES.md 3.8).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct GunFacts {
    /// The cone's angle in degrees.
    pub cone: f32,
    pub magazine: u8,
    pub reserve: u16,
    pub low: bool,
    pub reloading: bool,
}

/// The marks of a map the HUD shows (`Bsp::goals`, `Bsp::signs`), read once a map.
#[derive(Clone, Debug, Default)]
pub(crate) struct HudMarks {
    pub goals: Vec<gm_bsp::Goal>,
    pub signs: Vec<gm_bsp::Sign>,
    pub shrines: Vec<Vec3>,
    /// Where the practice ground's weapon racks stand, those side by side as one.
    pub racks: Vec<Vec3>,
    pub forges: Vec<Vec3>,
    pub altars: Vec<Vec3>,
    pub doors: Vec<gm_bsp::Travel>,
    pub travels: Vec<gm_bsp::Travel>,
    /// The map's places by their keys (`yard`, `square`), as boxes.
    pub areas: Vec<gm_bsp::Area>,
    pub foot: Vec<(String, &'static str)>,
}

impl HudMarks {
    pub(crate) fn of(bsp: &Bsp) -> HudMarks {
        HudMarks {
            goals: bsp.goals(),
            signs: bsp.signs(),
            shrines: bsp.points("gm_shrine"),
            racks: rack_signs(bsp),
            forges: bsp.points("gm_forge"),
            altars: bsp.points("gm_altar"),
            doors: bsp.doors(),
            travels: bsp.travels(),
            areas: bsp.areas(),
            foot: Vec::new(),
        }
    }

    pub(crate) fn on_land(&mut self, zones: &[gm_land::regions::Zone]) {
        let stands = |t: &gm_bsp::Travel| {
            let at = gm_land::regions::zone_at(zones, t.origin.x, t.origin.y)?;
            let the = gm_words::find("place", &zones[at.zone].key, "the")?;
            Some((t.to.clone(), the))
        };
        self.foot = self.travels.iter().filter_map(stands).collect();
    }

    pub(super) fn is_here(&self, key: &str, goal: Vec3, me: Vec3) -> bool {
        let feet = feet_of(me);
        let by = |points: &[Vec3]| {
            let mut points = points.iter();
            points.any(|p| gm_net::control::stall_in_reach((*p).into(), feet.into()))
        };
        match key {
            "shrine" => by(&self.shrines),
            "forge" => by(&self.forges),
            gm_net::control::RITE if !self.altars.is_empty() => by(&self.altars),
            _ => match key.strip_prefix("to:") {
                Some(zone) => {
                    let door =
                        gm_bsp::marks::door_among(&self.doors, &self.travels, &self.areas, feet);
                    door.is_some_and(|door| door.to == zone)
                }
                None => (goal - me).length() <= HERE_UNITS,
            },
        }
    }

    /// The place of the journey's `at` lies in: the key of a stage of this zone that is a
    /// place of the map too. (A map's other places are not on the journey, and a sign with
    /// one more name helps nobody who has just come.)
    pub(crate) fn place_of(
        &self,
        at: Vec3,
        zone: &str,
        stages: &[gm_core::build::StageDef],
    ) -> Option<&str> {
        let on_the_way = |key: &str| stages.iter().any(|s| s.key == key && s.zone == zone);
        self.areas
            .iter()
            .find(|area| area.contains(at) && on_the_way(&area.key))
            .map(|area| area.key.as_str())
    }
}

/// Racks nearer than this to one another are one thing to the eye, and have one name.
const RACKS_APART: f32 = 256.0;

/// The weapon racks of the map's practice grounds (START.md 3.3), as one names them from
/// across the ground: the middle of each row of them. (A rack elsewhere lends nothing.)
fn rack_signs(bsp: &Bsp) -> Vec<Vec3> {
    let areas = bsp.areas();
    let lends = |at: &Vec3| {
        let body = *at - Vec3::Z * Hull::Player.mins().z;
        areas.iter().any(|a| a.practice && a.contains(body))
    };
    let racks = bsp.entities.iter();
    let racks = racks.filter(|e| gm_net::control::is_rack(e.classname(), e.get("model")));
    let mut rows: Vec<Vec<Vec3>> = Vec::new();
    for at in racks.filter_map(|e| e.origin()).filter(lends) {
        let near = |row: &&mut Vec<Vec3>| row.iter().any(|r| (*r - at).length() < RACKS_APART);
        match rows.iter_mut().find(near) {
            Some(row) => row.push(at),
            None => rows.push(vec![at]),
        }
    }
    let middle = |row: Vec<Vec3>| row.iter().sum::<Vec3>() / row.len() as f32;
    rows.into_iter().map(middle).collect()
}

/// What the HUD keeps beside the zone's own state: the toolkit's memory of its frame,
/// where the last frame put everything, and the map's marks.
#[derive(Default)]
pub(crate) struct HudKept {
    pub ui: ui::UiState,
    pub layout: Option<HudPlaces>,
    pub marks: HudMarks,
    /// What the HUD has cost on the CPU since `--report` last asked: seconds spent
    /// reading its facts and laying it out, and the frames that was over.
    pub cost: (f32, u32),
    /// The refusal of an item's key that was last said as a toast: when it was noted.
    pub noted: Option<Instant>,
}

impl HudKept {
    /// The HUD's mean cost a frame in milliseconds since this was last asked (0 with no
    /// frame drawn), and the count starts over.
    pub(crate) fn take_cost_ms(&mut self) -> f32 {
        let (secs, frames) = std::mem::take(&mut self.cost);
        if frames == 0 {
            0.0
        } else {
            secs * 1000.0 / frames as f32
        }
    }
}

/// What a frame knows beside the connection: the bodies' health as the scene read it,
/// the camera's side of the gun, the pointer.
pub(crate) struct FrameSeen<'a> {
    pub manifest: Option<&'a gm_model::manifest::Manifest>,
    pub marks: &'a HudMarks,
    /// The own HP, ST and MP as drawn (`Glides`), while the body lives.
    pub pools: Option<[f32; 3]>,
    pub squad: &'a [MateSeen],
    pub party: &'a [(String, Option<Option<u16>>)],
    pub target: Option<TargetSeen>,
    pub own_name: &'a str,
    pub scoped: bool,
    /// The body under the sight is out of the weapon's reach.
    pub falls_short: bool,
    pub fingers: bool,
    /// The cell under a free pointer, as the last frame laid the bar out.
    pub hovered: Option<usize>,
    /// The Classic style's cast that waits for a click, and the pointer.
    pub waits: Option<crate::rpg::Act>,
    pub pointer: (f32, f32),
    /// The lessons' marks of the character (`who`), the questions heard among them.
    pub taught: &'a crate::settings::Taught,
    pub who: &'a str,
    /// The lesson up in the teaching lane, by its id: a question of its cell waits.
    pub teaching: Option<&'a str>,
}

/// A companion as the scene found it this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MateSeen {
    pub id: u32,
    /// As drawn (`Glides`), points.
    pub health: Option<f32>,
    /// Whether it is up; `None` before the first snapshot that has it.
    pub alive: Option<bool>,
    /// How far from the own body it is, in the engine's units, and whether that is at its
    /// side (`beside`).
    pub dist: f32,
    pub beside: bool,
}

/// Whether a companion `dist` units away is at the own body's side, when a frame ago it
/// was (`was`): within 8 m, and once there until it is 10 m away, so that the row does not
/// turn over at every step of a walk.
pub(crate) fn beside(dist: f32, was: bool) -> bool {
    dist <= if was { 320.0 } else { 256.0 }
}

/// The body whose plate the HUD shows, as the scene found it this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TargetSeen {
    pub id: u32,
    pub side: BodySide,
    /// As drawn (`Glides`), points.
    pub health: Option<f32>,
    /// Its elements, bits by `Element`'s order.
    pub aspects: u8,
    /// Its statuses, a bit each by `Status`'s index, as the zone sends them.
    pub status: u32,
}

/// A body's name as a player reads it: a creature's and a townsman's from the table by
/// its key, a companion's by its preset, anybody else's own.
pub(crate) fn name_of(o: &Online, id: u32) -> String {
    let said = o.names.get(&id).map_or("", |n| n.0.as_str());
    match (o.kinds.get(&id), &o.pack) {
        (Some(BodyKind::Creature { def }), Some(pack)) => pack
            .creatures
            .get(*def as usize)
            .and_then(|d| {
                find("creature", &d.key, "name").or_else(|| find("person", &d.role, "name"))
            })
            .map_or_else(|| said.to_string(), str::to_string),
        (Some(BodyKind::Companion { .. }), _) => companion_name(said),
        _ => said.to_string(),
    }
}

/// A companion's name: the table's for its preset, else what the zone called it.
fn companion_name(said: &str) -> String {
    find("companion", &said.to_lowercase(), "name")
        .unwrap_or(said)
        .to_string()
}

pub(crate) fn role_word(role: u8) -> &'static str {
    w(match role {
        0 => W::RoleHeal,
        1 => W::RoleTank,
        2 => W::RoleScout,
        _ => W::RoleDps,
    })
}

/// A body inside a sentence: `the Warden`, `a venomer`, `the smith`; anybody else by name.
pub(crate) fn whom(o: &Online, id: u32) -> String {
    let def = match (o.kinds.get(&id), &o.pack) {
        (Some(BodyKind::Creature { def }), Some(pack)) => pack.creatures.get(*def as usize),
        _ => None,
    };
    def.and_then(|d| find("creature", &d.key, "a").or_else(|| find("person", &d.role, "a")))
        .map_or_else(|| name_of(o, id), str::to_string)
}

/// What a companion does now, in the words of its row (LOOK.md 3.1): as the zone says its
/// mind has it (`SquadEntry::doing`), and with nothing to do, at the own body's side or how
/// far from it. `me`: the own body; `whom`: a body inside a sentence.
pub(super) fn does(
    doing: Doing,
    me: Option<u32>,
    seen: &MateSeen,
    whom: impl Fn(u32) -> String,
) -> String {
    let who = |line: W, id: u32| say(line, &[("who", whom(id).as_str().into())]);
    match doing {
        Doing::Fight(id) => who(W::OrderFights, id),
        Doing::Heal(id) if Some(id) == me => w(W::OrderHealsYou).to_string(),
        Doing::Heal(id) if id == seen.id => w(W::OrderHealsSelf).to_string(),
        Doing::Heal(id) => who(W::OrderHeals, id),
        Doing::Wait(_) => w(W::OrderWaits).to_string(),
        Doing::Holds(_) => w(W::OrderHolds).to_string(),
        Doing::Spent => w(W::OrderSpent).to_string(),
        Doing::Rests => w(W::OrderRests).to_string(),
        Doing::Hold => w(W::OrderHold).to_string(),
        Doing::Move => w(W::OrderMove).to_string(),
        Doing::Follow if seen.beside => w(W::OrderFollow).to_string(),
        Doing::Follow => say(
            W::OrderFollows,
            &[("dist", num::metres(seen.dist).as_str().into())],
        ),
    }
}

/// Who has the mark of a giver of questions, and the place over his head: everybody alive
/// who has a question for this character that it has not heard (TB-294: one mark over the
/// first found stood between two names and read as the other's).
fn asks_at(
    o: &Online,
    c: &ClientState,
    pack: &ContentPack,
    seen: &FrameSeen<'_>,
) -> Vec<(u32, Vec3)> {
    let Some(j) = o.hud.journey.as_ref() else {
        return Vec::new();
    };
    let heard = |k: &str| seen.taught.had(seen.who, &crate::quests::heard(k));
    let near = c.others_at(c.render_tick(0.0));
    let waits = |id: &u32| {
        let Some(BodyKind::Creature { def }) = o.kinds.get(id) else {
            return false;
        };
        let role = pack.creatures.get(*def as usize).map(|d| d.role.as_str());
        role.is_some_and(|role| crate::quests::waits(pack, &c.sheet, &j.passed, role, heard))
    };
    let alive = near.iter().filter(|e| e.alive() && waits(&e.id));
    alive.map(|e| (e.id, e.pos + Vec3::Z * 40.0)).collect()
}

impl HudFacts {
    /// The frame's facts from the zone's state. Nothing of the own body before the zone
    /// has sent its content.
    pub(crate) fn read(o: &Online, seen: &FrameSeen<'_>) -> HudFacts {
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return HudFacts::default();
        };
        let mut cells = shown_cells(o);
        // The pictures: asked of the manifest by the ability's or the item's key.
        if let Some(m) = seen.manifest {
            for cell in &mut cells {
                cell.icon = match cell.count {
                    Some(_) => m.template(&cell.ability).and_then(|t| t.icon.clone()),
                    None => crate::goods::ability_picture(m, &cell.ability).map(str::to_string),
                };
            }
        }
        let tip = seen
            .hovered
            .and_then(|i| cells.get(i).map(|cell| (i, cell_tip(o, c, pack, cell))));
        let stage = stage_now(o, pack);
        let platform = if seen.fingers {
            Platform::Touch
        } else {
            Platform::HERE
        };
        // The journey is walked: the way goes on by the steps after it.
        let on = match stage {
            Some(_) => None,
            None => after::now(o, pack),
        };
        // His stage's room is down in this raid and the stage is not his: it is fought once a
        // raid, so he is told that and sent to the way out, not to a room with nobody in it.
        let gone = stage.and_then(|(_, s)| Some((o.stage_gone(pack, s)?, s)));
        let goal = match (stage, on) {
            (Some((_, s)), _) => goal_of(o, c, s, seen.marks),
            (None, Some(after::On::To(row))) => {
                after::goal(row, &o.zone_name, c.mover.mv.origin, seen.marks)
            }
            _ => None,
        };
        // A door between here and the stage comes first, but for the venom of a fight won.
        let washes =
            |s: &gm_core::build::StageDef| o.hud.part_of(&s.trial).is_some_and(|part| part.over);
        let doors = c.fixtures();
        let step = (gone.is_none() && !stage.is_some_and(|(_, s)| washes(s)))
            .then(|| {
                let here = |s: &gm_core::build::StageDef| s.zone == o.zone_name;
                let fought = |room: &str| pack.stages.iter().position(|s| s.key == room && here(s));
                doors::Step::of(doors, c.zone_tick(), stage.map(|(i, _)| i), fought)
            })
            .flatten();
        let goal = match step {
            Some(step) => Some(step.goal(doors, c.mover.mv.origin)),
            None => goal,
        };
        let gun = gun_facts(c, seen.scoped);
        HudFacts {
            style: c.sheet.kit.mode,
            platform,
            speech: o.speech(platform),
            asks: asks_at(o, c, pack, seen),
            own: Some(own_facts(o, c, pack, seen)),
            squad: mates(o, seen),
            statuses: statuses(c, seen.manifest),
            fresh: o.hud.fresh_cells(),
            tip,
            target: seen.target.map(|t| target_facts(o, pack, seen.manifest, t)),
            tracker: match on {
                Some(on) => after::tracker(o, pack, on, goal.as_ref(), &seen.marks.foot),
                None => tracker_facts(o, pack, stage, goal.as_ref(), platform),
            }
            .map(|mut t| {
                if let (Some(step), Some(goal)) = (step, &goal) {
                    t.task = step.task(doors);
                    t.share = None;
                    t.place = Some((goal.name.clone(), goal.far()));
                }
                // What is true of a stage this raid cannot give, and what to do about it.
                if let Some((gone, s)) = gone {
                    t.task = gm_words::order::stage_gone(&s.key, gone);
                    t.share = None;
                    t.notes.push(gm_words::order::new_when().to_string());
                }
                t.keys = o.hud.keys.facts(doors, pack);
                t.question = o.hud.journey.as_ref().and_then(|j| {
                    let marks = seen.taught.of(seen.who);
                    let key = crate::quests::shown(pack, &c.sheet, &j.passed, &o.hud.asked, marks)?;
                    let mut todo =
                        crate::quests::todo(pack, &c.sheet, &j.passed, key, seen.teaching)?;
                    // A thing to take at a place of this map: the place and how far, under it
                    // (TB-309: a spot in a quarry full of stone has no mark of its own).
                    let q = pack.quests.iter().find(|q| q.key == key)?;
                    let place = crate::quests::to_take(pack, &c.sheet, &j.passed, q);
                    let goal = seen
                        .marks
                        .goals
                        .iter()
                        .find(|g| Some(g.key.as_str()) == place);
                    if let Some(g) = goal {
                        let dist = num::metres((g.origin - c.mover.mv.origin).length());
                        let at = find("quest", key, "at").unwrap_or_default();
                        let said = [("place", at.into()), ("dist", dist.as_str().into())];
                        todo = todo + "\n" + &say(W::UiHudGoal, &said);
                    }
                    Some((crate::quests::asker(pack, key), todo))
                });
                t.notes.extend(o.hud.closes.map(doors::closes_in));
                // A land's gate shut to the character, within reach (`keep_gates`).
                t.notes.extend(o.hud.gate.map(str::to_string));
                // (An ability's picture is asked for by its key, as a cell's is.)
                if let Some((icon, _, _)) = &mut t.earns {
                    let own = |key: String| seen.manifest?.ability(&key)?.icon.clone();
                    *icon = icon.take().and_then(own);
                }
                t
            }),
            goal,
            sight: Some(SightFacts::of(c, gun.as_ref(), seen.falls_short)),
            gun,
            commanding: c.mover.commanding(c.tick),
            waits: seen.waits.and_then(|act| {
                let pointer = (!seen.fingers).then_some(seen.pointer);
                WaitFacts::of(c, &cells, act, pointer)
            }),
            cells,
        }
    }
}

fn own_facts(o: &Online, c: &ClientState, pack: &ContentPack, seen: &FrameSeen<'_>) -> OwnFacts {
    let build = &c.sheet.build;
    // The name the zone announced the own body by, else what the command line said.
    let name = o
        .names
        .get(&c.my_id)
        .map(|n| n.0.as_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(seen.own_name);
    let body = build.body_def(pack);
    let d = &c.sheet.derived;
    let [hp, st, mp] =
        (seen.pools).unwrap_or([c.own_health.max(0) as f32, c.mover.stamina, c.mover.focus]);
    OwnFacts {
        name: name.to_string(),
        body: body.map_or_else(String::new, |b| {
            find("body", &b.key, "name").unwrap_or(&b.name).to_string()
        }),
        bound: body.and(o.hud.journey.as_ref()).map(|j| j.bound),
        practice: o.practice.lent(),
        portrait: face_of(o, seen.manifest, c.my_id),
        pools: [
            (hp, d.health.max(1) as f32),
            (st, d.stamina.max(1.0)),
            (mp, d.focus.max(1.0)),
        ],
    }
}

/// The squad's rows, then the party's other people.
fn mates(o: &Online, seen: &FrameSeen<'_>) -> Vec<MateFacts> {
    let mut out = Vec::new();
    let me = o.client.as_ref().map(|c| c.my_id);
    // The healer says what she cannot take off him (START.md 5), unless she is at somebody.
    let venom = |c: &ClientState| c.mover.statuses.has(gm_core::vocab::Status::Venom);
    let venom = o.client.as_ref().is_some_and(venom);
    let shrine_s = |m: &gm_net::control::SquadEntry, me: Option<u32>| {
        let free = match m.doing {
            Doing::Heal(id) => Some(id) == me,
            Doing::Follow | Doing::Holds(_) | Doing::Hold => true,
            _ => false,
        };
        venom && m.role == 0 && free
    };
    for (i, m) in o.squad.iter().enumerate() {
        let stands = seen.squad.get(i).copied().unwrap_or_default();
        out.push(MateFacts {
            id: Id::n("hud.squad", i + 1),
            name: companion_name(&m.name),
            role: role_word(m.role).to_string(),
            state: match stands.alive {
                Some(true) if shrine_s(m, me) => MateState::Here(w(W::OrderShrine).to_string()),
                Some(true) => MateState::Here(does(m.doing, me, &stands, |id| whom(o, id))),
                Some(false) => MateState::Down,
                None => MateState::Here(String::new()),
            },
            health: stands.health.map(|h| h / m.max_health.max(1) as f32),
            portrait: face_of(o, seen.manifest, m.id),
        });
    }
    for (i, (name, here)) in seen.party.iter().enumerate() {
        out.push(MateFacts {
            id: Id::n("hud.party", i + 1),
            name: name.clone(),
            role: String::new(),
            state: match here {
                Some(Some(0)) => MateState::Down,
                Some(_) => MateState::Here(String::new()),
                None => MateState::Away,
            },
            health: None,
            portrait: person_named(o, name).and_then(|id| face_of(o, seen.manifest, id)),
        });
    }
    out
}

/// The own body's effects, a chip for each: several of one (the venomers' five, B-51) are one
/// chip with their number, and the time of the one that stays longest.
fn statuses(c: &ClientState, manifest: Option<&gm_model::manifest::Manifest>) -> Vec<StatusFacts> {
    let left = |until| gm_core::sim::tick_delta(until, c.tick).max(0) as u32;
    let mut on: Vec<(gm_core::vocab::Status, u32, u8)> = Vec::new();
    for slot in c.mover.statuses.active() {
        let Some(status) = slot.status else { continue };
        match on.iter_mut().find(|(s, ..)| *s == status) {
            Some((_, ticks, n)) => {
                *ticks = left(slot.until).max(*ticks);
                *n = n.saturating_add(slot.stacks);
            }
            None => on.push((status, left(slot.until), slot.stacks)),
        }
    }
    on.into_iter()
        .map(|(status, ticks, stacks)| {
            let key = status.name();
            StatusFacts {
                key,
                name: find("status", key, "name").unwrap_or(key).to_string(),
                icon: manifest.and_then(|m| m.status_icon(key).map(str::to_string)),
                harm: !status.is_boon(),
                // (Venom has no time of its own: it goes at the shrine.)
                left: match status.lingers() {
                    true => w(W::UiHudToTheShrine).to_string(),
                    false => num::secs((c.rate.ticks_to_ms(ticks) / 1000).max(1) * 1000),
                },
                stacks: stacks.min(99),
            }
        })
        .collect()
}

fn target_facts(
    o: &Online,
    pack: &ContentPack,
    manifest: Option<&gm_model::manifest::Manifest>,
    t: TargetSeen,
) -> TargetFacts {
    let def = match o.kinds.get(&t.id) {
        Some(BodyKind::Creature { def }) => pack.creatures.get(*def as usize),
        _ => None,
    };
    let aspects = Aspects(t.aspects & Element::MASK);
    let against = |want: fn(f32) -> bool| -> Vec<Element> {
        Element::ALL
            .into_iter()
            .filter(|e| aspects.count() > 0 && want(aspects.mult_against(*e)))
            .collect()
    };
    // Its whole health: a creature's from the content, a companion's as the zone said. One
    // that cannot be hurt has no health to show.
    let whole = match def {
        Some(d) => (!d.npc).then_some(d.health),
        None => o.squad.iter().find(|m| m.id == t.id).map(|m| m.max_health),
    };
    TargetFacts {
        name: name_of(o, t.id),
        health: t.health.zip(whole),
        portrait: face_of(o, manifest, t.id),
        side: t.side,
        line: (t.side != BodySide::Foe)
            .then(|| what_it_is(o, def, t.id))
            .flatten(),
        elements: aspects.iter().collect(),
        weak: against(|m| m > 1.0),
        shrugs: against(|m| m < 1.0),
        statuses: {
            let now = web_time::Instant::now();
            statuses_on(t.id, t.status, &o.hud.put, now, manifest)
        },
    }
}

/// What one that is no foe is, in a line under its name: what a townsman does, a
/// companion's role, a person's body where that is what one sees (`seen_body`).
fn what_it_is(o: &Online, def: Option<&gm_core::build::CreatureDef>, id: u32) -> Option<String> {
    if let Some(d) = def {
        return find("person", &d.role, "line").map(str::to_string);
    }
    if let Some(m) = o.squad.iter().find(|m| m.id == id) {
        return Some(role_word(m.role).to_string());
    }
    let body = seen_body(o, id)?;
    Some(
        find("body", &body.key, "name")
            .unwrap_or(&body.name)
            .to_string(),
    )
}

/// The stage the character stands at: by what the zone said of its journey; before it
/// has, by the locks of its kit, as the objective line read them (the yard while the
/// second move is locked, the gate, the hall, then the Warden).
fn stage_now<'p>(
    o: &Online,
    pack: &'p ContentPack,
) -> Option<(usize, &'p gm_core::build::StageDef)> {
    if let Some(way) = &o.hud.way_to
        && let Some(found) = pack.stages.iter().enumerate().find(|(_, s)| &s.key == way)
    {
        return Some(found);
    }
    if let Some(journey) = &o.hud.journey {
        // The first blow landed passes the arrival: the zone's word of it may be a
        // round trip behind the blow (and a zone older than the ladder never says it).
        let arrived =
            |s: &gm_core::build::StageDef| o.hud.struck && s.trial == gm_net::control::ARRIVAL;
        return pack
            .stages
            .iter()
            .enumerate()
            .find(|(_, s)| !journey.passed.contains(&s.trial) && !arrived(s));
    }
    use gm_core::build::locked;
    let l = o.worn.locked;
    let key = if l & locked::SECOND != 0 {
        "yard"
    } else if l & locked::TRICK != 0 {
        "gate"
    } else if l & locked::SPELL != 0 {
        "hall"
    } else if o.worn.essence.is_none() {
        "warden"
    } else {
        return None;
    };
    pack.stages.iter().enumerate().find(|(_, s)| s.key == key)
}

/// Where a stage is in this map (START.md 5): the goal of its own key, else the way to
/// its zone. (The first creature of its encounter, the third place to look, is not
/// known to a client: the zone does not say which creature is of which encounter.)
pub(crate) fn goal_of(
    o: &Online,
    c: &ClientState,
    stage: &gm_core::build::StageDef,
    marks: &HudMarks,
) -> Option<GoalFacts> {
    let me = c.mover.mv.origin;
    let far = |at: &Vec3| (*at - me).length();
    if o.stage_gone(o.pack.as_ref()?, stage).is_some() {
        return doors::way_out(marks, me);
    }
    // The fight is won and the wash is left: the way is to the shrine.
    if o.hud.part_of(&stage.trial).is_some_and(|part| part.over)
        && let Some(at) = marks
            .shrines
            .iter()
            .copied()
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    {
        return Some(GoalFacts {
            at,
            name: crate::words::place("shrine").0.to_string(),
            dist: far(&at),
            here: marks.is_here("shrine", at, me),
        });
    }
    // A stage that is one creature's fight, wherever it stands: over its head.
    if let Some((id, at)) = o.stage_s_own(o.pack.as_ref()?, &stage.trial) {
        return Some(GoalFacts {
            at,
            name: name_of(o, id),
            dist: far(&at),
            here: far(&at) <= HERE_UNITS,
        });
    }
    let way = format!("to:{}", stage.zone);
    let raid = (o.pack.as_ref()?.raids.iter()).any(|r| r.map == o.zone_name);
    let home = goal_counts(&stage.zone, &o.zone_name, raid);
    let own = marks.goals.iter().find(|g| g.key == stage.key && home);
    let (goal, place) = match own {
        Some(goal) => (goal, stage.key.as_str()),
        None if stage.zone != o.zone_name => (
            marks.goals.iter().find(|g| g.key == way)?,
            stage.zone.as_str(),
        ),
        None => return None,
    };
    // The marker says what it stands on (the Sparring Master, the altar) where the table has
    // a word for it, else the place's one name.
    let name = own
        .and_then(|_| find("stage", &stage.key, "mark"))
        .or_else(|| find("place", place, "name"))
        .or_else(|| find("stage", &stage.key, "name"))
        .unwrap_or(&stage.name);
    Some(GoalFacts {
        at: goal.origin,
        name: name.to_string(),
        dist: far(&goal.origin),
        here: marks.is_here(&goal.key, goal.origin, me),
    })
}

/// Whether a goal of a stage's key in this map marks the stage (START.md 5, "A stage's goal
/// in its own zone"): in the stage's zone, and in another only where it is no raid's,
/// so that the Dungeon's altar room does not catch the pointer of a Rite of the valley's.
pub(super) fn goal_counts(stage_zone: &str, here: &str, raid: bool) -> bool {
    stage_zone == here || !raid
}

/// The stage the tracker is on and its place (`None` where this map has no mark for it): my
/// character's window says the same (CLIENT.md 4.5.1).
pub(crate) fn way_now(o: &Online, marks: &HudMarks) -> Option<(String, Option<GoalFacts>)> {
    let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
    let (_, stage) = stage_now(o, pack)?;
    Some((stage.key.clone(), goal_of(o, c, stage, marks)))
}

pub(super) fn feet_of(me: Vec3) -> Vec3 {
    me + Vec3::Z * Hull::Player.mins().z
}

/// Nearer than this to a place where nothing is used the tracker says "Here" and no waypoint
/// is drawn: 3 m. Where `E` is pressed, "Here" is where it works (`GoalFacts::here`).
pub(super) const HERE_UNITS: f32 = 96.0;

fn tracker_facts(
    o: &Online,
    pack: &ContentPack,
    stage: Option<(usize, &gm_core::build::StageDef)>,
    goal: Option<&GoalFacts>,
    platform: Platform,
) -> Option<TrackerFacts> {
    if pack.stages.is_empty() {
        return None;
    }
    let Some((index, stage)) = stage else {
        // The journey is walked: what the world offers now.
        return Some(TrackerFacts {
            title: find("stage", "after", "name")?.to_string(),
            task: find("stage", "after", "do")?.to_string(),
            ..TrackerFacts::default()
        });
    };
    // The own part while this stage's fight is on, as the zone says it; once it is won and
    // the wash is left, that is the task.
    let part = o.hud.part_of(&stage.trial);
    let washing = part
        .filter(|part| part.over)
        .and_then(|_| find("stage", &stage.key, "do_2"));
    // A teacher's round says what it wants, and which it is (his fight is one's own alone:
    // there is no part of it to tell).
    let round = part.and_then(|part| o.round_task(part, platform));
    let (asked, which) = round.unzip();
    Some(TrackerFacts {
        title: find("stage", &stage.key, "name")
            .unwrap_or(&stage.name)
            .to_string(),
        count: Some(pack.in_part(index)),
        task: asked
            .or_else(|| washing.map(str::to_string))
            .or_else(|| crate::words::objective(&stage.key, &stage.zone, &o.zone_name))
            .unwrap_or_else(|| stage.task.clone()),
        notes: o.hud.order.notes(),
        keys: Vec::new(),
        question: None,
        share: match which {
            Some(line) => Some(ShareFacts { line, bar: None }),
            None => part.filter(|part| !part.over).map(ShareFacts::of),
        },
        earns: earns(o, pack, stage),
        place: goal.map(|g| (g.name.clone(), g.far())),
    })
}

/// What a stage's pass gives, as the table words it (`stage.<key>.gives`), with the
/// ability it opens for this body and this weapon where that is known.
fn earns(
    o: &Online,
    pack: &ContentPack,
    stage: &gm_core::build::StageDef,
) -> Option<(Option<String>, &'static str, String)> {
    use gm_core::build::opens;
    // (Nothing is earned at the arrival: what one has, one came with.)
    let gives = find("stage", &stage.key, "gives").filter(|gives| !gives.is_empty())?;
    let build = &o.client.as_ref()?.sheet.build;
    let (kind, index) = if stage.opens & opens::SECOND != 0 {
        ("second", Some(o.worn.secondary.unwrap_or(build.secondary)))
    } else if stage.opens & opens::SPELL != 0 {
        ("spell", o.worn.spell)
    } else if stage.opens & opens::SIGNATURE != 0 {
        ("signature", o.worn.essence)
    } else {
        // (Coin, or the way on: no thing with a picture. It had the flask that stands in
        // for one, under "The way to the Warden".)
        return Some((None, "", gives.to_string()));
    };
    let cell = cell_name(kind);
    let Some(def) = index.and_then(|i| pack.abilities.get(i as usize)) else {
        // Nothing to name: what the pass gives all the same, where this weapon brings nothing
        // to the cell (a bow or a gun in First Person has no Weapon skill); or the cell alone
        // (the Essence's form is chosen at the rite).
        let none = find("stage", &stage.key, "gives_none");
        return Some((None, kind, none.unwrap_or(cell).to_string()));
    };
    let name = crate::words::ability_name(&def.key, &def.ability.name);
    Some((
        Some(def.key.clone()),
        kind,
        gm_words::fill(
            gives,
            &[("unlock", name.as_str().into()), ("cell", cell.into())],
        ),
    ))
}

fn gun_facts(c: &ClientState, scoped: bool) -> Option<GunFacts> {
    let (f, g) = c.mover.gun_in_hand(&c.sheet.kit)?;
    let cone = gm_core::sim::cone_deg(
        f,
        c.sheet.derived.max_speed,
        &c.mover,
        g,
        c.mover.crouched,
        scoped,
        g.spray,
        c.tick,
    );
    Some(GunFacts {
        cone,
        magazine: g.magazine,
        reserve: g.reserve,
        low: (g.magazine as u32) * 2 < f.magazine as u32 || g.magazine == 0,
        reloading: c.mover.reloading(c.tick),
    })
}

/// The lines of a cell's tip: its name; what it is and when it is back; what it does;
/// its rules in plain numbers. A locked one: where it is earned, and how.
fn cell_tip(o: &Online, c: &ClientState, pack: &ContentPack, cell: &HotbarCell) -> ui::TipLines {
    let mut lines = vec![(cell.name.clone(), ui::TEXT)];
    if cell.locked() {
        let stage = cell.earned_at.as_deref();
        let at = stage.map(stage_place).unwrap_or_default();
        let how = match stage {
            Some(ALTAR) => Some(w(W::RiteLateLead)),
            _ => stage.and_then(|key| find("stage", key, "do")),
        };
        lines.push(match how {
            Some(how) if !at.is_empty() => (
                format!(
                    "{}: {how}",
                    say(W::CellstateLockedAt, &[("stage", at.as_str().into())])
                ),
                ui::FAINT,
            ),
            _ => (w(W::CellstateLocked).to_string(), ui::FAINT),
        });
        return lines;
    }
    if cell.count.is_some() {
        if let Some(line) = find("item", &cell.ability, "line") {
            lines.push((line.to_string(), ui::FAINT));
        }
        return lines;
    }
    let def = pack.abilities.iter().find(|d| d.key == cell.ability);
    let mut kind = cell_name(cell.kind).to_string();
    if let Some(def) = def {
        kind += w(W::RulesJoin);
        kind += w(crate::teach::How::goes(&def.ability));
    }
    lines.push((kind, ui::FAINT));
    if let Some(line) = find("ability", &cell.ability, "line") {
        lines.push((line.to_string(), ui::TEXT));
    }
    if let Some(def) = def {
        let rules = crate::describe::rules_line(def, c.rate);
        if !rules.is_empty() {
            lines.push((rules, ui::FAINT));
        }
    }
    let _ = o;
    lines
}

/// Where a stage is earned, inside a sentence: `the Yard`, `the Rite`.
pub(crate) fn stage_place(stage: &str) -> String {
    find("place", stage, "the")
        .map(str::to_string)
        .or_else(|| (stage == gm_net::control::RITE).then(|| w(W::BindingTheAct).to_string()))
        .or_else(|| find("stage", stage, "name").map(str::to_string))
        .unwrap_or_default()
}
