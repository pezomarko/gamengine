//! The encounter ledger (COMPANIONS.md 9): who did what to an encounter's creatures and what
//! the creatures did back. Pure bookkeeping: the zone feeds it the simulation's events and
//! reads the loot parties (section 10) and the trial standings (section 11) out of it.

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
    /// Melee and projectile damage the creatures aimed at this body, before its block.
    pub blows: u64,
    /// Every damage the creatures dealt to this body (the cap on healing credit).
    pub taken: u64,
    /// Healing this body is credited for, as the healer.
    pub healing: u64,
    /// Healing others were credited for on this body; never more than `taken`.
    pub mended: u64,
    pub deaths: u32,
}

impl Entry {
    pub fn damage(&self) -> u64 {
        self.dealt.iter().map(|(_, d)| *d).sum()
    }

    /// What this body did in the fight, in points of health: the damage it dealt, the
    /// healing it is credited for, and the blows the creatures aimed at it (PARTY.md 2).
    /// Somebody who heals or holds the boss deals little, and has done its part.
    pub fn work(&self) -> u64 {
        self.damage() + self.healing + self.blows
    }

    /// Its part of the fight, as a step of the journey counts it (START.md 5): its work,
    /// when it acted: one that neither dealt damage nor healed has no part, whatever was
    /// aimed at it (a body that only stands in the swings is at nothing wherever it
    /// stands; one that holds the boss and strikes back keeps the blows it took).
    pub fn part(&self) -> u64 {
        if self.damage() + self.healing == 0 {
            0
        } else {
            self.work()
        }
    }
}

/// One who fought beside a trial's candidate (`Ledger::helpers`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Helper {
    pub id: EntityId,
    /// A player; else a companion.
    pub human: bool,
    /// Per mille of the damage its party dealt to the encounter, and of the party's
    /// credited healing.
    pub damage: u32,
    pub healing: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ledger {
    /// Server tick the encounter was engaged at.
    pub engaged: Tick,
    entries: BTreeMap<EntityId, Entry>,
    /// The creatures of the encounter that fell, in order, each with the body whose blow
    /// felled it (0: nobody's: the world, or a party that has gone out since).
    felled: Vec<(EntityId, EntityId)>,
}

