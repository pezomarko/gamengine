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
    /// asked. The same number of each of a party's people.
    pub own: u16,
    /// The pass asks for the lesson's act too (START.md 5, the Antechamber): a harmful
    /// effect of the fight washed or cleansed off the candidate, or a wash at a shrine once
    /// the creatures are dead (`Standing::washed`).
    pub wash: bool,
    /// A sparring partner's trial (START.md 5, the Yard): beaten, he stays down this many
    /// seconds, and he does not strike first at who beat him. 0: his creature's own
    /// `respawn_s`, and no such courtesy.
    pub rest_s: u16,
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
    /// turned counts as two: a body may be made for guarding). By their number and not by his health: of
    /// eight bodies one deals six times what another does (START.md 5).
    pub blows: u8,
    /// Seconds a teacher stays on his knee between two rounds.
    pub knee_s: u16,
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
    /// A creature of the fight put a harmful effect on it.
    pub afflicted: bool,
    /// The lesson's act is done (`TrialDef::wash`).
    pub washed: bool,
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
    /// All but the lesson's act (`TrialDef::wash`): the stage waits for it.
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
            Failure::Unwashed => write!(f, "nothing was washed or cleansed off you"),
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
    // Where the lesson is the wash, doing it is a part of the stage as much as a blow is:
    // who was poisoned and washed it off has done what the room is for.
    let lesson = def.wash && s.afflicted && s.washed;
    if def.own > 0 && s.own < def.own as u32 && !s.last_blow && !lesson {
        return Err(Failure::OwnShare {
            have: s.own,
            need: def.own as u32,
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
    if def.wash && !s.washed {
        return Err(Failure::Unwashed);
    }
    Ok(())
}

/// Whether a candidate whose fight is won lacks nothing but the wash: its stage is not
/// failed, it waits.
pub fn owes_the_wash(def: &TrialDef, s: &Standing) -> bool {
    let washed = Standing { washed: true, ..*s };
    def.wash && !s.washed && judge(def, &washed).is_ok()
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
    /// squad did the work has neither. Each of a party's people is asked the same.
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
        // Two people in one party: the same is asked of each.
        let of_two = Standing {
            own: 250,
            humans: 2,
            ..bystander
        };
        assert_eq!(judge(&def, &of_two), Ok(()));
        assert_eq!(
            judge(&def, &Standing { own: 249, ..of_two }),
            Err(Failure::OwnShare {
                have: 249,
                need: 250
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

    /// START.md 5, the Antechamber: the pass asks for the wash. Who took part waits for it;
    /// who was poisoned and did nothing else may still learn the lesson; who was neither
    /// has no part and nothing to wash.
    #[test]
    fn the_cleanse_lesson_asks_for_the_wash() {
        let def = TrialDef {
            time_limit_s: 0,
            max_party_deaths: None,
            max_humans: 0,
            own: 1,
            wash: true,
            ..trial(Lens::default())
        };
        let none = Standing::default();
        let share = Err(Failure::OwnShare { have: 0, need: 1 });
        assert_eq!(judge(&def, &none), share);
        assert!(
            !owes_the_wash(&def, &none),
            "a wash gives no part in the fight"
        );
        let fought = Standing { own: 40, ..none };
        assert_eq!(judge(&def, &fought), Err(Failure::Unwashed));
        assert!(owes_the_wash(&def, &fought));
        let washed = |s: Standing| Standing { washed: true, ..s };
        assert_eq!(judge(&def, &washed(fought)), Ok(()));
        assert!(!owes_the_wash(&def, &washed(fought)));
        let poisoned = Standing {
            afflicted: true,
            ..none
        };
        assert_eq!(judge(&def, &poisoned), share);
        assert!(owes_the_wash(&def, &poisoned));
        assert_eq!(judge(&def, &washed(poisoned)), Ok(()));
        // A stage without the lesson: as before.
        let plain = TrialDef { wash: false, ..def };
        assert_eq!(judge(&plain, &fought), Ok(()));
        assert_eq!(judge(&plain, &washed(poisoned)), share);
        assert!(!owes_the_wash(&plain, &fought));
    }
}
