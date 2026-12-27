//! The encounter ledger (COMPANIONS.md 9): who did what to an encounter's creatures and what
//! the creatures did back. Pure bookkeeping: the zone feeds it the simulation's events and
//! reads the loot parties (section 10) and the trial standings (section 11) out of it.
//!
//! **Taking part** (START.md 5, COMPANIONS.md 11) is one measure, `Entry::work`, read by a
//! stage's own part and by the loot's member share alike: what a body fought, what it
//! guarded, what it mended and what it helped, in points of health. A tank that never
//! deals damage and a healer that only heals have done their part; a body that never acts
//! has done none, wherever it stands.

use std::collections::BTreeMap;

use crate::loot;
use crate::tick::Tick;
use crate::trial::Standing;
use crate::vocab::EntityId;

/// A body as the ledger files it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Who {
    pub id: EntityId,
    pub party: u32,
    /// The human it fights for: itself, or a companion's commander.
    pub owner: EntityId,
    pub human: bool,
}

/// How taking part is judged (START.md 5): when the blows aimed at a body count for it,
/// and what an application of support is worth. Times are ticks of the zone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Acts no further apart than this are one streak of holding the fight, and the blows
    /// aimed at a body count until this long after its streak's last act.
    pub gap: Tick,
    /// A streak counts once it has lasted this long: one press and nothing more is no
    /// streak. When it has, the blows aimed at the body since it began count too.
    pub sustain: Tick,
    /// What one application of support that mattered is worth, in points of health.
    pub support: u64,
    /// The most support one body is credited with in one fight.
    pub support_most: u64,
    /// How long a boon put on an ally waits for that ally to deal or take a blow.
    pub boon_wait: Tick,
    /// How long an area's hits are one act (`AREA_ACT_MS`).
    pub area_act: Tick,
}

/// The gap of `Rules::gap`, in milliseconds. Set by measurement (COMPANIONS.md 11): a
/// tank that holds its guard and is knocked down, staggered or has its guard broken is
/// acting again inside it; an idle body is not kept alive by it.
pub const HOLD_GAP_MS: u32 = 4000;
/// `Rules::sustain`, in milliseconds: longer than one parry's window or one skill's
/// script, so that a single press earns nothing.
pub const HOLD_SUSTAIN_MS: u32 = 2000;
/// The pulses of an area on the ground are one act for this long, in milliseconds: a patch of
/// briars that lies for ten seconds is not ten blows.
pub const AREA_ACT_MS: u32 = 3000;
/// `Rules::boon_wait`, in milliseconds.
pub const BOON_WAIT_MS: u32 = 10_000;
/// One application of support is worth the health of the fight's creatures over this
/// (half a per cent of the foes), and at least one point.
pub const SUPPORT_PER_HEALTH: u64 = 200;
/// A body is credited with at most this many applications a fight.
pub const SUPPORT_MOST: u64 = 20;

impl Rules {
    /// The rules for a zone of `hz` ticks a second and a fight against creatures of
    /// `health` points together.
    pub fn of(hz: u32, health: u64) -> Rules {
        Rules::holding(hz, health, HOLD_GAP_MS, HOLD_SUSTAIN_MS)
    }

    /// The same with a gap and a sustain of one's own, in milliseconds (the measure that
    /// set `HOLD_GAP_MS` and `HOLD_SUSTAIN_MS` tries others).
    pub fn holding(hz: u32, health: u64, gap_ms: u32, sustain_ms: u32) -> Rules {
        let ticks = |ms: u32| (ms as u64 * hz as u64).div_ceil(1000) as Tick;
        let support = (health / SUPPORT_PER_HEALTH).max(1);
        Rules {
            gap: ticks(gap_ms),
            sustain: ticks(sustain_ms),
            support,
            support_most: support * SUPPORT_MOST,
            boon_wait: ticks(BOON_WAIT_MS),
            area_act: ticks(AREA_ACT_MS),
        }
    }
}

/// A run of acting (`Rules::gap`): since when, its last act, and the blows aimed at the
/// body during it that do not count yet (it has not lasted `Rules::sustain`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Streak {
    from: Tick,
    last: Tick,
    pending: u64,
    /// How many blows `pending` is.
    blows: u32,
}

/// One body's line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub party: u32,
    pub owner: EntityId,
    pub human: bool,
    /// Damage dealt to each creature of the encounter.
    pub dealt: Vec<(EntityId, u64)>,
    /// Of that, what a companion dealt to a creature its commander had ordered it to attack.
    pub ordered: u64,
    /// Melee and projectile damage the creatures aimed at this body, before its block
    /// (whom the creatures aimed at, whatever the body did: the vanguard's lens).
    pub blows: u64,
    /// Of `blows`, those aimed at it while it held the fight (`Rules`): what it guarded.
    /// A blocked or a parried blow is in it in full.
    pub held: u64,
    /// Support it is credited with (`Rules::support` a time), in points of health.
    pub support: u64,
    streak: Option<Streak>,
    /// Every damage the creatures dealt to this body (the cap on healing credit).
    pub taken: u64,
    /// Healing this body is credited for, as the healer.
    pub healing: u64,
    /// Healing others were credited for on this body; never more than `taken`.
    pub mended: u64,
    pub deaths: u32,
    /// Health its own blows took off the bodies of its own party in this fight (friendly fire
    /// is always on, VOCABULARY.md 8): told, and never work.
    pub wounded: u64,
    /// Its own acts that told in this fight, by kind as `mix` has them: blows of its own that
    /// landed, blows it took while it held the fight, heals that were needed, support that
    /// mattered. The second way to a stage (`TrialDef::acts`): a healer beside a tank is a small
    /// part of a long fight's work however well she heals.
    pub acts: [u32; 4],
    /// When its last blow landed, and its last area's (`Rules::area_act`).
    landed: Option<Tick>,
    area: Option<Tick>,
    /// A creature put on this body what only a shrine takes off (`TrialDef::wash`).
    pub afflicted: bool,
    /// It was washed off it.
    pub washed: bool,
}