impl Ledger {
    pub fn new(engaged: Tick) -> Ledger {
        Ledger {
            engaged,
            entries: BTreeMap::new(),
            felled: Vec::new(),
        }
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

    /// A creature damaged `who`: `amount` is what landed, `raw` what was aimed (before the
    /// block), `blow` whether it was a swing or a projectile (not an area, not a status).
    pub fn struck(&mut self, who: &Who, amount: u32, raw: u32, blow: bool) {
        let e = self.entry(who);
        e.taken += amount as u64;
        if blow {
            e.blows += raw as u64;
        }
    }

    /// `healer` restored `amount` health on `target`. Credited only as far as it mends what
    /// the creatures did to that target; returns the credit.
    pub fn healed(&mut self, healer: &Who, target: EntityId, amount: u32) -> u32 {
        let Some(t) = self.entries.get_mut(&target) else {
            return 0;
        };
        let credit = (t.taken.saturating_sub(t.mended)).min(amount as u64);
        if credit == 0 {
            return 0;
        }
        t.mended += credit;
        self.entry(healer).healing += credit;
        credit as u32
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
    /// humans, each credited with its own work and that of the companions it commands
    /// (`Entry::work`: damage, healing and blows taken).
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
                            contribution: e.work() + squad().map(|c| c.work()).sum::<u64>(),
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

    /// Who fought beside `candidate` (START.md 5: a result names them): the other bodies
    /// of its party on the ledger, each with its share of the damage the party dealt to
    /// the encounter and of the party's credited healing, per mille (with the candidate's
    /// `Standing::own` they are the whole); by damage, the most first.
    pub fn helpers(&self, candidate: EntityId) -> Vec<Helper> {
        let Some(me) = self.entries.get(&candidate) else {
            return Vec::new();
        };
        let pm = |num: u64, den: u64| -> u32 { (num * 1000).checked_div(den).unwrap_or(0) as u32 };
        let party = || self.entries.values().filter(|e| e.party == me.party);
        let damage: u64 = party().map(|e| e.damage()).sum();
        let healing: u64 = party().map(|e| e.healing).sum();
        let mut out: Vec<Helper> = self
            .entries
            .iter()
            .filter(|(id, e)| **id != candidate && e.party == me.party)
            .map(|(id, e)| Helper {
                id: *id,
                human: e.human,
                damage: pm(e.damage(), damage),
                healing: pm(e.healing, healing),
            })
            .collect();
        out.sort_by(|a, b| b.damage.cmp(&a.damage).then(a.id.cmp(&b.id)));
        out
    }

    /// What a trial sees of `candidate` (a human participant), `secs` after engaging.
    pub fn standing(&self, candidate: EntityId, secs: u32) -> Option<Standing> {
        let me = self.entries.get(&candidate).filter(|e| e.human)?;
        let pm = |num: u64, den: u64| -> u32 { (num * 1000).checked_div(den).unwrap_or(0) as u32 };
        let all = || self.entries.values();
        let mine = |e: &&Entry| e.party == me.party;
        let squad = |e: &&Entry| !e.human && e.owner == candidate;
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
            own: pm(me.part(), all().filter(mine).map(|e| e.part()).sum()),
            last_blow: self.last_blow() == Some(candidate),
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

    #[test]
    fn a_commander_is_credited_with_its_squad() {
        let mut l = Ledger::new(10);
        let (leader, tank, dps) = (human(1), companion(2, 1), companion(3, 1));
        // The leader fights from the stance: no damage of its own.
        l.dealt(&tank, BOSS, 300, true);
        l.dealt(&dps, BOSS, 500, true);
        l.dealt(&dps, ADD, 100, false);
        l.struck(&tank, 40, 200, true);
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
            // What its squad dealt, and the blows its tank took.
            vec![loot::Member {
                id: 1,
                contribution: 900 + 200,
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
        l.struck(&tank, 1200, 3000, true);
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
        l.struck(&tank, 1600, 2000, true);
        l.dealt(&striker, BOSS, 6000, false);
        l.struck(&bystander, 1000, 3600, true);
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
        l.struck(&tank, 80, 400, true);
        assert_eq!(l.healed(&healer, tank.id, 50), 50);
        // Only 30 of the next 50 mend what the boss did.
        assert_eq!(l.healed(&healer, tank.id, 50), 30);
        assert_eq!(l.healed(&healer, tank.id, 50), 0);
        // An area is damage taken but not a blow: it does not count for the tank lens.
        l.struck(&healer, 70, 70, false);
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
        // the 910 its party did (what a step's `own` asks of). The rival, alone in its
        // party, has all of its own.
        let s = l.standing(1, 5).unwrap();
        assert_eq!((s.damage, s.own), (10, 10));
        let r = l.standing(9, 5).unwrap();
        assert_eq!((r.damage, r.own), (90, 1000));
        // The part is work, as the loot counts it, of a body that acted: one who holds
        // the boss and strikes back has its blows and the blows it took; one who mends
        // has its mending; one who only stands in the swings has nothing.
        let mut w = Ledger::new(0);
        let of_party = |id| Who {
            id,
            party: 1,
            owner: id,
            human: true,
        };
        let (tank, healer, idle) = (of_party(1), of_party(3), of_party(4));
        let striker = companion(2, 1);
        w.dealt(&striker, BOSS, 500, true);
        w.dealt(&tank, BOSS, 100, false);
        w.struck(&tank, 300, 300, true);
        assert_eq!(w.healed(&healer, 1, 100), 100);
        w.struck(&idle, 250, 250, true);
        let part = |id| w.standing(id, 5).unwrap().own;
        assert_eq!((part(1), part(3), part(4)), (400, 100, 0));
        // The loot's split still counts what was aimed at the idle one (ECONOMY.md 9).
        assert_eq!(
            w.participants().find(|(id, _)| *id == 4).unwrap().1.work(),
            250
        );
        // Who fought beside it: its companion, by its share of the party's damage; the
        // rival is another party.
        assert_eq!(
            l.helpers(1),
            vec![Helper {
                id: 2,
                human: false,
                damage: 989,
                healing: 0
            }]
        );
        assert!(l.helpers(9).is_empty() && l.helpers(77).is_empty());
        // A blow from nobody on the ledger (the world, a party gone out) is nobody's.
        l.felled(BOSS, 77);
        assert_eq!(l.last_blow(), None);
        let mut m = Ledger::new(0);
        m.dealt(&rival, BOSS, 5, false);
        m.felled(BOSS, 9);
        assert!(m.standing(9, 1).unwrap().last_blow);
        assert!(m.remove_party(9).len() == 1 && m.last_blow().is_none());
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
}
