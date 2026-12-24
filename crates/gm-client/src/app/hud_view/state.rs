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
    /// The own part of a trial's fight as the zone said it, per mille, by the trial's key:
    /// what the tracker shows beside the trial's rule (`set_part`).
    pub part: Option<(String, u16)>,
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
    /// The own part of the fight of `trial`, per mille of the party's work: **the one
    /// way a number reaches the tracker, and it is the zone's** (START.md 5). The client
    /// counts nothing itself: what counts (blows blocked, healing that was needed, a
    /// window after a body last acted) is the zone's ledger's alone to know. Today the
    /// zone says it with the verdict (`TrialResult::own_part`); when it says it while
    /// the fight runs, that word comes here too.
    pub(crate) fn set_part(&mut self, trial: &str, per_mille: u16) {
        self.part = Some((trial.to_string(), per_mille));
    }

    /// The own part the zone last said of `trial`.
    pub(crate) fn part_of(&self, trial: &str) -> Option<u16> {
        self.part
            .as_ref()
            .filter(|(key, _)| key == trial)
            .map(|(_, part)| *part)
    }
}

/// The zone's words to the HUD (the handlers of `app/online.rs` call these and nothing of
/// the HUD's is decided there).
impl App {
    /// Whether a body is of the own side: the own squad, the own party's people and
    /// their companions.
    pub(crate) fn of_own_side(o: &Online, me: u32, id: u32) -> bool {
        let of_party = |id: u32| {
            o.names.get(&id).is_some_and(|n| {
                o.kinds.get(&id) == Some(&BodyKind::Human) && o.social.party.contains(&n.0)
            })
        };
        id == me
            || o.squad.iter().any(|m| m.id == id)
            || match o.kinds.get(&id) {
                Some(BodyKind::Companion { owner }) => *owner == me || of_party(*owner),
                Some(BodyKind::Human) => of_party(id),
                _ => false,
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
            o.hud.light(cell);
        }
    }

    /// `FromZone::TrialResult`: the zone's verdict, with the own part of that fight.
    pub(in crate::app) fn hud_trial_result(&mut self, result: &gm_net::control::TrialResult) {
        if let Some(o) = self.online.as_mut() {
            o.hud.set_part(&result.key, result.own_part);
        }
    }

    /// `FromZone::Hit`: whom the own body fights. Returns how the own hand's blow met the
    /// body it landed on (`fx::Pop::matchup`).
    pub(in crate::app) fn hud_hit(
        &mut self,
        attacker: u32,
        target: u32,
        amount: u16,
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
}
