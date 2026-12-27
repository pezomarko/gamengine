use super::*;
use crate::teach::{Attack, Cell, Facts, Guard, How};
use gm_core::build::StageDef;
use gm_core::vocab::{Guard as GuardVerb, Mode, Verb};
use gm_net::control::{ARRIVAL, Doing, Journey, MomentKind, RITE};

/// The healing kit's template, as the content names it (MODES.md 11.3).
const KIT: &str = "kit";
/// How far a creature is one that may matter, in the engine's units (25 m).
const SIGHT: f32 = 800.0;
/// A shrine or an altar this near is one to go to, in the engine's units (30 m): the
/// room's own.
const SHRINE_NEAR: f32 = 960.0;
/// Blows were traded this lately, or one was swung at the body: a fight is on.
const FIGHT_SECS: f32 = 4.0;
/// A creature's blow under way this near, by one that faces the body, is meant for it: in
/// the engine's units (8 m), and the cosine of the angle (60 degrees).
const SWING_NEAR: f32 = 256.0;
const SWING_FACES: f32 = 0.5;
/// An effect with less than this left is gone before a sentence about it is read.
const LASTING_MS: u32 = 3000;

/// The creatures round the body, by kind: what a lesson is about.
#[derive(Default)]
struct Near {
    dummy: Option<(String, f32)>,
    /// The nearest of any kind.
    enemy: Option<(String, f32)>,
    /// How far one that fights is from seeing the body, and how many see it.
    foe: Option<f32>,
    foes: usize,
    /// One that fights has a blow under way at the body.
    swing: bool,
}

pub(super) fn kit_cell(cells: &[HotbarCell]) -> Option<&HotbarCell> {
    cells
        .iter()
        .find(|c| c.ability == KIT && c.state != "empty")
}

/// The bar's cell of this kind, when it is earned.
fn cell(o: &Online, cells: &[HotbarCell], kind: &str) -> Option<Cell> {
    let pack = o.pack.as_ref()?;
    let c = cells.iter().find(|c| c.kind == kind && !c.locked())?;
    let ability = pack.abilities.iter().find(|d| d.key == c.ability);
    // (A weapon's cell of the gun style is lit while it is in hand: that is not a use.)
    let in_hand = matches!(c.action, keys::Action::Weapon(_));
    Some(Cell {
        name: c.name.clone(),
        action: c.action,
        how: ability.map_or(How::Alone, |d| How::of(&d.ability)),
        used: matches!(c.state, "cooling" | "using") || (c.state == "active" && !in_hand),
    })
}

/// What the weapon in hand asks for before it hits.
fn attack(c: &ClientState) -> Attack {
    let kit = &c.sheet.kit;
    match c.mover.in_hand(kit).map(|i| &kit.abilities[i as usize]) {
        Some(a) if a.firearm.as_ref().is_some_and(|f| f.scope > 1) => Attack::Scoped,
        Some(a) if a.shoots() => Attack::Shot,
        _ => Attack::Close,
    }
}

/// A blow of the own hand's is running. (Read from the body and not from the attack's cell:
/// a weapon that chains turns its cell to the next blow, ready, as the first begins.)
fn striking(c: &ClientState) -> bool {
    let blow = |s: &gm_core::vocab::Step| matches!(s.verb, Verb::MeleeArc(_));
    c.mover.script.as_ref().is_some_and(|script| {
        let kit = &c.sheet.kit;
        let ability = kit.abilities.get(script.ability as usize);
        ability.is_some_and(|a| a.steps.iter().any(blow))
    })
}

/// How far the nearest of the squad is who has lost a tenth of his health or more.
fn wounded(o: &Online, c: &ClientState) -> Option<f32> {
    let bodies = c.others_at(c.render_tick(0.0));
    let hurt = bodies.iter().filter(|e| {
        let mate = o.squad.iter().find(|m| m.id == e.id);
        let part = mate
            .zip(e.health)
            .map(|(m, h)| h as f32 / m.max_health.max(1) as f32);
        e.alive() && part.is_some_and(|part| part < 0.9)
    });
    hurt.map(|e| (e.pos - c.mover.mv.origin).length())
        .min_by(f32::total_cmp)
}

