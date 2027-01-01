//! Hub protocol (HUB.md 3): `bitcode` messages, one request per bidirectional stream, framed
//! like PROTOCOL.md 8.

use std::net::SocketAddr;

use bitcode::{Decode, Encode};
use gm_core::build::Build;
use gm_core::matrix::Gear;
pub use gm_net::control::{BodyChoice, BuildChoice, Journey, RiteCard, RiteForm, RiteOther};

pub type AccountId = i64;
pub type CharacterId = i64;
pub type ZoneId = String;
/// SHA-256 of an ingested model file (MODELS.md 5).
pub type ModelId = [u8; 32];

/// Sixteen random bytes; lives in hub memory for 24 h or until `Logout`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Encode, Decode)]
pub struct SessionId(pub [u8; 16]);

/// What outlives a zone (HUB.md 3.2).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct CharacterState {
    pub build: Build,
    /// Where the position belongs; `None` = spawn at the next zone.
    pub zone: Option<ZoneId>,
    pub position: [f32; 3],
    pub yaw: f32,
    pub viewport: u8,
    pub play_seconds: u32,
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct CharacterSummary {
    pub id: CharacterId,
    pub name: String,
    pub build: Build,
    pub location: LocationSummary,
    /// The zone its saved position belongs to: where `Enter` with no zone named takes it
    /// (CLIENT.md 7). `None` for a character that has never been in one.
    pub last_zone: Option<ZoneId>,
    pub play_seconds: u32,
    /// The model the character wears (MODELS.md 6), whatever its status.
    pub model: Option<ModelId>,
    /// The keys of the templates worn in its places (ITEMS.md 2, `PLACE_NAMES`; empty
    /// for nothing), so the selector draws the character as the zone does (CLIENT.md
    /// 4.2). Since `PLAYER_VERSION` 9; twelve since 11; six since 12.
    pub worn: [String; PLACES],
    /// Where it stands on its journey (START.md 5): the trials it passed, and whether
    /// the rite has bound its build. `PLAYER_VERSION` 17.
    pub journey: Journey,
}

/// What a zone is told about a character's avatar: the id clients fetch by and the frame the
/// model was ingested for (MODELS.md 6.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub struct ModelRef {
    pub id: ModelId,
    pub frame: u8,
}

/// A hired avatar as the hirer's zone is told about it (COMPANIONS.md 3.3): a copy of the
/// listed character, driven by a mind until the hire ends.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct HiredAvatar {
    pub hire: i64,
    pub character: CharacterId,
    pub name: String,
    /// What it is, in the hub's words: its build's name, frame and armour
    /// (`ironclad: colossus in plate`), and the role a mind plays it in (`tank`).
    pub what: String,
    pub role: String,
    pub build: Build,
    pub model: Option<ModelRef>,
    /// Unix seconds.
    pub expires_at: u64,
}

/// A character listed for hire, as the tavern shows it.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct TavernEntry {
    pub character: CharacterId,
    pub name: String,
    pub price: i64,
    /// Hires in the last 12 h (three or more sort last).
    pub hires: i64,
    /// What it brings, in the hub's words (as `HiredAvatar::what` and `role`), and as a
    /// build.
    pub what: String,
    pub role: String,
    pub build: Build,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum ModelStatus {
    Pending,
    Active,
    Rejected,
    Takedown,
}

impl ModelStatus {
    pub const fn name(self) -> &'static str {
        match self {
            ModelStatus::Pending => "pending",
            ModelStatus::Active => "active",
            ModelStatus::Rejected => "rejected",
            ModelStatus::Takedown => "takedown",
        }
    }

    pub fn from_name(s: &str) -> Option<ModelStatus> {
        [
            ModelStatus::Pending,
            ModelStatus::Active,
            ModelStatus::Rejected,
            ModelStatus::Takedown,
        ]
        .into_iter()
        .find(|m| m.name() == s)
    }
}

/// Why a model was refused or removed (MODELS.md 10). Every code but `Other` is a strike.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum ReasonCode {
    None,
    Copyright,
    Likeness,
    Sexual,
    Hateful,
    Other,
}

impl ReasonCode {
    pub const fn name(self) -> &'static str {
        match self {
            ReasonCode::None => "",
            ReasonCode::Copyright => "copyright",
            ReasonCode::Likeness => "likeness",
            ReasonCode::Sexual => "sexual",
            ReasonCode::Hateful => "hateful",
            ReasonCode::Other => "other",
        }
    }

    pub fn from_name(s: &str) -> Option<ReasonCode> {
        [
            ReasonCode::None,
            ReasonCode::Copyright,
            ReasonCode::Likeness,
            ReasonCode::Sexual,
            ReasonCode::Hateful,
            ReasonCode::Other,
        ]
        .into_iter()
        .find(|c| c.name() == s)
    }

    pub const fn is_strike(self) -> bool {
        !matches!(self, ReasonCode::None | ReasonCode::Other)
    }
}

/// A model as its holder (or a moderator) sees it.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ModelSummary {
    pub id: ModelId,
    pub frame: u8,
    pub status: ModelStatus,
    pub bytes: u32,
    pub triangles: u32,
    pub texture: [u16; 2],
    /// The statement of reasons for a rejection or a takedown.
    pub code: ReasonCode,
    pub reason: String,
}

/// One entry of the moderation queue.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ModEntry {
    pub model: ModelSummary,
    pub uploader: String,
    pub holders: u32,
    pub waiting_secs: u64,
}

/// What a moderator may ask (MODELS.md 10).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum ModOp {
    /// Pending models, oldest first.
    Queue {
        limit: u32,
    },
    /// The preview image of a model (answered with a blob).
    Preview {
        model: ModelId,
    },
    /// `pending → active | rejected`.
    Decide {
        model: ModelId,
        approve: bool,
        code: ReasonCode,
        reason: String,
    },
    /// `active → takedown`; `reference` names the notice.
    Takedown {
        model: ModelId,
        code: ReasonCode,
        reason: String,
        reference: String,
    },
    /// `takedown → active` (a counter-notice).
    Reinstate {
        model: ModelId,
        reason: String,
    },
    SetUpload {
        email: String,
        allow: bool,
    },
    SetTrust {
        email: String,
        tier: u8,
    },
    ClearStrikes {
        email: String,
    },
    // Conduct (ANTICHEAT.md 7). Every one of these is a row in `mod_log`.
    /// Who stands out by aim over the last `weeks`, most suspicious first.
    AimReport {
        weeks: u8,
        min_shots: u32,
    },
    /// Replays, newest first: of one account, or the reported or flagged ones.
    Replays {
        email: Option<String>,
        reported: bool,
        flagged: bool,
        limit: u32,
    },
    /// The bytes of a replay (answered with a blob).
    ReplayGet {
        id: i64,
    },
    Reports {
        open_only: bool,
    },
    /// `open → upheld | not_proven | abusive`.
    ReportVerdict {
        id: i64,
        verdict: Verdict,
        note: String,
    },
    /// Ban the account for `days`; `cheat` writes `cheat_confirmed` to its reputation.
    Ban {
        email: String,
        days: u32,
        reason: String,
        cheat: bool,
    },
    Unban {
        email: String,
        note: String,
    },
    /// The account's reputation ledger, its tier, its flags and its ban.
    Reputation {
        email: String,
    },
    /// A reputation row by hand.
    Adjust {
        email: String,
        delta: i32,
        note: String,
    },
}

