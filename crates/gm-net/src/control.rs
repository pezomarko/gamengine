//! Reliable control messages (PROTOCOL.md 8): `bitcode` payloads with a big-endian u16 length.

use bitcode::{Decode, Encode};
use gm_core::build::{Build, ContentPack, Reward, Worn};
use gm_core::scene::{Ending, Start};

/// How near somebody of the town (the smith, ITEMS.md 6.6) a body must stand to deal
/// with them: the zone enforces it, the client offers the key by it. (The trainer's
/// reach until 2026-10-20, MATRIX.md 20.)
pub const NPC_REACH: f32 = 160.0;

/// How a client asks for a build: a preset by name (the zone resolves it against its
/// content; the bots' and the arena's), a full allocation (validated by the zone against
/// MATRIX.md 9), or a body with what a player chooses on top of it (BODIES.md 3.5: the
/// thirty points, the elements, the spells; v27).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum BuildChoice {
    Preset(String),
    Custom(Build),
    Body(BodyChoice),
}

/// A player's choice at creation (BODIES.md 3.5): the body by key, the mode, the five
/// attributes (at or above the body's floors, thirty points above them), the aspects,
/// and the actives (none for a player since MATRIX.md 20; the arena's and the bots'
/// presets keep theirs). The frame, the body skill and the bare hands are the body's
/// and the content's.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct BodyChoice {
    pub body: String,
    pub mode: gm_core::vocab::Mode,
    pub attributes: gm_core::matrix::Attributes,
    pub aspects: gm_core::matrix::Aspects,
    pub actives: Vec<u16>,
}

impl BodyChoice {
    /// The build this choice is in `pack` (unvalidated; `Build::validate` says the rest).
    pub fn build(&self, pack: &ContentPack) -> Result<Build, String> {
        let body = pack
            .body(&self.body)
            .ok_or_else(|| format!("unknown body {:?}", self.body))?;
        Build::of_body(
            pack,
            body,
            self.mode,
            self.attributes,
            self.aspects,
            self.actives.clone(),
        )
        .map_err(|e| e.to_string())
    }
}

/// Where a character stands on its journey (START.md 5): the keys of the trials it has
/// passed (`ContentPack::stages` name the ones that are stages; the role trials are
/// among them too), and whether the rite has bound its build. The hub reads it, the zone
/// carries it, the client draws it; `ContentPack::current_stage` says what is next.
#[derive(Clone, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct Journey {
    pub passed: Vec<String>,
    /// The rite is done (the trial `RITE` is among `passed`): the build is fixed.
    pub bound: bool,
}

/// The trial that is the rite (START.md 5): a character that has it is bound, and the
/// arena asks for it.
pub const RITE: &str = "rite";
/// The trial that lets the rite be performed: the Warden's fall.
pub const WARDEN: &str = "warden";
/// The trial that is a new character's first blow.
pub const ARRIVAL: &str = "arrival";

impl Journey {
    pub fn has(&self, trial: &str) -> bool {
        self.passed.iter().any(|p| p == trial)
    }

    /// The Warden has fallen and the rite is not done: the character may bind, and may
    /// still change its build.
    pub fn rite_pending(&self) -> bool {
        self.has(WARDEN) && !self.bound
    }
}

/// What a client asks in the practice ground (START.md 3.3).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub enum PracticeAsk {
    /// Lift the ladder's locks: every cell the weapon and the body would have.
    Begin,
    /// Take a weapon from the rack in reach (template keys; `off` empty for none),
    /// in place of what the hands hold. An empty `weapon`: the own again.
    Take {
        weapon: String,
        off: String,
    },
    /// Show the Essence form of the weapon in hand as the signature, or stop.
    Form(bool),
    End,
    /// What hangs on the racks in reach, and what each thing would bring this body:
    /// answered by `Rack`, and nothing begins by it. v47.
    Look,
}

/// The practice state of the own body, as the zone holds it (START.md 3.3).
#[derive(Clone, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct PracticeState {
    /// The rack's weapon in the right hand and the left, template keys; empty: the own.
    pub weapon: String,
    pub off: String,
    /// The form shown as the signature, an index into the pack's abilities.
    pub form: Option<u16>,
    /// What the rack in reach lends this body, template keys; empty away from a rack.
    pub rack: Vec<String>,
}

/// A thing on a practice rack, as the body that looks at it would have it (START.md 3.3).
/// v47.
#[derive(Clone, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct RackThing {
    /// Its template's key: what `PracticeAsk::Take` names.
    pub template: String,
    /// It goes into the left hand (a shield, a focus); else into the right.
    pub left: bool,
    /// It takes both hands: with it the left is empty.
    pub both: bool,
    /// Why this body's hands cannot take it now; `None`: `Take` gives it.
    pub no: Option<RackNo>,
    pub brings: Brings,
}

/// Why a thing on the rack is not for these hands. v47.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum RackNo {
    /// The control style's hands do not hold it.
    Style,
    /// It is for the left hand, and what is in the right takes both.
    BothHands,
}

/// What a thing in hand puts on the bar for one body: indexes into the pack's abilities,
/// `None` where it changes nothing. (The zone knows which weapon brings what; a client reads
/// no item content.) v47.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct Brings {
    pub attack: Option<u16>,
    pub second: Option<u16>,
    pub guard: Option<u16>,
    /// The weapon's skill, by the body's element.
    pub skill: Option<u16>,
    /// The form the Essence would wake in it at the rite.
    pub signature: Option<u16>,
}

/// A weapon the character carries that takes an Essence form (START.md 3.2): what a
/// `Bind` may name.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct RiteForm {
    /// The item: what `Bind { item }` names.
    pub item: i64,
    /// Its template's key (`sword`).
    pub template: String,
    /// The form the Essence would take in it: the key of an ability of the pack.
    pub form: String,
    /// It is the weapon in the right hand: the signature would be on the bar at once.
    pub in_hand: bool,
}

/// What the Essence would become in a kind of weapon the character does not carry (START.md
/// 3.2): said on the card and named by no `Bind`.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct RiteOther {
    /// The key of a template of that kind: the content's first.
    pub template: String,
    /// The key of the ability it would become.
    pub form: String,
}

/// What the rite's card shows (START.md 3.2), from the hub, as it was when `Altar` was
/// asked: whether the rite may be performed, what it will fix, and the forms the
/// Essence may take. The zone remembers which build this card showed: a `Bind` fixes
/// that build or is refused (`Rite(Err)`: the build changed, ask `Altar` again).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct RiteCard {
    /// The rite may be performed: every stage of the journey before it is passed (or
    /// it was performed: always true beside `bound`). False: a `Bind` is refused in
    /// words that name the first stage missing; the client knows which from its
    /// `Journey` and the pack's stages.
    pub ready: bool,
    /// The rite was performed: nothing is redone. With `essence` none and `forms` not
    /// empty, the one late waking is still open (`Bind { item: Some }`).
    pub bound: bool,
    /// The build the rite fixes (of a bound character: the build that is fixed): the
    /// hub's copy, which is the character's whatever the client last drew.
    pub build: Build,
    /// The weapons a `Bind` may name: carried in the inventory (not at the own stall,
    /// not in storage, offered in no open trade), of a model that has a form and that the
    /// hands of the build's control style take (a First Person build's: what shoots); the one
    /// in hand first. Empty when `essence` is some: nothing is chosen then.
    pub forms: Vec<RiteForm>,
    /// Every other form the Essence may take in the hands of the build's control style, with
    /// a weapon it takes it in: none of `forms`, each once, in the content's order. One who
    /// wants one of these goes and gets that weapon first. Empty when `essence` is some. v45.
    pub others: Vec<RiteOther>,
    /// The weapon in hand takes none (a firearm), or the hand is empty: the place to
    /// say that one may bind without an Essence and wake it later.
    pub in_hand_takes_none: bool,
    /// The form of the Essence that is awake already, an ability key: a bound
    /// character's; or, unbound, one the Warden's fall woke before the rite was an act
    /// (2026-12-24): the rite then keeps it, and `Bind { item: None }` binds.
    pub essence: Option<String>,
}

/// What somebody did in a fight, in points of health, as `PartMix` counts its kinds: a row of
/// "Who did what", whose four numbers are all of its work. v46.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct Did {
    pub damage: u32,
    pub guarded: u32,
    pub healed: u32,
    pub helped: u32,
}

impl Did {
    pub fn work(&self) -> u32 {
        [self.guarded, self.healed, self.helped]
            .into_iter()
            .fold(self.damage, u32::saturating_add)
    }
}

impl From<gm_core::encounter::Did> for Did {
    fn from(did: gm_core::encounter::Did) -> Did {
        Did {
            damage: did.damage,
            guarded: did.guarded,
            healed: did.healed,
            helped: did.helped,
        }
    }
}

/// One of the candidate's side in a trial's fight (START.md 5), itself among them. v46 (until
/// then the others alone, each by a share of the damage and of the healing).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct OfSide {
    pub name: String,
    /// A companion (lent or hired), not a player.
    pub companion: bool,
    pub did: Did,
}

