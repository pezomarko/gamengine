//! Role trials (COMPANIONS.md 11): an encounter plus conditions, judged for each human
//! participant when the encounter is cleared. The verdict is a pure function of the trial
//! and of what the ledger says about the candidate.

/// The role lens: each share is per mille of the encounter's total; 0 = not asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Lens {
    /// The candidate's own damage, of all damage dealt to the creatures.
    pub damage: u16,
    /// The blows aimed at the candidate, of all blows the creatures aimed at anyone.
    pub tank: u16,
    /// The candidate's credited healing, of all credited healing.
    pub healing: u16,
    /// Damage the candidate's companions dealt under its `Attack` orders, of the party's.
    pub command: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct TrialDef {
    /// What is recorded on the character.
    pub key: String,
    pub name: String,
    pub map: String,
    pub encounter: String,
    /// Seconds from engaging to clearing; 0 = no limit.
    pub time_limit_s: u32,
    /// Deaths among the candidate and its companions; `None` = any number.
    pub max_party_deaths: Option<u8>,
    /// Humans in the candidate's party; 0 = any number.
    pub max_humans: u8,
    pub lens: Lens,
    /// The candidate's own part (START.md 5, 2026-12-24), per mille of its party's work
    /// (`Standing::own`: damage dealt, healing credited, blows taken): this much, or the
    /// last blow, so that a step is not cleared for somebody who does nothing; 0 = not
    /// asked. Of several people of one party each is asked his share (`TrialDef::asks`).
    pub own: u16,
    /// Or so many of its own acts that told: any one of the kinds.
    pub acts: Acts,
    /// The same for one who fights it beside somebody of his party who has the stage
    /// already (START.md 5, "Doors": who is behind his party): the fight beside a veteran
    /// is too short for a measure that was set for a squad that waits. All 0: not asked
    /// (the Warden's: his pass opens the rite).
    pub beside: Acts,
    /// The pass waits while the candidate carries what only a shrine takes off (START.md 5,
    /// the Antechamber: `Standing::venom`): the part and a clean body make it his.
    pub wash: bool,
    /// A sparring partner's trial (START.md 5, the Yard): beaten, he rests this many seconds.
    /// 0: his creature's own `respawn_s`.
    pub rest_s: u16,
    /// For how many seconds of the fight a lent squad holds back for a commander who has not
    /// passed this stage and has not taken part in it yet (START.md 5): it guards and heals
    /// him and does no harm. 0: it does not wait.
    pub hold_s: u16,
    /// What such a squad's harm to the stage's creatures is then, per mille of what it would
    /// be: the room is there to be won by its commander. 1000: all of it.
    pub squad_harm: u16,
    /// Of whom the trial is, by the creature's key (START.md 5, the Yard): every post of
    /// that creature on `map` is this trial's fight, whatever the map calls its encounter.
    /// Empty: the encounter's name says it alone.
    pub creature: String,
    /// The creature is a teacher: he fights one pupil at a time, in these rounds, each of
    /// which asks for one thing; after each he goes down on a knee, and after the last he
    /// yields, which clears the encounter. He strikes nobody first, and fights nobody who
    /// has the stage before this one to pass. Empty: an ordinary fight.
    pub rounds: Vec<Round>,
    /// How many blows landed on him a teacher's round of striking asks for (one of his own
    /// turned counts as two: a body may be made for guarding). By their number and not by his
    /// health: of eight bodies one deals six times what another does (START.md 5).
    pub blows: u8,
    /// Seconds a teacher stays on his knee between two rounds.
    pub knee_s: u16,
}

impl TrialDef {
    /// What a step asks of each of `people` who fight it as one party: the row's numbers are
    /// of one with his squad; two who come together have two squads at the same foes, and
    /// each is asked half (rounded up).
    pub fn asks(&self, people: u32) -> (u16, Acts) {
        let share = |n: u16| n.div_ceil(people.clamp(1, 100) as u16);
        let acts = Acts {
            struck: share(self.acts.struck),
            guarded: share(self.acts.guarded),
            mended: share(self.acts.mended),
        };
        (share(self.own), acts)
    }
}

/// How many of one kind of act make a stage one's own whatever they were worth beside the
/// squad's (START.md 5): a healer who heals through the Warden's whole fight does 8% of its
/// work, next to a tank and two who strike, and has played her part (the owner, 2026-12-24:
/// "Tank and healer should really not have to deal damage for 'pass'"). 0: no number will do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Acts {
    /// Blows of its own that landed.
    pub struck: u16,
    /// Blows it took while it held the fight.
    pub guarded: u16,
    /// Heals that were needed.
    pub mended: u16,
}

