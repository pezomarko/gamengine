//! Builds and content packs (MATRIX.md 9 and 10): the slots, validation, and the runtime
//! [`Kit`] a build compiles to. Nothing is priced in points since 2026-10-20 (MATRIX.md 20):
//! a build is a body, thirty attribute points, its elements and its mode; what it plays is
//! the gear's and the body's.

use crate::matrix::{Aspects, Attributes, Derived, Element};
use crate::tick::{Tick, TickRate};
use crate::vocab::{
    Ability, ArchetypeFrame, DamageType, Guard, Mode, MoveKind, MoveSelf, Riposte, Trigger, Verb,
};

pub const MAX_ACTIVES: usize = 4;
/// Companions a character commands without a leadership ability, and with every bonus
/// (COMPANIONS.md 3.2).
pub const SQUAD_BASE: usize = 3;
pub const SQUAD_MAX: usize = 5;
/// The largest health a creature definition may override to (it rides the wire as a u16).
pub const MAX_CREATURE_HEALTH: u16 = 6_000;

/// What slot an ability may be put in (MATRIX.md 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[repr(u8)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Slot {
    Primary = 0,
    Secondary = 1,
    Guard = 2,
    Active = 3,
    /// Never slotted by a build: it comes with another ability (the stages of a chain,
    /// MODES.md 4.3) or with a mode (the knife of a gun build, MODES.md 3.7).
    Extra = 4,
}

/// An ability as content ships it: the verb script plus its slot and gating.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct AbilityDef {
    /// Stable content key (`"hammer"`), unique within a pack.
    pub key: String,
    pub ability: Ability,
    pub slot: Slot,
    /// Required aspect; also the element of every elemental packet in the script.
    pub aspect: Option<Element>,
    /// Squad slots the ability adds while slotted (COMPANIONS.md 3.2).
    pub squad: u8,
    /// Only a creature may slot it (COMPANIONS.md 8.1).
    pub creature: bool,
    /// A primary an FPS build may hold beside a firearm (MODES.md 2, BODIES.md 6.7 and
    /// 7): the empty hands of a body (the knife, the fists, the magic blows).
    pub gun_melee: bool,
}

impl Mode {
    /// Whether a build of this mode holds the ability `def` (MODES.md 2, GEAR.md 5.1): an
    /// FPS build's hands take what shoots (a firearm, a crossbow, a bow, a bolt-throwing
    /// wand) and the body's own melee (`gun_melee`); an action or RPG build's take
    /// anything but a firearm.
    pub fn holds(self, def: &AbilityDef) -> bool {
        match self {
            Mode::Fps => def.ability.shoots() || def.gun_melee,
            Mode::Action | Mode::Rpg => def.ability.firearm.is_none(),
        }
    }
}

/// What a boss drops (COMPANIONS.md 10): `components` items per kill, drawn in order from
/// `standard` for a party that brought companions and from `top` for a party of humans only.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Loot {
    pub components: u8,
    pub standard: Vec<String>,
    pub top: Vec<String>,
    /// Silver, split among the recipients.
    pub coin: u32,
    /// What each recipient is given beside its share, one of each (ECONOMY.md 12.2: a
    /// run pays its coin and a healing kit): stacks of `items.toml`, by template. The
    /// hub puts one onto the stack carried, up to its cap, and makes nothing beyond it.
    pub each: Vec<String>,
}

/// A creature (COMPANIONS.md 8.1): a build without a budget, with its health set by content.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct CreatureDef {
    pub key: String,
    pub name: String,
    /// Frame, attributes, armour class, aspects and kit: the body is read by the same rules
    /// as a player's.
    pub build: Build,
    pub health: u16,
    /// 0 = the derived threshold (MATRIX.md 6).
    pub stagger_threshold: u16,
    /// How far it perceives, and how far from its post it goes.
    pub sight: f32,
    pub leash: f32,
    pub boss: bool,
    /// How large it is against its frame (a boss's alone: 1 for everything else): the
    /// client draws it so, and its hitbox is as large (COMPANIONS.md 15).
    pub scale: f32,
    /// Seconds after its encounter was cleared until it stands on its post again; 0 = never.
    pub respawn_s: u16,
    pub loot: Option<Loot>,
    /// Stands on its post and does nothing, whatever is done to it (the training dummy):
    /// no mind drives it.
    pub still: bool,
    /// A still `npc` on his knees (the sacristan before the altar): the zone holds him in
    /// the kneel and he turns to nobody (docs/WORLD.md 16, TB-293).
    pub kneels: bool,
    /// Somebody of the town (the trainer): cannot be hurt, is spoken to with `E`.
    pub npc: bool,
    /// What an `npc` is for, by name (`trainer`: a build is worn beside it, MATRIX.md 9.1;
    /// `smith`: sells the materials and keeps the forge, ITEMS.md 6.6); empty for nobody in
    /// particular. The zone and the client read the same word.
    pub role: String,
    /// What an npc wears for its look alone (ITEMS.md 6.6: the smith's cuirass): a
    /// template a body place in the wire's order, chest, head, legs; empty for nothing.
    pub wears: [String; 3],
    /// What its blows and spells are multiplied by beyond its attributes (1 = a player's
    /// numbers): a creature's health is set apart from the bands, and so is its damage.
    pub might: f32,
    /// The share of a body's whole health its blows always leave (0..=1; 0: they kill): a
    /// teacher's (`TrialDef::rounds`, START.md 5).
    pub spares: f32,
}

/// A character build (MATRIX.md 9). Ability references are indices into the content pack.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Build {
    /// The game the character plays (MODES.md 2). Builds stored before it was there are
    /// read as `Action`, today's play.
    #[cfg_attr(feature = "serde", serde(default))]
    pub mode: Mode,
    /// The body (BODIES.md 3): an index into the pack's `bodies`, which fixes the frame,
    /// the attribute floors and the first active (the body skill). `None` for a preset,
    /// a creature and a bot: a build of the flat floor, as every build was before
    /// 2026-10-19.
    #[cfg_attr(feature = "serde", serde(default))]
    pub body: Option<u16>,
    /// The body's frame when there is a body; the build's own otherwise.
    pub frame: ArchetypeFrame,
    pub attributes: Attributes,
    pub aspects: Aspects,
    /// What plays in nothing (GEAR.md 2): the worn weapon brings its own in place of it.
    /// With a body these three are the bare hands' (`bare_hands`).
    pub primary: u16,
    pub secondary: u16,
    pub guard: Option<u16>,
    /// The actives beside the body skill, which stands before them with a body (so at
    /// most `MAX_ACTIVES - 1` here). A player's body has none since 2026-10-20 (MATRIX.md
    /// 20: nothing is bought); the presets of the bots and the creatures keep theirs.
    pub actives: Vec<u16>,
}

/// How a body attacks (BODIES.md 7, 2026-10-20): what its empty hands do, and what a
/// weapon upgrades. The melee group's hands are fists, the magic group's a weak bolt of
/// its element (force without one), the ranged group's the knife, until a weapon is
/// held. Of a build without a body (a preset, a creature) it is the mode's: FPS ranged,
/// RPG magic, action melee.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Group {
    Melee,
    Magic,
    Ranged,
}

impl Group {
    pub const fn name(self) -> &'static str {
        match self {
            Group::Melee => "melee",
            Group::Magic => "magic",
            Group::Ranged => "ranged",
        }
    }

    /// A bodiless build's group: the mode's.
    pub const fn of_mode(mode: Mode) -> Group {
        match mode {
            Mode::Fps => Group::Ranged,
            Mode::Rpg => Group::Magic,
            Mode::Action => Group::Melee,
        }
    }

    pub fn from_name(s: &str) -> Option<Group> {
        [Group::Melee, Group::Magic, Group::Ranged]
            .into_iter()
            .find(|g| g.name() == s)
    }
}

/// A body's group (BODIES.md 7): its own, or `ByMode` (the Soldier: ranged in the FPS
/// mode, melee in the others).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub enum BodyGroup {
    Fixed(Group),
    ByMode,
}

impl BodyGroup {
    pub const fn in_mode(self, mode: Mode) -> Group {
        match self {
            BodyGroup::Fixed(g) => g,
            BodyGroup::ByMode => match mode {
                Mode::Fps => Group::Ranged,
                Mode::Action | Mode::Rpg => Group::Melee,
            },
        }
    }

    /// `melee`, `magic`, `ranged` or `by_mode`.
    pub fn from_name(s: &str) -> Option<BodyGroup> {
        if s == "by_mode" {
            return Some(BodyGroup::ByMode);
        }
        Group::from_name(s).map(BodyGroup::Fixed)
    }
}

/// What a body starts with (START.md 4, 2026-12-23): the keys of `items.toml` templates,
/// empty for nothing. The hub grants them at creation and wears them; the creation
/// screen draws the body in them. The shipped bodies start with a weapon (and what the
/// left hand holds) and no armour: their clothes are their models'.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct BodyStart {
    /// The right hand's weapon.
    pub weapon: String,
    /// The left hand's (a shield, a focus).
    pub off: String,
    pub chest: String,
    pub head: String,
    pub legs: String,
}

/// A body (BODIES.md 3): who the character is. Its frame is the hitbox and the gait, its
/// floors are where the thirty points start, its skill is the first active, free, and
/// its stamina is the pool's share (the whelp's youth). A player picks one at creation
/// and keeps it; its points, its elements and its mode are its own to change until the
/// rite binds them (MATRIX.md 25, 2026-12-23).
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct BodyDef {
    /// Stable content key (`"brute"`), unique within a pack.
    pub key: String,
    pub name: String,
    pub frame: ArchetypeFrame,
    /// How it attacks (BODIES.md 7): what its empty hands do.
    pub group: BodyGroup,
    /// The five floors, each `Attributes::MIN..=MAX`, summing to `Attributes::FLOOR_SUM`.
    pub floors: Attributes,
    /// The body skill: an `active` of no aspect and no creature's, the first active of
    /// every build of this body at no cost.
    pub skill: u16,
    /// The stamina pool, percent of the derived one (100 for most; the whelp 115).
    pub stamina: u8,
    /// What the body is, in a line or two of plain words (at most 160 ASCII characters).
    pub blurb: String,
    /// The spread a new character of this body starts with (START.md 3): thirty points
    /// above the floors, the content's own or `suggested_spread` of the floors.
    pub suggested: Attributes,
    /// The element a new character of this body starts with; `None`: no element.
    pub element: Option<Element>,
    /// The control style the creation screen offers first for this body.
    pub mode: Mode,
    /// What a new character of this body owns and wears.
    pub start: BodyStart,
    /// The body this one is the man of (BODIES.md 6.10, 2026-12-27): an index into the
    /// pack's `bodies`, of a body that was a woman only. The two are one body in
    /// everything but who is seen and what is said of them (the key, the name, the
    /// blurb), and the creation screen shows one face for both and lets the player
    /// pick. `None` for every other body.
    pub man_of: Option<u16>,
}

/// Thirty points laid along a body's floors (BODIES.md 6.7; the creation screen's
/// "suggested spread" until 2026-12-23, when the hub began to need it too): each
/// attribute gets its share of the floors' sum, the remainder goes to the highest
/// floors, one each, and nothing passes the cap.
pub fn suggested_spread(floors: Attributes) -> Attributes {
    let floors = floors.as_array();
    let total: u32 = floors.iter().map(|&f| f as u32).sum::<u32>().max(1);
    let mut out = floors;
    let mut given = 0;
    for (o, &f) in out.iter_mut().zip(&floors) {
        let room = Attributes::MAX.saturating_sub(f);
        let add = ((Attributes::FREE_POINTS * f as u32 / total) as u8).min(room);
        *o = f + add;
        given += add as u32;
    }
    let mut order: Vec<usize> = (0..5).collect();
    order.sort_by_key(|&i| core::cmp::Reverse(floors[i]));
    let mut left = Attributes::FREE_POINTS.saturating_sub(given);
    while left > 0 {
        let before = left;
        for &i in &order {
            if left > 0 && out[i] < Attributes::MAX {
                out[i] += 1;
                left -= 1;
            }
        }
        if left == before {
            break;
        }
    }
    let [str_, agi, con, int, spr] = out;
    Attributes::new(str_, agi, con, int, spr)
}

/// What a stage of the journey opens (START.md 5), as bits of `StageDef::opens`. The
/// kit's cells are the bits of `locked` (the second move, the weapon's spell); the
/// signature and the arena come with the rite.
pub mod opens {
    pub const SECOND: u8 = super::locked::SECOND;
    pub const SPELL: u8 = super::locked::SPELL;
    pub const SIGNATURE: u8 = 8;
    pub const ARENA: u8 = 16;