/// The character has passed a stage that is a fight.
fn fought(j: &Journey, pack: &ContentPack) -> bool {
    let fight = |s: &StageDef| s.trial != ARRIVAL && s.trial != RITE;
    pack.stages.iter().any(|s| fight(s) && j.has(&s.trial))
}

/// The cells it has passed one more stage with than the one that opened them.
fn used_to(j: &Journey, pack: &ContentPack) -> u8 {
    let stages = pack.stages.iter().enumerate();
    stages.fold(0, |cells, (i, s)| {
        let later = pack.stages[i + 1..].iter().any(|s| j.has(&s.trial));
        cells | if later { s.opens } else { 0 }
    })
}

/// The body's kit has a dash the jump's key would dodge with, ready or not.
fn dashes(kit: &gm_core::build::Kit) -> bool {
    let slots = kit.actives.iter().flatten();
    let mut skills = slots.filter_map(|slot| kit.abilities.get(*slot as usize));
    skills.any(keys::dodges)
}

fn guard(c: &ClientState, cells: &[HotbarCell]) -> Option<Guard> {
    let kit = &c.sheet.kit;
    let ability = &kit.abilities[kit.guard? as usize];
    let name = cells.iter().find(|c| c.kind == "guard")?.name.clone();
    let parry = |s: &gm_core::vocab::Step| matches!(s.verb, Verb::Guard(GuardVerb::Parry(_)));
    Some(Guard {
        name,
        parry: ability.steps.iter().any(parry),
        up: c.mover.guard != gm_core::sim::GuardState::None,
    })
}

/// The harmful effect with the longest to go, as one says that one is it ("You are Bleeding",
/// "full of venom"). One that no time takes off is only spoken of where a shrine is near: the
/// other lesson says that it runs out.
fn harm(c: &ClientState, shrine: bool) -> Option<String> {
    let left = |s: &gm_core::status::StatusSlot| {
        let ticks = gm_core::sim::tick_delta(s.until, c.tick).max(0) as u32;
        c.rate.ticks_to_ms(ticks)
    };
    let slot = c
        .mover
        .statuses
        .active()
        .filter(|s| {
            s.status
                .is_some_and(|s| !s.is_boon() && (shrine || !s.lingers()))
                && left(s) > LASTING_MS
        })
        .max_by_key(|s| left(s))?;
    let key = slot.status?.name();
    let being = gm_words::find("status", key, "being");
    being
        .or_else(|| gm_words::find("status", key, "name"))
        .map(str::to_string)
}

impl App {
    /// The creatures round the own body, by kind.
    fn creatures_near(o: &Online, c: &ClientState, pack: &ContentPack) -> Near {
        let mut near = Near::default();
        // (One that strikes nobody first, the Yard's teacher, is a foe to his pupil alone.)
        let teacher = o.hud.taught.filter(|_| o.hud.in_a_round()).map(|t| t.by);
        for e in c.others_at(c.render_tick(0.0)) {
            let Some(BodyKind::Creature { def }) = o.kinds.get(&e.id) else {
                continue;
            };
            let way = c.mover.mv.origin - e.pos;
            let far = way.length();
            match pack.creatures.get(*def as usize) {
                Some(d) if e.alive() && !d.npc && far <= SIGHT => {
                    if near.enemy.as_ref().is_none_or(|(_, was)| far < *was) {
                        near.enemy = Some((whom(o, e.id), far));
                    }
                    if !d.still {
                        let (sin, cos) = e.yaw.to_radians().sin_cos();
                        let faces = way.x * cos + way.y * sin >= SWING_FACES * far;
                        near.swing |= e.acting != 0 && far <= SWING_NEAR && faces;
                    }
                    if !d.still && (d.sight > 0.0 || teacher == Some(e.id)) {
                        let unseen = far - d.sight;
                        near.foes += usize::from(unseen <= 0.0);
                        near.foe = Some(near.foe.map_or(unseen, |was| was.min(unseen)));
                    } else if d.still && near.dummy.as_ref().is_none_or(|(_, was)| far < *was) {
                        near.dummy = Some((whom(o, e.id), far));
                    }
                }
                _ => {}
            }
        }
        near
    }