/// Which share of a role trial was short (`TrialFailure::Role`), in `Lens`'s order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum RoleLens {
    Damage,
    Tank,
    Healing,
    Command,
}

/// The first condition of a trial its candidate failed (`gm_core::trial::Failure`, and
/// the zone's own `Practised`): a code, with its numbers, that the client words.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum TrialFailure {
    /// Neither the own part of the party's work (per mille) nor the last blow. (The
    /// numbers are for a log: a player reads what would have counted for its `role`.)
    OwnShare {
        have: u16,
        need: u16,
    },
    TooSlow {
        secs: u32,
        limit: u32,
    },
    Deaths {
        deaths: u8,
        limit: u8,
    },
    Humans {
        humans: u8,
        limit: u8,
    },
    Role {
        lens: RoleLens,
        have: u16,
        need: u16,
    },
    /// Fought with the practice ground's open kit.
    Practised,
    /// Won, but for the lesson's act (`Wash`). (Its candidate is not told a failure: the
    /// verdict waits for the wash.) v41.
    Unwashed,
    /// Its squad won it without it: it neither acted there nor was struck at. v41.
    NotThere,
    /// The hub has not written the pass (START.md 5, "In order"): a stage before this one
    /// comes first, the pack's at this index. v43.
    OutOfTurn {
        first: u8,
    },
}

/// The round of a teacher's fight that is on, or comes when he gets up (START.md 5, the Yard):
/// which of how many, from one, and what it asks for. v49.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Round {
    pub n: u8,
    pub of: u8,
    pub asks: gm_core::trial::Round,
    /// Blows landed or turned in the round of striking, and how many it asks for.
    pub done: u8,
    pub need: u8,
}

/// What a teacher says to a body (START.md 5, the Yard): the client has the words, by the
/// guard and the skill its body has. The last four are about the own guard, and stand over the
/// own head. v49.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum Lesson {
    /// The stage before his comes first: the blow did nothing.
    NotYet,
    /// He has another pupil: the blow did nothing.
    Busy,
    /// He is on his knee after a lesson, for a while yet.
    Rests,
    /// The body stands off his ground: the blow did nothing.
    Outside,
    /// The first round, as the fight begins; `practice`: with something of the practice
    /// ground's in it, which proves nothing.
    Strike {
        practice: bool,
    },
    /// The round of a turned blow.
    Turn,
    /// The round of the body's skill, and how the blow of the round before was turned.
    Skill {
        after: Turned,
    },
    Yields,
    /// The pupil left his ground, or did nothing for long.
    BreaksOff,
    /// The guard was over before the blow, or came after it.
    Early,
    Late,
    /// The own swing was running.
    Striking,
    /// The guard was up and looked another way.
    Aside,
}

/// How a teacher's shown blow was turned. v49.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum Turned {
    /// It was not (a trial whose rounds are in another order).
    No,
    Blocked,
    Parried,
    /// The body was out of its shape when it landed.
    Left,
}

impl Lesson {
    /// About the own guard: a word over the own head, not one of the teacher's.
    pub fn own(self) -> bool {
        matches!(
            self,
            Lesson::Early | Lesson::Late | Lesson::Striking | Lesson::Aside
        )
    }
}

/// What only a shrine takes off, in the fight of a stage that waits for a clean body
/// (START.md 5, the Antechamber): not on it, on it and to be washed off, or washed off.
/// v41; since v48 `Owed` stands only while the venom is on the body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub enum Wash {
    #[default]
    NotAsked,
    Owed,
    Done,
}

impl Wash {
    /// Of a trial that asks (`TrialDef::wash`) and how its candidate stands.
    pub fn of(asked: bool, standing: &gm_core::trial::Standing) -> Wash {
        match (asked, standing.venom, standing.washed) {
            (true, true, _) => Wash::Owed,
            (true, false, true) => Wash::Done,
            _ => Wash::NotAsked,
        }
    }
}

/// The creatures of a room of the journey, on their way back before their time because
/// somebody who needs its stage stands in it (START.md 5, "In order"). v43.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Returning {
    /// The stage the room is, by its key.
    pub stage: String,
    /// Milliseconds until they stand there, from when this was sent.
    pub in_ms: u32,
    /// Whom they come back for; empty: the one this is told.
    pub who: String,
    /// They would have carried something, and this time they do not.
    pub bare: bool,
}

impl From<gm_core::trial::Failure> for TrialFailure {
    fn from(f: gm_core::trial::Failure) -> TrialFailure {
        use gm_core::trial::Failure as F;
        let pm = |v: u32| v.min(1000) as u16;
        let small = |v: u32| v.min(u8::MAX as u32) as u8;
        let role = |lens, have, need| TrialFailure::Role {
            lens,
            have: pm(have),
            need: pm(need),
        };
        match f {
            F::TooSlow { secs, limit } => TrialFailure::TooSlow { secs, limit },
            F::Deaths { deaths, limit } => TrialFailure::Deaths {
                deaths: small(deaths),
                limit: small(limit),
            },
            F::Humans { humans, limit } => TrialFailure::Humans {
                humans: small(humans),
                limit: small(limit),
            },
            F::Damage { have, need } => role(RoleLens::Damage, have, need),
            F::Tank { have, need } => role(RoleLens::Tank, have, need),
            F::Healing { have, need } => role(RoleLens::Healing, have, need),
            F::Command { have, need } => role(RoleLens::Command, have, need),
            F::OwnShare { have, need } => TrialFailure::OwnShare {
                have: pm(have),
                need: pm(need),
            },
            F::Unwashed => TrialFailure::Unwashed,
        }
    }
}

/// What a body's own work in a fight is made of (START.md 5, COMPANIONS.md 11), each per
/// mille of that work: the four add up to 1000, or all are 0 for a body that has done
/// nothing. v40.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct PartMix {
    /// The damage it dealt to the fight's creatures.
    pub fought: u16,
    /// The blows the creatures aimed at it while it held the fight (guarding, using its
    /// skills, its taunt standing): a blocked or a parried blow in full.
    pub guarded: u16,
    /// The healing it did that was needed (none of it past full health, none for wounds
    /// the fight did not make).
    pub mended: u16,
    /// Support: a cleanse that took something off an ally, a boon on an ally who then
    /// fought, a control or a bane put new on a foe; worth little a time, and capped.
    pub helped: u16,
}

impl From<[u32; 4]> for PartMix {
    /// From `gm_core::encounter::Entry::mix`.
    fn from(mix: [u32; 4]) -> PartMix {
        let pm = |v: u32| v.min(1000) as u16;
        PartMix {
            fought: pm(mix[0]),
            guarded: pm(mix[1]),
            mended: pm(mix[2]),
            helped: pm(mix[3]),
        }
    }
}

/// The own acts that told in a fight (`gm_core::encounter::Entry::acts`), and how many of a kind
/// make its stage one's own whatever the share (`TrialDef::acts`; 0: no number will). v48.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct Acts {
    /// Blows of its own that landed.
    pub struck: u16,
    /// Blows it took while it held the fight.
    pub guarded: u16,
    /// Heals that were needed.
    pub mended: u16,
    pub need_struck: u16,
    pub need_guarded: u16,
    pub need_mended: u16,
}

impl Acts {
    pub fn of(did: [u32; 4], need: gm_core::trial::Acts) -> Acts {
        let [struck, guarded, mended, _] = did.map(|n| n.min(u16::MAX as u32) as u16);
        Acts {
            struck,
            guarded,
            mended,
            need_struck: need.struck,
            need_guarded: need.guarded,
            need_mended: need.mended,
        }
    }

    pub fn did(&self) -> [u16; 3] {
        [self.struck, self.guarded, self.mended]
    }

    pub fn need(&self) -> [u16; 3] {
        [self.need_struck, self.need_guarded, self.need_mended]
    }
}

/// The own part in the fight this body is in, while a trial of that fight asks for one
/// (START.md 5): the zone's measure, which a client cannot make from `Hit` and `Healed`
/// (it does not see which blows counted, nor support). v40.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct TakingPart {
    /// The trial that asks (a stage's: `yard`, `gate`, `warden`).
    pub key: String,
    /// Its own work, per mille of its party's work, now.
    pub part: u16,
    /// What the trial asks of him (`TrialDef::asks`): `part >= need` is "you took part" (the
    /// last blow would be too, and `acts`).
    pub need: u16,
    pub mix: PartMix,
    pub acts: Acts,
    /// The blows aimed at this body count for it right now: it holds the fight.
    pub holding: bool,
    /// What its kit makes it (`SquadEntry::role`): which sentence says what counts. v41.
    pub role: u8,
    pub wash: Wash,
    /// The fight is won, and the stage waits for the wash: this stands until it is done.
    pub over: bool,
    /// The round of a teacher's fight. v49.
    pub round: Option<Round>,
}