    /// The bit of a name in `journey.toml`.
    pub fn from_name(s: &str) -> Option<u8> {
        match s {
            "second" => Some(SECOND),
            "spell" => Some(SPELL),
            "signature" => Some(SIGNATURE),
            "arena" => Some(ARENA),
            _ => None,
        }
    }
}

/// What the hub pays once, at a stage's first pass (START.md 5): silver, once an account;
/// and a refill (ECONOMY.md 12.1): the healing kits **up to** `kits`, the shot of the firearm
/// in hand up to its stack's cap. Told of a pass, it is what was really given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct Reward {
    pub coin: u32,
    pub kits: u8,
    pub ammo: bool,
}

/// A stage of the journey (START.md 5, `assets/content/journey.toml`): a place, what to
/// do there, the trial whose pass completes it, and what that opens. The stages stand in
/// the pack in the order they are walked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct StageDef {
    /// Stable key; also the `key` of the `gm_goal` entity that marks it in its map.
    pub key: String,
    /// What a player reads: the stage, where it is, what to do, what it teaches.
    pub name: String,
    pub place: String,
    pub task: String,
    pub lesson: String,
    /// The map the stage is played in (a zone's map name: `town`, `dungeon`).
    pub zone: String,
    /// The trial whose pass completes the stage (`TrialDef::key`).
    pub trial: String,
    /// What its pass opens, bits of `opens`.
    pub opens: u8,
    pub reward: Reward,
    /// The part it is of (START.md 5, "Stages in parts": `valley`); empty: the journey's own.
    pub part: String,
}

/// What the world offers once the rite is done (START.md 5): a pointer on the journey's
/// map, lit when the trial `needs` names has passed (empty: always).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct AfterDef {
    pub key: String,
    pub name: String,
    pub text: String,
    pub zone: String,
    pub needs: String,
}

/// What every new character is given beside its body's own things (START.md 4): what the
/// starter things are made of, the purse, the kits, and the firearm an FPS character
/// holds, with its shot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct StartDef {
    /// The materials of every made starter thing (`core/tin`, `frame/oak`).
    pub make: Vec<String>,
    /// Silver.
    pub purse: u32,
    pub kits: u8,
    /// The firearm's template, the stack it draws on, and how much of it.
    pub fps_weapon: String,
    pub fps_ammo: String,
    pub fps_rounds: u16,
}

/// What a body wears, as its sheet reads it (GEAR.md 2 and 4): the kit the worn things
/// bring, as indices into the content pack. The zone derives it from the worn templates
/// with the item content (`gm_content::worn`) and tells the owning client, so that
/// neither the simulation nor a client reads `items.toml`, and both build the one sheet.
/// `NONE` is a body in nothing: the build's own kit, as before gear brought any.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Worn {
    /// The primary the weapon in the right hand brings (GEAR.md 2), in place of the
    /// build's; `None`: the hand is empty, the build's primary plays.
    pub primary: Option<u16>,
    /// The secondary the hands bring (BODIES.md 3.4 and 3.6): the left hand's own where
    /// it has one (a shield's bash, the pistol, a focus's mend), else the right hand's
    /// weapon's second move (a caster weapon's blast of the body's element, a hammer's
    /// slam, a sword's pommel); `None`: the build's secondary plays (the kick).
    pub secondary: Option<u16>,
    /// The guard the thing in the left hand brings (a shield's wall, a focus's brace), in
    /// place of the build's; `None`: the build's guard, or none.
    pub guard: Option<u16>,
    /// The spell the weapon in the right hand brings (BODIES.md 7.2): a staff's or a
    /// wand's of the body's element, the active after the body skill; `None`: nothing.
    pub spell: Option<u16>,
    /// The character's Essence (SKILLS.md 4): its form, wherever it sits.
    pub essence: Option<u16>,
    /// The form, when the weapon in the right hand holds the Essence: the signature.
    pub signature: Option<u16>,
    /// The cells not yet earned on the ladder (SKILLS.md 5), bits of `locked`.
    pub locked: u8,
    /// The techniques of the weapon in the right hand (BODIES.md 3.8): every primary that
    /// holds its prop and the build may use, the one in `primary` among them; the K page
    /// offers them, and the build's stored primary picks one when it is one of them.
    pub techniques: Vec<u16>,
    /// The armour's base mitigation (BODIES.md 3.7): what the worn pieces add to the
    /// body's armour and ward before the caps (the chest whole, the head and the legs a
    /// third), and what they do to its speed and stamina regen (percent; 100 for nothing).
    pub armour: f32,
    pub ward: f32,
    pub speed: u8,
    pub regen: u8,
    /// The worn weapon's frame (GEAR.md 6): the stamina of the blows, percent of the cost.
    /// The client predicts stamina, so it rides here, not in the zone's gear alone.
    pub stamina_blows: u8,
    /// The guard pieces' frames: the stamina of the guard and of a block, percent.
    pub stamina_block: u8,
    /// A shield's own block (GEAR.md 7), played in place of the guard ability's numbers
    /// when the guard is the shield's.
    pub block: Option<crate::vocab::Block>,
}

impl Worn {
    pub const NONE: Worn = Worn {
        primary: None,
        secondary: None,
        guard: None,
        spell: None,
        essence: None,
        signature: None,
        locked: 0,
        techniques: Vec::new(),
        armour: 0.0,
        ward: 0.0,
        speed: 100,
        regen: 100,
        stamina_blows: 100,
        stamina_block: 100,
        block: None,
    };
}

/// The cells a character earns on the ladder (SKILLS.md 5, START.md 5), as bits of
/// `Worn.locked`: the second move at the Yard, the weapon's spell at the dungeon's Gate
/// (`journey.toml` says which stage opens which: `opens`). The signature needs the
/// Essence. The body skill is never locked: it was the Gate's until 2026-12-23 (`TRICK`,
/// a bit nobody sets now and no kit reads; it goes with the last screen that names it).
pub mod locked {
    pub const SECOND: u8 = 1;
    pub const TRICK: u8 = 2;
    pub const SPELL: u8 = 4;
}

/// A build with the name content gave it.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NamedBuild {
    pub name: String,
    pub build: Build,
}

/// Everything a zone loaded from `assets/content` and sends to its clients (MATRIX.md 10).
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "bitcode", derive(bitcode::Encode, bitcode::Decode))]
pub struct ContentPack {
    pub abilities: Vec<AbilityDef>,
    pub builds: Vec<NamedBuild>,
    pub creatures: Vec<CreatureDef>,
    pub trials: Vec<crate::trial::TrialDef>,
    /// The bodies a player chooses from (BODIES.md 3); empty for a pack of presets only.
    pub bodies: Vec<BodyDef>,
    /// The journey (START.md 5): its stages in the order they are walked, what the world
    /// offers after them, and what a new character starts with. Empty for a pack without
    /// a `journey.toml` (a fixture).
    pub stages: Vec<StageDef>,
    pub after: Vec<AfterDef>,
    pub start: StartDef,
    /// What the smith takes to move an Essence into another weapon of its form, in silver,
    /// burned (SKILLS.md 4; `journey.toml`, `[essence] fee`). The client shows it and the
    /// hub asks for it: both read this row.
    pub essence_fee: u32,
    /// The scenes (docs/SCENES.md 3): the rows the zone's runner plays and its clients
    /// draw. Empty for a pack without a `scenes.toml`.
    pub scenes: Vec<crate::scene::SceneDef>,
    /// The kinds of fixtures a map may place (START.md 5, "Doors"; `fixtures.toml`): what a
    /// door or a chest is, how it looks in each state and what of it is solid. The zone and
    /// the client read one table.
    pub fixtures: Vec<crate::fixture::FixtureKind>,
    /// A raid's numbers, a row a map (`raid.toml`).
    pub raids: Vec<crate::fixture::RaidDef>,
    /// The questions (`quests.toml`, START.md 5, "Toma's questions"), in the order they are
    /// asked. Each is carried in `trials` as an act of its map too ([`ContentPack::carry_quests`]),
    /// which is how the hub writes its answer. Empty for a pack without a `quests.toml`.
    pub quests: Vec<crate::trial::QuestDef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    AttributeOutOfRange,
    AttributePoints {
        spent: u32,
    },
    TooManyAspects,
    UnknownAbility(u16),
    WrongSlot {
        index: u16,
        expected: Slot,
    },
    DuplicateAbility(u16),
    MissingAspect {
        index: u16,
        needs: Element,
    },
    SharedCooldownGroup(u8),
    TooManyActives,
    CreatureOnly(u16),
    /// A chain stage or a mode's extra, slotted by hand (MODES.md 4.3).
    NotSlottable(u16),
    /// An FPS build's primary does not shoot (MODES.md 2, GEAR.md 5.1).
    GunNeedsRanged,
    /// A firearm in a build of another mode.
    FirearmNeedsGun(u16),
    /// A gun build with a guard (MODES.md 3.7).
    GunHasNoGuard,
    /// A body the pack does not have (BODIES.md 3).
    UnknownBody(u16),
    /// The frame is not the body's.
    BodyFrame,
    /// An attribute under its body's floor.
    AttributeUnderFloor,
}

impl core::fmt::Display for BuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            BuildError::AttributeOutOfRange => write!(
                f,
                "attributes must be {}..={}",
                Attributes::MIN,
                Attributes::MAX
            ),
            BuildError::TooManyAspects => write!(f, "at most two aspects"),
            BuildError::UnknownAbility(i) => write!(f, "unknown ability {i}"),
            BuildError::WrongSlot { index, expected } => {
                write!(f, "ability {index} does not fit the {expected:?} slot")
            }
            BuildError::DuplicateAbility(i) => write!(f, "ability {i} slotted twice"),
            BuildError::NotSlottable(i) => {
                write!(
                    f,
                    "ability {i} comes with another and is not slotted by hand"
                )
            }
            BuildError::GunNeedsRanged => {
                write!(f, "an FPS build's primary shoots: a firearm or a bow")
            }
            BuildError::FirearmNeedsGun(i) => {
                write!(f, "ability {i} is a firearm: only a gun build holds one")
            }
            BuildError::GunHasNoGuard => write!(f, "a gun build has no guard"),
            BuildError::MissingAspect { index, needs } => {
                write!(f, "ability {index} needs the {} aspect", needs.name())
            }
            BuildError::SharedCooldownGroup(g) => {
                write!(f, "two abilities share cooldown group {g}")
            }
            BuildError::TooManyActives => write!(f, "at most {MAX_ACTIVES} actives"),
            BuildError::AttributePoints { spent } => write!(
                f,
                "attributes take {spent} of {} points",
                Attributes::FREE_POINTS
            ),
            BuildError::CreatureOnly(i) => write!(f, "ability {i} is a creature's"),
            BuildError::UnknownBody(i) => write!(f, "unknown body {i}"),
            BuildError::BodyFrame => write!(f, "the frame is the body's"),
            BuildError::AttributeUnderFloor => write!(f, "an attribute is under its body's floor"),
        }
    }
}

impl core::error::Error for BuildError {}

#[derive(Debug, PartialEq, Eq)]
pub struct ContentError {
    pub key: String,
    pub reason: String,
}

impl core::fmt::Display for ContentError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "content {}: {}", self.key, self.reason)
    }
}

impl core::error::Error for ContentError {}

impl Build {
    /// Every slotted ability index in kit order: primary, secondary, actives, guard.
    pub fn slots(&self) -> Vec<(u16, Slot)> {
        self.kit_slots(&Worn::NONE)
    }