impl Entry {
    pub fn damage(&self) -> u64 {
        self.dealt.iter().map(|(_, d)| *d).sum()
    }

    /// What this body did in the fight, in points of health (START.md 5, PARTY.md 2): the
    /// damage it dealt, the healing it is credited for, the blows it guarded (those aimed
    /// at it while it held the fight) and the support it gave. The one measure of taking
    /// part: a stage's own part and the loot's member share both read it. Somebody who
    /// heals or holds the boss deals little, and has done its part; somebody who stands
    /// in the swings and does nothing has done none.
    pub fn work(&self) -> u64 {
        self.damage() + self.healing + self.held + self.support
    }

    /// The same as its four kinds, which add up to it.
    pub fn did(&self) -> Did {
        let points = |v: u64| v.min(u32::MAX as u64) as u32;
        Did {
            damage: points(self.damage()),
            guarded: points(self.held),
            healed: points(self.healing),
            helped: points(self.support),
        }
    }

    /// Whether the body was in the fight itself, and is not on the ledger by its
    /// companions alone: it acted, or a creature aimed at it.
    pub fn there(&self) -> bool {
        self.streak.is_some() || self.work() > 0 || self.blows > 0 || self.taken > 0
    }

    /// What the work is made of, per mille of it: fought, guarded, mended, helped (all 0
    /// for a body that has done nothing; else they add up to 1000).
    pub fn mix(&self) -> [u32; 4] {
        let work = self.work();
        if work == 0 {
            return [0; 4];
        }
        let pm = |v: u64| (v * 1000 / work) as u32;
        let (fought, mended, helped) = (pm(self.damage()), pm(self.healing), pm(self.support));
        [fought, 1000 - fought - mended - helped, mended, helped]
    }
}

/// What a body did in a fight, in points of health (`Entry::work` is their sum).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Did {
    pub damage: u32,
    /// The blows aimed at it while it held the fight.
    pub guarded: u32,
    pub healed: u32,
    pub helped: u32,
}

impl Did {
    pub fn work(&self) -> u32 {
        let Did {
            damage,
            guarded,
            healed,
            helped,
        } = *self;
        [guarded, healed, helped]
            .into_iter()
            .fold(damage, u32::saturating_add)
    }
}

/// One of a trial's candidate's side, itself among them (`Ledger::side`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfSide {
    pub id: EntityId,
    /// A player; else a companion.
    pub human: bool,
    pub did: Did,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    /// Server tick the encounter was engaged at.
    pub engaged: Tick,
    entries: BTreeMap<EntityId, Entry>,
    /// The creatures of the encounter that fell, in order, each with the body whose blow
    /// felled it (0: nobody's: the world, or a party that has gone out since).
    felled: Vec<(EntityId, EntityId)>,
    rules: Rules,
    /// Boons put on an ally that wait for the ally to fight: who gave it, to whom, when.
    boons: Vec<(Who, EntityId, Tick)>,
    /// Heals put on an ally that have mended nothing yet: by whom, on whom.
    mends: Vec<(EntityId, EntityId)>,
}

impl Ledger {
    /// A ledger with the rules of a 64 Hz zone and a fight of no particular size.
    pub fn new(engaged: Tick) -> Ledger {
        Ledger::with_rules(engaged, Rules::of(64, 0))
    }