/// A trial's verdict on this client, with what a result card shows (START.md 5).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct TrialResult {
    /// The trial's key; the stage is the one whose `trial` it is
    /// (`ContentPack::stage_of`).
    pub key: String,
    pub passed: bool,
    /// Not passed before: the stage's reward and what it opens follow.
    pub first: bool,
    /// Seconds from engaging to clearing.
    pub secs: u32,
    /// The candidate's own part: its own work (what it fought, guarded, mended and
    /// helped: `mix`), per mille of the work of its whole party (itself, its party's
    /// people, their companions): what the trial's `own` asks of.
    pub own_part: u16,
    /// How much of it was asked of him (`TrialDef::asks`; 0: no part). v48.
    pub need: u16,
    /// What that work was made of. v40.
    pub mix: PartMix,
    pub acts: Acts,
    pub last_blow: bool,
    /// Deaths among the candidate and its companions.
    pub party_deaths: u8,
    /// Health its own blows took off its own side in the fight (friendly fire is always on): a
    /// number of its own, never work. v46.
    pub own_side: u16,
    /// Who did what: the candidate first, then everybody of its party who was in the fight, by
    /// what they did. v46.
    pub side: Vec<OfSide>,
    /// What this pass pays: the stage's reward on a first pass, nothing otherwise.
    pub reward: Reward,
    pub failure: Option<TrialFailure>,
    /// What the candidate's kit makes it (`SquadEntry::role`; 4: a tank without a guard, v48):
    /// which sentence says what would have counted. v41.
    pub role: u8,
    pub wash: Wash,
    /// Seconds until the creatures stand there again, as the zone knows it; `None`: they
    /// stand there now.
    pub back: Option<u16>,
}

/// The most a side can be: a full party, each with all the companions one can lead.
pub const MAX_SIDE: usize = 30;

/// How a blow was delivered (`gm_core::sim::HitKind`), on the wire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum Delivery {
    Melee,
    Projectile,
    Area,
    /// Damage over time (a bleed, a burn, a poison).
    Dot,
}

/// What a death card advises (START.md 5): the zone picks one from how the body died.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub enum Advice {
    #[default]
    None,
    /// A kit was on the bar, unused.
    UseKit,
    /// A plain blow, unguarded.
    Guard,
    /// A heavy blow: it breaks a guard.
    DodgeHeavy,
    /// An area: step out of it.
    StepOut,
    /// Damage over time: the shrine, or a cleanse.
    Cleanse,
    /// Shot from afar: close in, or raise a shield.
    CloseIn,
}

/// How the own body died (START.md 5), to the one who died.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Death {
    /// 0 = the world.
    pub killer: u32,
    pub by: Delivery,
    pub dtype: gm_core::vocab::DamageType,
    pub heavy: bool,
    pub advice: Advice,
    /// Kits left on the item bar.
    pub kits_left: u8,
    /// The bandages it has used are given back where it gets up (START.md 5). v48.
    pub bandages: bool,
}

/// A moment of a fight worth a word the first time (START.md 5): told to the two
/// bodies involved, `other` being the one that is not the client's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum MomentKind {
    /// The own parry turned `other`'s blow.
    Parried,
    /// `other` parried the own blow.
    WasParried,
    /// The own guard broke under `other`'s blow.
    GuardBroke,
    /// The own blow broke `other`'s guard.
    BrokeGuard,
    /// The own body was staggered.
    Staggered,
}

/// Who drives a body (COMPANIONS.md 2.1), as a zone announces it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub enum BodyKind {
    #[default]
    Human,
    /// A companion of the player with this entity id.
    Companion { owner: u32 },
    /// An instance of creature definition `def` of the content pack.
    Creature { def: u16 },
}

/// What a body holds and wears, as indices into the pack's `props` list the zone sent
/// (LOOK.md 6.2; `NONE` for nothing). The indices are of that session's pack: a client
/// reads an index past the list as `NONE`. `worn` is the armour overlay of Phase 16 and
/// always `NONE` until then. `off` (v17, LOOK.md 6.5) is the off hand: the prop of the
/// build's guard ability (a shield), drawn in the left hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Look {
    pub held: u16,
    /// The overlays worn on the body (LOOK.md 6.6, EQUIPMENT.md 10.8), one a body place
    /// in the order chest, head, legs (v22; seven in v20 and v21, one before).
    pub worn: [u16; BODY_PLACES],
    pub off: u16,
    /// Out of a fight (v21, LOOK.md 6.7, EQUIPMENT.md 5.3): `held` rests on the back, at
    /// `prop_back`, instead of in the right fist. The zone sets it when the body has
    /// neither fought nor swung for the fight lock's ten seconds (ITEMS.md 5), and clears
    /// it the tick it does either; a gun build's is never set.
    pub sheathed: bool,
    /// Whose look it is drawn in, when its row names one (CONTENT.md 3.2): the key of an
    /// official look in the same list, before the body's index and the frame. A creature's
    /// or a lent companion's; `NONE` for everybody else.
    pub body: u16,
}

/// The body's places an overlay is drawn for (`gm_content::items::Place::BODY`).
pub const BODY_PLACES: usize = 3;

impl Look {
    pub const NONE: u16 = u16::MAX;
    pub const EMPTY: Look = Look {
        held: Look::NONE,
        worn: [Look::NONE; BODY_PLACES],
        off: Look::NONE,
        sheathed: false,
        body: Look::NONE,
    };
}

impl Default for Look {
    fn default() -> Look {
        Look::EMPTY
    }
}

/// One body as a zone announces it: a player, a companion or a creature.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct PlayerEntry {
    pub id: u32,
    pub name: String,
    pub team: u8,
    pub model: Option<[u8; 32]>,
    pub kind: BodyKind,
    /// v8: what it holds.
    pub look: Look,
    /// v37: the body it is (BODIES.md 3.1), an index into the pack's `bodies`, so that a
    /// client draws the body's official look (CONTENT.md 3.2) before its frame's; `None`
    /// for a creature and a character from before the bodies.
    pub body: Option<u16>,
}

/// A standing order (COMPANIONS.md 5.3).
#[derive(Clone, Copy, Debug, PartialEq, Encode, Decode)]
pub enum Order {
    Follow,
    Hold,
    MoveTo([f32; 3]),
    Attack(u32),
}

/// One companion as its commander is told about it (COMPANIONS.md 13).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct SquadEntry {
    pub id: u32,
    pub name: String,
    /// `gm_ai::Role` index: 0 heal, 1 tank, 2 scout, 3 dps.
    pub role: u8,
    pub order: Order,
    pub max_health: u16,
    /// Lent by the zone rather than hired.
    pub recruit: bool,
    /// v42: what it does now.
    pub doing: Doing,
}

/// v42 (LOOK.md 3.1): what a companion does at this moment, as its own mind has it, for
/// its row on its commander's HUD. (That it is down, and how far away it is, the snapshot
/// says.)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub enum Doing {
    /// Beside its commander, or on its way there.
    #[default]
    Follow,
    /// At its post.
    Hold,
    /// On the way to where it was sent.
    Move,
    /// It fights this body, or goes for it.
    Fight(u32),
    /// It heals this body, or goes to.
    Heal(u32),
    /// It holds back from this body until its commander has opened the fight.
    Wait(u32),
    /// The fight with this body is on, and it holds the line in it for its commander: it
    /// guards and heals and does no harm until he has taken part. v48.
    Holds(u32),
    /// Somebody of its party is hurt and it has no MP left to mend with, in a fight. v48.
    Spent,
    /// The same with the fight over: it sits until it can. v48.
    Rests,
}

/// What an encounter did (COMPANIONS.md 9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum EncounterState {
    Engaged,
    Reset,
    Cleared { secs: u32 },
}

/// An open stall as a zone shows it (ECONOMY.md 7): where it stands and who keeps it. The
/// Why a client reports a body (ANTICHEAT.md 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum ReportReason {
    /// Its aim is not a hand's.
    Aim,
    /// It plays to spoil the game for its own side.
    Griefing,
    Other,
}

impl ReportReason {
    pub fn name(self) -> &'static str {
        match self {
            ReportReason::Aim => "aim",
            ReportReason::Griefing => "griefing",
            ReportReason::Other => "other",
        }
    }
}

/// Where a WebTransport listener is and how a browser may trust it (WEB.md 2.3).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct WebAddr {
    /// `https://host:port`.
    pub url: String,
    /// The pinned certificate's SHA-256; `None` means a publicly trusted certificate.
    pub cert_sha256: Option<[u8; 32]>,
}

/// keeper is drawn as a body that never moves; it costs no snapshot bytes.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct StallEntry {
    pub id: i64,
    /// Centre of the tile, on the ground.
    pub pos: [f32; 3],
    /// Yaw the keeper faces.
    pub yaw: f32,
    pub owner: String,
    /// The keeper's frame and avatar model, as in `PlayerInfo`.
    pub frame: u8,
    pub model: Option<[u8; 32]>,
    /// The body the keeper is and what it wears, as a `PlayerEntry` says them.
    pub body: Option<u16>,
    pub look: Look,
}