impl Acts {
    /// `did`: `Standing::acts`.
    pub fn done(&self, did: &[u32; 4]) -> bool {
        [self.struck, self.guarded, self.mended]
            .iter()
            .zip(did)
            .any(|(need, did)| *need > 0 && *did >= *need as u32)
    }
}

/// The one thing a teacher's round asks for ([`TrialDef::rounds`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Round {
    /// Land so many blows on him ([`TrialDef::blows`]).
    Strike,
    /// Turn one of his shown blows: block it, parry it, or be out of its shape.
    Turn,
    /// Use the body's own skill, on whatever it is for.
    Skill,
}

impl Round {
    pub fn from_name(name: &str) -> Option<Round> {
        match name {
            "strike" => Some(Round::Strike),
            "turn" => Some(Round::Turn),
            "skill" => Some(Round::Skill),
            _ => None,
        }
    }
}

/// A cell of the bar (WORDS.md 1), by the name content gives it: `journey.toml`'s `opens`
/// and the kinds of LOOK.md 2.5 (`attack`, `second`, `guard`, `skill`, `spell`,
/// `signature`). The words name it `cell.<key>` by its slot (`primary`, `body`, `weapon`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Cell {
    Attack,
    Second,
    Guard,
    /// The body skill.
    Skill,
    /// The weapon skill.
    Spell,
    Signature,
}

impl Cell {
    /// The six in the bar's order.
    pub const ALL: [Cell; 6] = [
        Cell::Attack,
        Cell::Second,
        Cell::Guard,
        Cell::Skill,
        Cell::Spell,
        Cell::Signature,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Cell::Attack => "attack",
            Cell::Second => "second",
            Cell::Guard => "guard",
            Cell::Skill => "skill",
            Cell::Spell => "spell",
            Cell::Signature => "signature",
        }
    }

    pub fn from_name(name: &str) -> Option<Cell> {
        Cell::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// A row of the table of quests (`assets/content/quests.toml`, CONTENT.md 3.5): brother
/// Toma's six questions today, and any giver's quest beside them (TB-306). A row says who
/// asks, what opens it, the deed that answers it and where, and what its answer lights. Its
/// pass is carried as an act of the pack's trials (no encounter, its own map:
/// [`QuestDef::act`]), so that the hub writes it as it writes any trial's and pays nothing
/// for it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct QuestDef {
    /// What is recorded on the character; unique among quests and trials.
    pub key: String,
    /// Who asks: a person's role (`CreatureDef::role`).
    pub giver: String,
    /// What answers it, and what that deed names.
    pub deed: Deed,
    /// The trial whose pass opens it: a stage's, whose name says what it waits for
    /// (`ContentPack::stage_of`); empty: open from the first second.
    pub after: String,
    /// The map its deed is done on, a zone's map name (`town`: the Town, and the land the
    /// journey's stack serves from a directory of that name; `dungeon`).
    pub map: String,
    /// The letter an answer lights (START.md 5), 1 to 6; `None`: it lights none.
    pub letter: Option<u8>,
}

/// The kind of deed that answers a quest (CONTENT.md 3.5, TB-306), with what that kind
/// names. The zone judges each kind by its own arm (`gm-server` `zone/questions.rs`) and
/// the client says each by its own (`gm-client` `quests.rs`). One kind today.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum Deed {
    /// The asked cell's own ability, used by the character's own body so that it tells
    /// (START.md 5, "Toma's questions, the contract"), done against a creature of the trial
    /// `against` (`yard`: a Sparring Master); `against` empty: whoever the cell tells on.
    Cell { cell: Cell, against: String },
    /// Speaking to each of these persons (roles, `CreatureDef::role`), in any order: each is
    /// a part, written under an act of its own ([`QuestDef::part_key`]); with every part in,
    /// speaking to the giver answers the quest (TB-307).
    Speak { to: Vec<String> },
    /// Carrying a thing to the person `to` (a role): the thing is taken (a part,
    /// [`TAKEN`]: today from the giver, spoken to), and speaking to `to` with it answers the
    /// quest (TB-308). The thing is the part on the books, not an item in the bag.
    Carry { to: String },
    /// Taking a thing at a place of the land (`place`: its key) and bringing it back to the
    /// giver (TB-309): `E` at the place takes it (the part [`TAKEN`]); with it taken, speaking
    /// to the giver answers the quest.
    Take { place: String },
}