    /// The body of this build, when the pack has it.
    pub fn body_def<'p>(&self, pack: &'p ContentPack) -> Option<&'p BodyDef> {
        pack.bodies.get(self.body? as usize)
    }

    /// The body skill (BODIES.md 3.4): the first active of a build with a body.
    pub fn body_skill(&self, pack: &ContentPack) -> Option<u16> {
        self.body_def(pack).map(|b| b.skill)
    }

    /// How this build attacks (BODIES.md 7): the body's group in this mode, else the
    /// mode's.
    pub fn group(&self, pack: &ContentPack) -> Group {
        self.body_def(pack)
            .map_or(Group::of_mode(self.mode), |b| b.group.in_mode(self.mode))
    }

    /// The bare hands of this build (BODIES.md 7): what its group plays in nothing.
    pub fn bare_hands(&self, pack: &ContentPack) -> (u16, u16, Option<u16>) {
        pack.bare_hands(self.group(pack), self.aspects, self.mode)
    }

    /// Where the thirty points start: the body's floors, or five each without one.
    pub fn floors(&self, pack: &ContentPack) -> Attributes {
        self.body_def(pack)
            .map_or(Attributes::flat(Attributes::BASE), |b| b.floors)
    }

    /// The attribute points spent above the floors (MATRIX.md 2).
    pub fn points_spent(&self, pack: &ContentPack) -> u32 {
        self.attributes.spent(self.floors(pack))
    }

    /// The derived stats with the body's say (BODIES.md 3.1: the stamina pool's share).
    pub fn derived_in(&self, pack: &ContentPack) -> Derived {
        let mut d = self.derived();
        if let Some(b) = self.body_def(pack) {
            d.stamina *= b.stamina as f32 / 100.0;
        }
        d
    }

    /// The derived stats of this build wearing `worn` (BODIES.md 3.7): the armour's base
    /// mitigation added before the caps, its weight on the speed and the stamina regen.
    pub fn derived_wearing(&self, worn: &Worn, pack: &ContentPack) -> Derived {
        let mut d = self.derived_in(pack);
        d.armour = (d.armour + worn.armour).clamp(0.0, crate::matrix::MAX_ARMOUR);
        d.ward = (d.ward + worn.ward).clamp(0.0, crate::matrix::MAX_WARD);
        d.max_speed *= worn.speed.clamp(1, 200) as f32 / 100.0;
        let regen = worn.regen.clamp(1, 200) as f32 / 100.0;
        d.stamina_regen *= regen;
        d.rest_stamina *= regen;
        d
    }

    /// The slots as the kit plays them with `worn` (GEAR.md 2): the worn weapon's primary
    /// in place of the build's, the off hand's guard in place of the build's (or added,
    /// when the build has none). Nothing worn: `slots()`. The body skill, when there is a
    /// body (`body_skill`, told apart from the pack: `kit_slots_in`), is the first
    /// active; this reading has no pack and lists the build's own actives.
    pub fn kit_slots(&self, worn: &Worn) -> Vec<(u16, Slot)> {
        self.kit_slots_with(worn, None)
    }

    /// `kit_slots` with the body skill first among the actives (BODIES.md 3.4).
    pub fn kit_slots_in(&self, worn: &Worn, pack: &ContentPack) -> Vec<(u16, Slot)> {
        self.kit_slots_with(worn, self.body_skill(pack))
    }

    fn kit_slots_with(&self, worn: &Worn, skill: Option<u16>) -> Vec<(u16, Slot)> {
        let open = |cell| worn.locked & cell == 0;
        let mut out = vec![(worn.primary.unwrap_or(self.primary), Slot::Primary)];
        if open(locked::SECOND) {
            out.push((worn.secondary.unwrap_or(self.secondary), Slot::Secondary));
        }
        // The body skill is the body's from the first second (START.md 4): no step of
        // the ladder gives it, and none locks it.
        out.extend(skill.map(|i| (i, Slot::Active)));
        // The weapon's spell (BODIES.md 7.2), after the body skill; a preset that holds
        // it among its own actives (the arena's frostweaver, the nova) has it once.
        out.extend(
            [worn.spell.filter(|_| open(locked::SPELL)), worn.signature]
                .into_iter()
                .flatten()
                .filter(|i| !self.actives.contains(i))
                .map(|i| (i, Slot::Active)),
        );
        out.extend(self.actives.iter().map(|&i| (i, Slot::Active)));
        if let Some(g) = worn.guard.or(self.guard) {
            out.push((g, Slot::Guard));
        }
        out
    }

    /// MATRIX.md 9: ranges, the free points, aspects, slots, gating, cooldown groups; with
    /// a body (BODIES.md 3.2), the body's frame, its floors and the
    /// points above them.
    pub fn validate(&self, pack: &ContentPack) -> Result<(), BuildError> {
        if !self.attributes.in_range() {
            return Err(BuildError::AttributeOutOfRange);
        }
        if let Some(i) = self.body {
            let body = pack
                .bodies
                .get(i as usize)
                .ok_or(BuildError::UnknownBody(i))?;
            if self.frame != body.frame {
                return Err(BuildError::BodyFrame);
            }
            if !self.attributes.at_floors(body.floors) {
                return Err(BuildError::AttributeUnderFloor);
            }
            if self.actives.len() + 1 > MAX_ACTIVES {
                return Err(BuildError::TooManyActives);
            }
        }
        let points = self.points_spent(pack);
        if points > Attributes::FREE_POINTS {
            return Err(BuildError::AttributePoints { spent: points });
        }
        self.check_kit(pack, false)
    }

    /// A build of a body (BODIES.md 3.5): the body's frame, its floors lifted to where
    /// `attributes` puts them, the aspects and the actives asked for, the bare hands for
    /// what plays in nothing. Validated by the caller.
    pub fn of_body(
        pack: &ContentPack,
        body: u16,
        mode: Mode,
        attributes: Attributes,
        aspects: Aspects,
        actives: Vec<u16>,
    ) -> Result<Build, BuildError> {
        let def = pack
            .bodies
            .get(body as usize)
            .ok_or(BuildError::UnknownBody(body))?;
        let (primary, secondary, guard) = pack.bare_hands(def.group.in_mode(mode), aspects, mode);
        Ok(Build {
            mode,
            body: Some(body),
            frame: def.frame,
            attributes,
            aspects,
            primary,
            secondary,
            guard,
            actives,
        })
    }

    /// A stored build the content no longer takes, made into one it does (MATRIX.md 9.1):
    /// attributes clamped to the range and, past the free points, scaled down to them; a
    /// kit the pack refuses replaced by the preset with the same primary, else the first
    /// preset. `None` when the build is fine as it is, or nothing can be made of it.
    pub fn repaired(&self, pack: &ContentPack) -> Option<Build> {
        if self.validate(pack).is_ok() {
            return None;
        }
        let mut out = self.clone();
        // A body the pack lost is no body: the build reads as a preset's would.
        if out
            .body
            .is_some_and(|i| pack.bodies.get(i as usize).is_none())
        {
            out.body = None;
        }
        if let Some(body) = out.body_def(pack) {
            out.frame = body.frame;
            if out.actives.len() + 1 > MAX_ACTIVES {
                out.actives.truncate(MAX_ACTIVES - 1);
            }
        }
        // Lifted to the floors (BODIES.md 3.2) and clamped to the range; past the free
        // points, scaled down to them.
        let floors = out.floors(pack).as_array();
        let mut attrs = out.attributes.as_array();
        for (a, f) in attrs.iter_mut().zip(floors) {
            *a = (*a).clamp(f, Attributes::MAX);
        }
        let spent: u32 = attrs.iter().zip(floors).map(|(&v, f)| (v - f) as u32).sum();
        if spent > Attributes::FREE_POINTS {
            // Each stat keeps its share of the points, rounded down; the remainder goes to
            // the largest ones, one each, so that every point is kept.
            let mut kept: Vec<u32> = attrs
                .iter()
                .zip(floors)
                .map(|(&v, f)| (v - f) as u32 * Attributes::FREE_POINTS / spent)
                .collect();
            let mut left = Attributes::FREE_POINTS - kept.iter().sum::<u32>();
            let mut order: Vec<usize> = (0..5).collect();
            order.sort_by_key(|&i| core::cmp::Reverse(attrs[i]));
            for i in order {
                if left == 0 {
                    break;
                }
                kept[i] += 1;
                left -= 1;
            }
            for ((a, k), f) in attrs.iter_mut().zip(kept).zip(floors) {
                *a = f + k as u8;
            }
        }
        let [str_, agi, con, int, spr] = attrs;
        out.attributes = Attributes::new(str_, agi, con, int, spr);
        if out.validate(pack).is_ok() {
            return Some(out);
        }
        // A kit the pack refuses: with a body, the bare hands and no spells; without
        // one, the preset with the same primary, else the first preset.
        if let Some(body) = out.body {
            let fixed = Build::of_body(
                pack,
                body,
                out.mode,
                out.attributes,
                Aspects(out.aspects.0 & Element::MASK),
                Vec::new(),
            )
            .ok()?;
            return fixed.validate(pack).is_ok().then_some(fixed);
        }
        let preset = pack
            .builds
            .iter()
            .find(|nb| nb.build.primary == self.primary)
            .or_else(|| pack.builds.first())?;
        out = Build {
            attributes: out.attributes,
            ..preset.build.clone()
        };
        out.validate(pack).is_ok().then_some(out)
    }

    /// A creature's build (COMPANIONS.md 8.1): the kit rules without the budget and without
    /// the attribute range, and creature abilities allowed.
    pub fn validate_creature(&self, pack: &ContentPack) -> Result<(), BuildError> {
        self.check_kit(pack, true)
    }

    /// Companions this build commands (COMPANIONS.md 3.2): three, plus the slots its
    /// abilities add, at most five.
    pub fn squad_capacity(&self, pack: &ContentPack) -> usize {
        let bonus: usize = self
            .kit_slots_in(&Worn::NONE, pack)
            .iter()
            .filter_map(|(i, _)| pack.abilities.get(*i as usize))
            .map(|a| a.squad as usize)
            .sum();
        (SQUAD_BASE + bonus).min(SQUAD_MAX)
    }

    /// Aspects, slot types, duplicates, aspect gating, cooldown groups.
    fn check_kit(&self, pack: &ContentPack, creature: bool) -> Result<(), BuildError> {
        if self.aspects.0 & !Element::MASK != 0 {
            return Err(BuildError::TooManyAspects);
        }
        // None is neutral (MATRIX.md 5): 1x on every element, and nothing elemental slots.
        if self.aspects.count() > 2 {
            return Err(BuildError::TooManyAspects);
        }
        if self.actives.len() > MAX_ACTIVES {
            return Err(BuildError::TooManyActives);
        }
        let mut seen: Vec<u16> = Vec::new();
        let mut groups: Vec<u8> = Vec::new();
        for (index, expected) in self.kit_slots_in(&Worn::NONE, pack) {
            let def = pack
                .abilities
                .get(index as usize)
                .ok_or(BuildError::UnknownAbility(index))?;
            if def.slot == Slot::Extra {
                return Err(BuildError::NotSlottable(index));
            }
            // A creature may hold a second primary (a bow beside its blade) where a
            // player holds a utility, and a second move (the staff's stomp, BODIES.md
            // 3.6) among its actives: the slot rules of MATRIX.md 10 are for players.
            let allowed = def.slot == expected
                || (creature && expected == Slot::Secondary && def.slot == Slot::Primary)
                || (creature && expected == Slot::Active && def.slot == Slot::Secondary);
            if !allowed {
                return Err(BuildError::WrongSlot { index, expected });
            }
            if def.creature && !creature {
                return Err(BuildError::CreatureOnly(index));
            }
            // The mode and the firearm go together (MODES.md 2); a creature's mind holds
            // what content gives it.
            if !creature {
                match (self.mode, expected) {
                    (Mode::Fps, Slot::Primary) if !self.mode.holds(def) => {
                        return Err(BuildError::GunNeedsRanged);
                    }
                    (Mode::Fps, Slot::Guard) => return Err(BuildError::GunHasNoGuard),
                    (Mode::Action | Mode::Rpg, _) if !self.mode.holds(def) => {
                        return Err(BuildError::FirearmNeedsGun(index));
                    }
                    _ => {}
                }
            }
            if seen.contains(&index) {
                return Err(BuildError::DuplicateAbility(index));
            }
            seen.push(index);
            if let Some(needs) = def.aspect
                && !self.aspects.contains(needs)
            {
                return Err(BuildError::MissingAspect { index, needs });
            }
            if let Some(g) = def.ability.cooldown.group {
                if groups.contains(&g) {
                    return Err(BuildError::SharedCooldownGroup(g));
                }
                groups.push(g);
            }
        }
        Ok(())
    }

    pub fn derived(&self) -> Derived {
        Derived::compute(self.attributes, self.frame)
    }
}

impl ContentPack {
    pub fn find(&self, key: &str) -> Option<u16> {
        self.abilities
            .iter()
            .position(|a| a.key == key)
            .map(|i| i as u16)
    }

    pub fn build(&self, name: &str) -> Option<&Build> {
        self.builds
            .iter()
            .find(|b| b.name == name)
            .map(|b| &b.build)
    }

    /// A body's index by its key (BODIES.md 3).
    pub fn body(&self, key: &str) -> Option<u16> {
        self.bodies
            .iter()
            .position(|b| b.key == key)
            .map(|i| i as u16)
    }

    /// The man of a body that has one (BODIES.md 6.10).
    pub fn man(&self, body: u16) -> Option<u16> {
        self.bodies
            .iter()
            .position(|b| b.man_of == Some(body))
            .map(|i| i as u16)
    }

    /// The woman and the man of the body `body` is a form of, when it has the two.
    pub fn forms(&self, body: u16) -> Option<(u16, u16)> {
        let woman = self.bodies.get(body as usize)?.man_of.unwrap_or(body);
        Some((woman, self.man(woman)?))
    }