/// How near a body must stand to a stall to buy at it (ITEMS.md 5): this far from the
/// centre of its tile along the ground (a tile is 128 wide, and a body in front of the
/// counter is about 80 from its middle; the next stall's middle is 160 away), its feet no
/// further above or below the tile than `STALL_REACH_UP`.
pub const STALL_REACH: f32 = 120.0;
/// How near the hearth a body stands to work the forge (ITEMS.md 6.6): the stall's rule.
pub const FORGE_REACH: f32 = STALL_REACH;
pub const STALL_REACH_UP: f32 = 96.0;

/// How near two bodies must stand for one to ask the other for a trade (PARTY.md 6):
/// this far apart along the ground, and no further above or below than
/// `TRADE_REACH_UP`. A request lapses after `TRADE_ASK_SECS`.
pub const TRADE_REACH: f32 = 160.0;
pub const TRADE_REACH_UP: f32 = 96.0;
pub const TRADE_ASK_SECS: u64 = 30;

/// May two bodies whose feet are at `a` and `b` ask each other for a trade? The zone
/// decides with this, and a client offers the button with the same.
pub fn trade_in_reach(a: [f32; 3], b: [f32; 3]) -> bool {
    let (dx, dy, dz) = (a[0] - b[0], a[1] - b[1], a[2] - b[2]);
    dx * dx + dy * dy <= TRADE_REACH * TRADE_REACH && dz.abs() <= TRADE_REACH_UP
}

/// The channels of `Heard`.
pub const CHANNEL_PARTY: u8 = 1;
pub const CHANNEL_WHISPER: u8 = 2;
pub const CHANNEL_WHISPERED: u8 = 3;

/// May a body whose feet are at `feet` buy at the stall whose tile's centre is `stall`?
/// The zone decides with this, and a client offers the stall with the same.
pub fn stall_in_reach(stall: [f32; 3], feet: [f32; 3]) -> bool {
    let (dx, dy, dz) = (feet[0] - stall[0], feet[1] - stall[1], feet[2] - stall[2]);
    dx * dx + dy * dy <= STALL_REACH * STALL_REACH && dz.abs() <= STALL_REACH_UP
}

/// The scenery that is a weapon rack to whoever sees it (`assets/scenery/scenery.toml`): the
/// Yard's long rack, and the stands beside it. (`tool_rack` is a smith's.)
const RACK_PROPS: [&str; 2] = ["rack_long", "weapon_stand"];

/// Whether an entity of a map is a weapon rack (START.md 3.3): a `gm_rack`, or a `gm_prop` of
/// a model one takes for a rack, marked or not (of the three in the Yard one was marked, and
/// the other two answered nobody, 2026-12-25). The zone lends at each and the client offers
/// each, by this one rule; both only inside a practice ground.
pub fn is_rack(classname: &str, model: Option<&str>) -> bool {
    match classname {
        "gm_rack" => true,
        "gm_prop" => model.is_some_and(|m| RACK_PROPS.contains(&m)),
        _ => false,
    }
}

/// What a client says to its zone (PROTOCOL.md 8).
///
/// The two directions of the control stream are two types: each side carries the code to
/// write the one and to read the other (the browser build is a megabyte, and the code for
/// one enum of everything was a twelfth of it), and neither can send what is not its to
/// send. A client and a zone of different versions must still be able to say so, so three
/// messages keep the bytes they had when both directions were one enum (to v6): `Hello`
/// is number 0 here, and `Reject` and `Kick` are numbers 14 and 25 of [`FromZone`]. What a
/// version adds goes at the end of its enum.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum FromClient {
    Hello {
        version: u16,
        name: String,
        token: Vec<u8>,
        /// `None`: the zone's default preset.
        build: Option<BuildChoice>,
        /// Preferred team, 0 = let the zone balance.
        team: u8,
    },
    Chat(String),
    /// A team zone's (MATRIX.md 9.1): applied at the next respawn; the world refuses it
    /// (MATRIX.md 20). Answered by `RespecResult`.
    Respec(BuildChoice),
    /// Ask the hub (through the zone) for a ticket to another zone (HUB.md 3.3).
    Travel(String),
    /// Open a stall on the market tile the player stands on; answered by `StallResult`.
    StallOpen,
    /// Close the own stall; answered by `StallResult`.
    StallClose,
    /// An order for the squad slots in `slots` (bit i = slot i), from the command stance
    /// (COMPANIONS.md 5.3). A refusal is answered by `OrderRefused`; an accepted order shows
    /// in the next `Squad`.
    Order {
        slots: u8,
        order: Order,
    },
    Bye,
    /// Report the body `target` (ANTICHEAT.md 5): one the client is being sent, or one
    /// that left within the last two minutes.
    Report {
        target: u32,
        reason: ReportReason,
    },
    /// Buy a listing of the stall the player stands at, at the price it was shown
    /// (ITEMS.md 5); answered by `BuyResult`, always.
    StallBuy {
        stall: i64,
        listing: i64,
        price: i64,
    },
    /// Put an item of the inventory on, or take one off (ITEMS.md 2); answered by
    /// `WearResult`, always. The zone is asked, because gear takes effect in the zone and
    /// only the zone knows whether the body is in a fight.
    Wear {
        item: i64,
    },
    TakeOff {
        item: i64,
    },
    // v7 (PARTY.md 4). The answers to these are lines of the zone (`ChatFrom` from
    // nobody) and, when the party changed, `Party`.
    /// Invite the character of that name, wherever in the game it is.
    PartyInvite {
        name: String,
    },
    /// Answer the invitation of the character of that name.
    PartyAnswer {
        from: String,
        join: bool,
    },
    PartyLeave,
    /// The leader takes a member out.
    PartyRemove {
        name: String,
    },
    /// A line to the party, and a line to one character anywhere in the game: chat, with
    /// chat's limits (PARTY.md 5).
    PartySay(String),
    Whisper {
        to: String,
        text: String,
    },
    /// Ask the body `with` for a trade, or answer its asking with one's own: when both
    /// have asked within half a minute, standing together, the zone has the hub open the
    /// trade and says `TradeOpened` to both (PARTY.md 6).
    TradeAsk {
        with: u32,
    },
    // v10 (GM.md 2).
    /// Something only a game master may ask (the zone says `Gm(Refused)` to anyone else).
    Gm(GmOp),
    // v19 (ITEMS.md 2).
    /// `Wear`, into a named place: `gm_hub_proto::PLACE_WEAPON` (the right hand), `PLACE_OFF`
    /// (the left), `PLACE_ARMOUR`. A sword goes into the left hand beside another this way;
    /// answered by `WearResult` as `Wear` is.
    WearIn {
        item: i64,
        place: u8,
    },
    // v27 (ITEMS.md 6.6).
    /// Buy one of a material from the smith the player stands by, at the price it was
    /// shown; answered by `SmithResult`, always.
    SmithBuy {
        material: String,
        price: i64,
    },
    /// Make `template` of these component items of the inventory at the forge the player
    /// stands at, paying `fee` (the fee it was shown); answered by `ForgeResult`, always.
    Forge {
        template: String,
        components: Vec<i64>,
        fee: i64,
    },
    /// Have the smith the player stands by move its Essence into the weapon in its hand,
    /// paying `fee` (the fee it was shown); answered by a line, always (SKILLS.md 4). v35.
    Infuse {
        fee: i64,
    },
    /// Kneel at the shrine the player stands at: every harmful status is washed off the body;
    /// answered by a line, always (SKILLS.md 5). v36.
    Shrine,
    // v38 (START.md 3.2, 3.3).
    /// In the practice ground: lift the locks, take a rack's weapon, try its form, or
    /// end it; answered by `Practice`, always.
    Practice(PracticeAsk),
    /// At an altar: ask for the rite's card; answered by `Rite`, always.
    Altar,
    /// At an altar: perform the rite, the Essence waking in the carried weapon `item`
    /// (none: bind without an Essence); answered by `Bound`, or by `Rite(Err)`.
    Bind {
        item: Option<i64>,
    },
    // v51 (docs/SCENES.md 5; START.md 5, "Doors").
    /// The player leaves the watching of scene `id`: his eye is his again; his body keeps
    /// its mark until the scene ends. Not answered.
    SceneLeave {
        id: u16,
    },
    /// `E` at a fixture: its place among the map's `gm_fixture`s, in entity order.
    /// Answered by a line when it is refused.
    Use {
        fixture: u8,
    },
    // v54 (MODES.md 17).
    /// The weapon's homing upgrade is on, or off: the bolts of the first move follow whom
    /// they were let go at. A player's own switch for now (a quest or a craft is to give
    /// it); said on arrival and whenever it changes. Not answered.
    Homing(bool),
    // v55 (MATRIX.md 26).
    /// The sender's body spares its own side, or no longer does: its blows, bolts, areas
    /// and harmful statuses do nothing to who is no enemy of its. A player's own switch;
    /// said on arrival and whenever it changes. Not answered.
    Spare(bool),
    // v64 (START.md 5, "Any giver's quests"; TB-307).
    /// `E` at the person `to` (an entity): whom the player spoke to. The zone takes it as a
    /// quest's deed when `to` is a living person of the pack within reach of the own body,
    /// and drops anything else without a word. Not answered.
    Talk {
        to: u32,
    },
    // v66 (START.md 5, "Taking a thing at a place"; TB-309).
    /// `E` at a place where a quest's thing is taken: its number among the map's `gm_goal`s,
    /// in entity order. The zone takes it as a quest's deed from a living body within the
    /// stall's reach of that goal, and drops anything else without a word. Not answered.
    Take {
        place: u8,
    },
}