/// A moderator's word on a report (ANTICHEAT.md 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum Verdict {
    /// The report was right.
    Upheld,
    /// Nothing to see either way: no consequence for anybody.
    NotProven,
    /// The report was made to harm.
    Abusive,
}

pub use gm_net::control::ReportReason;
pub use gm_replay::aim::AimStats;

/// What a zone tells the hub about a replay it wrote (ANTICHEAT.md 3.3).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ReplaySummary {
    pub started_unix: u64,
    pub seconds: f32,
    /// Written for a report rather than as a fight.
    pub reported: bool,
    /// The reports this file was written for.
    pub reports: Vec<i64>,
    pub kills: u32,
    /// Damage between clients' parties.
    pub damage: u64,
    /// Every character in it and its aim numbers over the file.
    pub participants: Vec<(CharacterId, AimStats)>,
}

/// One account of the aim report (ANTICHEAT.md 4.4).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct AimRow {
    pub account: AccountId,
    pub email: String,
    pub stats: AimStats,
    /// Rules broken: `lock`, `flick`, `laser`, `reaction`, `outlier`.
    pub rules: Vec<String>,
    /// Robust z-scores against the accounts of the report: hit rate on hard shots, lock
    /// rate, flick rate.
    pub z_hard_hits: f32,
    pub z_lock: f32,
    pub z_flick: f32,
    /// The account's most recent replays.
    pub replays: Vec<i64>,
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ReplayRow {
    pub id: i64,
    pub zone: String,
    pub started_unix: u64,
    pub seconds: f32,
    pub reported: bool,
    pub kills: u32,
    pub damage: u64,
    pub bytes: u32,
    /// `(character name, rules its numbers in this file break)`.
    pub participants: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ReportRow {
    pub id: i64,
    pub reporter: String,
    pub target: String,
    pub zone: String,
    pub reason: String,
    pub state: String,
    pub replay: Option<i64>,
    pub created_unix: u64,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ReputationRow {
    pub kind: String,
    pub delta: i32,
    pub reference: String,
    pub note: String,
    pub at_unix: u64,
}

/// An account as a moderator sees it.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct Standing {
    pub reputation: i32,
    pub trust_tier: i16,
    /// `(until, reason)` of the ban in force.
    pub ban: Option<(u64, String)>,
    /// `(rule, week, detail)` of the open flags.
    pub flags: Vec<(String, String, String)>,
    pub ledger: Vec<ReputationRow>,
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum LocationSummary {
    Offline,
    Zone(ZoneId),
    Transit { from: ZoneId, to: ZoneId },
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ZoneSummary {
    pub id: ZoneId,
    pub map: String,
    pub players: u32,
    /// How many clients it takes; whether a browser can reach it; what it asks of a
    /// character (a trust tier, one of these trials).
    pub max_players: u32,
    pub web: bool,
    pub min_trust: i16,
    pub requires: Vec<String>,
    pub addr: SocketAddr,
    /// FNV-1a 64 of the zone's certificate DER.
    pub cert_hash: u64,
    pub up_secs: u64,
}

/// Entry to a zone (HUB.md 3.1).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct TokenPayload {
    pub account: AccountId,
    pub character: CharacterId,
    pub zone: ZoneId,
    /// Unix seconds.
    pub issued_at: u64,
    pub expires_at: u64,
    pub nonce: [u8; 16],
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct SessionToken {
    pub payload: TokenPayload,
    /// ed25519 over the bitcode-encoded payload.
    pub signature: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct ZoneTicket {
    pub zone: ZoneId,
    pub addr: SocketAddr,
    pub cert_der: Vec<u8>,
    pub token: SessionToken,
    /// Where a browser reaches the zone (WEB.md 2.3); `None`: the zone has no web listener.
    pub web: Option<WebAddr>,
}

pub use gm_net::control::WebAddr;

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum HubRequest {
    // anyone
    Register {
        email: String,
        password: String,
    },
    Login {
        email: String,
        password: String,
    },
    // accounts
    Characters {
        session: SessionId,
    },
    CreateCharacter {
        session: SessionId,
        name: String,
        /// A preset of the hub's content, or a full build (validated either way).
        build: BuildChoice,
    },
    ListZones {
        session: SessionId,
    },
    /// The content pack a zone would send (abilities and preset builds): what a client
    /// shows when a character is made, before any zone is entered (CLIENT.md 4.3).
    Content {
        session: SessionId,
    },
    /// The trials a character of the session's account has passed (COMPANIONS.md 11).
    Trials {
        session: SessionId,
        character: CharacterId,
    },
    /// A ticket for `zone`; an empty name asks for the zone the character was last in
    /// if it is up, else the hub's start zone (CLIENT.md 7).
    Enter {
        session: SessionId,
        character: CharacterId,
        zone: ZoneId,
    },
    Logout {
        session: SessionId,
    },
    // zones (the secret authenticates the connection once; later requests ride on it)
    ZoneHello {
        secret: String,
        zone: ZoneId,
        map: String,
        map_hash: u64,
        addr: SocketAddr,
        cert_der: Vec<u8>,
        /// The zone's WebTransport listener, if it has one (WEB.md 2.3).
        web: Option<WebAddr>,
        /// The least trust tier the zone admits (ANTICHEAT.md 6); 0 = everybody.
        min_trust: i16,
        /// Trials that open this zone: a character must have passed one of them to be let
        /// in (COMPANIONS.md 11); empty = open to all.
        requires: Vec<String>,
        /// How many clients the zone takes: the hub sends nobody to a full one.
        max_players: u32,
    },
    Heartbeat {
        players: u32,
        tick_mean_us: f32,
        /// A raid is over in this zone and everybody is taken out of it in so many
        /// milliseconds (START.md 5, "Doors"): nobody is sent there meanwhile
        /// (`HubError::Closing`). Said at once when it changes. v37.
        closing: Option<u32>,
    },
    Claim {
        token: SessionToken,
    },
    Save {
        character: CharacterId,
        state: CharacterState,
        leaving: bool,
    },
    Handoff {
        character: CharacterId,
        state: CharacterState,
        to_zone: ZoneId,
        /// The traveller's client is a browser: a zone without a web listener is not
        /// somewhere it can follow its character to.
        web: bool,
    },
    /// A character passed a trial in this zone (COMPANIONS.md 11): one that plays in it,
    /// or that was in it last (it left, or travelled on, in the moment of the pass).
    /// Answered `Passed`; the same report again is answered `first: false`, with what the
    /// first pass paid and how long ago it was, and pays nothing, so a zone repeats it
    /// until it is answered. v28.
    Trial {
        character: CharacterId,
        trial: String,
        secs: u32,
    },
    // a session, about one of its characters (ECONOMY.md)
    Econ {
        session: SessionId,
        character: CharacterId,
        op: EconOp,
    },
    // a registered zone connection (ECONOMY.md 8, 9)
    ZoneEcon(ZoneEconOp),
    // a registered zone connection, about the parties of its characters (PARTY.md 3.2)
    ZoneParty(ZonePartyOp),
    // models (MODELS.md 6.2). `ModelUpload` is followed on the same stream by `len` raw bytes.
    ModelUpload {
        session: SessionId,
        /// Archetype frame index the model is for.
        frame: u8,
        /// The upload terms the account certifies (MODELS.md 10).
        tos_version: u16,
        len: u32,
    },
    ModelList {
        session: SessionId,
    },
    /// Give up holding a model; the account's characters stop wearing it.
    ModelDrop {
        session: SessionId,
        model: ModelId,
    },
    /// What an offline character wears.
    SetModel {
        session: SessionId,
        character: CharacterId,
        model: Option<ModelId>,
    },
    /// Answered with `Blob { len }` followed by `len` raw bytes: the model's BC1 file, or,
    /// for `format` `TEX_ETC2_SRGB` (MODELS.md 5.2), its ETC2 variant when the hub has one
    /// and the BC1 file when it has not (the client takes either: `gm_model::stands_for`).
    ModelGet {
        session: SessionId,
        model: ModelId,
        /// A `gm_model::format::TextureFormat` byte; anything else is the BC1 file.
        format: u8,
    },
    Mod {
        session: SessionId,
        op: ModOp,
    },
    // zones: conduct (ANTICHEAT.md 8)
    /// A client's aim numbers since the last report: added to its account's week. `nonce`
    /// makes a repeated report count once.
    ZoneAim {
        nonce: u64,
        character: CharacterId,
        stats: AimStats,
    },
    /// A replay: the summary, then `len` raw bytes on the stream. Answered `ReplayStored`.
    ZoneReplay {
        summary: ReplaySummary,
        len: u32,
    },
    /// A client's report of another body. Answered `ReportOpened` when it is within the
    /// reporter's limits; the zone then records and uploads the replay that belongs to it.
    ZoneReport {
        reporter: CharacterId,
        target: CharacterId,
        reason: ReportReason,
    },
    /// This zone has no body for a character it claimed (it is full after all, the build
    /// is not valid here, the client went away): the character is offline again, as it
    /// came, and nothing else about it is written (HUB.md 3.8).
    Release {
        character: CharacterId,
    },
    /// A character playing in this zone changes its build (MATRIX.md 25, START.md 3.1):
    /// its points, its elements, its mode; never its body. The zone vouches that it
    /// stands alive and out of a fight; the hub validates the build, keeps the body, and
    /// refuses a character the rite has bound (`HubError::Bound`). Answered `Build` since
    /// v27 (`Gear` before): the build as saved, its number, the reading after the change.
    /// With the build its hands change when the style's class does (MATRIX.md 25.2);
    /// `HubError::Full`: the new style's first weapon has no room in the bag, and nothing
    /// was changed. v25. (The players' `SetBuild` of an offline character
    /// went with `HUB_VERSION` 22. A zone's `Save` and `Handoff` still carry a build in
    /// their state, and the hub no longer takes it: this is the only way a build changes
    /// while a character plays.)
    SetBuild {
        character: CharacterId,
        build: Build,
    },
    /// The build of a character playing in this zone, as the hub holds it now, with its
    /// number and a reading (MATRIX.md 25.2): asked by a zone that a reading told of a
    /// newer build than its body wears. Answered `Build`. v27.
    Build {
        character: CharacterId,
    },
    /// Whether a new character could be called `name` (CLIENT.md 7): asked by the
    /// creation screen before `CreateCharacter`, by the same rules. Answered `Name`. A
    /// few a second per account and no more (`Busy`), so that it lists nobody's names.
    /// v25.
    NameFree {
        session: SessionId,
        name: String,
    },
    /// Whoever plays this character of the session's account now, in another window or on
    /// another device, is sent away: its zone is told to drop it (`HubNotice::Kick`), saves
    /// it and lets it go, as at a `Logout`; an `Enter` is let in as soon as it has (`Busy`
    /// until then). Answered `Ok`, also when nobody played it. v36.
    PlayHere {
        session: SessionId,
        character: CharacterId,
    },
    /// The zone stands behind a door (HUB.md 3.5, 2026-12-27; the Dungeon and the Arena on
    /// the land's journey stack): from now on, for as long as its connection lives, `Enter`
    /// gives it by name only to a character whose saved place is in it. Said once, after
    /// `ZoneHello`; answered `Ok`. v39.
    ZoneBehindADoor,
}

/// The answer to `NameFree`: the name may be taken by a new character, another character
/// has it (or one that looks like it at a glance), or it is no name, and why.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum NameAnswer {
    Free,
    Taken,
    Invalid(crate::names::NameFault),
}

pub type ItemId = i64;

/// What may be asked of the economy for a character (ECONOMY.md). Every op is one
/// transaction. A session is taken those a player has (`is_a_players`) and no other.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum EconOp {
    Inventory,
    /// The item bar (LOOK.md 3.2, ITEMS.md 4): the template on each of the four cells, as
    /// the character arranged it, or the default. v12.
    Bar,
    /// Arrange it: four cells, a stack template or nothing each; the character's zone is
    /// told with its gear. v12.
    SetBar {
        cells: Vec<Option<String>>,
    },
    Storage,
    StorageDeposit {
        item: ItemId,
    },
    StorageWithdraw {
        item: ItemId,
    },
    Craft {
        template: String,
        components: Vec<ItemId>,
    },
    Decompose {
        item: ItemId,
    },
    TradeOfferItem {
        trade: i64,
        item: ItemId,
    },
    TradeRetractItem {
        trade: i64,
        item: ItemId,
    },
    TradeSetCoin {
        trade: i64,
        coin: i64,
    },
    /// `version` is the offer version the client is showing.
    TradeAccept {
        trade: i64,
        version: i32,
    },
    TradeCancel {
        trade: i64,
    },
    /// The offers as the hub holds them, with the version an accept must name.
    TradeView {
        trade: i64,
    },
    /// Into the caller's own open stall, which stands in the zone the character plays in.
    StallList {
        item: ItemId,
        price: i64,
    },
    /// Out of it again, back into the inventory.
    StallUnlist {
        listing: i64,
    },
    StallClose,
    BuyOrderPost {
        material: String,
        price: i64,
        quantity: i32,
    },
    BuyOrderFill {
        order: i64,
        item: ItemId,
    },
    BuyOrderCancel {
        order: i64,
    },
    ContractPost {
        instance: String,
        price: i64,
        collateral: i64,
    },
    ContractCancel {
        contract: i64,
    },
    /// By the party leader; `sellers` includes the leader.
    ContractAccept {
        contract: i64,
        sellers: Vec<CharacterId>,
    },
    ChestDeposit {
        chest: i64,
        item: ItemId,
    },
    ChestWithdraw {
        chest: i64,
        item: ItemId,
    },
    HireList {
        price: i64,
    },
    /// `price`: the price the hirer was shown; the hub refuses when it is another now.
    Hire {
        avatar: CharacterId,
        price: i64,
    },
    /// Take the character off the tavern's list.
    HireUnlist,
    /// The price the character is listed at; answered `Id` (0: it is not listed).
    HireListed,
    Tavern,
    /// The character's active hires (COMPANIONS.md 3.3).
    Squad,
    /// End one of them early; nothing is refunded.
    Dismiss {
        hire: i64,
    },
    /// What a stall has for sale and whose it is, from anywhere. Buying is not here: it is
    /// done standing at the stall, through the zone (`ZoneEconOp::StallBuy`); nor is
    /// wearing, which the zone asks for too (`ZoneEconOp::Wear`).
    StallView {
        stall: i64,
    },
    /// The smith's wares and what a forge may make (ITEMS.md 6.6), from anywhere; buying
    /// and forging are done standing there, through the zone. v20.
    Smithy,
    /// What `template` made of these component items of the inventory would be, and the
    /// forge's fee for it (ITEMS.md 6.6): the craft's checks without the craft, so a screen
    /// can say what it would make before anything is paid. Answered `CraftView`; refused
    /// in words as the craft would be. v20.
    CraftView {
        template: String,
        components: Vec<ItemId>,
    },
}

/// What a zone reports (ECONOMY.md 8, 9): only a registered zone connection may send these.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum ZoneEconOp {
    /// The boss split's result: one component per entry.
    GrantComponents {
        grants: Vec<(CharacterId, String)>,
        reference: i64,
    },
    GrantCoin {
        character: CharacterId,
        amount: i64,
        reference: i64,
    },
    /// Everything one kill gives (ECONOMY.md 9, COMPANIONS.md 10): one transaction, and
    /// one only per `reference`, so the zone may repeat it until it is answered. A
    /// recipient who is no longer playing in the zone gets no coin, and its components lie
    /// on the zone's ground. Answered `Ids`, or `Done` when the kill was paid before.
    /// Since v35 a `components` entry may name a stack's template in place of a material
    /// (a kit: what the kill gives everybody it pays, ECONOMY.md 12.2): one more onto the
    /// stack carried, nothing at its cap or for one who has gone, and no id answered.
    GrantKill {
        reference: i64,
        components: Vec<(CharacterId, String)>,
        coin: Vec<(CharacterId, i64)>,
    },
    ContractReport {
        contract: i64,
        outcome: ContractOutcome,
    },
    /// A character drops an item onto this zone's ground, or picks one up from it. The zone
    /// asks, because only the zone knows where the character stands.
    Drop {
        character: CharacterId,
        item: ItemId,
    },
    Pickup {
        character: CharacterId,
        item: ItemId,
    },
    /// A character opens a stall on a tile of this zone's market. The zone asks, because only
    /// the zone knows that the character stands on that tile and that the tile exists
    /// (ECONOMY.md 7).
    StallOpen {
        character: CharacterId,
        tile_x: i32,
        tile_y: i32,
    },
    /// The owner, standing in this zone, closes the stall.
    StallClose { character: CharacterId },
    /// Every open stall of this zone (asked once, when the zone starts).
    Stalls,
    /// A character standing at a stall of this zone buys one of its listings (ITEMS.md 5):
    /// the zone vouches for the place, the hub for everything else. `price` is the price
    /// the buyer was shown.
    StallBuy {
        character: CharacterId,
        stall: i64,
        listing: i64,
        price: i64,
    },
    /// A character playing in this zone puts an item of its inventory on, or takes one
    /// off (ITEMS.md 2). The zone asks, because the zone is where gear takes effect and
    /// where it is known whether the body is in a fight; answered `Gear`, what the
    /// character's worn items do from now on.
    Wear {
        character: CharacterId,
        item: ItemId,
    },
    TakeOff {
        character: CharacterId,
        item: ItemId,
    },
    /// A character playing in this zone used `quantity` of a stack it carries (MODES.md
    /// 11.2: a reload's rounds, a kit): the zone has already spent them in the
    /// simulation and tells the hub; answered `Gear`, the reading after. v11.
    Consume {
        character: CharacterId,
        item: ItemId,
        quantity: u32,
    },
    /// A character playing in this zone died and got up at the dungeon's door (START.md 5):
    /// the bandages it used are given back while it is unbound, up to what it started with;
    /// answered `Gear`, the reading after. v34.
    Risen { character: CharacterId },
    /// Two characters playing in this zone, standing together, both asked to trade with
    /// each other (PARTY.md 6): the zone vouches for that, and the hub opens the trade
    /// (calling off any trade either still had open). Answered `Id`.
    TradeOpen { a: CharacterId, b: CharacterId },
    /// `Wear`, into a named place (`PLACE_WEAPON`, `PLACE_OFF`, `PLACE_ARMOUR`): a sword
    /// into the left hand beside another (ITEMS.md 2). Refused in words when the item
    /// does not go there. v13.
    WearIn {
        character: CharacterId,
        item: ItemId,
        place: u8,
    },
    /// A character standing by the smith of this zone buys one of `material` (ITEMS.md
    /// 7): the zone vouches for the place, the hub for the price (the content's; `price`
    /// is what the buyer was shown), the coin and the room. The coin is burned; the
    /// part is made. Answered `Id`. v20.
    SmithBuy {
        character: CharacterId,
        material: String,
        price: i64,
    },
    /// A character standing by the smith of this zone moves its Essence into the weapon in
    /// its hand, which must take the same form, for `fee` (the fee it was shown), burned
    /// (SKILLS.md 4). Answered `Gear`. v23.
    Infuse { character: CharacterId, fee: i64 },
    /// A character standing at a forge of this zone makes `template` of these component
    /// items of its inventory for the content's fee (`fee` is what it was shown; refused
    /// when that is not the fee now). The fee is burned. Answered `Id`. v20.
    Forge {
        character: CharacterId,
        template: String,
        components: Vec<ItemId>,
        fee: i64,
    },
    /// A character standing at an altar of this zone looks at the rite (START.md 3.2):
    /// whether it may be performed, the build it would fix, the weapons carried that
    /// take a form. Answered `Rite`. v25.
    RiteView { character: CharacterId },
    /// A character standing at an altar of this zone performs the rite: its build is
    /// bound (the trial `rite`, which opens the arena) and its Essence wakes in the
    /// carried weapon `item`, in that weapon's form (none: bound without one; a bound
    /// character without an Essence wakes it this way, once). One transaction, under
    /// the character's row. `build_seq`: the number of the build the card showed
    /// (`EconReply::Rite`): a character whose build has another number by now is not
    /// bound (the card showed one build and the rite would fix another). Answered
    /// `Bound`. v25; `build_seq` and the answer since v32.
    Bind {
        character: CharacterId,
        item: Option<ItemId>,
        build_seq: u64,
    },
}

/// What the smith sells (ITEMS.md 6.6): one material, its price, and the part as a person
/// is shown it (no id: it is made when bought).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Ware {
    pub material: String,
    pub price: i64,
    pub item: ItemSummary,
}

