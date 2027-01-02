use super::*;

/// How long a cell a stage just opened stays lit (LOOK.md 3.2).
pub(crate) const NEW_SECS: f32 = 4.0;
/// How long the one fought keeps its plate after the last blow either way (LOOK.md 3.4).
pub(crate) const FOUGHT_SECS: f32 = 8.0;

/// What the HUD keeps of a zone between frames (LOOK.md 3): where the character stands on
/// its journey, the cell a stage just opened, whom the own body last fought, the own part
/// of the fight under way, and a stage whose way was asked for.
#[derive(Default)]
pub(crate) struct HudState {
    /// As the zone last said (`FromZone::Journey`); `None` before it has.
    pub journey: Option<gm_net::control::Journey>,
    /// The cells a pass just opened (bits of `gm_core::build::opens`), and when.
    pub fresh: Option<(u8, Instant)>,
    /// The body the own hand last hit, or that last hit the own body, and when.
    pub fought: Option<(u32, Instant)>,
    /// The harmful statuses the own hand may have put on the bodies it hit, each until
    /// when (`kit_puts`): the time the plate of the one fought says of a status that the
    /// zone says the body has.
    pub put: Vec<(u32, gm_core::vocab::Status, Instant)>,
    /// The own part in the fight that is on, as the zone last said it (`FromZone::Part`);
    /// `None` while no stage's rule applies to a fight of this body's.
    pub part: Option<gm_net::control::TakingPart>,
    /// The stage whose goal the waypoint leads to in place of the current one's (the
    /// journey map's "Show me the way"); gone once that stage is passed.
    pub way_to: Option<String>,
    /// The own hand has landed a blow on a training dummy in this zone: the journey's first
    /// stage is done by that (START.md 5), whether or not the zone has said so yet.
    pub struck: bool,
    /// What the Yard's teacher said last (START.md 5).
    pub taught: Option<Taught>,
    /// The steps after the journey the character has been shown (`after.rs`), by their keys.
    pub shown: Vec<String>,
    /// What the smith would make of what is carried, while the step to him is on.
    pub smith: super::smith::Smith,
    /// The rooms filling again (START.md 5, "In order").
    pub order: OrderState,
    /// The sentence of a land's gate shut to the character within reach of the own body
    /// (`said.gate_<key>`; docs/WORLD.md, "A gate that opens by the journey"), this frame.
    pub gate: Option<&'static str>,
    /// A person of the place spoken to: who, its line, and when (WORLD.md 16, "A person who
    /// speaks").
    pub said: Option<(u32, String, Instant)>,
    /// What each giver of quests says at `E` next, by his role (START.md 5, "Any giver's
    /// quests"); the quests heard or advanced on this connection, the last last
    /// (`quests::shown` picks the block under the objective from them); and the role of the
    /// person at whose `E` a quest was heard last, while that `E` is the last one (what it
    /// writes does not take the block from the quest it heard).
    pub talks: Vec<(String, crate::quests::Talk)>,
    pub asked: Vec<String>,
    pub spoke: Option<String>,
    /// The raid's keys as the tracker has shown them, and when the place closes (START.md 5,
    /// "Doors").
    pub keys: Keys,
    pub closes: Option<Instant>,
    /// The zone's tick at which this client first knew the place: a room that was down by
    /// then fell before he came.
    pub came: Option<u32>,
    pub won: Won,
    pub kills: u32,
    pub deaths: u32,
}

/// Whether a body only stands and takes blows (a training dummy): what the first lesson asks
/// for.
fn is_dummy(o: &Online, id: u32) -> bool {
    let def = match (o.kinds.get(&id), &o.pack) {
        (Some(BodyKind::Creature { def }), Some(pack)) => pack.creatures.get(*def as usize),
        _ => None,
    };
    def.is_some_and(|d| d.still && !d.npc)
}

impl HudState {
    pub(crate) fn in_another_zone(self) -> HudState {
        HudState {
            journey: self.journey,
            fresh: self.fresh,
            way_to: self.way_to,
            struck: self.struck,
            shown: self.shown,
            smith: self.smith,
            ..HudState::default()
        }
    }

    pub(crate) fn killed(&mut self, me: Option<u32>, victim: u32, killer: u32) {
        self.kills += u32::from(me == Some(killer) && victim != killer);
        self.deaths += u32::from(me == Some(victim));
    }

    /// A pass opened these cells: lit from now on for `NEW_SECS`, beside what is lit still
    /// (the rite tells of the signature and, in the same breath, of the arena).
    pub(crate) fn light(&mut self, cells: u8) {
        self.fresh = Some((self.fresh_cells() | cells, Instant::now()));
    }

    /// The cells lit as just earned (bits of `opens`), for `NEW_SECS` after their pass.
    pub(crate) fn fresh_cells(&self) -> u8 {
        match self.fresh {
            Some((cells, at)) if at.elapsed().as_secs_f32() < NEW_SECS => cells,
            _ => 0,
        }
    }

    /// The body whose plate stands in the top middle outside the Classic style: the one
    /// the own hand hit or was hit by in the last `FOUGHT_SECS`.
    pub(crate) fn fought_now(&self) -> Option<u32> {
        self.fought
            .filter(|(_, at)| at.elapsed().as_secs_f32() < FOUGHT_SECS)
            .map(|(id, _)| id)
    }
}