/// What a game master may do to a running zone (GM.md 2): tune its timings, make a body
/// whole, wear another build at once. Every change of the content is told to every client
/// as a new `Content`.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum GmOp {
    /// Every script's windups, windows and cast times take this many times as long.
    Tempo(f32),
    /// Numbers set outright on one ability (its key in the pack); all `None` forgets it.
    Ability(gm_core::tuning::AbilityTuning),
    /// Back to the content as loaded.
    ResetTuning,
    /// Full health, stamina and focus, every cooldown ready: the own body, or everyone.
    Heal { everyone: bool },
    /// This build now, not at the next respawn (validated as a respec is).
    Respec(Build),
    /// Play a row of the scene table, by its key, before the own body, with whoever its
    /// cast's rule names (docs/SCENES.md 8.1; v51).
    Scene { key: String },
    /// A fixture of the map (START.md 5, "Doors"), by its place among the map's
    /// `gm_fixture`s, is put in a state at once, whatever its rules: for a test, a capture,
    /// the scenes' bench (v51).
    Fixture { fixture: u8, state: u8 },
}

/// What the zone answers a game master (GM.md 2).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum GmNews {
    /// Sent after `Content` to a client whose character may do these things.
    Granted,
    /// The zone's tuning as it stands (after `Content` when it is not the default, and
    /// after every change).
    Tuning(gm_core::tuning::Tuning),
    /// Why the last `Gm` was not done.
    Refused(String),
}

/// What a zone says to a client (PROTOCOL.md 8). `Reject` is number 14 and `Kick` number
/// 25, as they were to v6 (see [`FromClient`]): the eight messages before `Welcome` stand
/// where the client's eight stood then.
// (`Content` holds the whole pack by value: sent once a session, and boxing it would be
// paid for at every other use of the pack.)
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum FromZone {
    /// To a commander: its squad, in slot order, whenever a member or an order changes.
    Squad(Vec<SquadEntry>),
    OrderRefused(String),
    /// An encounter the client takes part in, or stands near, changed state.
    Encounter {
        name: String,
        state: EncounterState,
    },
    /// What a boss kill gave this client (COMPANIONS.md 10).
    Loot {
        encounter: String,
        items: Vec<String>,
        coin: u32,
    },
    /// The answer to `Report`: the report was taken and the fight around it is kept, or
    /// why not.
    ReportResult(Result<(), String>),
    /// A trial's verdict on this client (COMPANIONS.md 11): passed, or why not.
    Trial {
        key: String,
        name: String,
        passed: bool,
        detail: String,
        secs: u32,
    },
    /// The answer to `StallBuy`, naming the listing it was about; a refusal is in words
    /// for the buyer.
    BuyResult {
        listing: i64,
        result: Result<(), String>,
    },
    /// The answer to `Wear` or `TakeOff`, naming the item it was about.
    WearResult {
        item: i64,
        result: Result<(), String>,
    },
    Welcome {
        entity: u32,
        server_tick: u32,
        hz: u16,
        map: String,
        map_hash: u64,
    },
    /// Sent right after `Welcome`: the zone's content and the client's own build and team.
    /// Clients run exactly these numbers (MATRIX.md 10).
    Content {
        pack: ContentPack,
        own: Build,
        team: u8,
        /// v8: the keys of every prop the content names, in the order a `Look` indexes
        /// (LOOK.md 6.2). The client finds the files; the zone never reads one.
        props: Vec<String>,
        /// v23: what the own body wears, as its kit reads it (GEAR.md 2 and 4): the client
        /// builds its sheet from `own` and this, as the zone did.
        worn: Worn,
    },
    /// The requested build was accepted and, under a hub, saved to it (`Ok`: worn now in
    /// the world, at the next respawn in a team zone; MATRIX.md 9.1), or refused with the
    /// reason; `worn here, but not saved: ...` when the zone took it and the hub did not.
    RespecResult(Result<(), String>),
    /// The pending build took effect (at the respawn); the client's prediction switches now.
    BuildApplied(Build),
    /// The hub issued a ticket for another zone: say `Bye`, connect there with `token`
    /// (HUB.md 3.3). The body stays as a ghost here until the other zone claims it.
    TravelTicket {
        zone: String,
        addr: String,
        cert_der: Vec<u8>,
        token: Vec<u8>,
        /// The zone's WebTransport listener, if it has one (WEB.md 2.3).
        web: Option<WebAddr>,
    },
    /// The travel request failed.
    TravelRefused(String),
    /// Number 14, whatever the version.
    Reject(String),
    /// To a joiner: everyone already in the zone, itself included, in one message.
    Roster(Vec<PlayerEntry>),
    /// A player joined, or what it wears changed. `model` is the id of its avatar model
    /// (MODELS.md 7), absent for the frame's mannequin.
    PlayerInfo {
        id: u32,
        name: String,
        team: u8,
        model: Option<[u8; 32]>,
        kind: BodyKind,
        /// v8: what it holds.
        look: Look,
        /// v37: the body it is, as in `PlayerEntry`.
        body: Option<u16>,
    },
    /// A model was taken down: forget it, delete it (MODELS.md 8).
    ModelRevoked([u8; 32]),
    /// To a joiner: every open stall of the zone.
    Stalls(Vec<StallEntry>),
    StallOpened(StallEntry),
    StallClosed(i64),
    /// The answer to `StallOpen` or `StallClose`.
    StallResult(Result<(), String>),
    PlayerLeft(u32),
    Killed {
        victim: u32,
        /// 0 = the world.
        killer: u32,
    },
    ChatFrom {
        from: u32,
        text: String,
    },
    /// Number 25, whatever the version.
    Kick(String),
    // v7 (PARTY.md 4).
    /// The hub's word on the client's party: its members by name, the leader first
    /// (nobody: the client is in none).
    Party(Vec<String>),
    /// Somebody invites the client to a party.
    Invited {
        from: String,
    },
    /// A line that came through the hub: `channel` 1, a line of the party's; 2, a
    /// whisper to the client; 3, the client's own whisper as it went out (`from` is the
    /// name of whom it went to).
    Heard {
        channel: u8,
        from: String,
        text: String,
    },
    /// The body `from` asks for a trade.
    TradeAsked {
        from: u32,
    },
    /// The hub opened a trade between the client and the character of that name: the
    /// window is the hub's from here (ECONOMY.md 6).
    TradeOpened {
        trade: i64,
        with: String,
    },
    // v8 (LOOK.md 6.2).
    /// A body's look changed: what it holds, by the pack's prop list.
    Look {
        id: u32,
        look: Look,
    },
    // v10 (GM.md 2).
    Gm(GmNews),
    /// v10 (LOOK.md 13.8): a hand landed a blow. `amount` came off the target's
    /// health after its block took `absorbed`; the number the client floats over it.
    /// Since v32 (LOOK.md 13.13) to everyone in the zone, with whose hand: the own
    /// hand's blows are drawn large, another's small, and a blow on the own body not
    /// at all, since the own hurts are read from the own health, which the snapshot
    /// carries.
    Hit {
        /// v32: whose hand (0 = the world).
        attacker: u32,
        target: u32,
        amount: u16,
        absorbed: u16,
        /// v13 (LOOK.md 13.11): where the blow landed, in world units; the number is
        /// drawn there, not over the head.
        at: [f32; 3],
        /// v42 (LOOK.md 13.8): how its element met the target, by the matrix: `true` where
        /// the target is weak to it, `false` where it shrugs it off, `None` for a blow of
        /// no element and one that is neither.
        matchup: Option<bool>,
        /// v62: the ability that struck (`AbilityId`: the pack's index and one); of a bolt
        /// or an area the one that let it go, whatever its owner does by now. 0: no
        /// ability's (a pulse of a status, a parry's answer).
        ability: u16,
    },
    /// v10 (LOOK.md 13.8): a Regen gave `target` `amount` health back this pulse. Since
    /// v32 (LOOK.md 13.13) to everyone in the zone, with whose Regen: the own hand's
    /// large, another's small, the own body's not at all (the own health says it).
    Healed {
        /// v32: whose Regen.
        source: u32,
        target: u32,
        amount: u16,
    },
    /// v13 (MODES.md 10.2): a bullet met the world here, the surface facing `normal`;
    /// the mark it leaves for a while is the client's. To everyone in the zone.
    Impact {
        at: [f32; 3],
        normal: [f32; 3],
    },
    /// v23: what the own body wears changed (GEAR.md 4): the kit its worn things bring,
    /// at once, out of a fight. The client compiles its sheet again from its build and
    /// this, and rearms its prediction as the zone did (every cooldown ready). (Last,
    /// so that `Reject` and `Kick` keep their numbers for the handshake.)
    Worn(Worn),
    // v27 (ITEMS.md 6.6).
    /// The answer to `SmithBuy`, naming the material it was about.
    SmithResult {
        material: String,
        result: Result<(), String>,
    },
    /// The answer to `Forge`: the new item's id, or why not, in words for the crafter.
    ForgeResult(Result<i64, String>),
    // v38 (START.md 5).
    /// Where the own character stands on its journey: after `Content` at a join, and
    /// whenever the hub's reading changes it.
    Journey(Journey),
    /// A stage's pass opened something: a cell of the kit (`cell`: bits of
    /// `gm_core::build::opens`), with the ability that now sits in it, an index into the
    /// pack (`None`: the weapon in hand and the body's element bring nothing there). The
    /// key is the client's to name: it knows its mode and its bindings.
    Unlocked {
        stage: String,
        cell: u8,
        ability: Option<u16>,
    },
    /// A trial's verdict on this client, as data (the sentence of `Trial` goes with the
    /// client's old handler).
    TrialResult(TrialResult),
    /// How the own body died.
    Death(Death),
    /// A moment of the own body's fight.
    Moment {
        kind: MomentKind,
        other: u32,
    },
    /// The own body's practice state (`None`: not practising), or why an ask was not
    /// done, in words for the player.
    Practice(Result<Option<PracticeState>, String>),
    /// The answer to `Altar`, and to a `Bind` that was refused, in words for the player.
    Rite(Result<RiteCard, String>),
    /// The rite is done (the answer to a `Bind` the hub took): the build is fixed, and
    /// this is the form of the character's Essence (an index into the pack's abilities;
    /// `None`: bound without one). What the reading after the rite changed follows, in
    /// this order: `Journey` (bound), `Worn` when the kit changed (the signature, when
    /// the weapon in hand holds the Essence), `Unlocked` for the signature when an
    /// Essence woke, `Unlocked` for the arena. Also the answer to the one late waking
    /// of a character bound without an Essence: `Worn` and the signature's `Unlocked`
    /// follow then, and no `Journey`.
    Bound {
        form: Option<u16>,
    },
    // v40 (START.md 5, COMPANIONS.md 11).
    /// The own part in the fight this body is in, to the body it is about: when the
    /// fight becomes its own (after `Encounter { state: Engaged }`), then whenever it
    /// changed, four times a second at most; `None` when no rule applies to it any more
    /// (the fight was cleared or reset, or its party went out; before `TrialResult` at a
    /// clear). Only for a fight a trial with `own` above 0 judges: never in a room that
    /// asks nothing, never at a dummy. Since v41 it stands on after a clear while the
    /// stage waits for the wash (`over`), and `TrialResult` comes with that.
    Part(Option<TakingPart>),
    // v43 (START.md 5, "In order").
    /// To everybody who stands in a room of the journey whose creatures are on their way
    /// back before their time: once, and again when it changes; `None` when they stand
    /// there, nobody is coming after all, or this body has left the room.
    Returning(Option<Returning>),
    // v44 (START.md 3.2, the rite).
    /// The hub has not answered a `Bind` yet, and may have performed the rite: nothing can
    /// be taken back any more, and nothing is refused. Said once; `Bound` follows when it
    /// was done, or a line of the zone when it was not.
    RiteLate,
    // v47 (START.md 3.3).
    /// The answer to `PracticeAsk::Look`: everything on the racks in reach, what the hands
    /// can take first; or why this body may take nothing now, in words for the player.
    Rack(Result<Vec<RackThing>, String>),
    // v49 (START.md 5, the Yard).
    /// The teacher `by` has something to say to this body.
    Teaches {
        by: u32,
        lesson: Lesson,
    },
    // v51 (docs/SCENES.md 5).
    /// A scene begins, to each player of its cast, at the zone's call: a lead before the
    /// cast is put on its marks at `t0`. Again to one of them who comes back while it
    /// plays. Nobody else is told of a scene.
    Scene(Start),
    /// The scene is over, to its cast's players: every body is free where it stands.
    SceneEnd {
        id: u16,
        why: Ending,
    },
    // v51 (START.md 5, "Doors"; filled by the dungeon's packages).
    /// Every fixture of the map as it is now, in entity order: to an arrival before its
    /// first snapshot, and when the dungeon is made new.
    Fixtures(Vec<FixtureNow>),
    /// One fixture changed.
    Fixture {
        index: u8,
        now: FixtureNow,
    },
    /// The dungeon closes in so many milliseconds; `None`: no clock runs.
    Closing(Option<u32>),
}