/// The part a carry deed's thing is taken by: `<key>_taken`.
pub const TAKEN: &str = "taken";

impl QuestDef {
    /// The trial its pass is written under: an act of its map, which no encounter's
    /// clearing passes (as the first blow is).
    pub fn act(&self) -> TrialDef {
        TrialDef {
            key: self.key.clone(),
            map: self.map.clone(),
            ..TrialDef::default()
        }
    }

    /// The cell it asks about, where its deed is a cell's.
    pub fn cell(&self) -> Option<Cell> {
        match self.deed {
            Deed::Cell { cell, .. } => Some(cell),
            Deed::Speak { .. } | Deed::Carry { .. } | Deed::Take { .. } => None,
        }
    }

    /// Its parts' names, each written under
    /// `<key>_<name>`: a speak deed's roles in the row's order, a carry deed's one [`TAKEN`];
    /// none for a deed of one act.
    pub fn parts(&self) -> Vec<&str> {
        match &self.deed {
            Deed::Cell { .. } => Vec::new(),
            Deed::Speak { to } => to.iter().map(String::as_str).collect(),
            Deed::Carry { .. } | Deed::Take { .. } => vec![TAKEN],
        }
    }

    /// Whom the quest waits for once its parts are all in: the giver, or a carry deed's
    /// receiver.
    pub fn back_to(&self) -> &str {
        match &self.deed {
            Deed::Carry { to } => to,
            _ => &self.giver,
        }
    }

    /// The key a part's pass is written under: `<key>_<role>` (TB-307), an act of the pack's
    /// trials as its answer's is, so that the hub keeps a quest's progress with no table of
    /// its own.
    pub fn part_key(&self, role: &str) -> String {
        format!("{}_{role}", self.key)
    }

    /// Whether the part of `role` is among `passed` (a journey's), without making its key.
    pub fn part_done(&self, role: &str, passed: &[String]) -> bool {
        let of = |p: &String| {
            p.strip_prefix(self.key.as_str())
                .and_then(|r| r.strip_prefix('_'))
                == Some(role)
        };
        passed.iter().any(of)
    }

    /// The trials it is carried by: its answer's act, then each part's.
    pub fn acts(&self) -> Vec<TrialDef> {
        let part = |name: &str| TrialDef {
            key: self.part_key(name),
            ..self.act()
        };
        std::iter::once(self.act())
            .chain(self.parts().into_iter().map(part))
            .collect()
    }
}

/// What a trial sees of one candidate (`gm_core::encounter::Ledger::standing`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Standing {
    pub secs: u32,
    pub party_deaths: u32,
    pub humans: u32,
    /// Per mille, as in [`Lens`].
    pub damage: u32,
    pub tank: u32,
    pub healing: u32,
    pub command: u32,
    /// The candidate's own part: its own work (`Entry::work`: what it fought, guarded,
    /// mended and helped; the loot's member share reads the same), per mille of the work
    /// of its whole **party** (itself, its party's people, their companions): what a
    /// step's `own` asks of. Another party at the same creatures neither thins it nor
    /// feeds it.
    pub own: u32,
    /// What the own work is made of, per mille of it: fought, guarded, mended, helped
    /// (`Entry::mix`).
    pub mix: [u32; 4],
    /// Of the blows the creatures aimed at the candidate, per mille: those that counted
    /// (it held the fight when they came). 0 when none was aimed at it.
    pub held: u32,
    /// The candidate struck the blow that felled the encounter's last creature.
    pub last_blow: bool,
    /// It was in the fight itself: it acted there, or a creature aimed at it. False: it is
    /// on the ledger by its companions alone.
    pub there: bool,
    /// Health its own blows took off its own side in the fight (`Entry::wounded`).
    pub wounded: u32,
    /// Its own acts that told, by kind as `mix` has them (`Entry::acts`).
    pub acts: [u32; 4],
    /// A creature of the fight put on it what only a shrine takes off.
    pub afflicted: bool,
    /// It was washed off it.
    pub washed: bool,
    /// It is on it now (the zone's to say, not the ledger's).
    pub venom: bool,
    /// Somebody of its party who fought beside it has this stage already (the zone's to
    /// say): `TrialDef::beside` is what is asked of it then.
    pub beside: bool,
}

