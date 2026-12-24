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
    /// The own part in the fight that is on, as the zone last said it (`FromZone::Part`);
    /// `None` while no stage's rule applies to a fight of this body's.
    pub part: Option<gm_net::control::TakingPart>,
    /// The stage whose goal the waypoint leads to in place of the current one's (the
    /// journey map's "Show me the way"); gone once that stage is passed.
    pub way_to: Option<String>,
    /// The element of the ability the own body last acted, and when it was seen acting
    /// it: what a number's "Weak!" is judged by.
    pub cast: Option<(gm_core::matrix::Element, Instant)>,
    /// The own hand has landed a blow in this zone: the journey's first stage is done
    /// by that (START.md 5), whether or not the zone has said so yet.
    pub struck: bool,
    /// The rooms shut to the own character, and the ones filling again (START.md 5, "In
    /// order").
    pub order: OrderState,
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

impl HudState {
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
        self.keep_order();
    }

    /// `FromZone::Unlocked`: a pass opened cells of the kit: lit for a moment.
    pub(in crate::app) fn hud_unlocked(&mut self, cell: u8) {
        if let Some(o) = self.online.as_mut() {
            o.hud.fresh = Some((cell, Instant::now()));
        }
    }

    /// `FromZone::Part`: the own part in the fight that is on, or that no rule applies any
    /// more.
    pub(in crate::app) fn hud_part(&mut self, part: Option<gm_net::control::TakingPart>) {
        if let Some(o) = self.online.as_mut() {
            o.hud.part = part;
        }
    }

    /// A stage that was fought and not passed says why, what would have counted for this
    /// body and what now (START.md 5), until its result card says it (UI-07): a banner and
    /// two lines under the tracker. A role trial's verdict is `on_trial`'s, and of a stage
    /// that is his already nothing is said.
    pub(in crate::app) fn stage_not_passed(&mut self, result: &gm_net::control::TrialResult) {
        use gm_net::control::TrialFailure;
        let there = match result.failure {
            Some(TrialFailure::OwnShare { .. }) => true,
            Some(TrialFailure::NotThere) => false,
            _ => return,
        };
        let Some(o) = self.online.as_ref() else {
            return;
        };
        let his = o.hud.journey.as_ref();
        if his.is_some_and(|j| j.passed.contains(&result.key)) {
            return;
        }
        let stage = o.pack.as_ref().and_then(|p| p.stage_of(&result.key));
        let Some((_, stage)) = stage else {
            return;
        };
        let name = gm_words::find("stage", &stage.key, "name").unwrap_or(&stage.name);
        let title = gm_words::say(gm_words::W::StagecardTitleNot, &[("stage", name.into())]);
        let id = format!("stage.{}", stage.key);
        let banner = crate::notice::Banner::line(title, gm_words::part::why_not(there));
        self.screens.notices.banner(&id, banner);
        let mut say = |what: &str, text: String| {
            self.toast(&format!("{id}.{what}"), crate::notice::Tone::Plain, text)
        };
        say("counts", gm_words::part::what_counts(result.role).into());
        if let Some(secs) = result.back.filter(|s| *s > 0) {
            say("back", gm_words::part::back_in(secs.into()));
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