/// One fixture of the map as everybody draws and collides with it (START.md 5, "Doors"):
/// the state it is in or on its way to, by its place among its kind's states, the zone
/// tick the change began at, how many ticks its parts take to get there, and how they
/// ease (`gm_core::scene::Ease` as a number). A door is a wall until `since + over`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct FixtureNow {
    pub state: u8,
    pub since: u32,
    pub over: u16,
    pub ease: u8,
}

pub const MAX_MESSAGE_BYTES: usize = u16::MAX as usize;

#[derive(Debug, thiserror::Error)]
pub enum ControlError {
    #[error("control message exceeds 65535 bytes")]
    TooLarge,
    #[error("control message did not decode: {0}")]
    Decode(#[from] bitcode::Error),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("stream read failed: {0}")]
    Read(#[from] quinn::ReadExactError),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("stream write failed: {0}")]
    Write(#[from] quinn::WriteError),
    /// The browser's stream failed (WEB.md 2.1).
    #[error("stream failed: {0}")]
    Stream(String),
}

/// Length-prefixed bytes for one message of any `bitcode` type (the hub protocol uses the
/// same framing, HUB.md 3).
pub fn encode_framed_any<T: Encode>(msg: &T) -> Result<Vec<u8>, ControlError> {
    let payload = bitcode::encode(msg);
    if payload.len() > MAX_MESSAGE_BYTES {
        return Err(ControlError::TooLarge);
    }
    let mut out = Vec::with_capacity(payload.len() + 2);
    out.extend_from_slice(&(payload.len() as u16).to_be_bytes());
    out.extend_from_slice(&payload);
    Ok(out)
}

/// Length-prefixed bytes for one message.
pub fn encode_framed<T: Encode>(msg: &T) -> Result<Vec<u8>, ControlError> {
    encode_framed_any(msg)
}

/// Write one message of any `bitcode` type to a QUIC stream.
#[cfg(not(target_arch = "wasm32"))]
pub async fn send_any<T: Encode>(
    stream: &mut quinn::SendStream,
    msg: &T,
) -> Result<(), ControlError> {
    let bytes = encode_framed_any(msg)?;
    stream.write_all(&bytes).await?;
    Ok(())
}

/// Read one message of any `bitcode` type; `Ok(None)` on a clean end of stream.
#[cfg(not(target_arch = "wasm32"))]
pub async fn recv_any<T: for<'a> Decode<'a>>(
    stream: &mut quinn::RecvStream,
) -> Result<Option<T>, ControlError> {
    match recv_frame(stream).await? {
        Some(payload) => Ok(Some(bitcode::decode(&payload)?)),
        None => Ok(None),
    }
}

/// Read one frame's payload, whatever it encodes; `Ok(None)` on a clean end of stream.
#[cfg(not(target_arch = "wasm32"))]
pub async fn recv_frame(stream: &mut quinn::RecvStream) -> Result<Option<Vec<u8>>, ControlError> {
    let mut len = [0u8; 2];
    match stream.read_exact(&mut len).await {
        Ok(()) => {}
        Err(quinn::ReadExactError::FinishedEarly(0)) => return Ok(None),
        Err(e) => return Err(e.into()),
    }
    let len = u16::from_be_bytes(len) as usize;
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).await?;
    Ok(Some(payload))
}

/// Decode one framed message from `buf`, returning it and the bytes consumed; `None` when the
/// buffer does not yet hold a whole message.
pub fn decode_framed<T: for<'a> Decode<'a>>(
    buf: &[u8],
) -> Result<Option<(T, usize)>, ControlError> {
    if buf.len() < 2 {
        return Ok(None);
    }
    let len = u16::from_be_bytes([buf[0], buf[1]]) as usize;
    if buf.len() < 2 + len {
        return Ok(None);
    }
    let msg: T = bitcode::decode(&buf[2..2 + len])?;
    Ok(Some((msg, 2 + len)))
}

/// Write one message to a QUIC stream.
#[cfg(not(target_arch = "wasm32"))]
pub async fn send<T: Encode>(stream: &mut quinn::SendStream, msg: &T) -> Result<(), ControlError> {
    send_any(stream, msg).await
}

/// Read one message from a QUIC stream; `Ok(None)` on a clean end of stream. To be waited for
/// to its end: a loop that waits for datagrams too reads through a [`Reader`].
#[cfg(not(target_arch = "wasm32"))]
pub async fn recv<T: for<'a> Decode<'a>>(
    stream: &mut quinn::RecvStream,
) -> Result<Option<T>, ControlError> {
    recv_any(stream).await
}

/// The receiving half of a control stream, read beside other things. [`Reader::recv`] may be
/// dropped before it is done, as `tokio::select!` drops what it raced: the bytes that had come
/// wait here for the next call. [`recv`] loses them, and the stream is out of step for good.
/// That is any message whose end comes a packet after its beginning, with a snapshot in
/// between (PROTOCOL.md 1).
#[cfg(not(target_arch = "wasm32"))]
pub struct Reader {
    stream: crate::link::RecvHalf,
    /// What has come and is no whole message yet, or not taken yet.
    buf: Vec<u8>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Reader {
    /// The most taken from the stream at once.
    const CHUNK: usize = 16 * 1024;

    pub fn new(stream: impl Into<crate::link::RecvHalf>) -> Reader {
        Reader {
            stream: stream.into(),
            buf: Vec::new(),
        }
    }

    /// The next message; `Ok(None)` on a clean end of stream.
    pub async fn recv<T: for<'a> Decode<'a>>(&mut self) -> Result<Option<T>, ControlError> {
        loop {
            if let Some((msg, used)) = decode_framed(&self.buf)? {
                self.buf.drain(..used);
                return Ok(Some(msg));
            }
            // (Dropped here, `read_chunk` has taken nothing: quinn calls it cancel-safe.)
            match self.stream.read_chunk(Self::CHUNK, true).await {
                Ok(Some(chunk)) => self.buf.extend_from_slice(&chunk.bytes),
                Ok(None) if self.buf.is_empty() => return Ok(None),
                Ok(None) => return Err(quinn::ReadExactError::FinishedEarly(self.buf.len()).into()),
                Err(e) => return Err(quinn::ReadExactError::from(e).into()),
            }
        }
    }
}

/// The longest chat line, in characters (PROTOCOL.md 8, CLIENT.md 5).
pub const MAX_CHAT_CHARS: usize = 200;
/// A client's chat bucket: this many lines at once, one more every `CHAT_REFILL_SECS`.
pub const CHAT_BURST: u32 = 5;
pub const CHAT_REFILL_SECS: f32 = 2.0;

/// A character that cannot be seen: a control character, one that takes no room, or one
/// that changes the order of those around it. A line or a name that carries one is not
/// what it looks like.
pub fn unseen(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{00AD}'
                | '\u{061C}'
                | '\u{180E}'
                | '\u{200B}'..='\u{200F}'
                | '\u{2028}'..='\u{202E}'
                | '\u{2060}'..='\u{206F}'
                | '\u{FEFF}'
                | '\u{FFF9}'..='\u{FFFB}'
                | '\u{E0000}'..='\u{E007F}'
        )
}

/// Validate a chat line: 1..=`MAX_CHAT_CHARS` characters after trimming, none of them one
/// that cannot be seen (a line break in a line would draw as somebody else's line).
pub fn valid_chat(text: &str) -> Option<String> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().count() > MAX_CHAT_CHARS {
        return None;
    }
    if trimmed.chars().any(unseen) {
        return None;
    }
    Some(trimmed.to_string())
}

/// Validate a `Hello.name` (PROTOCOL.md 8): 1..=24 bytes of printable UTF-8 after trimming.
pub fn valid_name(name: &str) -> Option<String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 24 {
        return None;
    }
    if trimmed.chars().any(unseen) {
        return None;
    }
    Some(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::sim::test_content;
    use gm_core::tick::TickRate;

    /// A client and a zone of different versions must still be able to say so: the
    /// messages of the handshake keep the bytes they had in v5 (taken from that build),
    /// when both directions were one enum, and what a version adds goes at the end of
    /// its enum.
    #[test]
    fn the_handshake_s_messages_keep_their_bytes_across_versions() {
        fn hex<T: Encode>(m: &T) -> String {
            bitcode::encode(m)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect()
        }
        let unhex = |h: &str| -> Vec<u8> {
            (0..h.len() / 2)
                .map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap())
                .collect()
        };
        let reject = FromZone::Reject("protocol version mismatch".into());
        let kick = FromZone::Kick("bye".into());
        let hello = FromClient::Hello {
            version: 5,
            name: "a".into(),
            token: vec![1, 2],
            build: None,
            team: 0,
        };
        for (now, then) in [
            (
                hex(&reject),
                "0e1970726f746f636f6c2076657273696f6e206d69736d61746368",
            ),
            (hex(&kick), "1903627965"),
            (hex(&hello), "00050001610201020000"),
        ] {
            assert_eq!(now, then);
        }
        // And read back from those bytes, as a newer build reads an older one's.
        assert_eq!(
            bitcode::decode::<FromZone>(&unhex("1903627965")).unwrap(),
            kick
        );
        assert_eq!(
            bitcode::decode::<FromClient>(&unhex("00050001610201020000")).unwrap(),
            hello
        );
        // Both enums have more than sixteen messages, as the one enum had: `bitcode`
        // then writes a message's number as a plain byte (with sixteen or fewer it packs
        // it), which is what the bytes above are.
        let last_of_the_client = FromClient::TradeAsk { with: 1 };
        assert!(bitcode::encode(&last_of_the_client)[0] > 16);
        // What the other side cannot say is not read as something else: a zone's
        // `Welcome` is no message of a client's.
        let welcome = FromZone::Welcome {
            entity: 7,
            server_tick: 1,
            hz: 64,
            map: "m".into(),
            map_hash: 1,
        };
        assert!(bitcode::decode::<FromClient>(&bitcode::encode(&welcome)).is_err());
    }