/// What a forge may make (ITEMS.md 6.6): a template, what kind of thing it is, and the
/// layers it has room for, in the content's order.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct CraftTemplate {
    pub template: String,
    pub kind: String,
    pub layers: Vec<String>,
}

/// An open stall as its zone shows it: where it is and who keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct StallSummary {
    pub id: i64,
    pub tile_x: i32,
    pub tile_y: i32,
    pub owner: CharacterId,
    pub owner_name: String,
    /// The keeper's frame, and its avatar model while that is active.
    pub frame: u8,
    pub model: Option<ModelRef>,
    /// The body the keeper is (BODIES.md 3.1), and the templates it wears by place.
    pub body: Option<u16>,
    pub worn: [String; PLACES],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum ContractOutcome {
    Completed,
    Wipe,
    Abandon,
}

/// Where an item is worn (ITEMS.md 2); `PLACE_NONE` for what is not (a component).
pub const PLACE_NONE: u8 = 0;
pub const PLACE_WEAPON: u8 = 1;
/// The chest (the body, before the other places came).
pub const PLACE_ARMOUR: u8 = 2;
/// The off hand (ITEMS.md 2): a shield, or a one-handed weapon beside another. v8.
pub const PLACE_OFF: u8 = 3;
/// The head, the legs and the accessory (EQUIPMENT.md 10.8). v11 had twelve places (the
/// hands, the feet, the back, the shoulders, the neck and two fingers beside these); v12
/// six.
pub const PLACE_HEAD: u8 = 4;
pub const PLACE_LEGS: u8 = 5;
pub const PLACE_ACCESSORY: u8 = 6;
/// How many places a character has (EQUIPMENT.md 10.8; `gm_content::items::PLACES`): the
/// width of a reading's `templates` and a character's `worn`, in the order weapon, off,
/// armour (the chest), head, legs, accessory.
pub const PLACES: usize = 6;
/// The indices, in `templates`, of the body's places an overlay is drawn for, in the
/// order the wire's `Look.worn` lists them (`gm_content::items::Place::BODY`).
pub const BODY_INDICES: [usize; 3] = [2, 3, 4];
/// The place names, by index, as the hub's `worn.slot` and a UI script name them.
pub const PLACE_NAMES: [&str; PLACES] = ["weapon", "off", "armour", "head", "legs", "accessory"];
/// A place's code (`PLACE_*`) from its index in `templates`, and back.
pub fn place_code(index: usize) -> u8 {
    match index {
        0 => PLACE_WEAPON,
        1 => PLACE_OFF,
        2 => PLACE_ARMOUR,
        3 => PLACE_HEAD,
        4 => PLACE_LEGS,
        5 => PLACE_ACCESSORY,
        _ => PLACE_NONE,
    }
}
pub fn place_index(code: u8) -> Option<usize> {
    (0..PLACES).find(|i| place_code(*i) == code)
}