    /// What a body of `group` with `aspects` plays in nothing in `mode` (BODIES.md 7):
    /// the fists (melee), the bolt of the first element it holds or of force (magic),
    /// the knife (ranged); the kick; the parry (none in FPS). A pack without them (a
    /// fixture) falls back to the first plain primary the mode holds (a firearm for FPS,
    /// anything else otherwise). The worn things bring their own over these.
    pub fn bare_hands(
        &self,
        group: Group,
        aspects: Aspects,
        mode: Mode,
    ) -> (u16, u16, Option<u16>) {
        let plain = |slot: Slot, want_firearm: Option<bool>| -> Option<u16> {
            self.abilities
                .iter()
                .enumerate()
                .filter(|(_, d)| d.slot == slot && !d.creature && d.aspect.is_none())
                .filter(|(_, d)| {
                    want_firearm.is_none_or(|want| d.ability.firearm.is_some() == want)
                })
                .map(|(i, _)| i as u16)
                .next()
        };
        let gun = mode == Mode::Fps;
        let hands = match group {
            Group::Melee => self.find("fists"),
            Group::Ranged => self.find("knife_hands"),
            Group::Magic => aspects
                .iter()
                .find_map(|e| self.find(&format!("{}_blow", e.name())))
                .or_else(|| self.find("force_blow")),
        };
        let primary = hands
            .or_else(|| plain(Slot::Primary, Some(gun)))
            .unwrap_or(0);
        let secondary = self
            .find("kick")
            .or_else(|| plain(Slot::Secondary, Some(false)))
            .unwrap_or(0);
        let guard = if gun {
            None
        } else {
            self.find("parry").or_else(|| plain(Slot::Guard, None))
        };
        (primary, secondary, guard)
    }

    /// Every ability validates against VOCABULARY.md 11, keys are unique, elemental packets
    /// match the ability's aspect, guard abilities are exactly one `Guard` step, and every
    /// preset build validates.
    pub fn validate(&self, rate: TickRate) -> Result<(), ContentError> {
        for (i, def) in self.abilities.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: def.key.clone(),
                reason,
            };
            if def.key.is_empty() || self.abilities[..i].iter().any(|o| o.key == def.key) {
                return Err(err("duplicate or empty key".into()));
            }
            def.ability
                .validate(rate)
                .map_err(|e| err(e.reason.to_string()))?;
            let is_guard =
                def.ability.steps.len() == 1 && matches!(def.ability.steps[0].verb, Verb::Guard(_));
            if (def.slot == Slot::Guard) != is_guard {
                return Err(err(
                    "guard slot abilities are exactly one Guard step, and only those".into(),
                ));
            }
            // A chain (MODES.md 4.3) names a stage that exists, and never comes round.
            let mut at = i;
            let mut hops = 0;
            while let Some(c) = self.abilities[at].ability.chain {
                let next = c.next as usize;
                if next >= self.abilities.len() {
                    return Err(err(format!(
                        "chain names ability {next}, which is not there"
                    )));
                }
                if self.abilities[next].slot != Slot::Extra {
                    return Err(err("a chain's next stage is an extra".into()));
                }
                hops += 1;
                if hops > crate::sim::MAX_ABILITIES || next == i {
                    return Err(err("a chain comes round to itself".into()));
                }
                at = next;
            }
            if def.ability.firearm.is_some() && !matches!(def.slot, Slot::Primary | Slot::Secondary)
            {
                return Err(err("a firearm is a primary or a secondary".into()));
            }
            let mut types = Vec::new();
            collect_types(&def.ability, &mut types);
            for t in types {
                match (t.element(), def.aspect) {
                    (Some(e), Some(a)) if e != a => {
                        return Err(err(format!(
                            "{} packet in a {} ability",
                            t.name(),
                            a.name()
                        )));
                    }
                    (Some(e), None) => {
                        return Err(err(format!(
                            "{} packet in an ability without an aspect",
                            e.name()
                        )));
                    }
                    _ => {}
                }
            }
        }
        for nb in &self.builds {
            nb.build.validate(self).map_err(|e| ContentError {
                key: nb.name.clone(),
                reason: e.to_string(),
            })?;
        }
        for (i, b) in self.bodies.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: b.key.clone(),
                reason,
            };
            if b.key.is_empty() || self.bodies[..i].iter().any(|o| o.key == b.key) {
                return Err(err("duplicate or empty body key".into()));
            }
            if !b.floors.in_range() {
                return Err(err(format!(
                    "floors must be {}..={}",
                    Attributes::MIN,
                    Attributes::MAX
                )));
            }
            if b.floors.sum() != Attributes::FLOOR_SUM {
                return Err(err(format!(
                    "floors sum to {}, not {}",
                    b.floors.sum(),
                    Attributes::FLOOR_SUM
                )));
            }
            let skill = self
                .abilities
                .get(b.skill as usize)
                .ok_or_else(|| err(format!("unknown skill {}", b.skill)))?;
            if skill.slot != Slot::Active || skill.creature || skill.aspect.is_some() {
                return Err(err(format!(
                    "skill {:?} is not a plain active (a body skill has no aspect)",
                    skill.key
                )));
            }
            if b.stamina == 0 {
                return Err(err("stamina is a percent of the pool, above zero".into()));
            }
            if b.name.is_empty() {
                return Err(err("a body has a name".into()));
            }
            // A man is his woman's body (BODIES.md 6.10): she stands before him and is
            // nobody's man, has no other, and he differs from her in who he is alone.
            if let Some(w) = b.man_of {
                let woman = self.bodies[..i]
                    .get(w as usize)
                    .filter(|o| o.man_of.is_none())
                    .ok_or_else(|| err("is the man of no body before it".into()))?;
                if self.bodies[..i].iter().any(|o| o.man_of == Some(w)) {
                    return Err(err(format!("{} has a man already", woman.key)));
                }
                let as_hers = BodyDef {
                    key: woman.key.clone(),
                    name: woman.name.clone(),
                    blurb: woman.blurb.clone(),
                    man_of: None,
                    ..b.clone()
                };
                if as_hers != *woman {
                    return Err(err(format!(
                        "is the man of {} and differs from her in more than key, name and blurb",
                        woman.key
                    )));
                }
            }
            // Every body makes a build of every mode: the bare hands exist and the body
            // validates with its floors and nothing bought.
            for mode in [Mode::Action, Mode::Rpg, Mode::Fps] {
                let build =
                    Build::of_body(self, i as u16, mode, b.floors, Aspects::NONE, Vec::new())
                        .map_err(|e| err(e.to_string()))?;
                build
                    .validate(self)
                    .map_err(|e| err(format!("in {} mode: {e}", mode.name())))?;
            }
        }
        for (i, c) in self.creatures.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: c.key.clone(),
                reason,
            };
            if c.key.is_empty() || self.creatures[..i].iter().any(|o| o.key == c.key) {
                return Err(err("duplicate or empty creature key".into()));
            }
            c.build
                .validate_creature(self)
                .map_err(|e| err(e.to_string()))?;
            if c.health == 0 || c.health > MAX_CREATURE_HEALTH {
                return Err(err(format!("health must be 1..={MAX_CREATURE_HEALTH}")));
            }
            // One that stands still has no sight and no leash to speak of; one with a mind and
            // no sight (0) strikes nobody first.
            if !c.still && !(c.sight >= 0.0 && c.leash > 0.0) {
                return Err(err("sight is 0 or more, and leash is positive".into()));
            }
            if c.kneels && !(c.still && c.npc) {
                return Err(err("only a still npc kneels".into()));
            }
            if !(0.0..=1.0).contains(&c.spares) {
                return Err(err("what its blows spare is a share (0..=1)".into()));
            }
            if c.scale != 1.0 && !c.boss {
                return Err(err("only a boss is larger than its frame (scale)".into()));
            }
            if !(c.scale.is_finite() && (0.5..=2.0).contains(&c.scale)) {
                return Err(err("scale is 0.5 to 2".into()));
            }
            match &c.loot {
                Some(_) if !c.boss => return Err(err("only a boss drops (no junk loot)".into())),
                Some(l) if l.components > 0 && (l.standard.is_empty() || l.top.is_empty()) => {
                    return Err(err("loot needs a standard and a top list".into()));
                }
                _ => {}
            }
        }
        // (The questions first: a fault of one is said as the question's, though its act
        // among the trials would trip on it too.)
        self.validate_quests()?;
        for (i, t) in self.trials.iter().enumerate() {
            let err = |reason: &str| ContentError {
                key: t.key.clone(),
                reason: reason.into(),
            };
            if t.key.is_empty() || self.trials[..i].iter().any(|o| o.key == t.key) {
                return Err(err("duplicate or empty trial key"));
            }
            // (No encounter: an act, the first blow or the rite; no clear passes it.)
            if t.map.is_empty() {
                return Err(err("a trial names its map"));
            }
            if t.own > 1000 {
                return Err(err("the own share is per mille (0..=1000)"));
            }
            if t.rounds.contains(&crate::trial::Round::Strike) && t.blows == 0 {
                return Err(err("a round of striking asks for a number of blows"));
            }
            // (A teacher's fight is whoever he is: the rule reads his posts by his kind.)
            if !t.rounds.is_empty() && t.creature.is_empty() {
                return Err(err("a trial of rounds names its creature"));
            }
            if !t.creature.is_empty() && !self.creatures.iter().any(|c| c.key == t.creature) {
                return Err(err("a trial's creature is one of the pack's"));
            }
            let l = &t.lens;
            if [l.damage, l.tank, l.healing, l.command]
                .iter()
                .any(|&v| v > 1000)
            {
                return Err(err("lens shares are per mille (0..=1000)"));
            }
        }
        self.validate_journey()
    }

    /// Each question carried as an act of the pack's trials (no encounter, its own map), the
    /// trial the hub writes its answer under, and each of its parts as one more (TB-307): a
    /// pass of a trial of the zone's map is the one thing a zone may report (`gm-hub`
    /// `zones.rs`), and a trial no stage completes pays nothing (`ladder.rs`). The loader
    /// calls it once the questions are read.
    pub fn carry_quests(&mut self) {
        let acts: Vec<_> = self
            .quests
            .iter()
            .flat_map(crate::trial::QuestDef::acts)
            .collect();
        self.trials.extend(acts);
    }

    /// Whether `key` is a quest's own act or one of its parts' (the zone reports both as a
    /// quest's pass, and the words name neither as a trial).
    pub fn is_quest_act(&self, key: &str) -> bool {
        self.quests
            .iter()
            .any(|q| q.key == key || q.parts().iter().any(|p| q.part_key(p) == key))
    }

    /// The questions (START.md 5, "Toma's questions, the contract"; CONTENT.md 3.5): a key is
    /// unique among the questions and carried by exactly one trial, its own act; the one who
    /// asks is a person of the pack; the trial that opens it is one, and completes a stage of
    /// the journey where the pack has one; the map is one the trials name. A cell's deed:
    /// whom it is done against is a trial of a creature, of the question's map, and one giver
    /// asks one question a cell (TB-306: a giver's rule, not the table's). A letter, where a
    /// row gives one, is 1 to 6 and lights for one question of the table.
    pub fn validate_quests(&self) -> Result<(), ContentError> {
        for (i, q) in self.quests.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: format!("quest {}", q.key),
                reason,
            };
            let key_like = q
                .key
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
            if q.key.is_empty() || !key_like {
                return Err(err("its key is lower-case letters, digits and _".into()));
            }
            if self.quests.iter().filter(|o| o.key == q.key).count() > 1 {
                return Err(err("its key is another question's too".into()));
            }
            // (The persons a deed names: each a person of the pack; a speak deed's none twice
            // and not the giver; a carry deed's receiver not the giver.)
            let is_person = |role: &str| {
                self.creatures
                    .iter()
                    .any(|c| c.npc && !c.role.is_empty() && c.role == role)
            };
            let names: Vec<&str> = match &q.deed {
                crate::trial::Deed::Cell { .. } => Vec::new(),
                crate::trial::Deed::Speak { to } => to.iter().map(String::as_str).collect(),
                crate::trial::Deed::Carry { to } => vec![to.as_str()],
                crate::trial::Deed::Take { .. } => Vec::new(),
            };
            // (A take deed's place: a key of the land's, held to the land by its check.)
            if let crate::trial::Deed::Take { place } = &q.deed {
                let key_like = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
                if place.is_empty() || !place.chars().all(key_like) {
                    return Err(err(format!("its place {place:?} is no key of the land's")));
                }
            }
            for (n, role) in names.iter().enumerate() {
                if !is_person(role) {
                    return Err(err(format!(
                        "it asks to speak to {role:?}, the role of no person of the pack"
                    )));
                }
                if names[..n].contains(role) || *role == q.giver {
                    return Err(err(format!(
                        "it asks to speak to {role:?} twice, or to its own giver"
                    )));
                }
            }
            if matches!(&q.deed, crate::trial::Deed::Speak { to } if to.is_empty()) {
                return Err(err("it asks to speak to nobody".into()));
            }
            // (Its acts as carried, whatever name the words gave them: its answer's, then its
            // parts'.)
            let unnamed = |t: &crate::trial::TrialDef| crate::trial::TrialDef {
                name: String::new(),
                ..t.clone()
            };
            for (n, own) in q.acts().iter().enumerate() {
                let carried: Vec<_> = self.trials.iter().filter(|t| t.key == own.key).collect();
                let whose = match n {
                    0 => "its key".to_string(),
                    _ => format!("its part's key {}", own.key),
                };
                match carried.as_slice() {
                    [] => {
                        return Err(err(format!(
                            "{whose} is not carried as a trial of the pack"
                        )));
                    }
                    [act] if unnamed(act) == *own => {}
                    _ => {
                        return Err(err(format!(
                            "{whose} is a trial's too: a key is unique among quests and trials"
                        )));
                    }
                }
            }
            if q.map.is_empty() {
                return Err(err("it names the map its deed is done on".into()));
            }
            // (A map the trials name, theirs and not the questions' own acts: one no zone
            // plays would have every answer refused by the hub.)
            if !self
                .trials
                .iter()
                .any(|t| t.map == q.map && !self.is_quest_act(&t.key))
            {
                return Err(err(format!(
                    "its map {:?} is no map the pack's trials name",
                    q.map
                )));
            }
            // (One giver's: two givers may ask of one cell, and one deed answers both.)
            let same_cell =
                |o: &&crate::trial::QuestDef| o.giver == q.giver && o.cell() == q.cell();
            if let (Some(cell), Some(o)) = (q.cell(), self.quests[..i].iter().find(same_cell)) {
                return Err(err(format!(
                    "it asks of the cell {}, as {} does: one question a cell of a giver",
                    cell.name(),
                    o.key
                )));
            }
            let person = |c: &&CreatureDef| c.npc && !c.role.is_empty() && c.role == q.giver;
            if !self.creatures.iter().any(|c| person(&c)) {
                return Err(err(format!(
                    "the one who asks, {:?}, is the role of no person of the pack",
                    q.giver
                )));
            }
            if !q.after.is_empty() {
                if !self.trials.iter().any(|t| t.key == q.after) {
                    return Err(err(format!(
                        "it is opened by {:?}, which is no trial",
                        q.after
                    )));
                }
                // (What it waits for is said by the stage's name: a pack with a journey
                // names a trial one of its stages completes.)
                if !self.stages.is_empty() && self.stage_of(&q.after).is_none() {
                    return Err(err(format!(
                        "it is opened by {:?}, which completes no stage of the journey",
                        q.after
                    )));
                }
            }
            let against = match &q.deed {
                crate::trial::Deed::Cell { against, .. } => against.as_str(),
                crate::trial::Deed::Speak { .. }
                | crate::trial::Deed::Carry { .. }
                | crate::trial::Deed::Take { .. } => "",
            };
            if !against.is_empty() {
                let Some(t) = self.trials.iter().find(|t| t.key == against) else {
                    return Err(err(format!(
                        "it is done against {against:?}, which is no trial"
                    )));
                };
                if t.creature.is_empty() {
                    return Err(err(format!(
                        "it is done against {against:?}, a trial of no creature"
                    )));
                }
                if t.map != q.map {
                    return Err(err(format!(
                        "it is done against {against:?}, of the map {:?}, and it names the map {:?}",
                        t.map, q.map
                    )));
                }
            }
            if let Some(letter) = q.letter {
                if !(1..=6).contains(&letter) {
                    return Err(err(format!("its letter is 1 to 6, not {letter}")));
                }
                if let Some(o) = self.quests[..i].iter().find(|o| o.letter == q.letter) {
                    return Err(err(format!("its letter {letter} is {}'s too", o.key)));
                }
            }
        }
        Ok(())
    }

    /// The journey (START.md 5): stage keys are unique, a stage's trial is a trial of
    /// the stage's own map, a cell is opened by one stage at most, and a pointer waits
    /// for a trial that exists.
    fn validate_journey(&self) -> Result<(), ContentError> {
        let mut opened = 0u8;
        for (i, s) in self.stages.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: format!("stage {}", s.key),
                reason,
            };
            if s.key.is_empty() || self.stages[..i].iter().any(|o| o.key == s.key) {
                return Err(err("duplicate or empty stage key".into()));
            }
            if s.name.is_empty() || s.task.is_empty() {
                return Err(err("a stage has a name and a task".into()));
            }
            let Some(trial) = self.trials.iter().find(|t| t.key == s.trial) else {
                return Err(err(format!("unknown trial {:?}", s.trial)));
            };
            if trial.map != s.zone {
                return Err(err(format!(
                    "its trial is of the map {:?}, not of {:?}",
                    trial.map, s.zone
                )));
            }
            if self.stages[..i].iter().any(|o| o.trial == s.trial) {
                return Err(err(format!("the trial {:?} completes two stages", s.trial)));
            }
            if s.opens & opened != 0 {
                return Err(err("it opens what an earlier stage opened".into()));
            }
            opened |= s.opens;
        }
        for (i, a) in self.after.iter().enumerate() {
            let err = |reason: String| ContentError {
                key: format!("after {}", a.key),
                reason,
            };
            if a.key.is_empty() || self.after[..i].iter().any(|o| o.key == a.key) {
                return Err(err("duplicate or empty key".into()));
            }
            if !a.needs.is_empty() && !self.trials.iter().any(|t| t.key == a.needs) {
                return Err(err(format!("unknown trial {:?}", a.needs)));
            }
        }
        for b in &self.bodies {
            let err = |reason: &str| ContentError {
                key: b.key.clone(),
                reason: reason.into(),
            };
            if !b.suggested.in_range() || !b.suggested.at_floors(b.floors) {
                return Err(err("the suggested spread is under a floor or out of range"));
            }
            if b.suggested.spent(b.floors) > Attributes::FREE_POINTS {
                return Err(err("the suggested spread takes more than the free points"));
            }
        }
        Ok(())
    }

    /// The stage a trial completes, and its place in the journey.
    pub fn stage_of(&self, trial: &str) -> Option<(usize, &StageDef)> {
        self.stages
            .iter()
            .enumerate()
            .find(|(_, s)| s.trial == trial)
    }

    /// The first stage of the journey whose trial is not among `passed`: where a
    /// character stands (START.md 5). `None`: the journey is walked.
    pub fn current_stage(&self, passed: &[String]) -> Option<(usize, &StageDef)> {
        self.stages
            .iter()
            .enumerate()
            .find(|(_, s)| !passed.contains(&s.trial))
    }

    /// Whether a stage is passed by a fight (START.md 5): the clearing of an encounter. The
    /// first blow and the rite are acts, and hold nothing back.
    pub fn fought(&self, stage: &StageDef) -> bool {
        self.trials
            .iter()
            .any(|t| t.key == stage.trial && !t.encounter.is_empty())
    }

    /// What stands between a character that has passed `passed` and the stage at `at`
    /// (START.md 5, "In order"): the first fought stage of the journey's own before it that
    /// it has not passed. `None`: the stage is open to it; a stage of another part always
    /// is ("Stages in parts").
    pub fn shut_by(&self, at: usize, passed: &[String]) -> Option<&StageDef> {
        if self.stages.get(at).is_some_and(|s| !s.part.is_empty()) {
            return None;
        }
        self.stages
            .iter()
            .take(at)
            .find(|s| s.part.is_empty() && self.fought(s) && !passed.contains(&s.trial))
    }

    /// Which stage of its part the one at `at` is, from one, and how many the part has
    /// (START.md 5, "Stages in parts"): what the tracker and the journey's tab count.
    pub fn in_part(&self, at: usize) -> (usize, usize) {
        let part = self.stages.get(at).map_or("", |s| &s.part);
        let of = |s: &&StageDef| s.part == part;
        let before = self.stages.iter().take(at).filter(of).count();
        (before + 1, self.stages.iter().filter(of).count())
    }

    /// A creature definition and its index (what `Roster` entries name).
    pub fn creature(&self, key: &str) -> Option<(u16, &CreatureDef)> {
        self.creatures
            .iter()
            .position(|c| c.key == key)
            .map(|i| (i as u16, &self.creatures[i]))
    }
}