    #[test]
    fn a_stall_is_in_reach_along_the_ground_and_not_from_a_roof() {
        let stall = [272.0, -320.0, 0.0];
        let at = |dx: f32, dy: f32, dz: f32| stall_in_reach(stall, [272.0 + dx, -320.0 + dy, dz]);
        // In front of the counter, at the edge of reach, and a step past it.
        assert!(at(-72.0, 0.0, 0.0) && at(0.0, 0.0, 0.0));
        assert!(at(STALL_REACH, 0.0, 0.0) && at(0.0, -STALL_REACH, 0.0));
        assert!(!at(STALL_REACH + 0.5, 0.0, 0.0));
        assert!(
            at(84.0, 84.0, 0.0) && !at(86.0, 86.0, 0.0),
            "a circle, not a square"
        );
        // The middle of the next stall is 160 away: standing on it is not standing here.
        assert!(!at(160.0, 0.0, 0.0));
        // Above and below: a floor up is out, a step up is in.
        assert!(at(0.0, 0.0, STALL_REACH_UP) && at(0.0, 0.0, -STALL_REACH_UP));
        assert!(!at(0.0, 0.0, STALL_REACH_UP + 0.5) && !at(0.0, 0.0, -STALL_REACH_UP - 0.5));
        // Two bodies and a trade: a little further than a stall's reach, and a circle too.
        let near = |dx: f32, dy: f32, dz: f32| {
            trade_in_reach([10.0, 20.0, 0.0], [10.0 + dx, 20.0 + dy, dz])
        };
        assert!(near(TRADE_REACH, 0.0, 0.0) && !near(TRADE_REACH + 0.5, 0.0, 0.0));
        assert!(near(113.0, 113.0, 0.0) && !near(114.0, 114.0, 0.0));
        assert!(near(0.0, 0.0, -TRADE_REACH_UP) && !near(0.0, 0.0, TRADE_REACH_UP + 0.5));
        assert!(!near(f32::NAN, 0.0, 0.0));
        assert!(
            !at(f32::NAN, 0.0, 0.0),
            "a place that is no number is nowhere"
        );
    }