#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct ItemSummary {
    pub id: ItemId,
    pub template: String,
    /// `(layer, material)` in layer order.
    pub components: Vec<(String, String)>,
    /// Where it is worn when nobody says: `PLACE_WEAPON`, `PLACE_OFF`, `PLACE_ARMOUR`, or
    /// `PLACE_NONE`.
    pub place: u8,
    /// It may be worn in the off hand as well (a one-handed weapon, ITEMS.md 2): the bag
    /// takes it dropped on the left hand's slot. Player protocol v8.
    pub off: bool,
    /// Its edge there, per mille per damage type in `DamageType`'s order (ITEMS.md 3.2).
    pub edge: [u16; 9],
    /// Its holder wears it now; and where (`PLACE_*`, `PLACE_NONE` when not). v8.
    pub worn: bool,
    pub worn_in: u8,
    /// The kind of thing it is, by its name (WORDS.md 2.11): `Weapon`, `Supplies`,
    /// `Element Stone`.
    pub what: String,
    /// What it does, in the words table's sentences, the strongest first, then how good it
    /// is: `Slash damage +18%`, `Quality 195 of 250`. A screen shows these as they are.
    pub does: Vec<String>,
    /// A stack (MODES.md 11.1): how many, and the most its holder may carry; `cap` 0 for
    /// what is not a stack (gear, a part). v11.
    pub quantity: u32,
    pub cap: u32,
    /// Whether the asking character's build holds a weapon like it (ITEMS.md 2: an
    /// ability of the build has the template's model as its prop); true for anything that
    /// is not a weapon. False, the hub refuses to wear it, and says why. Player protocol v5.
    pub fits: bool,
    /// Whose hands a weapon is for, true for everyone and whoever asks (ITEMS.md 2,
    /// EQUIPMENT.md 2): the presets whose kits hold its model, by their class names,
    /// `Blade, Ironclad`; `no preset's` for a weapon no preset holds; empty for anything
    /// that is not a weapon (armour, shields, parts and stacks fit everyone). Player
    /// protocol v10, hub protocol 14.
    pub hands: String,
    /// A weapon that takes both hands when worn (EQUIPMENT.md 3): the left hand's slot
    /// shows it ghosted while it is worn. v10.
    pub both_hands: bool,
}

