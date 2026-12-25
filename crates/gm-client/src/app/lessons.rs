use super::*;
use crate::teach::{Attack, Cell, Facts, Guard, How};
use gm_core::vocab::{Guard as GuardVerb, Mode, Verb};
use gm_net::control::MomentKind;

/// The healing kit's template, as the content names it (MODES.md 11.3).
const KIT: &str = "kit";
/// How far a creature is one that may matter, in the engine's units (25 m).
const SIGHT: f32 = 800.0;
/// A shrine this near is one to go to, in the engine's units (30 m): the room's own.
const SHRINE_NEAR: f32 = 960.0;
/// Blows were traded this lately: a fight is on.
const FIGHT_SECS: f32 = 4.0;
/// An effect with less than this left is gone before a sentence about it is read.
const LASTING_MS: u32 = 3000;

/// The creatures round the body, by kind: what a lesson is about.
#[derive(Default)]
struct Near {
    dummy: Option<(String, f32)>,
    /// How far one that fights is from seeing the body, and how many see it.
    foe: Option<f32>,
    foes: usize,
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
        for e in c.others_at(c.render_tick(0.0)) {
            let Some(BodyKind::Creature { def }) = o.kinds.get(&e.id) else {
                continue;
            };
            let far = (e.pos - c.mover.mv.origin).length();
            match pack.creatures.get(*def as usize) {
                Some(d) if e.alive() && !d.npc && far <= SIGHT => {
                    if !d.still {
                        let unseen = far - d.sight;
                        near.foes += usize::from(unseen <= 0.0);
                        near.foe = Some(near.foe.map_or(unseen, |was| was.min(unseen)));
                    } else if near.dummy.as_ref().is_none_or(|(_, was)| far < *was) {
                        near.dummy = Some((whom(o, e.id), far));
                    }
                }
                _ => {}
            }
        }
        near
    }

    /// The own body trades blows with a creature that fights, or with somebody.
    fn in_a_fight(o: &Online, pack: &ContentPack) -> bool {
        let still = |id: &u32| {
            matches!(o.kinds.get(id), Some(BodyKind::Creature { def })
                if pack.creatures.get(*def as usize).is_some_and(|d| d.still))
        };
        o.hud
            .fought
            .is_some_and(|(id, at)| !still(&id) && at.elapsed().as_secs_f32() < FIGHT_SECS)
    }

    /// What the lessons are judged by this frame; `open`: their lane is drawn.
    fn lesson_facts(&self, open: bool) -> Option<Facts> {
        let o = self.online.as_ref()?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let cells = shown_cells(o);
        let near = Self::creatures_near(o, c, pack);
        // (Who has had the way to a stage shown knows what the tracker is: `way_to`.)
        let shown = o.hud.way_to.is_some();
        let goal = (!shown).then(|| way_now(o, &self.hud_kept.marks)).flatten();
        let style = c.sheet.kit.mode;
        let part = |now: f32, whole: f32| (now / whole.max(1.0)).clamp(0.0, 1.0);
        let d = &c.sheet.derived;
        let journey = o.hud.journey.as_ref();
        let struck = |j: &gm_net::control::Journey| j.has(gm_net::control::ARRIVAL);
        let fingers = self.pointer.fingers.seen;
        let shrine = self
            .shrines
            .iter()
            .any(|at| (*at - c.mover.mv.origin).length() <= SHRINE_NEAR);
        Some(Facts {
            time: self.clock.started.elapsed().as_secs_f32(),
            style,
            platform: self.hands().platform,
            open,
            banner: self.screens.notices.announcing(),
            alive: c.own_alive,
            held: fingers || style == Mode::Rpg || self.pointer.grabbed,
            view: (self.sim.yaw, self.sim.pitch),
            at: c.mover.mv.origin,
            known: journey.is_some(),
            struck: o.hud.struck || journey.is_some_and(struck),
            attack: attack(c),
            striking: striking(c),
            dummy: near.dummy,
            foe: near.foe,
            foes: near.foes,
            fighting: Self::in_a_fight(o, pack),
            health: part(c.own_health.max(0) as f32, d.health as f32),
            stamina: part(c.mover.stamina, d.stamina),
            mana: part(c.mover.focus, d.focus),
            guard: guard(c, &cells),
            body: cell(o, &cells, "skill"),
            second: cell(o, &cells, "second"),
            weapon: cell(o, &cells, "spell"),
            signature: cell(o, &cells, "signature"),
            kit: cells
                .iter()
                .find(|c| c.ability == KIT && c.state != "empty")
                .and_then(|kit| cell(o, std::slice::from_ref(kit), "item")),
            seated: c.mover.seated(),
            reloading: c.mover.reloading(c.tick),
            target: self.rpg.target.filter(|_| style == Mode::Rpg),
            harm: harm(c, shrine),
            shrine,
            squad: o.squad.len(),
            goal: goal.and_then(|(_, far)| far),
            opened: journey.is_some_and(|j| {
                let opened = |s: &gm_core::build::StageDef| s.opens != 0 && j.has(&s.trial);
                pack.stages.iter().any(opened)
            }),
            unbound: journey.is_some_and(|j| !j.bound),
            sheet: self.screens.character_page.is_some(),
            map: keys::screen_key(keys::Action::OpenJourney).is_some(),
        })
    }

    /// What the zone tells that ends a lesson or makes one due: the own parry, a blow on the
    /// own guard, the own blow's "Weak!". Heard here and not where a hit is shown: that
    /// waits for the picture of the blow, which no lesson needs.
    pub(super) fn lessons_heard(&mut self, msg: &FromZone) {
        let me = self.online.as_ref().and_then(|o| o.client.as_ref());
        let Some(me) = me.map(|c| c.my_id) else {
            return;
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
                amount: 1..,
                matchup: Some(strong),
                ..
            } if attacker == me => lessons.tagged(strong),
            _ => {}
        }
    }

    /// A frame of the lessons (CLIENT.md 4.10), before the lanes are drawn: for a character
    /// of the hub's with a person at the client (nobody learns from a run on autopilot).
    pub(super) fn lessons_frame(&mut self, open: bool) {
        if self.session.character.is_none() || !self.returns_to_screens() || !self.in_zone() {
            return;
        }
        let who = self.opts.name.as_str();
        if !self.screens.lessons.wants(who, &self.settings.taught) {
            return;
        }
        let Some(facts) = self.lesson_facts(open) else {
            return;
        };
        let (lessons, notices) = (&mut self.screens.lessons, &mut self.screens.notices);
        lessons.frame(who, &facts, &mut self.settings.taught, notices);
    }

    /// Whether the chat's plate gives way to the lesson that is up: a low frame has no
    /// room for both and the prompt (CLIENT.md 4.10).
    pub(super) fn chat_folds(&self, at: &crate::notice::HudLayout) -> bool {
        at.low && self.screens.notices.teaching().is_some() && self.screens.chat.folds()
    }
}