impl core::fmt::Display for Standing {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let pc = |v: u32| v as f32 / 10.0;
        write!(
            f,
            "{} s, {} of the party died; {:.1}% of the damage, {:.1}% of the blows, {:.1}% of the healing, {:.1}% under orders",
            self.secs,
            self.party_deaths,
            pc(self.damage),
            pc(self.tank),
            pc(self.healing),
            pc(self.command)
        )
    }
}

/// The first condition a candidate failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    TooSlow {
        secs: u32,
        limit: u32,
    },
    Deaths {
        deaths: u32,
        limit: u32,
    },
    Humans {
        humans: u32,
        limit: u32,
    },
    Damage {
        have: u32,
        need: u32,
    },
    Tank {
        have: u32,
        need: u32,
    },
    Healing {
        have: u32,
        need: u32,
    },
    Command {
        have: u32,
        need: u32,
    },
    /// Neither the own share of the damage nor the last blow.
    OwnShare {
        have: u32,
        need: u32,
    },
    /// All but a clean body (`TrialDef::wash`): the stage waits for the wash.
    Unwashed,
}

impl core::fmt::Display for Failure {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let pc = |v: &u32| *v as f32 / 10.0;
        match self {
            Failure::TooSlow { secs, limit } => write!(f, "took {secs} s, the limit is {limit} s"),
            Failure::Deaths { deaths, limit } => {
                write!(f, "{deaths} of the party died, at most {limit} may")
            }
            Failure::Humans { humans, limit } => {
                write!(f, "{humans} players in the party, at most {limit} may be")
            }
            Failure::Damage { have, need } => write!(
                f,
                "dealt {:.1}% of the damage, {:.1}% is asked",
                pc(have),
                pc(need)
            ),
            Failure::Tank { have, need } => write!(
                f,
                "took {:.1}% of the blows, {:.1}% is asked",
                pc(have),
                pc(need)
            ),
            Failure::Healing { have, need } => write!(
                f,
                "did {:.1}% of the healing, {:.1}% is asked",
                pc(have),
                pc(need)
            ),
            Failure::Command { have, need } => write!(
                f,
                "{:.1}% of the party's damage was dealt under your orders, {:.1}% is asked",
                pc(have),
                pc(need)
            ),
            Failure::OwnShare { have, need } => write!(
                f,
                "you did {:.1}% of your party's work and not the last blow: {:.1}%, or the last blow, is asked",
                pc(have),
                pc(need)
            ),
            Failure::Unwashed => write!(f, "their venom is still on you"),
        }
    }
}

/// Judge one candidate: `Ok` is a pass, `Err` names the first condition that failed.
pub fn judge(def: &TrialDef, s: &Standing) -> Result<(), Failure> {
    if def.time_limit_s > 0 && s.secs > def.time_limit_s {
        return Err(Failure::TooSlow {
            secs: s.secs,
            limit: def.time_limit_s,
        });
    }
    if let Some(limit) = def.max_party_deaths
        && s.party_deaths > limit as u32
    {
        return Err(Failure::Deaths {
            deaths: s.party_deaths,
            limit: limit as u32,
        });
    }
    if def.max_humans > 0 && s.humans > def.max_humans as u32 {
        return Err(Failure::Humans {
            humans: s.humans,
            limit: def.max_humans as u32,
        });
    }
    let (own, acts) = def.asks(s.humans);
    let helped = s.beside && def.beside.done(&s.acts);
    if own > 0 && s.own < own as u32 && !s.last_blow && !acts.done(&s.acts) && !helped {
        return Err(Failure::OwnShare {
            have: s.own,
            need: own as u32,
        });
    }
    let l = &def.lens;
    if s.damage < l.damage as u32 {
        return Err(Failure::Damage {
            have: s.damage,
            need: l.damage as u32,
        });
    }
    if s.tank < l.tank as u32 {
        return Err(Failure::Tank {
            have: s.tank,
            need: l.tank as u32,
        });
    }
    if s.healing < l.healing as u32 {
        return Err(Failure::Healing {
            have: s.healing,
            need: l.healing as u32,
        });
    }
    if s.command < l.command as u32 {
        return Err(Failure::Command {
            have: s.command,
            need: l.command as u32,
        });
    }
    if def.wash && s.venom {
        return Err(Failure::Unwashed);
    }
    Ok(())
}

