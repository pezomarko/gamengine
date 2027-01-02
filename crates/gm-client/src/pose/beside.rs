//! What the build's count does not act. It acts with a weapon the abilities that are that
//! weapon's own, over the ground its first alone, and every guard standing: a movement of his
//! that Whirlwind plays, or Frost Breath on the run, is looked at by nobody there. So the bench
//! counts those by the same code (`gm_content::held`), and says of them that the build does not.

use std::collections::BTreeSet;

use gm_content::held::{Beat, Body, Stance, Weapon, World};
use gm_core::sim::anim;
use gm_model::anim::{Act, Motion, row_of};
use gm_model::blow::Blow;
use gm_model::clips::{ClipSet, NONE, Play, hold};

use super::moves::Ability;
use super::plays::{Kind, Player, Who, nobody};

/// A run, units a second: the count's own.
const RUN: f32 = gm_content::held::RUN;

/// How a weapon is acted beside the build's count: what plays, and on what ground.
#[derive(Clone, Debug, PartialEq)]
pub struct Ways {
    pub kind: Kind,
    pub stands: bool,
    pub runs: bool,
}

/// A weapon with one thing it is acted with, that the build does not count.
pub struct Beside {
    pub player: Player,
    /// The weapon with that one ability (one of nobody's, for a hold's plain blow or cast).
    pub weapon: Weapon,
    pub ways: Ways,
}

/// The stances that are counted of a weapon: all that the build has, or those of `ways`.
pub fn stances(world: &World, body: &Body, weapon: &Weapon, ways: Option<&Ways>) -> Vec<Stance> {
    let mut all = world.stances(body, weapon);
    let Some(ways) = ways else {
        return all;
    };
    if ways.kind == Kind::Guard {
        all.retain(|s| s.name == "guard");
        for s in &mut all {
            s.name = "running guard".into();
            for beat in &mut s.beats {
                let state = match beat.state {
                    anim::IDLE => anim::RUN,
                    state => state,
                };
                *beat = Beat {
                    state,
                    speed: RUN,
                    ..*beat
                };
            }
        }
        return all;
    }
    all.retain(|s| match &s.act {
        Some(_) if s.name.starts_with("running ") => ways.runs,
        Some(_) => ways.stands,
        None => false,
    });
    all
}

/// The set asked for what plays with a weapon in the hands.
struct Asks<'a> {
    now: &'a ClipSet,
    was: &'a ClipSet,
    weapon: &'a Weapon,
}

impl Asks<'_> {
    fn row<'s>(
        &self,
        set: &'s ClipSet,
        kind: Kind,
        ability: Option<(&str, Act)>,
    ) -> Option<&'s Play> {
        let off = self.weapon.off.as_deref();
        let motion = Motion {
            clips: Some(set),
            hold: set.hold_of(&self.weapon.right),
            off: off.map_or(hold::EMPTY, |k| set.hold_of(k)),
            act: ability.map(|a| a.1),
            ability: ability.map(|a| a.0),
            ..Motion::NONE
        };
        row_of(set, kind.state(), &motion)
    }

    /// The row that plays, where it plays a movement that is not the game's own there: one that
    /// was made or changed, or given to it, or put on other legs.
    fn his(&self, kind: Kind, ability: Option<(&str, Act)>) -> Option<&Play> {
        fn of<'s>(set: &'s ClipSet, row: &Play) -> Option<&'s Blow> {
            set.blows.get(usize::from(row.path))
        }
        let row = self.row(self.now, kind, ability)?;
        let path = of(self.now, row)?;
        let was = self.row(self.was, kind, ability);
        let same = was.is_some_and(|was| {
            let how = |p: &Play| (p.clip, p.legs, p.flags);
            how(was) == how(row) && of(self.was, was) == Some(path)
        });
        (!same).then_some(row)
    }
}

/// Everything that plays a movement of his and that the build does not act: each with the
/// weapons the game has it with, and with those it was `looked` at with here. The world's own
/// set is the game's; `set`: the rows as they are now, of these `holds`.
pub fn of(
    world: &World,
    (set, holds): (&ClipSet, &[String]),
    abilities: &[Ability],
    looked: &BTreeSet<(String, String)>,
) -> Vec<Beside> {
    let mut out = Vec::new();
    for weapon in world.weapons.iter() {
        let asks = Asks {
            now: set,
            was: &world.set,
            weapon,
        };
        let mine = |a: &Ability| a.with.contains(&weapon.key);
        let has = |a: &&Ability| {
            let any = a.with.is_empty() && !a.creature;
            let here = || (a.key.clone(), weapon.key.clone());
            any || mine(a) || looked.contains(&here())
        };
        let all = abilities.iter().filter(|a| !a.retired && !a.guards);
        let mut all: Vec<&Ability> = all.filter(has).collect();
        all.sort_by_key(|a| !mine(a));
        // Of a hold's plain blow and cast: who strikes it, and what the build acts of it.
        let mut plain: [Vec<(&Ability, &Play, bool, bool)>; 2] = Default::default();
        for a in all {
            let Some(row) = asks.his(a.kind(), Some((&a.key, a.act))) else {
                continue;
            };
            let at = weapon.acts.iter().position(|(k, _)| *k == a.key);
            let (stands, runs) = (at.is_none(), at != Some(0));
            if row.ability == NONE {
                plain[usize::from(a.kind() == Kind::Cast)].push((a, row, stands, runs));
            } else if a.is_shown() {
                let who = Who::Ability(a.key.clone());
                out.extend(act(world, weapon, (who, &a.key), a, (stands, runs)));
            }
        }
        // (A hold's number in the set is its place among the table's, from 1.)
        let hold = |row: &Play| {
            let at = usize::from(row.hold).checked_sub(1);
            let key = at.and_then(|i| holds.get(i)).cloned();
            Who::Hold(key.unwrap_or(gm_content::plays::ANY.into()))
        };
        for all in plain {
            // (One for all of them: it is the hold's one movement, at the times of the first.)
            let (stands, runs) = (all.iter().all(|a| a.2), all.iter().all(|a| a.3));
            if let Some((a, row, ..)) = all.iter().find(|a| a.0.is_shown()) {
                let who = (hold(row), nobody(&a.key));
                out.extend(act(world, weapon, (who.0, &who.1), a, (stands, runs)));
            }
        }
        if let Some(row) = asks.his(Kind::Guard, None) {
            let kind = Kind::Guard;
            out.push(Beside {
                player: Player {
                    who: hold(row),
                    kind,
                },
                weapon: Weapon {
                    acts: Vec::new(),
                    ..weapon.clone()
                },
                ways: Ways {
                    kind,
                    stands: false,
                    runs: true,
                },
            });
        }
    }
    out
}

/// An ability of the content acted with a weapon under a key; none: the build acts it all.
fn act(
    world: &World,
    weapon: &Weapon,
    (who, key): (Who, &str),
    a: &Ability,
    (stands, runs): (bool, bool),
) -> Option<Beside> {
    world.pack.abilities.iter().find(|d| d.key == a.key)?;
    // (At the times it is set to.)
    let script = a.script.clone()?;
    let kind = a.kind();
    (stands || runs).then(|| Beside {
        player: Player { who, kind },
        weapon: Weapon {
            acts: vec![(key.to_string(), script)],
            ..weapon.clone()
        },
        ways: Ways { kind, stands, runs },
    })
}