/// A reading of what a character's worn items do to damage (ITEMS.md 3.3). `seq` orders
/// the hub's readings: of two a zone has for one character, the one with the larger number
/// is true, whichever arrived first.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct GearReading {
    pub seq: u64,
    pub gear: Gear,
    /// The keys of the templates worn, by place (`PLACE_NAMES`: weapon, off hand, the
    /// chest, head, legs, accessory); empty for nothing (LOOK.md 6.2: keys, so that a hub
    /// and a zone on different content versions disagree about nothing but what to
    /// draw). v1.9; three since v13; twelve since v15; six since v16.
    pub templates: [String; PLACES],
    /// The stacks in the inventory (MODES.md 11.2): a firearm's reserve is the quantity of
    /// the one its `ammo` names, the kits are the ones that heal. v11.
    pub stacks: Vec<StackReading>,
    /// The item bar (LOOK.md 3.2): the template key set on each of the four cells, or
    /// nothing. The zone counts a cell's stack from `stacks`. v12.
    pub bar: Vec<Option<String>>,
    /// The character's Essence (SKILLS.md 4), once the rite woke it. v23.
    pub essence: Option<Essence>,
    /// The kit's cells not yet earned on the ladder (SKILLS.md 5), `gm_core::build::locked`
    /// bits: what the journey's stages open (`journey.toml`, `opens`) and the character's
    /// passes have not. v24.
    pub locked: u8,
    /// Where the character stands on its journey (START.md 5), read in the same
    /// transaction. v25.
    pub journey: Journey,
    /// The number of the character's build as the hub holds it (MATRIX.md 25.2), read in
    /// the same transaction: every write of the build raises it. A zone whose body wears
    /// a build of a smaller number asks for the build (`HubRequest::Build`). v27.
    pub build_seq: u64,
}

