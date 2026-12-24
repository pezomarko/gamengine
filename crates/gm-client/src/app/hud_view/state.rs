use super::*;

/// How long a cell a stage just opened stays lit (LOOK.md 3.2).
pub(crate) const NEW_SECS: f32 = 4.0;
/// How long the one fought keeps its plate after the last blow either way (LOOK.md 3.4).
pub(crate) const FOUGHT_SECS: f32 = 8.0;
/// How long after the own body was seen acting an ability a blow is still read as its.
const CAST_SECS: f32 = 3.0;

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
    pub tally: Tally,
    /// The stage whose goal the waypoint leads to in place of the current one's (the
    /// journey map's "Show me the way"); gone once that stage is passed.
    pub way_to: Option<String>,
    /// The element of the ability the own body last acted, and when it was seen acting
    /// it: what a number's "Weak!" is judged by.
    pub cast: Option<(gm_core::matrix::Element, Instant)>,
    /// The own hand has landed a blow in this zone: the journey's first stage is done
    /// by that (START.md 5), whether or not the zone has said so yet.
    pub struck: bool,
}

impl HudState {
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

/// Whose a body is, for the own part of a fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Whose {
    /// The own body.
    Own,
    /// The own party's: its squad, the party's people and their companions.
    Party,
    Creature,
    Other,
}

/// One body of the own party in the fight under way: what it did and what was done to it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Line {
    id: u32,
    own: bool,
    /// The damage it dealt to creatures and the healing it is credited for.
    acted: u64,
    /// What the creatures aimed at it: what landed and what its block took.
    blows: u64,
    /// What the creatures took off it, and what was mended of that.
    taken: u64,
    mended: u64,
}

impl Line {
    /// Its part, as the ledger counts it (`gm_core::encounter::Entry::part`): its work
    /// when it acted; one that neither dealt damage nor healed has no part, whatever was
    /// aimed at it.
    fn part(&self) -> u64 {
        if self.acted == 0 {
            0
        } else {
            self.acted + self.blows
        }
    }
}

/// The own part of the fight under way, as the client can count it (START.md 5): the
/// zone's ledger asks that the player's own work (the damage it dealt, the healing it is
/// credited for, and, once it has done either, the blows the creatures aimed at it) be so
/// many per mille of its whole party's, and tells the true number only with the verdict
/// (`TrialResult::own_part`). Until then this is an estimate from what every client is
/// told (`FromZone::Hit` and `Healed`): it cannot tell a swing from a pool of fire (the
/// ledger counts the first as a blow aimed at the body and not the second), nor an
/// encounter's creatures from others that are fought at the same time.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tally {
    /// The encounter under way, by the name its trial knows (`yard` for `yard#2`).
    pub encounter: Option<String>,
    /// The bodies of the own party that took part, the own among them.
    lines: Vec<Line>,
}

impl Tally {
    /// An encounter was engaged: the count starts over.
    pub(crate) fn engaged(&mut self, name: &str) {
        *self = Tally {
            encounter: Some(name.split('#').next().unwrap_or(name).to_string()),
            lines: Vec::new(),
        };
    }

    /// It was cleared or reset: nothing is under way.
    pub(crate) fn over(&mut self) {
        self.encounter = None;
    }

    /// The line of a body of the own party; none for anybody else.
    fn line(&mut self, (id, whose): (u32, Whose)) -> Option<&mut Line> {
        if !matches!(whose, Whose::Own | Whose::Party) {
            return None;
        }
        if !self.lines.iter().any(|l| l.id == id) {
            self.lines.push(Line {
                id,
                own: whose == Whose::Own,
                ..Line::default()
            });
        }
        self.lines.iter_mut().find(|l| l.id == id)
    }

    /// A blow landed: `amount` came off the target after its block took `absorbed`.
    pub(crate) fn hit(
        &mut self,
        attacker: (u32, Whose),
        target: (u32, Whose),
        amount: u16,
        absorbed: u16,
    ) {
        if self.encounter.is_none() {
            return;
        }
        if target.1 == Whose::Creature {
            if let Some(line) = self.line(attacker) {
                line.acted += amount as u64;
            }
        } else if attacker.1 == Whose::Creature
            && let Some(line) = self.line(target)
        {
            line.blows += amount as u64 + absorbed as u64;
            line.taken += amount as u64;
        }
    }

    /// A healing was given: it counts as far as it mends what the creatures did.
    pub(crate) fn healed(&mut self, source: (u32, Whose), target: u32, amount: u16) {
        if self.encounter.is_none() || !matches!(source.1, Whose::Own | Whose::Party) {
            return;
        }
        let Some(hurt) = self.lines.iter_mut().find(|l| l.id == target) else {
            return;
        };
        let credit = hurt.taken.saturating_sub(hurt.mended).min(amount as u64);
        hurt.mended += credit;
        if let Some(line) = self.line(source) {
            line.acted += credit;
        }
    }