fn collect_types(a: &Ability, out: &mut Vec<DamageType>) {
    let area = |ae: &crate::vocab::AreaEffect, out: &mut Vec<DamageType>| {
        if let Some(d) = ae.damage {
            out.push(d.dtype);
        }
    };
    for s in &a.steps {
        match &s.verb {
            Verb::MeleeArc(m) => out.push(m.damage.dtype),
            Verb::Projectile(p) => {
                out.push(p.damage.dtype);
                for t in p.on_hit.iter().chain(&p.on_expire) {
                    if let Trigger::Area(ae) = t {
                        area(ae, out);
                    }
                }
            }
            Verb::AreaEffect(ae) => area(ae, out),
            Verb::Guard(Guard::Parry(p)) => {
                for r in &p.on_success {
                    if let Riposte::Swing(arc) = r {
                        out.push(arc.damage.dtype);
                    }
                }
            }
            Verb::ApplyStatus(_) | Verb::MoveSelf(_) | Verb::Guard(Guard::Block(_)) => {}
        }
    }
}

/// The abilities in play for one character, in kit order: primary, secondary, actives,
/// guard. This is what [`crate::sim::step_mover`] runs.
#[derive(Clone, Debug, PartialEq)]
pub struct Kit {
    pub abilities: Vec<Ability>,
    /// The mode the kit is played in (MODES.md 2).
    pub mode: Mode,
    /// Ticks a script occupies the actor (windup + active + recovery of its verbs).
    pub durations: Vec<Tick>,
    /// Elemental abilities are refused under `Silence`.
    pub elemental: Vec<bool>,
    pub primary: Option<u8>,
    pub secondary: Option<u8>,
    pub actives: [Option<u8>; MAX_ACTIVES],
    pub guard: Option<u8>,
    /// Per kit ability, the kit index of its chain's next stage (MODES.md 4.3).
    pub chain_next: Vec<Option<u8>>,
    /// The knife of a gun build (MODES.md 3.7): the pack's `knife`, when it has one.
    pub knife: Option<u8>,
    /// GEAR.md 6: the stamina of the blows and of the guard, percent of the cost (the worn
    /// frames; 100 in nothing).
    pub stamina_blows: u8,
    pub stamina_block: u8,
}

impl Kit {
    /// Compile a validated build against its pack.
    pub fn from_build(build: &Build, worn: &Worn, pack: &ContentPack) -> Kit {
        let mut kit = Kit::empty();
        kit.mode = build.mode;
        kit.stamina_blows = worn.stamina_blows.clamp(1, 100);
        kit.stamina_block = worn.stamina_block.clamp(1, 100);
        // (pack index, kit index) of everything pushed: a chain's stages are shared.
        let mut pushed: Vec<(u16, u8)> = Vec::new();
        for (index, slot) in build.kit_slots_in(worn, pack) {
            // A worn index the pack does not know (a zone and a client on different
            // content: never, by the version check) plays as the build's.
            let Some(def) = pack.abilities.get(index as usize) else {
                continue;
            };
            let i = kit.push(def.ability.clone(), def.aspect.is_some());
            pushed.push((index, i));
            match slot {
                Slot::Primary => kit.primary = Some(i),
                Slot::Secondary => kit.secondary = Some(i),
                Slot::Guard => kit.guard = Some(i),
                Slot::Active => {
                    if let Some(free) = kit.actives.iter_mut().find(|a| a.is_none()) {
                        *free = Some(i);
                    }
                }
                Slot::Extra => {}
            }
        }
        // A shield's own block (GEAR.md 7): the guard it brought plays the shield's numbers.
        if let (Some(g), Some(block), true) = (kit.guard, &worn.block, worn.guard.is_some()) {
            for step in &mut kit.abilities[g as usize].steps {
                if let crate::vocab::Verb::Guard(crate::vocab::Guard::Block(b)) = &mut step.verb {
                    *b = block.clone();
                }
            }
        }
        // The stages of every chain (MODES.md 4.3), then the knife of a gun (3.7): they
        // come with what was slotted and cost nothing.
        let mut k = 0;
        while k < kit.abilities.len() && kit.abilities.len() < crate::sim::MAX_ABILITIES {
            if let Some(chain) = kit.abilities[k].chain
                && let Some(def) = pack.abilities.get(chain.next as usize)
            {
                let next = match pushed.iter().find(|(p, _)| *p == chain.next) {
                    Some((_, i)) => *i,
                    None => {
                        let i = kit.push(def.ability.clone(), def.aspect.is_some());
                        pushed.push((chain.next, i));
                        i
                    }
                };
                kit.chain_next[k] = Some(next);
            }
            k += 1;
        }
        if build.mode == Mode::Fps
            && kit.abilities.len() < crate::sim::MAX_ABILITIES
            && let Some(index) = pack.find("knife")
            && let Some(def) = pack.abilities.get(index as usize)
        {
            kit.knife = Some(kit.push(def.ability.clone(), def.aspect.is_some()));
        }
        // What the sight shows is what is hit (MODES.md 3.3): whoever reads the kit, the
        // zone, the client's prediction, a mind, a bot, reads the bolt as it is tested.
        if build.mode == Mode::Fps {
            for step in kit.abilities.iter_mut().flat_map(|a| &mut a.steps) {
                if let crate::vocab::Verb::Projectile(bolt) = &mut step.verb {
                    bolt.along_the_sight();
                }
            }
        }
        kit
    }