/// The Essence: the form it took at the rite, and whether the weapon in hand holds it.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct Essence {
    pub form: String,
    pub in_hand: bool,
}

/// One stack of a character's inventory, as the zone reads it.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct StackReading {
    pub item: ItemId,
    pub template: String,
    pub quantity: u32,
    /// What one of it heals, when it is a kit.
    pub heals: Option<i32>,
}

/// The states of a trade in `EconReply::TradeView`.
pub const TRADE_OPEN: u8 = 0;
pub const TRADE_COMMITTED: u8 = 1;
pub const TRADE_CANCELLED: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Encode, Decode)]
pub enum TradeFault {
    Coin,
    Room,
    Gone,
    Limit,
}

/// The most characters in a party of people (PARTY.md 2).
pub const PARTY_MAX: usize = 5;
/// How long an invitation waits for its answer, seconds, and how many may wait for one
/// character at once.
pub const INVITE_SECS: u64 = 60;
pub const INVITES_WAITING: i64 = 5;

/// A party of people as the hub holds it (PARTY.md 3): its members in the order they
/// joined, the leader among them.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct PartyState {
    pub id: i64,
    pub leader: CharacterId,
    pub members: Vec<(CharacterId, String)>,
}

/// What the hub says of one character's party, numbered: of two readings a zone has for a
/// character, the one with the larger number is true, whichever arrived first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Encode, Decode)]
pub struct PartyReading {
    pub seq: u64,
    pub party: Option<PartyState>,
}

/// A change of a party: the party after it (no members: it was dissolved) and who is out
/// of it by this change. For each character it names, it is that character's reading
/// with the number `seq`.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct PartyNews {
    pub seq: u64,
    pub party: PartyState,
    pub left: Vec<CharacterId>,
}

/// Whom a line that goes through the hub is for (PARTY.md 5).
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub enum SayTo {
    Party,
    /// One character, by name, wherever in the game it is.
    Whisper(String),
}

/// The channels of `HubNotice::Heard` and of the zone's `Heard` (PROTOCOL.md 19).
pub const CHANNEL_PARTY: u8 = 1;
pub const CHANNEL_WHISPER: u8 = 2;
pub const CHANNEL_WHISPERED: u8 = 3;

/// What a zone asks about the parties of the characters that play in it (PARTY.md 3.2):
/// only a registered zone connection may send these, and the character each names must
/// be playing in that zone.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub enum ZonePartyOp {
    /// Answered `Invited`.
    Invite { from: CharacterId, to: String },
    /// Answered `News` when it joined, `Declined` when it did not.
    Answer {
        character: CharacterId,
        from: String,
        join: bool,
    },
    /// Answered `News`.
    Leave { character: CharacterId },
    /// Answered `News`.
    Remove { leader: CharacterId, name: String },
    /// Answered `Said`.
    Say {
        from: CharacterId,
        to: SayTo,
        text: String,
    },
    /// What the hub holds of a character's party now: asked by a zone whose own reading
    /// is behind the number a save was answered with. Answered `Reading`.
    Read { character: CharacterId },
}

#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub enum PartyReply {
    /// The invitation waits; the name as the hub has it.
    Invited {
        name: String,
    },
    Declined,
    News(PartyNews),
    /// The line was passed on; for a whisper, the name of whom it went to as the hub
    /// has it.
    Said {
        to: String,
    },
    Reading(PartyReading),
}

/// One thing a stall has for sale.
#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct ListingSummary {
    pub id: i64,
    pub item: ItemSummary,
    /// In silver (ECONOMY.md 2).
    pub price: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
pub struct TradeOffer {
    pub coin: i64,
    pub accepted: bool,
    pub items: Vec<ItemSummary>,
}