/// Whether a candidate whose fight is won lacks nothing but the wash: its stage is not
/// failed, it waits.
pub fn owes_the_wash(def: &TrialDef, s: &Standing) -> bool {
    let clean = Standing { venom: false, ..*s };
    def.wash && s.venom && judge(def, &clean).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trial(lens: Lens) -> TrialDef {
        TrialDef {
            key: "t".into(),
            name: "T".into(),
            map: "dungeon".into(),
            encounter: "warden".into(),
            time_limit_s: 300,
            max_party_deaths: Some(1),
            max_humans: 1,
            lens,
            own: 0,
            wash: false,
            rest_s: 0,
            creature: String::new(),
            rounds: Vec::new(),
            blows: 0,
            knee_s: 0,
            hold_s: 0,
            squad_harm: 1000,
            acts: Acts::default(),
            beside: Acts::default(),
        }
    }

    #[test]
    fn conditions_are_checked_in_order_and_named() {
        let def = trial(Lens {
            command: 500,
            ..Lens::default()
        });
        let good = Standing {
            secs: 120,
            party_deaths: 1,
            humans: 1,
            damage: 200,
            tank: 100,
            healing: 0,
            command: 640,
            own: 200,
            mix: [1000, 0, 0, 0],
            held: 0,
            ..Standing::default()
        };
        assert_eq!(judge(&def, &good), Ok(()));
        assert_eq!(
            judge(&def, &Standing { secs: 301, ..good }),
            Err(Failure::TooSlow {
                secs: 301,
                limit: 300
            })
        );
        assert_eq!(
            judge(
                &def,
                &Standing {
                    party_deaths: 2,
                    ..good
                }
            ),
            Err(Failure::Deaths {
                deaths: 2,
                limit: 1
            })
        );
        assert_eq!(
            judge(&def, &Standing { humans: 2, ..good }),
            Err(Failure::Humans {
                humans: 2,
                limit: 1
            })
        );
        let f = judge(
            &def,
            &Standing {
                command: 499,
                ..good
            },
        )
        .unwrap_err();
        assert_eq!(
            f,
            Failure::Command {
                have: 499,
                need: 500
            }
        );
        assert!(f.to_string().contains("49.9%"), "{f}");
    }

    #[test]
    fn no_limits_means_no_limits() {
        let def = TrialDef {
            time_limit_s: 0,
            max_party_deaths: None,
            max_humans: 0,
            ..trial(Lens::default())
        };
        let s = Standing {
            secs: 99_999,
            party_deaths: 40,
            humans: 12,
            ..Standing::default()
        };
        assert_eq!(judge(&def, &s), Ok(()));
        // Each lens fails on its own share.
        for (lens, expect) in [
            (
                Lens {
                    damage: 350,
                    ..Lens::default()
                },
                Failure::Damage { have: 0, need: 350 },
            ),
            (
                Lens {
                    tank: 500,
                    ..Lens::default()
                },
                Failure::Tank { have: 0, need: 500 },
            ),
            (
                Lens {
                    healing: 500,
                    ..Lens::default()
                },
                Failure::Healing { have: 0, need: 500 },
            ),
        ] {
            let def = TrialDef {
                lens,
                ..def.clone()
            };
            assert_eq!(judge(&def, &s), Err(expect));
        }
    }

    /// START.md 5: its part of its party's work, or the last blow; a bystander whose
    /// squad did the work has neither. Each of a party's people is asked his share of it.
    #[test]
    fn a_candidate_with_its_share_or_the_last_blow_passes_and_a_bystander_does_not() {
        let def = TrialDef {
            time_limit_s: 0,
            max_party_deaths: None,
            max_humans: 0,
            own: 250,
            ..trial(Lens::default())
        };
        let bystander = Standing {
            own: 0,
            humans: 1,
            ..Standing::default()
        };
        let f = judge(&def, &bystander).unwrap_err();
        assert_eq!(f, Failure::OwnShare { have: 0, need: 250 });
        assert!(f.to_string().contains("last blow"), "{f}");
        let share = Standing {
            own: 250,
            ..bystander
        };
        assert_eq!(judge(&def, &share), Ok(()));
        let finisher = Standing {
            own: 40,
            last_blow: true,
            ..bystander
        };
        assert_eq!(judge(&def, &finisher), Ok(()));
        assert_eq!(
            judge(
                &def,
                &Standing {
                    own: 249,
                    ..bystander
                }
            ),
            Err(Failure::OwnShare {
                have: 249,
                need: 250
            })
        );
        // Two people in one party: half is asked of each.
        let of_two = Standing {
            own: 125,
            humans: 2,
            ..bystander
        };
        assert_eq!(judge(&def, &of_two), Ok(()));
        assert_eq!(
            judge(&def, &Standing { own: 124, ..of_two }),
            Err(Failure::OwnShare {
                have: 124,
                need: 125
            })
        );
        // The share of everybody's damage is a role's lens, not the own hand's measure:
        // a second party at the same creature changes nothing here.
        let beside_strangers = Standing {
            damage: 100,
            own: 400,
            ..bystander
        };
        assert_eq!(judge(&def, &beside_strangers), Ok(()));
        // Not asked: as before.
        let open = TrialDef { own: 0, ..def };
        assert_eq!(judge(&open, &bystander), Ok(()));
    }

    /// START.md 5, the Antechamber: the pass waits for the wash of who took part and carries
    /// the venom, and of nobody else: a wash gives no part in a fight, and who was never
    /// poisoned has nothing to wash off.
    #[test]
    fn the_shrine_s_lesson_waits_for_who_carries_venom() {
        let def = TrialDef {
            time_limit_s: 0,
            max_party_deaths: None,
            max_humans: 0,
            own: 100,
            wash: true,
            ..trial(Lens::default())
        };
        let little = Standing {
            own: 40,
            ..Standing::default()
        };
        let share = Err(Failure::OwnShare {
            have: 40,
            need: 100,
        });
        assert_eq!(judge(&def, &little), share);
        // Poisoned and washed, with too small a part: still not his.
        let poisoned = Standing {
            afflicted: true,
            venom: true,
            ..little
        };
        assert_eq!(judge(&def, &poisoned), share);
        assert!(!owes_the_wash(&def, &poisoned));
        let washed = |s: Standing| Standing {
            washed: true,
            venom: false,
            ..s
        };
        assert_eq!(judge(&def, &washed(poisoned)), share);
        // His part, and the venom on him: it waits, and the wash makes it his.
        let fought = Standing {
            own: 100,
            ..poisoned
        };
        assert_eq!(judge(&def, &fought), Err(Failure::Unwashed));
        assert!(owes_the_wash(&def, &fought));
        assert_eq!(judge(&def, &washed(fought)), Ok(()));
        // Never touched by it: nothing to wait for.
        let untouched = Standing { own: 100, ..little };
        assert_eq!(judge(&def, &untouched), Ok(()));
        assert!(!owes_the_wash(&def, &untouched));
        // A stage without the lesson does not look.
        let plain = TrialDef { wash: false, ..def };
        assert_eq!(judge(&plain, &fought), Ok(()));
        assert!(!owes_the_wash(&plain, &fought));
    }

    /// START.md 5, 2026-12-25: a share of the work, or enough of any one kind of act, or the last
    /// blow; and one who did a little of everything has not done enough of anything.
    #[test]
    fn a_stage_is_ones_own_by_its_share_or_by_what_one_did() {
        let def = TrialDef {
            own: 50,
            acts: Acts {
                struck: 20,
                guarded: 8,
                mended: 0,
            },
            time_limit_s: 0,
            max_party_deaths: None,
            max_humans: 0,
            ..trial(Lens::default())
        };
        let did = |own, acts| Standing {
            own,
            acts,
            ..Standing::default()
        };
        for (standing, passes) in [
            (did(50, [0; 4]), true),
            (did(49, [0; 4]), false),
            (did(10, [20, 0, 0, 0]), true),
            (did(10, [0, 8, 0, 0]), true),
            (did(49, [19, 7, 0, 9]), false),
            (did(10, [0, 0, 99, 0]), false),
            (
                Standing {
                    last_blow: true,
                    ..did(1, [1, 0, 0, 0])
                },
                true,
            ),
        ] {
            assert_eq!(judge(&def, &standing).is_ok(), passes, "{standing:?}");
        }
        // Two people, two squads: each is asked half.
        let two = |own, acts| Standing {
            humans: 2,
            ..did(own, acts)
        };
        assert!(judge(&def, &two(25, [0; 4])).is_ok());
        assert!(judge(&def, &two(24, [10, 0, 0, 0])).is_ok());
        assert_eq!(
            judge(&def, &two(24, [9, 3, 0, 0])),
            Err(Failure::OwnShare { have: 24, need: 25 })
        );
    }
}