impl HudState {
    /// A word of a hit of the own hand's on the body `on`, whose statuses are `mask` in the
    /// newest snapshot: what its kit (`puts`, `kit_puts`) may have put there, and until when.
    /// The pulse of a harm the own hand put there is a word of the own hand too: a word that
    /// may be one (`a_pulse`) begins no time again that is counted already, of a status the
    /// body has (a burn that did stood at its first second until it was gone). What it costs:
    /// a blow that lands on a pulse's tick begins only what it newly puts there.
    pub(crate) fn put_by(
        &mut self,
        (on, word): (u32, &crate::fx::Word),
        mask: u32,
        puts: &[(gm_core::vocab::Status, u32)],
        rate: TickRate,
        now: Instant,
    ) {
        // (What is over is kept for its last pulse's word, which may come a little after.)
        let late = std::time::Duration::from_secs(2);
        self.put.retain(|(.., until)| *until + late > now);
        let pulse = super::online::a_pulse(word, mask, rate);
        for (status, ticks) in puts {
            let counts = |(body, s, _): &(u32, gm_core::vocab::Status, Instant)| {
                (*body, *s) == (on, *status)
            };
            if pulse && mask & (1 << status.index()) != 0 && self.put.iter().any(counts) {
                continue;
            }
            let lasts = std::time::Duration::from_millis(rate.ticks_to_ms(*ticks) as u64);
            self.put.retain(|put| !counts(put));
            self.put.push((on, *status, now + lasts));
        }
    }

    /// A teacher has the own body for his pupil, and a round of his is on.
    pub(crate) fn in_a_round(&self) -> bool {
        self.part.as_ref().is_some_and(|part| part.round.is_some())
    }

    /// The own part in the fight of `trial`, while that fight is on or waits for the wash:
    /// **the zone's word and nothing else** (START.md 5). The client counts nothing itself
    /// (what counts is the zone's ledger's alone to know) and keeps nothing: a fight that is
    /// over leaves no part of it on the tracker. (The last verdict's stood there until
    /// 2026-12-24, through the next room's fight.)
    pub(crate) fn part_of(&self, trial: &str) -> Option<&gm_net::control::TakingPart> {
        self.part.as_ref().filter(|part| part.key == trial)
    }
}

/// The zone's words to the HUD (the handlers of `app/online.rs` call these and nothing of
/// the HUD's is decided there).
impl App {
    /// `FromZone::Journey`: where the character stands.
    pub(in crate::app) fn hud_journey(&mut self, journey: gm_net::control::Journey) {
        if let Some(o) = self.online.as_mut() {
            if o.hud
                .way_to
                .as_ref()
                .is_some_and(|stage| journey.passed.contains(stage))
            {
                o.hud.way_to = None;
            }
            o.hud.journey = Some(journey);
        }
    }

    /// `FromZone::Unlocked`: a pass opened cells of the kit: lit for a moment.
    pub(in crate::app) fn hud_unlocked(&mut self, cell: u8) {
        if let Some(o) = self.online.as_mut() {
            o.hud.light(cell);
        }
    }

    /// `FromZone::Part`: the own part in the fight that is on, or that no rule applies any
    /// more.
    pub(in crate::app) fn hud_part(&mut self, part: Option<gm_net::control::TakingPart>) {
        if let Some(o) = self.online.as_mut() {
            o.hud.part = part;
        }
    }

    /// A word of a hit, as it comes: of the own hand's on one that is no friend, what it may
    /// have put there (`HudState::put_by`).
    pub(in crate::app) fn hud_put(&mut self, word: &crate::fx::Word) {
        let crate::fx::Said::Hit { on, .. } = word.said else {
            return;
        };
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = o.client.as_ref().filter(|c| c.my_id == word.by) else {
            return;
        };
        if on == word.by || side_of(o, on, 0) == BodySide::Friend {
            return;
        }
        let newest = c.tracks().get(&on).and_then(|t| t.samples.back());
        let mask = newest.map_or(0, |(_, e)| e.status);
        let puts = kit_puts(&c.sheet.kit);
        o.hud
            .put_by((on, word), mask, &puts, o.rate, Instant::now());
    }

    /// `FromZone::Hit`: whom the own body fights.
    pub(in crate::app) fn hud_hit(&mut self, attacker: u32, target: u32, amount: u16) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(me) = o.client.as_ref().map(|c| c.my_id) else {
            return;
        };
        // (A blow that met one of the own side is an accident: nobody is fought.)
        let friend = |id: u32| side_of(o, id, 0) == BodySide::Friend;
        if attacker == me && target != me {
            let missed = friend(target);
            o.hud.struck |= amount > 0 && is_dummy(o, target);
            if !missed {
                o.hud.fought = Some((target, Instant::now()));
            }
        } else if target == me && attacker != 0 && attacker != me {
            // The one the own hand is at keeps its plate while it is fought.
            let mine = o.hud.fought_now().filter(|id| *id != attacker);
            if mine.is_none() {
                o.hud.fought = Some((attacker, Instant::now()));
            }
        }
    }
}