    pub fn with_rules(engaged: Tick, rules: Rules) -> Ledger {
        Ledger {
            engaged,
            entries: BTreeMap::new(),
            felled: Vec::new(),
            rules,
            boons: Vec::new(),
            mends: Vec::new(),
        }
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    fn entry(&mut self, who: &Who) -> &mut Entry {
        // A commander takes part through its squad: a companion's line brings its owner's,
        // or a leader who fought from the stance would not be on the ledger at all.
        if !who.human && who.owner != 0 && who.owner != who.id {
            let o = self.entries.entry(who.owner).or_default();
            o.party = who.party;
            o.owner = who.owner;
            o.human = true;
        }
        let e = self.entries.entry(who.id).or_default();
        e.party = who.party;
        e.owner = who.owner;
        e.human = who.human;
        e
    }

    /// `who` damaged a creature of the encounter. `ordered`: it is a companion under its
    /// commander's `Attack` order naming that creature.
    pub fn dealt(&mut self, who: &Who, creature: EntityId, amount: u32, ordered: bool) {
        let e = self.entry(who);
        match e.dealt.iter_mut().find(|(c, _)| *c == creature) {
            Some((_, d)) => *d += amount as u64,
            None => e.dealt.push((creature, amount as u64)),
        }
        if ordered {
            e.ordered += amount as u64;
        }
    }

    /// A blow of `who`'s own landed on a creature at `now` (no poison's pulse): one act a
    /// moment, however many it met; an area's (`area`) one for as long as `Rules::area_act`.
    pub fn landed(&mut self, who: &Who, area: bool, now: Tick) {
        let apart = self.rules.area_act;
        let e = self.entry(who);
        let last = if area { &mut e.area } else { &mut e.landed };
        let same = match (*last, area) {
            (Some(at), true) => now.wrapping_sub(at) < apart,
            (Some(at), false) => at == now,
            (None, _) => false,
        };
        if !same {
            *last = Some(now);
            e.acts[0] += 1;
        }
    }

    /// `who` put a heal on its ally `target`: an act once it mends what the fight did to him.
    pub fn mends(&mut self, who: EntityId, target: EntityId) {
        if who != target && !self.mends.contains(&(who, target)) {
            self.mends.push((who, target));
        }
    }

    /// `who` struck a body of its own party for `amount`. Only for one that is on the ledger:
    /// a wound given to one's own is no way into a fight.
    pub fn wounded(&mut self, who: EntityId, amount: u32) {
        if let Some(e) = self.entries.get_mut(&who) {
            e.wounded += amount as u64;
        }
    }

    /// A creature damaged `who` at `now`: `amount` is what landed, `raw` what was aimed
    /// (before the block), `blow` whether it was a swing or a projectile (not an area, not
    /// a status). A blow counts for the body while it holds the fight (`Rules`): at once
    /// when its streak of acting has lasted, later when it comes to last, never when it
    /// does not.
    pub fn struck(&mut self, who: &Who, amount: u32, raw: u32, blow: bool, now: Tick) {
        let rules = self.rules;
        let e = self.entry(who);
        e.taken += amount as u64;
        if !blow {
            return;
        }
        e.blows += raw as u64;
        if let Some(s) = &mut e.streak
            && now.wrapping_sub(s.last) <= rules.gap
        {
            if s.last.wrapping_sub(s.from) >= rules.sustain {
                e.held += raw as u64;
                e.acts[1] += 1;
            } else {
                s.pending += raw as u64;
                s.blows += 1;
            }
        }
    }

    /// `who` acts at `now`: an ability of its own is running, its guard is up, a taunt of
    /// its own stands on one of the fight's creatures, or it has just dealt damage or
    /// healed. Acts no further apart than `Rules::gap` are one streak; once the streak
    /// has lasted `Rules::sustain`, the blows aimed at the body during it count.
    pub fn acted(&mut self, who: &Who, now: Tick) {
        let rules = self.rules;
        let e = self.entry(who);
        match &mut e.streak {
            Some(s) if now.wrapping_sub(s.last) <= rules.gap => s.last = now,
            streak => {
                *streak = Some(Streak {
                    from: now,
                    last: now,
                    pending: 0,
                    blows: 0,
                })
            }
        }
        if let Some(s) = &mut e.streak
            && s.last.wrapping_sub(s.from) >= rules.sustain
        {
            e.held += std::mem::take(&mut s.pending);
            e.acts[1] += std::mem::take(&mut s.blows);
        }
    }

    /// Whether the blows aimed at `id` count for it at `now`: it is in a streak of acting
    /// that has lasted.
    pub fn holding(&self, id: EntityId, now: Tick) -> bool {
        self.entries
            .get(&id)
            .and_then(|e| e.streak)
            .is_some_and(|s| {
                now.wrapping_sub(s.last) <= self.rules.gap
                    && s.last.wrapping_sub(s.from) >= self.rules.sustain
            })
    }

    /// `who` gave support that mattered (the caller has judged that it did: a control or
    /// a bane put new on a creature of the fight, a cleanse or a dispel that took
    /// something off an ally): worth `Rules::support`, up to `Rules::support_most` a
    /// body a fight. Returns what was credited.
    pub fn helped(&mut self, who: &Who) -> u64 {
        let rules = self.rules;
        let e = self.entry(who);
        let credit = rules
            .support
            .min(rules.support_most.saturating_sub(e.support));
        e.support += credit;
        e.acts[3] += (credit > 0) as u32;
        credit
    }

    /// `who` put a boon new on its ally `ally` at `now`: support once the ally deals or
    /// takes a blow while the boon could still stand (`fought`), and nothing if it never
    /// does.
    pub fn boon(&mut self, who: &Who, ally: EntityId, now: Tick) {
        self.boons.push((*who, ally, now));
    }

    /// `id` dealt or took a blow at `now`: the boons that waited for it are support of
    /// who gave them.
    pub fn fought(&mut self, id: EntityId, now: Tick) {
        if self.boons.is_empty() {
            return;
        }
        let wait = self.rules.boon_wait;
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.boons)
            .into_iter()
            .filter(|(_, _, at)| now.wrapping_sub(*at) <= wait)
            .partition(|(_, ally, _)| *ally == id);
        self.boons = rest;
        for (who, _, _) in due {
            self.helped(&who);
        }
    }

    /// `healer` restored `amount` health on `target`. Credited only as far as it mends what
    /// the creatures did to that target; returns how much of it did. What a body gives
    /// itself (a kit, its own Regen, its own spell) mends it and is nobody's work: a
    /// bystander who drinks in the swings has done nothing for the fight.
    pub fn healed(&mut self, healer: &Who, target: EntityId, amount: u32) -> u32 {
        let Some(t) = self.entries.get_mut(&target) else {
            return 0;
        };
        let credit = (t.taken.saturating_sub(t.mended)).min(amount as u64);
        if credit == 0 {
            return 0;
        }
        t.mended += credit;
        if healer.id != target {
            let due = self.mends.iter().position(|m| *m == (healer.id, target));
            let e = self.entry(healer);
            e.healing += credit;
            if let Some(i) = due {
                e.acts[2] += 1;
                self.mends.swap_remove(i);
            }
        }
        credit as u32
    }

    /// A creature put on `who` what only a shrine takes off.
    pub fn afflicted(&mut self, who: &Who) {
        self.entry(who).afflicted = true;
    }

    /// What it had of that was washed off a participant while the fight is on
    /// (`TrialDef::wash`).
    pub fn washed(&mut self, id: EntityId) {
        if let Some(e) = self.entries.get_mut(&id) {
            e.washed |= e.afflicted;
        }
    }