    /// A fight is on: blows were traded with a creature that fights, or with somebody, or one
    /// was swung at the body, a moment ago; an encounter the body is in goes on; its squad
    /// fights. (Until 2026-12-25 the blows traded alone were it, and in the pause of one the
    /// lesson about the build came up under a mace.)
    fn in_a_fight(&self, o: &Online, pack: &ContentPack) -> bool {
        let still = |id: &u32| {
            matches!(o.kinds.get(id), Some(BodyKind::Creature { def })
                if pack.creatures.get(*def as usize).is_some_and(|d| d.still))
        };
        let traded = o.hud.fought.is_some_and(|(id, at)| {
            // (Seconds of the game: at a slower pace the blows lie further apart.)
            !still(&id) && at.elapsed().as_secs_f32() * o.pace < FIGHT_SECS
        });
        let moments = &self.screens.moments;
        let swung = moments
            .since_swung(self.clock.game.secs())
            .is_some_and(|secs| secs < FIGHT_SECS);
        let doing = |m: &gm_net::control::SquadEntry| matches!(m.doing, Doing::Fight(_));
        traded || swung || moments.fight_on() || o.squad.iter().any(doing)
    }

    /// What the lessons are judged by this frame; `open`: their lane is drawn.
    fn lesson_facts(&self, open: bool) -> Option<Facts> {
        let o = self.online.as_ref()?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let cells = shown_cells(o);
        let near = Self::creatures_near(o, c, pack);
        let time = self.clock.started.elapsed().as_secs_f32();
        // (Who has had the way to a stage shown knows what the tracker is: `way_to`.)
        let way = o.hud.way_to.is_some();
        let goal = (!way).then(|| way_now(o, &self.hud_kept.marks)).flatten();
        let style = c.sheet.kit.mode;
        let picked = self.rpg.target.filter(|_| style == Mode::Rpg);
        let part = |now: f32, whole: f32| (now / whole.max(1.0)).clamp(0.0, 1.0);
        let d = &c.sheet.derived;
        let journey = o.hud.journey.as_ref();
        let struck = |j: &Journey| j.has(ARRIVAL);
        let fingers = self.pointer.fingers.seen;
        let by = |points: &[Vec3]| {
            let far = |at: &Vec3| (*at - c.mover.mv.origin).length();
            points.iter().any(|at| far(at) <= SHRINE_NEAR)
        };
        let rite_left = |j: &gm_net::control::Journey| {
            let next = pack.current_stage(&j.passed);
            !j.bound && next.is_some_and(|(_, s)| s.trial == gm_net::control::RITE)
        };
        let shrine = by(&self.shrines);
        Some(Facts {
            time,
            style,
            platform: self.hands().platform,
            open,
            banner: self.screens.notices.announcing(),
            alive: c.own_alive,
            held: fingers || style == Mode::Rpg || self.pointer.grabbed,
            at: c.mover.mv.origin,
            touched: !self.input.keys.is_empty()
                || !self.input.mouse.is_empty()
                || self.pointer.fingers.down(),
            dash: style == Mode::Action && dashes(&c.sheet.kit),
            known: journey.is_some(),
            struck: o.hud.struck || journey.is_some_and(struck),
            fought: journey.is_some_and(|j| fought(j, pack)),
            used_to: journey.map_or(0, |j| used_to(j, pack)),
            attack: attack(c),
            striking: striking(c),
            dummy: near.dummy,
            enemy: near.enemy,
            foe: near.foe,
            foes: near.foes,
            swing: near.swing,
            fighting: near.swing || self.in_a_fight(o, pack),
            health: part(c.own_health.max(0) as f32, d.health as f32),
            stamina: part(c.mover.stamina, d.stamina),
            mana: part(c.mover.focus, d.focus),
            guard: guard(c, &cells),
            body: cell(o, &cells, "skill"),
            second: cell(o, &cells, "second"),
            weapon: cell(o, &cells, "spell"),
            signature: cell(o, &cells, "signature"),
            kit: kit_cell(&cells).and_then(|kit| cell(o, std::slice::from_ref(kit), "item")),
            seated: c.mover.seated(),
            reloading: c.mover.reloading(c.tick),
            target: picked,
            friend: picked.is_some_and(|id| side_of(o, id, 0) == BodySide::Friend),
            wounded: wounded(o, c),
            harm: harm(c, shrine),
            shrine,
            way,
            goal: goal.and_then(|(_, goal)| Some(goal?.dist)),
            opened: journey.is_some_and(|j| {
                let opened = |s: &gm_core::build::StageDef| s.opens != 0 && j.has(&s.trial);
                pack.stages.iter().any(opened)
            }),
            unbound: journey.is_some_and(|j| !j.bound),
            sheet: self
                .screens
                .character_page
                .as_ref()
                .is_some_and(|page| page.tab == Tab::Me),
            altar: by(&self.altars) && journey.is_some_and(rite_left),
            map: keys::screen_key(keys::Action::OpenJourney).is_some(),
            rack: self.rack_near(),
            journey: self.screens.journey.is_some(),
        })
    }