    #[test]
    fn framing_round_trips_and_handles_partials() {
        let pack = test_content::pack(TickRate::COMBAT);
        let hello = FromClient::Hello {
            version: 2,
            name: "pezo".into(),
            token: vec![1, 2, 3],
            build: Some(BuildChoice::Preset("blade".into())),
            team: 0,
        };
        let framed = encode_framed(&hello).unwrap();
        assert!(decode_framed::<FromClient>(&framed[..1]).unwrap().is_none());
        assert!(decode_framed::<FromClient>(&framed[..5]).unwrap().is_none());
        assert_eq!(
            decode_framed::<FromClient>(&framed).unwrap(),
            Some((hello, framed.len()))
        );
        let msgs = [
            FromZone::Welcome {
                entity: 7,
                server_tick: 1000,
                hz: 64,
                map: "test_room".into(),
                map_hash: 0xdead_beef,
            },
            FromZone::Content {
                own: pack.build("blade").unwrap().clone(),
                team: 1,
                pack: pack.clone(),
                props: vec!["sword".into()],
                worn: Worn::NONE,
            },
            FromZone::Killed {
                victim: 3,
                killer: 0,
            },
            FromZone::Hit {
                attacker: 2,
                target: 3,
                amount: 40,
                absorbed: 5,
                at: [1.0, 2.0, 3.0],
                matchup: Some(true),
                ability: 0,
            },
            FromZone::Healed {
                source: 2,
                target: 3,
                amount: 25,
            },
            FromZone::Impact {
                at: [100.0, 200.0, 50.0],
                normal: [0.0, 0.0, 1.0],
            },
            FromZone::Journey(Journey {
                passed: vec![ARRIVAL.into(), "yard".into(), WARDEN.into()],
                bound: false,
            }),
            FromZone::Unlocked {
                stage: "yard".into(),
                cell: gm_core::build::opens::SECOND,
                ability: pack.find("kick"),
            },
            FromZone::TrialResult(TrialResult {
                key: "gate".into(),
                passed: false,
                first: true,
                secs: 35,
                own_part: 120,
                need: 250,
                mix: PartMix {
                    fought: 0,
                    guarded: 700,
                    mended: 250,
                    helped: 50,
                },
                acts: Acts {
                    struck: 3,
                    guarded: 14,
                    mended: 2,
                    need_struck: 25,
                    need_guarded: 12,
                    need_mended: 6,
                },
                last_blow: false,
                party_deaths: 0,
                own_side: 27,
                side: vec![OfSide {
                    name: "Ironclad".into(),
                    companion: true,
                    did: Did {
                        damage: 98,
                        guarded: 40,
                        healed: 0,
                        helped: 5,
                    },
                }],
                reward: Reward {
                    coin: 30,
                    kits: 3,
                    ammo: true,
                },
                failure: Some(
                    gm_core::trial::Failure::OwnShare {
                        have: 120,
                        need: 250,
                    }
                    .into(),
                ),
                role: 1,
                wash: Wash::NotAsked,
                back: Some(600),
            }),
            FromZone::Death(Death {
                killer: 9,
                by: Delivery::Dot,
                dtype: gm_core::vocab::DamageType::Pierce,
                heavy: false,
                advice: Advice::Cleanse,
                kits_left: 2,
                bandages: true,
            }),
            FromZone::Moment {
                kind: MomentKind::Parried,
                other: 9,
            },
            FromZone::Practice(Ok(Some(PracticeState {
                weapon: "greatsword".into(),
                off: String::new(),
                form: pack.find("dash"),
                rack: vec!["sword".into(), "greatsword".into()],
            }))),
            FromZone::Practice(Err("walk up to the rack first".into())),
            FromZone::Rack(Ok(vec![
                RackThing {
                    template: "sword".into(),
                    brings: Brings {
                        attack: pack.find("sword"),
                        second: pack.find("kick"),
                        guard: None,
                        skill: pack.find("dash"),
                        signature: Some(7),
                    },
                    ..RackThing::default()
                },
                RackThing {
                    template: "shield".into(),
                    left: true,
                    no: Some(RackNo::BothHands),
                    ..RackThing::default()
                },
            ])),
            FromZone::Rack(Err("walk up to the rack first".into())),
            FromZone::Rite(Ok(RiteCard {
                ready: true,
                bound: false,
                build: pack.build("blade").unwrap().clone(),
                forms: vec![RiteForm {
                    item: 41,
                    template: "sword".into(),
                    form: "break_armor".into(),
                    in_hand: true,
                }],
                others: vec![RiteOther {
                    template: "bow".into(),
                    form: "arrow_rain".into(),
                }],
                in_hand_takes_none: false,
                essence: None,
            })),
            FromZone::Rite(Err("the Warden still stands".into())),
            FromZone::Bound { form: None },
            FromZone::RiteLate,
            FromZone::Part(Some(TakingPart {
                key: "gate".into(),
                part: 131,
                need: 10,
                mix: PartMix::from([0, 1000, 0, 0]),
                acts: Acts::default(),
                holding: true,
                role: 1,
                wash: Wash::Owed,
                over: false,
                round: Some(Round {
                    n: 2,
                    of: 3,
                    asks: gm_core::trial::Round::Turn,
                    done: 5,
                    need: 5,
                }),
            })),
            FromZone::Part(None),
            FromZone::Teaches {
                by: 9,
                lesson: Lesson::Skill {
                    after: Turned::Parried,
                },
            },
        ];
        let mut buf = Vec::new();
        for m in &msgs {
            buf.extend(encode_framed(m).unwrap());
        }
        assert!(decode_framed::<FromZone>(&buf[..1]).unwrap().is_none());
        assert!(decode_framed::<FromZone>(&buf[..5]).unwrap().is_none());
        let mut pos = 0;
        let mut out = Vec::new();
        while let Some((m, n)) = decode_framed::<FromZone>(&buf[pos..]).unwrap() {
            out.push(m);
            pos += n;
        }
        assert_eq!(out, msgs);
        assert_eq!(pos, buf.len());
        // The whole content pack fits one message with room to spare.
        let content = encode_framed(&msgs[1]).unwrap();
        assert!(
            content.len() < 16 * 1024,
            "content is {} bytes",
            content.len()
        );
        println!("content pack on the wire: {} bytes", content.len());
    }

    #[test]
    fn a_full_market_fits_one_message() {
        // gm_bsp::stalls::MAX_STALL_TILES stalls, every keeper with the longest name and a
        // model.
        let market = FromZone::Stalls(
            (0..512)
                .map(|i| StallEntry {
                    id: i64::MAX - i,
                    pos: [1234.5, -2345.25, 96.0],
                    yaw: 180.0,
                    owner: "Ž".repeat(12),
                    frame: 3,
                    model: Some([i as u8; 32]),
                    body: Some((i % 8) as u16),
                    look: Look {
                        held: (i % 7) as u16,
                        worn: [(i % 5) as u16; BODY_PLACES],
                        off: Look::NONE,
                        sheathed: true,
                        body: (i % 11) as u16,
                    },
                })
                .collect(),
        );
        let bytes = encode_framed(&market).unwrap();
        println!("a market of 512 stalls is {} bytes", bytes.len());
        assert!(bytes.len() < MAX_MESSAGE_BYTES, "{} bytes", bytes.len());
        let (back, _) = decode_framed::<FromZone>(&bytes).unwrap().unwrap();
        assert_eq!(back, market);
    }

    #[test]
    fn a_roster_of_a_full_town_fits_one_message() {
        let roster = FromZone::Roster(
            (0..400)
                .map(|i| PlayerEntry {
                    id: 1000 + i,
                    name: format!("Žanamarija Škrinjarić{i:03}"),
                    team: (i % 3) as u8,
                    model: Some([i as u8; 32]),
                    kind: BodyKind::Companion { owner: i },
                    look: Look {
                        held: (i % 7) as u16,
                        worn: [Look::NONE; BODY_PLACES],
                        off: if i % 2 == 0 { 3 } else { Look::NONE },
                        sheathed: i % 3 == 0,
                        body: (i % 11) as u16,
                    },
                    body: Some((i % 8) as u16),
                })
                .collect(),
        );
        let bytes = encode_framed(&roster).unwrap();
        assert!(bytes.len() < MAX_MESSAGE_BYTES, "{} bytes", bytes.len());
        let (back, n) = decode_framed::<FromZone>(&bytes).unwrap().unwrap();
        assert_eq!(n, bytes.len());
        assert_eq!(back, roster);
    }

    #[test]
    fn oversized_messages_are_refused() {
        let msg = FromClient::Chat("x".repeat(70_000));
        assert!(matches!(encode_framed(&msg), Err(ControlError::TooLarge)));
    }

    #[test]
    fn names_are_validated() {
        assert_eq!(valid_name("  Marko "), Some("Marko".into()));
        assert_eq!(valid_name(""), None);
        assert_eq!(valid_name("   "), None);
        assert_eq!(valid_name("a\u{7}b"), None);
        assert_eq!(valid_name(&"x".repeat(25)), None);
        assert!(valid_name("Žanamarija Škrinjarić").is_some());
        // What cannot be seen is in no name and in no line: a zero-width space, a mark
        // that turns the letters around, a line break.
        assert_eq!(valid_name("Mar\u{200b}ko"), None);
        assert_eq!(valid_chat("hello"), Some("hello".into()));
        assert_eq!(valid_chat("  hello  there "), Some("hello  there".into()));
        assert_eq!(valid_chat("   "), None);
        assert_eq!(
            valid_chat(&"x".repeat(MAX_CHAT_CHARS)).map(|l| l.len()),
            Some(200)
        );
        assert_eq!(valid_chat(&"x".repeat(MAX_CHAT_CHARS + 1)), None);
        assert_eq!(
            valid_chat(&"š".repeat(MAX_CHAT_CHARS)).map(|l| l.chars().count()),
            Some(200)
        );
        for unseen in [
            "a\nZone: you win",
            "a\u{202e}b",
            "a\u{200d}b",
            "a\u{feff}",
            "x\u{2028}x",
        ] {
            assert_eq!(valid_chat(unseen), None, "{unseen:?}");
        }
    }
}