#[derive(Clone, Debug, PartialEq, Eq, Encode, Decode)]
// A gear reading is twelve names wide (EQUIPMENT.md 5), and lives in two variants.
#[allow(clippy::large_enum_variant)]
pub enum EconReply {
    Done,
    Id(i64),
    /// The item bar's four cells (`EconOp::Bar`). v12.
    Bar(Vec<Option<String>>),
    Ids(Vec<i64>),
    Holder {
        coin: i64,
        items: Vec<ItemSummary>,
    },
    /// A trade as one of its two sees it (PARTY.md 6): whether it is still open
    /// (`TRADE_*`), the version an accept must name, the milliseconds until an accept
    /// is taken, who the other is and whether both still play in one zone, why the last
    /// swap of these same offers was not done, and the two offers.
    TradeView {
        state: u8,
        version: i32,
        wait_ms: u32,
        with: String,
        together: bool,
        failed: Option<TradeFault>,
        mine: TradeOffer,
        theirs: TradeOffer,
    },
    /// `committed` is false while the other side has yet to accept.
    Trade {
        committed: bool,
    },
    /// The report decided the contract (false: it was already decided).
    Decided(bool),
    Tavern(Vec<TavernEntry>),
    Squad(Vec<HiredAvatar>),
    Stall(StallSummary),
    Stalls(Vec<StallSummary>),
    /// A stall's keeper and what it sells; `mine` when the asker keeps it.
    Listings {
        owner: String,
        mine: bool,
        listings: Vec<ListingSummary>,
    },
    /// What a character's worn items do to damage, read after the change (the answer to
    /// a zone's `Wear` and `TakeOff`).
    Gear(GearReading),
    /// The smith's wares and the forge's templates (ITEMS.md 6.6). v20.
    Smithy {
        wares: Vec<Ware>,
        templates: Vec<CraftTemplate>,
    },
    /// What a craft would make, and the forge's fee for it. v20.
    CraftView {
        item: ItemSummary,
        fee: i64,
    },
    /// The rite's card (START.md 3.2), and the number of the build it shows
    /// (`characters.build_seq`, MATRIX.md 25.2): what a `Bind` names. v25; the number
    /// since v32, what the weapons it does not carry would wake (`others`) since v33.
    Rite {
        card: RiteCard,
        build_seq: u64,
    },
    /// The rite is done (the answer to `Bind`): the form of the character's Essence
    /// after it (an ability key; none: bound without one), and the reading made after
    /// the commit (none when it could not be read: the character is bound all the
    /// same, and the zone asks for a reading). v32.
    Bound {
        form: Option<String>,
        reading: Option<GearReading>,
    },
}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum HubError {
    Credentials,
    Taken,
    NotFound,
    Busy,
    Unauthorized,
    Invalid(String),
    Internal,
    /// Not enough coin.
    Insufficient,
    /// No room in the inventory, the storage or the stall.
    Full,
    /// Too soon after the last change of a trade.
    Cooldown,
    /// The content was removed and is not served (MODELS.md 6.2).
    Gone,
    /// The zone opens only to characters that passed one of these trials.
    Locked(String),
    /// The account is banned until this unix second, for this reason (ANTICHEAT.md 6).
    Banned {
        until: u64,
        reason: String,
    },
    /// The character's build was fixed at the rite (MATRIX.md 25). v25.
    Bound,
    /// A raid has just ended in the zone (START.md 5, "Doors"): it is made new in so many
    /// seconds at the latest, and nobody is sent there until then. v37.
    Closing {
        secs: u32,
    },
}

impl std::fmt::Display for HubError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HubError::Credentials => write!(f, "wrong account name or password"),
            HubError::Taken => write!(f, "already taken"),
            HubError::NotFound => write!(f, "not found"),
            HubError::Busy => write!(f, "busy, try again"),
            HubError::Unauthorized => write!(f, "unauthorized"),
            HubError::Invalid(s) => write!(f, "invalid: {s}"),
            HubError::Internal => write!(f, "internal error"),
            HubError::Insufficient => write!(f, "not enough coin"),
            HubError::Full => write!(f, "no room"),
            HubError::Cooldown => write!(f, "too soon after the last change"),
            HubError::Gone => write!(f, "removed"),
            HubError::Locked(trials) => write!(f, "locked: pass one of {trials} first"),
            HubError::Banned { until, reason } => {
                write!(f, "this account is banned until unix {until}: {reason}")
            }
            HubError::Bound => {
                write!(f, "your build was bound at the rite and cannot change")
            }
            HubError::Closing { secs } => {
                write!(f, "a raid has ended there: it opens new in {secs} s")
            }
        }
    }
}

impl std::error::Error for HubError {}

#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub enum HubResponse {
    Ok,
    Err(HubError),
    Session {
        session: SessionId,
        account: AccountId,
    },
    Characters(Vec<CharacterSummary>),
    Character(CharacterSummary),
    /// `(trial key, best time in seconds)`.
    Trials(Vec<(String, u32)>),
    Zones(Vec<ZoneSummary>),
    /// The content pack, and what each of its preset builds is in plain words, in the
    /// pack's order (CLIENT.md 4.3).
    Content {
        pack: gm_core::build::ContentPack,
        blurbs: Vec<String>,
    },
    Ticket(ZoneTicket),
    ReplayStored {
        id: i64,
    },
    ReportOpened {
        id: i64,
    },
    AimReport(Vec<AimRow>),
    Replays(Vec<ReplayRow>),
    Reports(Vec<ReportRow>),
    Standing(Standing),
    Claimed {
        character: CharacterId,
        name: String,
        state: CharacterState,
        team: u8,
        /// The avatar model, present only while it is active (MODELS.md 6.3).
        model: Option<ModelRef>,
        /// The character's active hires, at most its squad capacity (COMPANIONS.md 3.3).
        squad: Vec<HiredAvatar>,
        /// What its worn items do to damage (ITEMS.md 3), read after the character
        /// became this zone's.
        gear: GearReading,
        /// The party it is in (PARTY.md 3), read after the character became this zone's.
        party: PartyReading,
        /// v10: the account is a moderator, so the character is a game master in the zone
        /// (GM.md 1).
        gm: bool,
        /// v27: the number of the build in `state` (MATRIX.md 25.2).
        build_seq: u64,
    },
    /// The answer to `SetBuild` and to `Build` (MATRIX.md 25.2): the character's build as
    /// the hub holds it, its number, and the reading made after (none: it could not be
    /// read, and the build is the character's all the same). For `SetBuild` this is the
    /// build as the hub made and saved it, which the zone applies in place of what it
    /// sent. v27.
    Build {
        seq: u64,
        build: Build,
        reading: Option<GearReading>,
    },
    Registered {
        public_key: [u8; 32],
    },
    /// A save that was not the character's last was taken; `party`: the number of the
    /// hub's present reading of its party (PARTY.md 3.2). A zone that holds a smaller
    /// one asks for the reading.
    Saved {
        party: u64,
    },
    Econ(EconReply),
    Party(PartyReply),
    Models(Vec<ModelSummary>),
    /// The upload was ingested (or already known): its id and where it stands.
    ModelAccepted {
        model: ModelId,
        status: ModelStatus,
    },
    /// `len` raw bytes follow on the stream.
    Blob {
        len: u32,
    },
    ModQueue(Vec<ModEntry>),
    /// The answer to `NameFree`. v25.
    Name(NameAnswer),
    /// The answer to a zone's `Trial` (v28).
    Passed(TrialPass),
}