    /// What the zone tells that ends a lesson or makes one due: the own parry, a blow on the
    /// own guard, the own blow's "Weak!". Heard here and not where a hit is shown: that
    /// waits for the picture of the blow, which no lesson needs.
    pub(super) fn lessons_heard(&mut self, msg: &FromZone) {
        let Some(o) = &self.online else { return };
        let Some(me) = o.client.as_ref().map(|c| c.my_id) else {
            return;
        };
        let enemy = |id: u32| side_of(o, id, 0) != BodySide::Friend;
        // (Whom a blow of his wounded that he did not mean to: friendly fire is always on,
        // VOCABULARY.md 8, and the number over a friend is an enemy's.)
        let own = match *msg {
            FromZone::Hit {
                attacker,
                target,
                amount: 1..,
                ..
            } if attacker == me && target != me && !enemy(target) => Some(whom(o, target)),
            _ => None,
        };
        let lessons = &mut self.screens.lessons;
        match *msg {
            FromZone::Moment {
                kind: MomentKind::Parried,
                ..
            } => lessons.parried(),
            FromZone::Hit {
                target, absorbed, ..
            } if target == me => {
                if absorbed > 0 {
                    lessons.blocked();
                }
            }
            FromZone::Hit {
                attacker,
                target,
                amount: 1..,
                matchup,
                ..
            } if attacker == me && enemy(target) => {
                lessons.landed();
                if let Some(strong) = matchup {
                    lessons.tagged(strong);
                }
            }
            _ => {}
        }
        if let Some(name) = own {
            lessons.struck_own(name);
        }
    }

    /// A frame of the lessons (CLIENT.md 4.10), before the lanes are drawn: for a character
    /// of the hub's with a person at the client (nobody learns from a run on autopilot).
    pub(super) fn lessons_frame(&mut self, open: bool) {
        if self.session.character.is_none() || !self.returns_to_screens() || !self.in_zone() {
            return;
        }
        let who = self.opts.name.as_str();
        if !self
            .screens
            .lessons
            .wants(who, self.style(), &self.settings.taught)
        {
            return;
        }
        let Some(facts) = self.lesson_facts(open) else {
            return;
        };
        if facts.swing {
            self.screens.moments.swung(self.clock.game.secs());
        }
        let (lessons, notices) = (&mut self.screens.lessons, &mut self.screens.notices);
        lessons.frame(who, &facts, &mut self.settings.taught, notices);
        if open && facts.alive {
            self.meet_squad();
        }
    }

    /// Whether the chat's plate gives way to the lesson that is up: a low frame has no
    /// room for both and the prompt (CLIENT.md 4.10).
    pub(super) fn chat_folds(&self, at: &crate::notice::HudLayout) -> bool {
        at.low && self.screens.notices.teaching().is_some() && self.screens.chat.folds()
    }
}