    pub fn died(&mut self, id: EntityId) {
        if let Some(e) = self.entries.get_mut(&id) {
            e.deaths += 1;
        }
    }

    /// A creature of the encounter fell to `killer`'s blow (START.md 5: the last blow is
    /// a step's other proof of the player's own hand).
    pub fn felled(&mut self, creature: EntityId, killer: EntityId) {
        self.felled.push((creature, killer));
    }

    /// Who struck the blow that felled the last creature to fall, if anybody on the
    /// ledger did.
    pub fn last_blow(&self) -> Option<EntityId> {
        self.felled
            .last()
            .map(|(_, killer)| *killer)
            .filter(|k| self.entries.contains_key(k))
    }

    pub fn is_participant(&self, id: EntityId) -> bool {
        self.entries.contains_key(&id)
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn participants(&self) -> impl Iterator<Item = (EntityId, &Entry)> {
        self.entries.iter().map(|(id, e)| (*id, e))
    }

    /// The parties on the ledger, ascending.
    pub fn parties(&self) -> Vec<u32> {
        let mut out: Vec<u32> = self.entries.values().map(|e| e.party).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    /// A party that brought any companion draws from the standard list (the loot ceiling).
    pub fn has_companions(&self, party: u32) -> bool {
        self.entries.values().any(|e| e.party == party && !e.human)
    }

    /// A party goes out (COMPANIONS.md 9): its lines leave the ledger and the damage it dealt
    /// is handed back, per creature, to be healed.
    pub fn remove_party(&mut self, party: u32) -> Vec<(EntityId, u64)> {
        let mut back: BTreeMap<EntityId, u64> = BTreeMap::new();
        self.entries.retain(|_, e| {
            if e.party != party {
                return true;
            }
            for (creature, d) in &e.dealt {
                *back.entry(*creature).or_default() += *d;
            }
            false
        });
        back.into_iter().collect()
    }

    /// The loot split's input (ECONOMY.md 9): one party per ledger party, its members the
    /// humans. A member's contribution is its own work (`Entry::work`: what it fought,
    /// guarded, mended and helped: the measure a stage's own part reads too); what its
    /// companions did counts for the party, in the damage that makes the party eligible
    /// and sets its share, and not for the member: somebody idle beside a squad is under
    /// the member floor where another person of the party worked.
    /// `present(party)`: a participant of the party is alive within the leash at the kill.
    /// `here(human)`: the human is still in the zone; one who left before the kill is no
    /// member any more, so its share goes to those who stayed instead of to nobody.
    pub fn loot_parties(
        &self,
        present: impl Fn(u32) -> bool,
        here: impl Fn(EntityId) -> bool,
    ) -> Vec<loot::Party> {
        self.parties()
            .into_iter()
            .map(|party| {
                let members = self
                    .entries
                    .iter()
                    .filter(|(id, e)| e.party == party && e.human && here(**id))
                    .map(|(&id, e)| {
                        let squad = || self.entries.values().filter(|c| !c.human && c.owner == id);
                        loot::Member {
                            id: id as u64,
                            contribution: e.work(),
                            damage: e.damage() + squad().map(|c| c.damage()).sum::<u64>(),
                        }
                    })
                    .collect();
                loot::Party {
                    id: party as u64,
                    living_member_present: present(party),
                    members,
                }
            })
            .collect()
    }

    /// The side of `candidate` in the fight (START.md 5: a result names it): itself first, then
    /// the other bodies of its party on the ledger by what they did, the most first; each with
    /// its work in points of health. Empty for one who is not on the ledger.
    pub fn side(&self, candidate: EntityId) -> Vec<OfSide> {
        let Some(me) = self.entries.get(&candidate) else {
            return Vec::new();
        };
        let mut out: Vec<OfSide> = self
            .entries
            .iter()
            .filter(|(_, e)| e.party == me.party)
            .map(|(id, e)| OfSide {
                id: *id,
                human: e.human,
                did: e.did(),
            })
            .collect();
        out.sort_by_key(|of| (of.id != candidate, std::cmp::Reverse(of.did.work()), of.id));
        out
    }

    /// What a trial sees of `candidate` (a human participant), `secs` after engaging.
    pub fn standing(&self, candidate: EntityId, secs: u32) -> Option<Standing> {
        let me = self.entries.get(&candidate).filter(|e| e.human)?;
        let pm = |num: u64, den: u64| -> u32 { (num * 1000).checked_div(den).unwrap_or(0) as u32 };
        let all = || self.entries.values();
        let mine = |e: &&Entry| e.party == me.party;
        let squad = |e: &&Entry| !e.human && e.owner == candidate;
        // The own part is of the party's work; of everybody's who fought the encounter
        // when the candidate is a party of one (no squad, no people): a carrier outside
        // the party is worth no more than one inside it. Work above nothing is never
        // told as nothing: 1 per mille at the least.
        let alone = all().filter(mine).count() == 1;
        let of: u64 = all().filter(|e| alone || mine(e)).map(|e| e.work()).sum();
        Some(Standing {
            secs,
            party_deaths: me.deaths + all().filter(squad).map(|e| e.deaths).sum::<u32>(),
            humans: all().filter(mine).filter(|e| e.human).count() as u32,
            damage: pm(me.damage(), all().map(|e| e.damage()).sum()),
            tank: pm(me.blows, all().map(|e| e.blows).sum()),
            healing: pm(me.healing, all().map(|e| e.healing).sum()),
            command: pm(
                all().filter(squad).map(|e| e.ordered).sum(),
                all().filter(mine).map(|e| e.damage()).sum(),
            ),
            own: pm(me.work(), of).max((me.work() > 0) as u32),
            mix: me.mix(),
            held: pm(me.held, me.blows),
            last_blow: self.last_blow() == Some(candidate),
            there: me.there(),
            wounded: me.wounded.min(u32::MAX as u64) as u32,
            acts: me.acts,
            afflicted: me.afflicted,
            washed: me.washed,
            venom: false,
            beside: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOSS: EntityId = 100;
    const ADD: EntityId = 101;

    fn human(id: EntityId) -> Who {
        Who {
            id,
            party: id,
            owner: id,
            human: true,
        }
    }

    fn companion(id: EntityId, owner: EntityId) -> Who {
        Who {
            id,
            party: owner,
            owner,
            human: false,
        }
    }

    /// `who` holds the fight from tick 0 to tick 200 (a streak of 3 s at 64 Hz): the
    /// blows aimed at it until the gap after that count.
    fn holds(l: &mut Ledger, who: &Who) {
        l.acted(who, 0);
        l.acted(who, 200);
    }

    /// A blow aimed at a body that holds the fight (`holds`).
    const HELD: Tick = 210;

    #[test]
    fn a_squad_s_work_is_its_party_s_and_not_its_commander_s() {
        let mut l = Ledger::new(10);
        let (leader, tank, dps) = (human(1), companion(2, 1), companion(3, 1));
        // The leader fights from the stance: no damage of its own.
        l.dealt(&tank, BOSS, 300, true);
        l.dealt(&dps, BOSS, 500, true);
        l.dealt(&dps, ADD, 100, false);
        holds(&mut l, &tank);
        l.struck(&tank, 40, 200, true, HELD);
        // (A rival that did a tenth of the work and a little: over the party floor.)
        let rival = human(9);
        l.dealt(&rival, BOSS, 150, false);
        let parties = l.loot_parties(|_| true, |_| true);
        assert_eq!(parties.len(), 2);
        // A human who left the zone before the kill is no member: nothing is split to it.
        let stayed = l.loot_parties(|_| true, |id| id != 9);
        assert!(stayed[1].members.is_empty());
        assert_eq!(loot::split(3, &stayed), vec![(1, 3)]);
        assert_eq!(parties[0].id, 1);
        assert_eq!(
            parties[0].members,
            // What its squad dealt is the party's damage (its share among the parties);
            // the member's own work is nothing here. Alone in its party it is still the
            // one the party's parts go to.
            vec![loot::Member {
                id: 1,
                contribution: 0,
                damage: 900,
            }]
        );
        assert_eq!(parties[1].members[0].contribution, 150);
        assert!(l.has_companions(1) && !l.has_companions(9));
        // The split of three components: the squad's work is the leader's work.
        let split = loot::split(3, &parties);
        assert_eq!(split, vec![(1, 2), (9, 1)]);
        // The leader's standing: its companions dealt 800 of the party's 900 under orders.
        let s = l.standing(leader.id, 90).unwrap();
        assert_eq!(s.command, 888);
        assert_eq!(s.damage, 0);
        assert_eq!(s.humans, 1);
        assert_eq!(s.tank, 0);
        // A companion is not a candidate.
        assert!(l.standing(tank.id, 90).is_none());
    }

    /// Five people and no companions (PARTY.md 2): the one who holds the boss and the one
    /// who mends are paid with the three who cut. By damage alone both would be under the
    /// member floor at every kill.
    #[test]
    fn people_who_tank_and_heal_have_done_their_part() {
        let mut l = Ledger::new(0);
        let member = |id| Who {
            id,
            party: 77,
            owner: id,
            human: true,
        };
        let (tank, mender) = (member(1), member(2));
        l.dealt(&tank, BOSS, 300, false);
        holds(&mut l, &tank);
        l.struck(&tank, 1200, 3000, true, HELD);
        assert_eq!(l.healed(&mender, tank.id, 1100), 1100);
        for (id, dealt) in [(3, 2400), (4, 2300), (5, 2500)] {
            l.dealt(&member(id), BOSS, dealt, false);
        }
        let parties = l.loot_parties(|_| true, |_| true);
        assert_eq!(parties.len(), 1);
        let work: Vec<u64> = parties[0].members.iter().map(|m| m.contribution).collect();
        assert_eq!(work, [3300, 1100, 2400, 2300, 2500]);
        // One each of five; of three, the three who did most.
        let mut split = loot::split(5, &parties);
        split.sort();
        assert_eq!(split, vec![(1, 1), (2, 1), (3, 1), (4, 1), (5, 1)]);
        let mut three = loot::split(3, &parties);
        three.sort();
        assert_eq!(three, vec![(1, 1), (3, 1), (5, 1)]);
        // By damage alone: the tank's 300 and the mender's nothing are under two fifths
        // of the average, and neither would ever be paid.
        let average = (300 + 2400 + 2300 + 2500) / 5;
        assert!(300 * 100 < average * loot::MEMBER_FLOOR_PER_CENT);
    }

    #[test]
    fn standing_in_the_cleave_earns_no_share_of_another_party_s_kill() {
        // A party kills the boss; a stranger stands in its arc for a minute and blocks,
        // and another mends the party's tank: work on the ledger, damage none. Among the
        // parties only damage counts (PARTY.md 2): neither takes a component.
        let mut l = Ledger::new(0);
        let member = |id| Who {
            id,
            party: 1,
            owner: id,
            human: true,
        };
        let (tank, striker) = (member(1), member(2));
        let (bystander, stranger_mender) = (human(8), human(9));
        l.dealt(&tank, BOSS, 1500, false);
        holds(&mut l, &tank);
        l.struck(&tank, 1600, 2000, true, HELD);
        l.dealt(&striker, BOSS, 6000, false);
        holds(&mut l, &bystander);
        l.struck(&bystander, 1000, 3600, true, HELD);
        assert_eq!(l.healed(&stranger_mender, tank.id, 1500), 1500);
        let parties = l.loot_parties(|_| true, |_| true);
        assert_eq!(parties.len(), 3);
        let of = |id: u64| parties.iter().find(|p| p.id == id).unwrap();
        assert_eq!((of(8).damage(), of(8).contribution()), (0, 3600));
        assert_eq!((of(9).damage(), of(9).contribution()), (0, 1500));
        let mut split = loot::split(3, &parties);
        split.sort();
        // (Two of a party of two: the tank's 3,100 of work is over the member floor.)
        assert_eq!(split, vec![(1, 1), (2, 2)]);
    }

    #[test]
    fn healing_is_credited_only_against_what_the_creatures_did() {
        let mut l = Ledger::new(0);
        let (healer, tank) = (human(1), companion(2, 1));
        // Nothing to mend yet: topping up a full body earns nothing.
        assert_eq!(l.healed(&healer, tank.id, 50), 0);
        l.struck(&tank, 80, 400, true, 0);
        assert_eq!(l.healed(&healer, tank.id, 50), 50);
        // Only 30 of the next 50 mend what the boss did.
        assert_eq!(l.healed(&healer, tank.id, 50), 30);
        assert_eq!(l.healed(&healer, tank.id, 50), 0);
        // An area is damage taken but not a blow: it does not count for the tank lens.
        l.struck(&healer, 70, 70, false, 0);
        let s = l.standing(1, 10).unwrap();
        assert_eq!(s.healing, 1000);
        assert_eq!(s.tank, 0);
        assert_eq!(l.participants().count(), 2);
    }

    /// START.md 5: the last blow is the candidate's own when its own hand felled the last
    /// creature to fall; a companion's blow is not its commander's.
    #[test]
    fn the_ledger_knows_who_felled_the_last_creature() {
        let mut l = Ledger::new(0);
        let (leader, dps, rival) = (human(1), companion(2, 1), human(9));
        l.dealt(&leader, ADD, 10, false);
        l.dealt(&dps, BOSS, 900, true);
        l.dealt(&rival, BOSS, 90, false);
        assert_eq!(l.last_blow(), None);
        assert!(!l.standing(1, 5).unwrap().last_blow);
        // The add falls to the leader, then the boss to its companion.
        l.felled(ADD, 1);
        assert_eq!(l.last_blow(), Some(1));
        assert!(l.standing(1, 5).unwrap().last_blow);
        assert!(!l.standing(9, 5).unwrap().last_blow);
        l.felled(BOSS, 2);
        assert_eq!(l.last_blow(), Some(2));
        assert!(
            !l.standing(1, 5).unwrap().last_blow,
            "its squad's blow is not its own"
        );
        // The leader's own hand: 10 of the 1000 everybody dealt (a role's lens), 10 of
        // the 910 its party did (what a step's `own` asks of). The rival is a party of
        // one: its 90 are measured against the 1000 everybody did.
        let s = l.standing(1, 5).unwrap();
        assert_eq!((s.damage, s.own), (10, 10));
        let r = l.standing(9, 5).unwrap();
        assert_eq!((r.damage, r.own), (90, 90));
        // Its side: itself first, whatever it did, then its companion; the rival is another
        // party, and has nobody beside it.
        let did = |damage| Did {
            damage,
            ..Did::default()
        };
        let of = |id, human, damage| OfSide {
            id,
            human,
            did: did(damage),
        };
        assert_eq!(l.side(1), vec![of(1, true, 10), of(2, false, 900)]);
        assert_eq!(l.side(9), vec![of(9, true, 90)]);
        assert!(l.side(77).is_empty());
        // A blow from nobody on the ledger (the world, a party gone out) is nobody's.
        l.felled(BOSS, 77);
        assert_eq!(l.last_blow(), None);
        let mut m = Ledger::new(0);
        m.dealt(&rival, BOSS, 5, false);
        m.felled(BOSS, 9);
        assert!(m.standing(9, 1).unwrap().last_blow);
        assert!(m.remove_party(9).len() == 1 && m.last_blow().is_none());
    }

    fn of_party(id: EntityId) -> Who {
        Who {
            id,
            party: 1,
            owner: id,
            human: true,
        }
    }

    /// START.md 5 (the owner, 2026-12-24: "tank and healer should really not have to deal
    /// damage"): a tank that only guards and a healer that only heals have done their
    /// part; a body that stands in the swings has done none, and one press earns nothing.
    /// The loot reads the same measure.
    #[test]
    fn a_tank_and_a_healer_take_part_without_a_blow_of_their_own() {
        let mut l = Ledger::new(0);
        let (tank, healer, idle, once) = (of_party(1), of_party(3), of_party(4), of_party(5));
        let striker = companion(2, 1);
        l.dealt(&striker, BOSS, 500, true);
        // The tank raises its shield and keeps it up: 300 aimed at it, 60 of it landing.
        holds(&mut l, &tank);
        l.struck(&tank, 60, 300, true, HELD);
        assert_eq!(l.healed(&healer, 1, 60), 60);
        // The idle one is aimed at as much and does nothing; another presses its guard
        // once, just before a blow, and nothing after.
        l.struck(&idle, 250, 250, true, HELD);
        l.acted(&once, 205);
        l.struck(&once, 250, 250, true, HELD);
        let part = |id| l.standing(id, 5).unwrap().own;
        // Of the party's 860: the tank's 300, the healer's 60.
        assert_eq!((part(1), part(3), part(4), part(5)), (348, 69, 0, 0));
        let s = l.standing(1, 5).unwrap();
        assert_eq!(s.mix, [0, 1000, 0, 0], "all of it guarded");
        assert_eq!(l.standing(3, 5).unwrap().mix, [0, 0, 1000, 0]);
        assert_eq!(l.standing(4, 5).unwrap().mix, [0; 4]);
        // The vanguard's lens is whom the creatures aimed at, whatever it did.
        assert_eq!(l.standing(4, 5).unwrap().tank, 312);
        // The loot's member share is the same work, and a member's own: the striker is
        // the tank's companion, and its 500 are the party's damage, not the tank's work.
        let parties = l.loot_parties(|_| true, |_| true);
        let work: Vec<u64> = parties[0].members.iter().map(|m| m.contribution).collect();
        assert_eq!(work, [300, 60, 0, 0]);
        assert_eq!(parties[0].damage(), 500);
        // Two parts of five: the tank and the healer, nothing for the two who did nothing.
        assert_eq!(loot::split_members(5, &parties[0]), [(1, 3), (3, 2)]);
    }

    /// The reviews of 2026-12-24 (S-01, S-14): what a body gives itself is no part and no
    /// act. A bystander who stands in the swings and drinks, twice and three seconds
    /// apart, has mended itself and done nothing for the fight: no work, no streak, and
    /// the blows aimed at it are not guarded.
    #[test]
    fn mending_oneself_is_no_part_of_the_fight() {
        let mut l = Ledger::new(0);
        let (drinker, healer) = (of_party(1), of_party(3));
        l.dealt(&companion(2, 1), BOSS, 500, true);
        l.struck(&drinker, 40, 40, true, 10);
        // A kit: mended, and nobody's work. Nothing is left of it for the healer to mend.
        assert_eq!(l.healed(&drinker, 1, 30), 30);
        l.struck(&drinker, 40, 40, true, 200);
        assert_eq!(l.healed(&drinker, 1, 30), 30);
        assert!(!l.holding(1, 200));
        l.struck(&drinker, 40, 40, true, 300);
        let s = l.standing(1, 5).unwrap();
        assert_eq!((s.own, s.mix, s.healing), (0, [0; 4], 0));
        // The healer mends the 60 that are left, and that is work.
        assert_eq!(l.healed(&healer, 1, 100), 60);
        assert_eq!(l.standing(3, 5).unwrap().mix, [0, 0, 1000, 0]);
        assert_eq!(l.standing(1, 5).unwrap().own, 0);
    }

    /// The reviews of 2026-12-24 (S-06): a candidate who is a party of one is measured
    /// against everybody who fought the encounter, so that a carrier outside the party is
    /// worth no more than one inside it; and work above nothing is never told as nothing.
    #[test]
    fn a_party_of_one_is_measured_against_everybody() {
        let mut l = Ledger::new(0);
        // A newcomer alone lands one arrow; a friend of another party and the friend's
        // companion do the rest.
        l.dealt(&human(1), BOSS, 5, true);
        l.dealt(&human(7), BOSS, 600, true);
        l.dealt(&companion(8, 7), BOSS, 395, true);
        assert_eq!(l.standing(1, 5).unwrap().own, 5);
        // The friend has a companion: a party of two, measured against its own.
        assert_eq!(l.standing(7, 5).unwrap().own, 603);
        // With a companion of its own the newcomer is measured against its party again.
        l.dealt(&companion(2, 1), BOSS, 15, true);
        assert_eq!(l.standing(1, 5).unwrap().own, 250);
        // One point of 2,001 is work: 1 per mille, not 0.
        let mut l = Ledger::new(0);
        l.dealt(&of_party(1), BOSS, 1, true);
        l.dealt(&of_party(3), BOSS, 2000, true);
        assert_eq!(l.standing(1, 5).unwrap().own, 1);
    }

    /// Holding is a streak of acting (`Rules`): the blows aimed at a body before its
    /// streak has lasted count once it has; a streak that ends too soon counts nothing;
    /// after the gap the body has fallen out and must hold again.
    #[test]
    fn blows_count_while_a_body_holds_the_fight() {
        let mut l = Ledger::new(0);
        let rules = l.rules();
        assert_eq!((rules.gap, rules.sustain), (256, 128));
        let tank = of_party(1);
        let held = |l: &Ledger| l.participants().next().unwrap().1.held;
        // Guard up from tick 10; a blow at 40, before the streak has lasted.
        l.acted(&tank, 10);
        l.struck(&tank, 5, 50, true, 40);
        assert!(!l.holding(1, 40));
        assert_eq!(held(&l), 0);
        // Still up at 138: two seconds of it. The blow of before counts now.
        l.acted(&tank, 138);
        assert!(l.holding(1, 138));
        assert_eq!(held(&l), 50);
        // Knocked down: no act for three seconds, and a blow in that time still counts
        // (the gap is four).
        l.struck(&tank, 40, 40, true, 138 + 192);
        assert_eq!(held(&l), 90);
        // Five seconds without an act: fallen out. A blow then is nobody's work, and a
        // new streak starts from nothing.
        assert!(!l.holding(1, 138 + 320));
        l.struck(&tank, 30, 30, true, 138 + 320);
        l.acted(&tank, 500);
        l.struck(&tank, 30, 30, true, 510);
        assert_eq!(held(&l), 90);
        // An area or a poison is damage taken and no blow: never guarded.
        l.acted(&tank, 700);
        l.struck(&tank, 20, 20, false, 705);
        assert_eq!(
            held(&l),
            90 + 30,
            "the blow of tick 510, now that the streak lasted"
        );
        assert_eq!(l.participants().next().unwrap().1.blows, 150);
    }

    /// Support is worth a little and capped (`Rules::support`): half a per cent of the
    /// foes' health a time, twenty times a fight; a boon counts when its ally then
    /// fights, and not when it does not.
    #[test]
    fn support_that_mattered_is_work_modest_and_capped() {
        let mut l = Ledger::with_rules(0, Rules::of(64, 1500));
        assert_eq!((l.rules().support, l.rules().support_most), (7, 140));
        let (elder, ally, late) = (of_party(1), of_party(2), of_party(3));
        l.dealt(&ally, BOSS, 1500, false);
        // A cleanse that took a poison off the ally; a slow put new on the boss.
        assert_eq!(l.helped(&elder), 7);
        assert_eq!(l.helped(&elder), 7);
        // A haste on the ally, who strikes within its time: support. One on somebody
        // who never fights in time: nothing.
        l.boon(&elder, 2, 100);
        l.boon(&elder, 3, 100);
        l.fought(2, 300);
        l.fought(3, 100 + 641);
        let e = |l: &Ledger, id| l.participants().find(|(i, _)| *i == id).unwrap().1.clone();
        assert_eq!(e(&l, 1).support, 21);
        assert_eq!(e(&l, 1).mix(), [0, 0, 0, 1000]);
        assert_eq!(l.standing(1, 5).unwrap().own, 13, "21 of the party's 1521");
        // Twenty applications at most, however often the button is pressed.
        for _ in 0..40 {
            l.helped(&elder);
        }
        assert_eq!(e(&l, 1).support, 140);
        assert_eq!(l.helped(&elder), 0);
        assert!(
            !l.is_participant(late.id),
            "a boon nobody used puts nobody on the ledger"
        );
        // A small fight: one point a time, so that one application is never a part by
        // itself (the Gate's shield-bearer has 160: 1 of at least 161 is under 10 per
        // mille).
        let mut gate = Ledger::with_rules(0, Rules::of(64, 160));
        gate.dealt(&ally, BOSS, 160, false);
        assert_eq!(gate.helped(&elder), 1);
        assert_eq!(gate.standing(1, 5).unwrap().own, 6);
    }

    #[test]
    fn a_party_that_goes_out_takes_its_damage_with_it() {
        let mut l = Ledger::new(0);
        let (a, a2, b) = (human(1), companion(2, 1), human(5));
        l.dealt(&a, BOSS, 100, false);
        l.dealt(&a2, BOSS, 250, false);
        l.dealt(&a2, ADD, 40, false);
        l.dealt(&b, BOSS, 70, false);
        l.died(a.id);
        l.died(a2.id);
        assert_eq!(l.standing(1, 5).unwrap().party_deaths, 2);
        assert_eq!(l.parties(), vec![1, 5]);
        let back = l.remove_party(1);
        assert_eq!(back, vec![(BOSS, 350), (ADD, 40)]);
        assert_eq!(l.parties(), vec![5]);
        assert!(!l.is_participant(1) && l.is_participant(5));
        // The rival's share is now the whole of what is left.
        assert_eq!(l.standing(5, 5).unwrap().damage, 1000);
        assert!(l.remove_party(1).is_empty());
    }

    /// START.md 5, "The stairs teach": what a body did, counted beside what it was worth. A
    /// swing that met three is one blow, and a patch on the ground one for a while; a heal
    /// counts once, when it has mended something; a blow taken counts while one holds the
    /// fight; and what wounds one's own is told and is no work.
    #[test]
    fn acts_that_told_are_counted_and_nobody_s_idleness_is() {
        let mut l = Ledger::new(0);
        let (me, mate, idle) = (human(1), companion(2, 1), human(3));
        for creature in [BOSS, ADD] {
            l.dealt(&me, creature, 5, false);
            l.landed(&me, false, 64);
        }
        l.landed(&me, false, 128);
        for pulse in [200, 264, 328] {
            l.landed(&me, true, pulse);
        }
        l.landed(&me, true, 200 + l.rules().area_act);
        let acts = |l: &Ledger, id| l.standing(id, 1).unwrap().acts;
        assert_eq!(acts(&l, 1), [4, 0, 0, 0]);
        // One heal, three pulses of it; the next one finds him whole.
        l.struck(&mate, 20, 20, true, 300);
        l.mends(1, 2);
        for _ in 0..3 {
            l.healed(&me, 2, 5);
        }
        assert_eq!(acts(&l, 1), [4, 0, 1, 0]);
        l.mends(1, 2);
        l.healed(&me, 2, 5);
        assert_eq!(acts(&l, 1), [4, 0, 2, 0]);
        l.mends(1, 2);
        assert_eq!(l.healed(&me, 2, 5), 0);
        l.mends(1, 1);
        assert_eq!(acts(&l, 1), [4, 0, 2, 0]);
        // Struck while it holds the fight, and struck standing there.
        holds(&mut l, &me);
        l.struck(&me, 3, 9, true, HELD);
        l.struck(&idle, 9, 9, true, HELD);
        assert_eq!(acts(&l, 1), [4, 1, 2, 0]);
        assert_eq!(acts(&l, 3), [0; 4]);
        let work = l.standing(1, 1).unwrap().own;
        l.wounded(1, 30);
        l.wounded(9, 30);
        let after = l.standing(1, 1).unwrap();
        assert_eq!((after.wounded, after.own), (30, work));
        assert!(l.standing(9, 1).is_none(), "a wound is no way into a fight");
    }
}