    pub fn empty() -> Kit {
        Kit {
            abilities: Vec::new(),
            mode: Mode::default(),
            durations: Vec::new(),
            elemental: Vec::new(),
            primary: None,
            secondary: None,
            actives: [None; MAX_ACTIVES],
            guard: None,
            chain_next: Vec::new(),
            knife: None,
            stamina_blows: 100,
            stamina_block: 100,
        }
    }

    /// What a blow of `ab` costs in stamina with the worn weapon's frame (GEAR.md 6).
    pub fn blow_cost(&self, ab: &Ability) -> f32 {
        ab.cost.stamina as f32 * self.stamina_blows as f32 / 100.0
    }

    /// What the guard costs in stamina with the guard pieces' frames (GEAR.md 6).
    pub fn guard_cost(&self, ab: &Ability) -> f32 {
        ab.cost.stamina as f32 * self.stamina_block as f32 / 100.0
    }

    /// Append an ability and return its index.
    pub fn push(&mut self, ability: Ability, elemental: bool) -> u8 {
        self.durations.push(script_duration(&ability));
        self.elemental.push(elemental);
        self.chain_next.push(None);
        self.abilities.push(ability);
        (self.abilities.len() - 1) as u8
    }

    /// The guard verb, if the kit has one.
    pub fn guard_verb(&self) -> Option<&Guard> {
        let i = self.guard? as usize;
        match &self.abilities[i].steps[0].verb {
            Verb::Guard(g) => Some(g),
            _ => None,
        }
    }
}

fn verb_duration(v: &Verb) -> Tick {
    match v {
        Verb::MeleeArc(m) => m.timing.total(),
        Verb::MoveSelf(MoveSelf {
            kind: MoveKind::Dash { duration, .. } | MoveKind::Charge { duration, .. },
            ..
        }) => *duration,
        _ => 0,
    }
}

/// The tick of a script after which it is in its recovery (MODES.md 4.3, 4.4): the end of
/// the last active window of its arcs, or the moment of its last step.
pub fn script_commit(a: &Ability) -> Tick {
    a.steps
        .iter()
        .map(|s| match &s.verb {
            Verb::MeleeArc(m) => s.at + m.timing.windup + m.timing.active,
            other => s.at + verb_duration(other),
        })
        .max()
        .unwrap_or(0)
}

/// How long a script runs: to the end of its last verb, and the ability's own recovery
/// after that (VOCABULARY.md 6).
pub fn script_duration(a: &Ability) -> Tick {
    (script_release(a) + a.recovery).max(1)
}

/// The tick of a script by which everything of it has left the body: the end of its last
/// verb, without the ability's own recovery. What is shown gathering before a release
/// (the glow at the hands, the charge's sound) lasts so long, not the script's length.
pub fn script_release(a: &Ability) -> Tick {
    a.steps
        .iter()
        .map(|s| s.at + verb_duration(&s.verb))
        .max()
        .unwrap_or(0)
        .max(1)
}

/// Everything the simulation needs per character.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub build: Build,
    /// What the kit was compiled with (GEAR.md 2): nothing, for a creature or a companion.
    pub worn: Worn,
    pub kit: Kit,
    pub derived: Derived,
    /// The body's group (BODIES.md 7.3), for the damage pipeline's factor; `None`
    /// without a body (a preset in nothing, a creature): no factor, and no affinity.
    pub group: Option<Group>,
    /// Build points left after the kit; informational.
    pub team: u8,
}

impl Sheet {
    /// The abilities that sit in `cell` in these hands now (`AbilityId`s), as the kit has them:
    /// the Attack and the Second move with their chains' further stages, the Guard, the body's
    /// own skill, the weapon's skill and the Signature where the ladder has opened them. Empty:
    /// the cell holds nothing, and nothing answers its question (START.md 5, "An empty cell").
    /// The zone judges a deed by it and the client says the cell empty by it: one rule.
    pub fn cell_abilities(&self, pack: &ContentPack, cell: crate::trial::Cell) -> Vec<u16> {
        use crate::trial::Cell;
        let kit = &self.kit;
        let id = |i: u8| kit.abilities.get(i as usize).map(|a| a.id.0);
        let with_chain = |start: Option<u8>| {
            let mut out = Vec::new();
            let mut at = start;
            while let Some(i) = at {
                match id(i) {
                    Some(a) if !out.contains(&a) => out.push(a),
                    _ => break,
                }
                at = kit.chain_next.get(i as usize).copied().flatten();
            }
            out
        };
        // (Of the pack's, one the kit has: a cell the ladder has not opened is not in it.)
        let in_kit = |index: Option<u16>| -> Vec<u16> {
            let held = index
                .and_then(|i| pack.abilities.get(i as usize))
                .map(|d| d.ability.id.0)
                .filter(|a| kit.abilities.iter().any(|k| k.id.0 == *a));
            held.into_iter().collect()
        };
        match cell {
            Cell::Attack => with_chain(kit.primary),
            Cell::Second => with_chain(kit.secondary),
            Cell::Guard => kit.guard.and_then(id).into_iter().collect(),
            Cell::Skill => in_kit(self.build.body_skill(pack)),
            Cell::Spell => in_kit(self.worn.spell),
            Cell::Signature => in_kit(self.worn.signature),
        }
    }

    /// Whether `cell` would hold something in these hands with the ladder's locks lifted (the
    /// Second move before the Yard, the weapon's skill before the Gate): a question asked only
    /// after a stage is "later" for a cell that will hold something then, and "empty" for one
    /// that will not (a gun brings no weapon skill). The Signature is no lock's: before the Rite
    /// it holds nothing in any hands.
    pub fn cell_opens(&self, pack: &ContentPack, cell: crate::trial::Cell) -> bool {
        let worn = Worn {
            locked: 0,
            ..self.worn.clone()
        };
        let open = Sheet::wearing(self.build.clone(), worn, pack, self.team);
        !open.cell_abilities(pack, cell).is_empty()
    }

    /// A body in nothing: the build's own kit.
    pub fn new(build: Build, pack: &ContentPack, team: u8) -> Sheet {
        Sheet::wearing(build, Worn::NONE, pack, team)
    }

    /// A body wearing `worn` (GEAR.md 2): the kit the worn things bring over the build's.
    /// The zone and the owning client both build their sheet here, from the same two.
    pub fn wearing(build: Build, worn: Worn, pack: &ContentPack, team: u8) -> Sheet {
        Sheet {
            kit: Kit::from_build(&build, &worn, pack),
            derived: build.derived_wearing(&worn, pack),
            group: build.body.map(|_| build.group(pack)),
            build,
            worn,
            team,
        }
    }

    /// A creature's sheet (COMPANIONS.md 8.1): its build's kit and derived stats, with the
    /// health and the stagger threshold the definition sets.
    pub fn creature(def: &CreatureDef, pack: &ContentPack, team: u8) -> Sheet {
        let mut sheet = Sheet::new(def.build.clone(), pack, team);
        sheet.derived.health = def.health as i32;
        if def.stagger_threshold > 0 {
            sheet.derived.stagger_threshold = def.stagger_threshold as f32;
        }
        sheet.derived.physical_mult *= def.might;
        sheet.derived.elemental_mult *= def.might;
        sheet.derived.scale = def.scale;
        if def.still {
            // What stands and does nothing takes a blow as the post it is, a colossus's way,
            // however narrow its hull (the dummy's is its picture's: MODES.md 15.1).
            let post = Derived::compute(def.build.attributes, ArchetypeFrame::Colossus);
            sheet.derived.armour = post.armour;
            sheet.derived.ward = post.ward;
            sheet.derived.evasion = post.evasion;
            sheet.derived.knockback_taken = post.knockback_taken;
        }
        sheet
    }
}

#[cfg(test)]
mod journey_tests {
    use super::*;