/// Hub → zone, on unidirectional streams (HUB.md 3.4).
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
#[allow(clippy::large_enum_variant)]
pub enum HubNotice {
    Claimed {
        character: CharacterId,
    },
    Kick {
        character: CharacterId,
        reason: String,
    },
    /// A model left `active`: nobody wears it any more (MODELS.md 6.3).
    ModelRevoked {
        model: ModelId,
    },
    /// A stall of this zone closed: its owner closed it, or its 48 h ran out (ECONOMY.md 7).
    StallClosed {
        stall: i64,
    },
    /// The inventory of a character playing in this zone changed by a request that did not
    /// come through the zone (the storage, a trade, a stall of its own): what it wears and
    /// carries now (MODES.md 11.2). v11.
    Gear {
        character: CharacterId,
        reading: GearReading,
    },
    /// A hire of a character playing in this zone ended early: the avatar's owner took it
    /// back, or the hirer dismissed it (COMPANIONS.md 3.3).
    HireEnded {
        hirer: CharacterId,
        hire: i64,
    },
    /// A party changed, and a character that plays in this zone, or is on its way to
    /// it, is in it or left it by this change (PARTY.md 3.2).
    Party(PartyNews),
    /// Somebody invites a character of this zone to a party.
    Invited {
        to: CharacterId,
        from: String,
    },
    /// An invitation a character of this zone made was refused.
    Declined {
        to: CharacterId,
        by: String,
    },
    /// A line for characters of this zone (`channel`: `CHANNEL_*`). `from` is the
    /// speaker's name; on `CHANNEL_WHISPERED`, the name of whom the line went to.
    Heard {
        to: Vec<CharacterId>,
        channel: u8,
        from: String,
        text: String,
    },
}

/// The largest replay the hub stores (ANTICHEAT.md 3.3).
pub const MAX_REPLAY_BYTES: u32 = 48 * 1024 * 1024;
/// Open reports one account may have, and how long a replay is kept, days.
pub const MAX_OPEN_REPORTS: i64 = 5;
pub const REPLAY_KEEP_DAYS: i32 = 14;
pub const CASE_KEEP_DAYS: i32 = 90;

/// Limits (HUB.md 3).
pub const MAX_CHARACTERS_PER_ACCOUNT: i64 = 10;
pub const TOKEN_VALID_SECS: u64 = 60;
pub const CLOCK_SKEW_SECS: u64 = 5;
pub const TRANSIT_ABANDON_SECS: u64 = 15;
pub const SESSION_SECS: u64 = 24 * 3600;
/// A session ends this many of its idle lifetimes after the login, however much it is
/// used (thirty days), and an account has at most this many at once.
pub const SESSION_LIFETIMES: u32 = 30;
pub const MAX_SESSIONS_PER_ACCOUNT: usize = 8;
/// What the hub made of a zone's `Trial` (START.md 5): the pass is on its books when
/// this is answered.
#[derive(Clone, Debug, PartialEq, Encode, Decode)]
pub struct TrialPass {
    /// The character had not passed this trial before: this report wrote the row.
    pub first: bool,
    /// What the first pass paid: a stage's reward, less what found no room (kits over the
    /// stack's cap, shot with no firearm in hand). Where `first` is false it is what the
    /// books say of that earlier pass (since v29), and nothing was paid now.
    pub paid: gm_core::build::Reward,
    /// How long ago the first pass was written, in milliseconds; 0 when `first`. A zone
    /// that has been reporting for longer than this wrote it itself, and the answer that
    /// said so was lost. v29.
    pub age_ms: u64,
    /// A stage's coin is paid once an account: the name of the account's other character
    /// that had this one's. `None`: the stage pays no coin, or it was this character's. v30.
    pub coin_went_to: Option<String>,
    /// The character's reading after the pass, when it still plays in the reporting
    /// zone and the trial is a stage's (the cells it opened, the journey, the coin and
    /// the stacks). `None`: nothing changed for the zone, or the character plays
    /// elsewhere by now, and that zone was told.
    pub gear: Option<GearReading>,
    /// The pass came before its turn (START.md 5, "In order"): nothing of it was written,
    /// and this is the trial of the stage that comes first (`gear` is then the reading as
    /// it is). `None`: it is on the books. v31.
    pub waits_for: Option<String>,
}

/// The version of the hub's messages (HUB.md 3: `HubRequest`, `HubResponse` and what they
/// carry); any change to them is a new one. A stream that speaks them begins with it, in
/// a frame of one byte, and the hub answers with its own before anything else: zones,
/// tools and bots of another build are told so instead of being garbled at.
pub const HUB_VERSION: u8 = 43;
pub const HUB_PREAMBLE: [u8; 3] = [0, 1, HUB_VERSION];
pub const HUB_BIDI_STREAMS: u32 = 1024;
/// Password hashes running at once; more answer `Busy`.
pub const HASH_PERMITS: usize = 8;
/// Models (MODELS.md 3, 5, 6.2).
pub const MAX_MODEL_UPLOAD_BYTES: u32 = 8 * 1024 * 1024;
pub const MAX_MODEL_BYTES: u32 = 1_572_864;
/// The largest blob a hub answers with (a model or its preview).
pub const MAX_BLOB_BYTES: u32 = MAX_MODEL_BYTES;
/// The upload terms an account must certify (MODELS.md 10).
pub const TOS_VERSION: u16 = 1;
pub const DEFAULT_MODEL_SLOTS: i16 = 4;
pub const MAX_PENDING_MODELS: i64 = 3;
pub const UPLOAD_STRIKES: i16 = 3;
/// Accounts at this trust tier or above skip the moderation queue.
pub const TRUSTED_TIER: i16 = 2;
/// Ingestion workers running at once; more answer `Busy`.
pub const INGEST_PERMITS: usize = 2;

/// Unix seconds now. Hub and zones only: the browser client has no use for the wall clock,
/// and the std clock panics there.
#[cfg(not(target_arch = "wasm32"))]
pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod names_round_trip {
    use super::*;

    #[test]
    fn every_reason_code_comes_back_from_its_name() {
        for code in [
            ReasonCode::None,
            ReasonCode::Copyright,
            ReasonCode::Likeness,
            ReasonCode::Sexual,
            ReasonCode::Hateful,
            ReasonCode::Other,
        ] {
            assert_eq!(ReasonCode::from_name(code.name()), Some(code));
        }
        assert_eq!(ReasonCode::from_name("no such reason"), None);
    }

    #[test]
    fn every_model_status_comes_back_from_its_name() {
        for status in [
            ModelStatus::Pending,
            ModelStatus::Active,
            ModelStatus::Rejected,
            ModelStatus::Takedown,
        ] {
            assert_eq!(ModelStatus::from_name(status.name()), Some(status));
        }
        assert_eq!(ModelStatus::from_name("no such status"), None);
    }
}