    /// The own part, per mille of the party's work; `None` while the party has done none.
    pub(crate) fn part(&self) -> Option<u16> {
        let party: u64 = self.lines.iter().map(Line::part).sum();
        let own: u64 = self.lines.iter().filter(|l| l.own).map(Line::part).sum();
        (party > 0).then(|| (own * 1000 / party) as u16)
    }
}

/// The zone's words to the HUD (the handlers of `app/online.rs` call these and nothing of
/// the HUD's is decided there).
impl App {
    /// Whose a body is, as the own part of a fight counts it.
    pub(crate) fn whose_side(o: &Online, me: u32, id: u32) -> Whose {
        if id == me {
            return Whose::Own;
        }
        let of_party = |id: u32| {
            o.names.get(&id).is_some_and(|n| {
                o.kinds.get(&id) == Some(&BodyKind::Human) && o.social.party.contains(&n.0)
            })
        };
        match o.kinds.get(&id) {
            Some(BodyKind::Creature { .. }) => Whose::Creature,
            Some(BodyKind::Companion { owner }) if *owner == me || of_party(*owner) => Whose::Party,
            Some(BodyKind::Human) if of_party(id) => Whose::Party,
            _ if o.squad.iter().any(|m| m.id == id) => Whose::Party,
            _ => Whose::Other,
        }
    }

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
            o.hud.fresh = Some((cell, Instant::now()));
        }
    }

    /// `FromZone::Encounter`: a fight began or ended.
    pub(in crate::app) fn hud_encounter(&mut self, name: &str, state: EncounterState) {
        if let Some(o) = self.online.as_mut() {
            match state {
                EncounterState::Engaged => o.hud.tally.engaged(name),
                _ => o.hud.tally.over(),
            }
        }
    }

    /// `FromZone::Hit`: whom the own body fights, and the own part of the fight. Returns
    /// how the own hand's blow met the body it landed on (`fx::Pop::matchup`).
    pub(in crate::app) fn hud_hit(
        &mut self,
        attacker: u32,
        target: u32,
        amount: u16,
        absorbed: u16,
    ) -> Option<bool> {
        let o = self.online.as_mut()?;
        let me = o.client.as_ref().map(|c| c.my_id)?;
        if attacker == me && target != me {
            o.hud.struck |= amount > 0;
            o.hud.fought = Some((target, Instant::now()));
        } else if target == me && attacker != 0 && attacker != me {
            // The one the own hand is at keeps its plate while it is fought.
            let mine = o.hud.fought_now().filter(|id| *id != attacker);
            if mine.is_none() {
                o.hud.fought = Some((attacker, Instant::now()));
            }
        }
        let (a, t) = (
            Self::whose_side(o, me, attacker),
            Self::whose_side(o, me, target),
        );
        o.hud
            .tally
            .hit((attacker, a), (target, t), amount, absorbed);
        if attacker != me || amount == 0 {
            return None;
        }
        // The element of what the own hand last cast, into a creature's own elements
        // (the matrix's word: MATRIX.md 5). The zone does not say which ability a blow
        // was of: a bolt still in the air when the next spell begins is read as that one.
        let element = o
            .hud
            .cast
            .filter(|(_, at)| at.elapsed().as_secs_f32() < CAST_SECS)?
            .0;
        let def = match o.kinds.get(&target) {
            Some(BodyKind::Creature { def }) => o.pack.as_ref()?.creatures.get(*def as usize)?,
            _ => return None,
        };
        let mult = def.build.aspects.mult_against(element);
        (mult != 1.0).then_some(mult > 1.0)
    }

    /// Once a frame: the element of the ability the own body acts, while it acts one.
    pub(in crate::app) fn hud_note_cast(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        let Some(script) = &c.mover.script else {
            return;
        };
        let def = c
            .sheet
            .kit
            .abilities
            .get(script.ability as usize)
            .and_then(|a| pack.abilities.get(a.id.0.saturating_sub(1) as usize));
        if let Some(def) = def {
            o.hud.cast = def.aspect.map(|e| (e, Instant::now()));
        }
    }

    /// `FromZone::Healed`: the own part of the fight.
    pub(in crate::app) fn hud_healed(&mut self, source: u32, target: u32, amount: u16) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(me) = o.client.as_ref().map(|c| c.my_id) else {
            return;
        };
        let whose = Self::whose_side(o, me, source);
        o.hud.tally.healed((source, whose), target, amount);
    }
}