    /// BODIES.md 6.7: thirty points along the floors, every one of them placed.
    #[test]
    fn the_suggested_spread_places_thirty_points_along_the_floors() {
        for floors in [
            [7, 3, 9, 3, 3],
            [7, 5, 7, 3, 3],
            [3, 4, 3, 9, 6],
            [5, 5, 5, 5, 5],
            [13, 3, 3, 3, 3],
        ] {
            let floors = Attributes::new(floors[0], floors[1], floors[2], floors[3], floors[4]);
            let spread = suggested_spread(floors);
            assert_eq!(spread.spent(floors), Attributes::FREE_POINTS, "{floors:?}");
            assert!(spread.in_range() && spread.at_floors(floors), "{floors:?}");
        }
        // The Soldier: the remainder goes to the highest floors, the first of equals first.
        assert_eq!(
            suggested_spread(Attributes::new(7, 5, 7, 3, 3)),
            Attributes::new(16, 11, 16, 6, 6)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::test_content;

    /// BODIES.md 6.10: four bodies have a man, who is his woman's body in everything but
    /// the key, the name and the blurb; the men of before have no other form; and a pack
    /// whose man differs from her, has no woman before him or is a second man is refused.
    #[test]
    fn a_man_is_his_woman_s_body_and_nothing_else() {
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        pack.validate(rate).expect("the fixture is valid");
        let body = |key: &str| pack.body(key).unwrap_or_else(|| panic!("no {key}"));
        for (woman, man) in [
            ("huntress", "hunter"),
            ("sorceress", "sorcerer"),
            ("elder", "elderman"),
            ("thief", "thiefman"),
        ] {
            let (w, m) = (body(woman), body(man));
            assert_eq!(pack.man(w), Some(m), "{woman}");
            assert_eq!(pack.forms(w), Some((w, m)), "{woman}");
            assert_eq!(pack.forms(m), Some((w, m)), "{man}");
            let (hers, his) = (&pack.bodies[w as usize], &pack.bodies[m as usize]);
            assert_eq!(
                (hers.frame, hers.floors, hers.skill, hers.stamina),
                (his.frame, his.floors, his.skill, his.stamina)
            );
            assert_ne!(hers.blurb, his.blurb);
        }
        for only in ["brute", "veteran", "soldier", "whelp"] {
            assert_eq!(pack.forms(body(only)), None, "{only}");
        }
        let hunter = body("hunter") as usize;
        let refused = |change: &dyn Fn(&mut ContentPack)| {
            let mut pack = pack.clone();
            change(&mut pack);
            pack.validate(rate).expect_err("refused").reason
        };
        let stronger = refused(&|p| p.bodies[hunter].floors = Attributes::new(6, 7, 5, 3, 4));
        assert!(stronger.contains("differs from her"), "{stronger}");
        let lone = refused(&|p| p.bodies[hunter].man_of = Some(hunter as u16));
        assert!(lone.contains("no body before it"), "{lone}");
        let second = refused(&|p| {
            let again = BodyDef {
                key: "hunter_too".into(),
                ..p.bodies[hunter].clone()
            };
            p.bodies.push(again);
        });
        assert!(second.contains("has a man already"), "{second}");
        // A man of a man is nobody's.
        let thiefman = body("thiefman") as usize;
        let chained = refused(&|p| {
            p.bodies[thiefman].man_of = Some(hunter as u16);
        });
        assert!(chained.contains("no body before it"), "{chained}");
    }

    /// MODES.md 15.1: an FPS kit's bolts are let go from the eyes; what a bolt is otherwise,
    /// its speed, its drop and its thickness, is the pack's, and in the other two styles all of
    /// it.
    #[test]
    fn an_fps_kit_s_bolts_go_along_the_sight() {
        let pack = test_content::pack(TickRate::COMBAT);
        let bow = pack.find("bow").expect("bow");
        let bolt = |a: &Ability| match &a.steps[0].verb {
            Verb::Projectile(p) => p.clone(),
            other => panic!("a bow shoots: {other:?}"),
        };
        let row = bolt(&pack.abilities[bow as usize].ability);
        assert!(matches!(row.spawn, crate::vocab::Origin::Weapon { .. }));
        for mode in Mode::ALL {
            let mut build = pack.build("musketeer").expect("musketeer").clone();
            (build.mode, build.primary) = (mode, bow);
            let kit = Kit::from_build(&build, &Worn::NONE, &pack);
            let shot = bolt(&kit.abilities[kit.primary.unwrap() as usize]);
            if mode == Mode::Fps {
                let along = crate::vocab::Projectile {
                    spawn: crate::vocab::Origin::SelfEyes,
                    ..row.clone()
                };
                assert_eq!(shot, along);
            } else {
                assert_eq!(shot, row, "{mode:?}");
            }
        }
    }

    /// GEAR.md 5.1: an FPS build's hands take what shoots, a firearm or a bow, and the
    /// body's own melee; an action or RPG build's take anything but a firearm.
    #[test]
    fn the_fps_mode_holds_what_shoots() {
        let pack = test_content::pack(TickRate::COMBAT);
        let def = |key: &str| {
            let i = pack.find(key).unwrap_or_else(|| panic!("no {key}"));
            &pack.abilities[i as usize]
        };
        assert!(Mode::Fps.holds(def("musket")));
        assert!(Mode::Fps.holds(def("crossbow")), "a crossbow shoots");
        assert!(Mode::Fps.holds(def("bow")));
        assert!(!Mode::Fps.holds(def("sword")));
        assert!(Mode::Rpg.holds(def("crossbow")));
        assert!(Mode::Rpg.holds(def("sword")));
        assert!(!Mode::Action.holds(def("musket")), "a firearm is FPS only");
        let mut musketeer = pack.build("musketeer").expect("musketeer").clone();
        musketeer.primary = pack.find("crossbow").unwrap();
        assert!(
            !matches!(musketeer.validate(&pack), Err(BuildError::GunNeedsRanged)),
            "an FPS build takes a crossbow as its primary"
        );
        musketeer.primary = pack.find("sword").unwrap();
        assert_eq!(musketeer.validate(&pack), Err(BuildError::GunNeedsRanged));
    }

    #[test]
    fn presets_validate_and_spend_all_their_points() {
        let pack = test_content::pack(TickRate::COMBAT);
        pack.validate(TickRate::COMBAT).unwrap();
        for nb in &pack.builds {
            assert_eq!(
                nb.build.attributes.cost(),
                Attributes::FREE_POINTS,
                "{}",
                nb.name
            );
            let kit = Kit::from_build(&nb.build, &Worn::NONE, &pack);
            assert!(
                kit.primary.is_some() && kit.secondary.is_some(),
                "{}",
                nb.name
            );
        }
    }

    #[test]
    fn what_is_worn_plays_over_the_build_s_hands_and_guard() {
        let pack = test_content::pack(TickRate::COMBAT);
        let blade = pack.build("blade").unwrap().clone();
        let hammer = pack.find("hammer").unwrap();
        let wall = pack.find("shield_wall").unwrap();
        let bare = Sheet::new(blade.clone(), &pack, 0);
        let armed = Sheet::wearing(
            blade.clone(),
            Worn {
                primary: Some(hammer),
                guard: Some(wall),
                ..Worn::NONE
            },
            &pack,
            0,
        );
        // The hammer swings in place of the sword, the wall stands in place of the parry;
        // the rest of the kit is the build's, and the build itself is untouched.
        let key = |s: &Sheet, i: Option<u8>| s.kit.abilities[i.unwrap() as usize].name.clone();
        assert_eq!(key(&bare, bare.kit.primary), "Sword");
        assert_eq!(key(&armed, armed.kit.primary), "Hammer");
        assert_eq!(key(&bare, bare.kit.guard), "Parry");
        assert_eq!(key(&armed, armed.kit.guard), "Shield wall");
        assert_eq!(
            key(&armed, armed.kit.secondary),
            key(&bare, bare.kit.secondary)
        );
        assert_eq!(armed.build, blade);
        assert_eq!(blade.kit_slots(&Worn::NONE), blade.slots());
        // A guard brought to a build that has none is added, not dropped.
        let musketeer = pack.build("musketeer").unwrap().clone();
        assert!(musketeer.guard.is_none());
        let slots = musketeer.kit_slots(&Worn {
            guard: Some(wall),
            ..Worn::NONE
        });
        assert_eq!(slots.last(), Some(&(wall, Slot::Guard)));
    }

    #[test]
    fn a_shield_s_own_block_plays_in_place_of_the_wall_s() {
        use crate::vocab::{Block, Guard, Verb};
        let pack = test_content::pack(TickRate::COMBAT);
        let blade = pack.build("blade").unwrap().clone();
        let wall = pack.find("shield_wall").unwrap();
        let buckler = Block {
            arc_deg: 90.0,
            mitigation: 0.7,
            stamina_per_hit: 8,
            stops_projectiles: false,
            move_speed_scale: 0.8,
        };
        let block_of = |sheet: &Sheet| {
            let g = sheet.kit.guard.unwrap();
            sheet.kit.abilities[g as usize]
                .steps
                .iter()
                .find_map(|s| match &s.verb {
                    Verb::Guard(Guard::Block(b)) => Some(b.clone()),
                    _ => None,
                })
                .unwrap()
        };
        let plain = Sheet::wearing(
            blade.clone(),
            Worn {
                guard: Some(wall),
                ..Worn::NONE
            },
            &pack,
            0,
        );
        let with = Sheet::wearing(
            blade.clone(),
            Worn {
                guard: Some(wall),
                block: Some(buckler.clone()),
                ..Worn::NONE
            },
            &pack,
            0,
        );
        assert_ne!(block_of(&plain), buckler);
        assert_eq!(block_of(&with), buckler);
        // The pack itself is untouched: the next body gets the wall as content wrote it.
        assert_ne!(
            block_of(&Sheet::wearing(
                blade,
                Worn {
                    guard: Some(wall),
                    ..Worn::NONE
                },
                &pack,
                0
            )),
            buckler
        );
    }

    #[test]
    fn a_chest_piece_changes_no_stat_of_the_sheet() {
        // GEAR.md 12 (2026-10-17): an armour guards by its own numbers (`Gear::taken`),
        // and the body's speed, regen, ward and evasion are the frame's and the
        // attributes' whatever it wears. A body in nothing and one dressed read alike.
        let pack = test_content::pack(TickRate::COMBAT);
        let blade = pack.build("blade").unwrap().clone();
        let bare = Sheet::new(blade.clone(), &pack, 0);
        let dressed = Sheet::wearing(blade.clone(), Worn::NONE, &pack, 0);
        assert_eq!(bare.derived, dressed.derived);
        assert_eq!(
            bare.derived,
            Derived::compute(blade.attributes, blade.frame)
        );
    }

    #[test]
    fn an_old_build_is_repaired_into_one_the_pack_takes() {
        let pack = test_content::pack(TickRate::COMBAT);
        let base = pack.build("blade").unwrap().clone();
        assert_eq!(base.repaired(&pack), None);
        // Sixty-eight attribute points, as the v1 presets had: scaled to thirty, in shape.
        let mut b = base.clone();
        b.attributes = Attributes::new(20, 20, 20, 15, 18);
        let r = b.repaired(&pack).expect("repairable");
        assert_eq!(r.attributes.cost(), Attributes::FREE_POINTS);
        assert!(r.attributes.str_ >= r.attributes.int, "{:?}", r.attributes);
        assert_eq!(r.validate(&pack), Ok(()));
        assert_eq!((r.primary, &r.actives), (base.primary, &base.actives));
        // A kit the pack refuses: the preset with that primary, the attributes kept.
        let mut b = base.clone();
        b.secondary = pack.find("ice_shard").unwrap();
        // (On the Soldier's floors, BODIES.md 7.5: the repair lifts nothing.)
        b.attributes = Attributes::new(25, 10, 7, 3, 3);
        let r = b.repaired(&pack).expect("repairable");
        assert_eq!(r.attributes, b.attributes);
        assert_eq!(r.secondary, base.secondary);
        assert_eq!(r.validate(&pack), Ok(()));
    }

    #[test]
    fn validation_catches_every_rule() {
        let pack = test_content::pack(TickRate::COMBAT);
        let base = pack.build("blade").unwrap().clone();
        let mut b = base.clone();
        b.attributes.str_ = Attributes::MAX + 1;
        assert_eq!(b.validate(&pack), Err(BuildError::AttributeOutOfRange));
        let mut b = base.clone();
        b.attributes.str_ += 1;
        assert!(matches!(
            b.validate(&pack),
            Err(BuildError::AttributePoints { .. })
        ));
        // No aspect is neutral (MATRIX.md 5): a blade without one is fine, and slots
        // nothing elemental.
        let mut b = base.clone();
        b.aspects = Aspects::NONE;
        assert_eq!(b.validate(&pack), Ok(()));
        b.primary = pack.find("ice_shard").unwrap();
        // (the ice shard is Water, which the blade had a moment ago)
        assert!(matches!(
            b.validate(&pack),
            Err(BuildError::MissingAspect { .. })
        ));
        let mut b = base.clone();
        b.primary = 999;
        assert_eq!(b.validate(&pack), Err(BuildError::UnknownAbility(999)));
        let mut b = base.clone();
        b.primary = b.secondary;
        assert!(matches!(
            b.validate(&pack),
            Err(BuildError::WrongSlot { .. })
        ));
        let mut b = base.clone();
        b.actives.push(b.actives[0]);
        assert!(matches!(
            b.validate(&pack),
            Err(BuildError::DuplicateAbility(_))
        ));
        // Fewer points than the free ones is a build; and since nothing is priced
        // (MATRIX.md 20) a second aspect under four plain actives is one too.
        let mut b = base.clone();
        b.attributes.str_ -= 1;
        assert_eq!(b.validate(&pack), Ok(()));
        let mut b = base.clone();
        b.aspects = Aspects::two(Element::Water, Element::Fire);
        // (Three bought beside the body skill, BODIES.md 7.5: the blade is a Soldier.)
        let skill = b.body_skill(&pack);
        b.actives = (0..pack.abilities.len() as u16)
            .filter(|&i| {
                pack.abilities[i as usize].slot == Slot::Active
                    && pack.abilities[i as usize].aspect.is_none()
                    && !pack.abilities[i as usize].creature
                    && skill != Some(i)
            })
            .take(MAX_ACTIVES - 1)
            .collect();
        assert_eq!(b.validate(&pack), Ok(()), "{b:?}");
        // Fire content needs the Fire aspect (the firebolt is a primary; the blade is Water).
        let mut b = base.clone();
        b.primary = pack.find("firebolt").unwrap();
        assert!(matches!(
            b.validate(&pack),
            Err(BuildError::MissingAspect { .. })
        ));
    }

    /// START.md 5, "Toma's questions, the contract": the fixture has brother Toma's six, one
    /// for each cell, each lighting its own letter and carried once among the trials as an
    /// act of its map (no encounter, nothing asked), which is the trial the hub writes.
    #[test]
    fn the_fixture_has_toma_s_six_questions_carried_as_acts() {
        use crate::trial::Cell;
        let pack = test_content::pack(TickRate::COMBAT);
        pack.validate(TickRate::COMBAT)
            .expect("the fixture is valid");
        let keys: Vec<&str> = pack.quests.iter().map(|q| q.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "toma_attack",
                "toma_guard",
                "toma_body",
                "toma_second",
                "toma_weapon",
                "toma_signature",
                "count_brethren",
                "herbs",
                "ringed_stone"
            ]
        );
        let mut cells: Vec<Cell> = pack.quests.iter().filter_map(|q| q.cell()).collect();
        cells.sort_by_key(|c| Cell::ALL.iter().position(|o| o == c));
        assert_eq!(cells, Cell::ALL);
        let letters: Vec<Option<u8>> = pack.quests.iter().map(|q| q.letter).collect();
        assert_eq!(
            letters,
            [
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                None,
                None,
                None
            ]
        );
        // The first three against a Sparring Master, the others against whoever it tells on.
        let against: Vec<&str> = pack
            .quests
            .iter()
            .map(|q| match &q.deed {
                crate::trial::Deed::Cell { against, .. } => against.as_str(),
                crate::trial::Deed::Speak { .. }
                | crate::trial::Deed::Carry { .. }
                | crate::trial::Deed::Take { .. } => "",
            })
            .collect();
        assert_eq!(against, ["yard", "yard", "yard", "", "", "", "", "", ""]);
        for q in &pack.quests {
            let carried: Vec<_> = pack.trials.iter().filter(|t| t.key == q.key).collect();
            assert_eq!(carried.len(), 1, "{}", q.key);
            let act = carried[0];
            assert!(act.encounter.is_empty() && act.creature.is_empty() && act.rounds.is_empty());
            assert_eq!(act.map, q.map, "{}", q.key);
            // A question is never a stage: it completes none and pays nothing.
            assert!(pack.stage_of(&q.key).is_none(), "{}", q.key);
        }
    }

    /// A question that names what the pack does not have, or that is not what it says, is
    /// refused with a sentence that names the row and the fault.
    #[test]
    fn a_bad_question_is_refused_with_its_row_and_its_fault() {
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let at = |key: &str| pack.quests.iter().position(|q| q.key == key).unwrap();
        // The change, made to a copy of the fixture whose acts are carried again after it.
        let refused = |change: &dyn Fn(&mut ContentPack)| -> ContentError {
            let mut p = pack.clone();
            // (Every quest's acts, its parts' too.)
            let acts: Vec<String> = (p.trials.iter())
                .filter(|t| p.is_quest_act(&t.key))
                .map(|t| t.key.clone())
                .collect();
            p.trials.retain(|t| !acts.contains(&t.key));
            change(&mut p);
            p.carry_quests();
            p.validate(rate).expect_err("refused")
        };
        let says = |found: ContentError, row: &str, fault: &str| {
            assert_eq!(found.key, format!("quest {row}"), "{found}");
            assert!(found.reason.contains(fault), "{row}: {:?}", found.reason);
        };
        let attack = at("toma_attack");
        says(
            refused(&|p| p.quests[attack].giver = "abbot".into()),
            "toma_attack",
            "the role of no person",
        );
        // A creature with the role who is no person (no `npc`) asks nothing either.
        says(
            refused(&|p| {
                let toma = p.creatures.iter().position(|c| c.key == "toma").unwrap();
                p.creatures[toma].npc = false;
            }),
            "toma_attack",
            "the role of no person",
        );
        let second = at("toma_second");
        says(
            refused(&|p| p.quests[second].after = "the_yard".into()),
            "toma_second",
            "which is no trial",
        );
        // Whom it is done against: a trial of the pack, of a creature, on the question's map.
        let against = |p: &mut ContentPack, i: usize, to: &str| {
            if let crate::trial::Deed::Cell { against, .. } = &mut p.quests[i].deed {
                *against = to.into();
            }
        };
        says(
            refused(&|p| against(p, attack, "no_such")),
            "toma_attack",
            "done against \"no_such\", which is no trial",
        );
        says(
            refused(&|p| against(p, attack, "gate")),
            "toma_attack",
            "done against \"gate\", a trial of no creature",
        );
        says(
            refused(&|p| p.quests[attack].map = "dungeon".into()),
            "toma_attack",
            "of the map \"town\", and it names the map \"dungeon\"",
        );
        // The Weapon skill's question is done against whoever it tells on, in the Dungeon.
        let weapon = at("toma_weapon");
        let open = crate::trial::Deed::Cell {
            cell: crate::trial::Cell::Spell,
            against: String::new(),
        };
        assert_eq!(pack.quests[weapon].deed, open);
        says(
            refused(&|p| p.quests[second].map = String::new()),
            "toma_second",
            "names the map",
        );
        says(
            refused(&|p| p.quests[second].map = "twon".into()),
            "toma_second",
            "its map \"twon\" is no map the pack's trials name",
        );
        let on_attack = crate::trial::Deed::Cell {
            cell: crate::trial::Cell::Attack,
            against: String::new(),
        };
        says(
            refused(&|p| p.quests[second].deed = on_attack.clone()),
            "toma_second",
            "it asks of the cell attack, as toma_attack does",
        );
        says(
            refused(&|p| p.quests[second].letter = Some(0)),
            "toma_second",
            "1 to 6, not 0",
        );
        says(
            refused(&|p| p.quests[second].letter = Some(7)),
            "toma_second",
            "1 to 6, not 7",
        );
        says(
            refused(&|p| p.quests[second].letter = Some(1)),
            "toma_second",
            "its letter 1 is toma_attack's too",
        );
        says(
            refused(&|p| p.quests[second].key = "toma_attack".into()),
            "toma_attack",
            "another question's too",
        );
        says(
            refused(&|p| p.quests[second].key = "Toma_second".into()),
            "Toma_second",
            "lower-case letters",
        );
        // A key that is a trial's of trials.toml: two trials carry it.
        says(
            refused(&|p| p.quests[second].key = "hall".into()),
            "hall",
            "unique among quests and trials",
        );
        // A question whose act was never carried has no trial to be written under.
        let mut bare = pack.clone();
        bare.trials.retain(|t| t.key != "toma_weapon");
        says(
            bare.validate(rate).expect_err("refused"),
            "toma_weapon",
            "not carried as a trial",
        );
        // An act that asks for something is no question's act.
        let mut asks = pack.clone();
        let act = asks
            .trials
            .iter()
            .position(|t| t.key == "toma_weapon")
            .unwrap();
        asks.trials[act].encounter = "gate".into();
        says(
            asks.validate(rate).expect_err("refused"),
            "toma_weapon",
            "unique among quests and trials",
        );
        // Where the pack has a journey, what opens a question is a stage's trial: its name
        // says what the question waits for.
        let with_stage = |p: &mut ContentPack| {
            p.stages = vec![StageDef {
                key: "yard".into(),
                name: "The Yard".into(),
                task: "Beat the master.".into(),
                zone: "town".into(),
                trial: "yard".into(),
                ..StageDef::default()
            }];
        };
        says(
            refused(&|p| {
                with_stage(p);
                p.quests.retain(|q| q.after.is_empty() || q.after == "yard");
                let second = p
                    .quests
                    .iter()
                    .position(|q| q.key == "toma_second")
                    .unwrap();
                p.quests[second].after = "warden_leader".into();
            }),
            "toma_second",
            "completes no stage of the journey",
        );
        let mut ok = pack.clone();
        with_stage(&mut ok);
        ok.quests
            .retain(|q| q.after.is_empty() || q.after == "yard");
        ok.validate(rate).expect("a question after a stage's trial");
        // The act's own name is the words' to give.
        let mut named = pack.clone();
        let act = named
            .trials
            .iter()
            .position(|t| t.key == "toma_body")
            .unwrap();
        named.trials[act].name = "Vidi".into();
        named
            .validate(rate)
            .expect("a named act is still its question's");
    }

    /// TB-306: the table's rules are a giver's. A second giver (the prior) may ask of a cell
    /// brother Toma asks of too, and a quest may light no letter; one giver still asks one
    /// question a cell, and a letter, where given, is lit by one quest of the whole table.
    #[test]
    fn a_second_giver_asks_by_his_own_rules() {
        use crate::trial::{Cell, Deed, QuestDef};
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let with = |extra: &[QuestDef]| {
            let mut p = pack.clone();
            p.quests.extend_from_slice(extra);
            p.trials.extend(extra.iter().map(QuestDef::act));
            p.validate(rate)
        };
        let prior = |key: &str, cell: Cell, letter: Option<u8>| QuestDef {
            key: key.into(),
            giver: "prior".into(),
            deed: Deed::Cell {
                cell,
                against: "yard".into(),
            },
            after: String::new(),
            map: "town".into(),
            letter,
        };
        let attack = prior("prior_attack", Cell::Attack, None);
        with(std::slice::from_ref(&attack)).expect("the prior asks of Toma's cell, with no letter");
        let twice = with(&[attack.clone(), prior("prior_again", Cell::Attack, None)]);
        let found = twice.expect_err("one giver, one question a cell");
        assert_eq!(found.key, "quest prior_again");
        assert!(found.reason.contains("as prior_attack does"), "{found}");
        let lit = with(&[prior("prior_lit", Cell::Guard, Some(2))]);
        let found = lit.expect_err("a letter is lit by one quest of the table");
        assert!(
            found.reason.contains("its letter 2 is toma_guard's too"),
            "{found}"
        );
        // A giver who is no person of the pack asks nothing, his letter or none.
        let stranger = QuestDef {
            giver: "abbot".into(),
            ..attack
        };
        let found = with(&[stranger]).expect_err("no such person");
        assert!(found.reason.contains("the role of no person"), "{found}");
    }

    /// TB-307: a quest of speaking names persons of the pack, each once and never its own
    /// giver; each is a part carried as an act of its own (`<key>_<role>`), whose key collides
    /// with nothing.
    #[test]
    fn a_quest_of_speaking_names_persons_and_carries_its_parts() {
        use crate::trial::{Deed, QuestDef};
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let greet = |key: &str, to: &[&str]| QuestDef {
            key: key.into(),
            giver: "prior".into(),
            deed: Deed::Speak {
                to: to.iter().map(|r| r.to_string()).collect(),
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        let with = |extra: &[QuestDef]| {
            let mut p = pack.clone();
            p.quests.extend_from_slice(extra);
            p.trials.extend(extra.iter().flat_map(QuestDef::acts));
            p.validate(rate)
        };
        let ok = greet("greet", &["porter", "ciril"]);
        with(std::slice::from_ref(&ok)).expect("two persons of the pack");
        let keys: Vec<String> = ok.acts().into_iter().map(|t| t.key).collect();
        assert_eq!(keys, ["greet", "greet_porter", "greet_ciril"]);
        assert!(ok.part_done("ciril", &["greet_ciril".into()]));
        assert!(!ok.part_done("ciril", &["greet_porter".into(), "greet".into()]));
        let mut carried = pack.clone();
        carried.quests.push(ok.clone());
        carried.carry_quests();
        assert!(carried.is_quest_act("greet_porter") && carried.is_quest_act("greet"));
        assert!(!carried.is_quest_act("yard"));
        let fault = |extra: &[QuestDef]| with(extra).expect_err("refused").reason;
        for (to, says) in [
            (&["porter", "abbot"][..], "\"abbot\", the role of no person"),
            (&["porter", "porter"][..], "twice, or to its own giver"),
            (&["prior"][..], "twice, or to its own giver"),
            (&[][..], "to nobody"),
        ] {
            let found = fault(&[greet("greet", to)]);
            assert!(found.contains(says), "{to:?}: {found}");
        }
        // A part's key that is another quest's: refused.
        let clash = QuestDef {
            key: "greet_porter".into(),
            ..greet("other", &["ciril"])
        };
        let found = fault(&[ok.clone(), clash]);
        assert!(found.contains("unique among quests and trials"), "{found}");
        // A part whose act was not carried: refused.
        let mut bare = pack.clone();
        bare.quests.push(ok.clone());
        bare.trials.push(ok.act());
        let found = bare.validate(rate).expect_err("refused").reason;
        assert!(found.contains("greet_porter is not carried"), "{found}");
    }

    /// TB-308: a quest of carrying names its receiver, a person of the pack and not its giver;
    /// its one part, the thing taken, is carried as the act `<key>_taken`.
    #[test]
    fn a_quest_of_carrying_names_its_receiver_and_carries_the_thing_taken() {
        use crate::trial::{Deed, QuestDef};
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let bring = |to: &str| QuestDef {
            key: "bring".into(),
            giver: "prior".into(),
            deed: Deed::Carry { to: to.into() },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        let with = |q: QuestDef| {
            let mut p = pack.clone();
            p.trials.extend(q.acts());
            p.quests.push(q);
            p.validate(rate)
        };
        let ok = bring("porter");
        let keys: Vec<String> = ok.acts().into_iter().map(|t| t.key).collect();
        assert_eq!(keys, ["bring", "bring_taken"]);
        assert_eq!((ok.back_to(), ok.parts()), ("porter", vec!["taken"]));
        with(ok).expect("to the porter");
        let found = with(bring("abbot")).expect_err("no such person").reason;
        assert!(
            found.contains("\"abbot\", the role of no person"),
            "{found}"
        );
        let found = with(bring("prior")).expect_err("to its own giver").reason;
        assert!(found.contains("its own giver"), "{found}");
    }

    /// TB-309: a quest of taking names a place of the land by its key; its one part, the thing
    /// taken, is carried as the act `<key>_taken`, and it goes back to its giver.
    #[test]
    fn a_quest_of_taking_names_a_place_and_goes_back_to_its_giver() {
        use crate::trial::{Deed, QuestDef};
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let stone = |place: &str| QuestDef {
            key: "stone".into(),
            giver: "prior".into(),
            deed: Deed::Take {
                place: place.into(),
            },
            after: "yard".into(),
            map: "town".into(),
            letter: None,
        };
        let with = |q: QuestDef| {
            let mut p = pack.clone();
            p.trials.extend(q.acts());
            p.quests.push(q);
            p.validate(rate)
        };
        let ok = stone("ringed_stone");
        let keys: Vec<String> = ok.acts().into_iter().map(|t| t.key).collect();
        assert_eq!(keys, ["stone", "stone_taken"]);
        assert_eq!((ok.back_to(), ok.parts()), ("prior", vec!["taken"]));
        with(ok).expect("a place of the land");
        for bad in ["", "Ringed Stone"] {
            let found = with(stone(bad)).expect_err("no key").reason;
            assert!(found.contains("no key of the land's"), "{found}");
        }
    }
}
