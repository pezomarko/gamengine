//! The zone's connection to the hub (HUB.md): registration, heartbeats, claims, saves,
//! handoffs and notices. Everything here is best effort from the tick loop's point of view:
//! requests run on their own tasks and come back as `ClientEvent`s.

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gm_core::build::Build;
use gm_hub_proto::protocol::{
    CharacterId, CharacterState, EconReply, GearReading, HiredAvatar, HubError, HubNotice,
    HubRequest, HubResponse, ModelRef, PartyReading, PartyReply, RiteCard, SessionToken,
    StallSummary, TokenPayload, TrialPass, ZoneEconOp, ZoneId, ZonePartyOp, ZoneTicket, now_secs,
};
use gm_hub_proto::{HubClient, HubClientError, TokenError, TokenVerifier};
use tokio::sync::mpsc;
use tracing::{info, warn};

use crate::net::ClientEvent;
use crate::zone::words::{self, W, w};

/// An answer of the hub's that fits no question: what it was is the log's, and the player
/// is told the game server had a problem (WORDS.md 5.4).
fn unexpected(other: &impl std::fmt::Debug) -> String {
    warn!("unexpected hub answer {other:?}");
    w(W::SaidServerTroubleText).to_string()
}

/// A kill is reported this many times at most, a quarter of a second apart at first and
/// twice as long each time (eight seconds in all).
const KILL_REPORT_TRIES: u32 = 6;

/// The hub's answer to a pass reported for `reporting` long, as this pass's own. The hub
/// says what the first pass paid and how long ago it was written: one written since the
/// reporting began was written by it, and the answer that said so was lost; an older one
/// is another fight's, and this pass is not the first and was paid nothing. (One that came
/// before its turn was not written at all.)
fn this_pass(mut pass: TrialPass, reporting: Duration) -> TrialPass {
    if pass.waits_for.is_some() {
        return pass;
    }
    pass.first |= u128::from(pass.age_ms) <= reporting.as_millis();
    if !pass.first {
        pass.paid = Default::default();
    }
    pass
}

pub struct HubLinkConfig {
    pub addr: SocketAddr,
    pub cert_der: Vec<u8>,
    pub zone: ZoneId,
    pub secret: String,
    pub map: String,
    pub map_hash: u64,
    /// What clients connect to.
    pub public_addr: SocketAddr,
    pub zone_cert_der: Vec<u8>,
    /// The zone's WebTransport listener (WEB.md 2.3).
    pub web: Option<gm_net::control::WebAddr>,
    /// The least trust tier the zone admits (ANTICHEAT.md 6); 0 = everybody.
    pub min_trust: i16,
    /// Trials that open this zone (COMPANIONS.md 11); empty = open to all.
    pub requires: Vec<String>,
    /// How many clients the zone takes: the hub sends nobody to a full one.
    pub max_players: u32,
}

pub struct HubLink {
    pub client: HubClient,
    pub zone: ZoneId,
    verifier: Mutex<TokenVerifier>,
    /// While a raid's clock runs (`zone/raid.rs`): when it ends, and what is said to be left
    /// at the least; and the word to the heartbeat that this has changed.
    closing: Mutex<Option<(Instant, Duration)>>,
    changed: tokio::sync::Notify,
}

/// What a verified token says about the joiner.
#[derive(Clone, Debug)]
pub struct Claimed {
    pub character: CharacterId,
    pub name: String,
    pub state: CharacterState,
    pub team: u8,
    /// The avatar model, while it is active (MODELS.md 6.3).
    pub model: Option<ModelRef>,
    /// The character's active hires (COMPANIONS.md 3.3).
    pub squad: Vec<HiredAvatar>,
    /// What its worn items do to damage (ITEMS.md 3.3).
    pub gear: GearReading,
    /// The party it is in (PARTY.md 3).
    pub party: PartyReading,
    /// The character is a game master here (GM.md 1).
    pub gm: bool,
    /// The number of the build in `state` (MATRIX.md 25.2).
    pub build_seq: u64,
}

/// The hub's word on a character's build (MATRIX.md 25.2): the build as it holds it, its
/// number, and the reading made after (none: the hub could not read it).
#[derive(Clone, Debug, PartialEq)]
pub struct BuildAnswer {
    pub seq: u64,
    pub build: Build,
    pub reading: Option<GearReading>,
}

/// The hub's answer to a bind (START.md 3.2): the rite is done. The form of the
/// character's Essence after it (an ability key; none: bound without one), and the
/// reading made after (none: the hub could not read it).
#[derive(Clone, Debug, PartialEq)]
pub struct BindAnswer {
    pub form: Option<String>,
    pub reading: Option<GearReading>,
}

/// How long a stopping zone waits for the hub to take one last thing.
const LAST_WORDS: Duration = Duration::from_secs(5);

impl HubLink {
    /// Connect and register; fails if the hub refuses.
    pub async fn connect(cfg: HubLinkConfig) -> anyhow::Result<Arc<HubLink>> {
        let client = HubClient::connect_with_cert(cfg.addr, cfg.cert_der).await?;
        let resp = client
            .request(&HubRequest::ZoneHello {
                secret: cfg.secret,
                zone: cfg.zone.clone(),
                map: cfg.map,
                map_hash: cfg.map_hash,
                addr: cfg.public_addr,
                cert_der: cfg.zone_cert_der,
                web: cfg.web,
                min_trust: cfg.min_trust,
                requires: cfg.requires,
                max_players: cfg.max_players,
            })
            .await?;
        let HubResponse::Registered { public_key } = resp else {
            anyhow::bail!("hub did not register the zone: {resp:?}");
        };
        info!(hub = %cfg.addr, zone = %cfg.zone, "registered with the hub");
        Ok(Arc::new(HubLink {
            client,
            zone: cfg.zone.clone(),
            verifier: Mutex::new(TokenVerifier::new(public_key, &cfg.zone)?),
            closing: Mutex::new(None),
            changed: tokio::sync::Notify::new(),
        }))
    }

    /// Verify a `Hello` token offline (HUB.md 3.1).
    pub fn verify(&self, token_bytes: &[u8]) -> Result<TokenPayload, String> {
        let token: SessionToken =
            bitcode::decode(token_bytes).map_err(|_| w(W::SaidJoinNoTicketText).to_string())?;
        self.verifier
            .lock()
            .unwrap()
            .accept(&token, now_secs())
            .map_err(|e: TokenError| {
                warn!("a ticket refused: {e}");
                w(W::SaidJoinNoTicketText).to_string()
            })
    }

    /// Claim the character the token names.
    pub async fn claim(&self, token_bytes: &[u8]) -> Result<Claimed, String> {
        let token: SessionToken =
            bitcode::decode(token_bytes).map_err(|_| w(W::SaidJoinNoTicketText).to_string())?;
        match self.client.request(&HubRequest::Claim { token }).await {
            Ok(HubResponse::Claimed {
                character,
                name,
                state,
                team,
                model,
                squad,
                gear,
                party,
                gm,
                build_seq,
            }) => Ok(Claimed {
                character,
                name,
                state,
                team,
                model,
                squad,
                gear,
                party,
                gm,
                build_seq,
            }),
            Ok(other) => Err(unexpected(&other)),
            Err(HubClientError::Refused(e)) => Err(match e {
                // (The ticket itself: spent, or too old.)
                HubError::Invalid(why) => {
                    warn!("a claim refused: {why}");
                    w(W::SaidJoinNoTicketText).to_string()
                }
                other => Self::words(&other, "claim"),
            }),
            Err(e) => Err(Self::trouble("claim", &e.to_string())),
        }
    }

    /// Save a character. `Err`: the hub says the character is not this zone's to save
    /// (it was taken out of here, or never arrived as far as the hub knows). `Ok`: the
    /// number of the hub's present reading of its party (PARTY.md 3.2), 0 when the hub
    /// did not say (a last save, a hub that could not be asked).
    pub async fn save(
        &self,
        character: CharacterId,
        state: CharacterState,
        leaving: bool,
    ) -> Result<u64, ()> {
        let req = HubRequest::Save {
            character,
            state,
            leaving,
        };
        match self.client.request(&req).await {
            Ok(HubResponse::Saved { party }) => Ok(party),
            Ok(_) => Ok(0),
            Err(e) => {
                warn!(character, leaving, "save refused: {e}");
                match e {
                    HubClientError::Refused(HubError::NotFound) => Err(()),
                    _ => Ok(0),
                }
            }
        }
    }

    /// A character playing here changes its build (MATRIX.md 25, 25.2): the hub keeps its
    /// body, refuses the bound, changes the hands with the style, and answers with the
    /// build as it saved it, its number and the reading after the change. `Err`: the
    /// words for the player, and the hub holds what it held.
    pub async fn set_build(
        &self,
        character: CharacterId,
        build: Build,
    ) -> Result<BuildAnswer, String> {
        let req = HubRequest::SetBuild { character, build };
        match self.client.request(&req).await {
            Ok(HubResponse::Build {
                seq,
                build,
                reading,
            }) => Ok(BuildAnswer {
                seq,
                build,
                reading,
            }),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Bound => w(W::SaidBuildBoundText).to_string(),
                HubError::Full => w(W::SaidBuildNoRoomText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "build"),
            }),
            other => Err(Self::trouble("build", &format!("{other:?}"))),
        }
    }

    /// The build the hub holds for a character playing here (MATRIX.md 25.2): asked when
    /// a reading names a newer one than the body wears. `Err`: for the zone's log.
    pub async fn build(&self, character: CharacterId) -> Result<BuildAnswer, String> {
        match self.client.request(&HubRequest::Build { character }).await {
            Ok(HubResponse::Build {
                seq,
                build,
                reading,
            }) => Ok(BuildAnswer {
                seq,
                build,
                reading,
            }),
            Err(e) => Err(e.to_string()),
            Ok(other) => Err(unexpected(&other)),
        }
    }

    /// The zone has no body for a character it claimed: the hub takes it back, offline
    /// as it came (HUB.md 3.8).
    pub async fn release(&self, character: CharacterId) {
        if let Err(e) = self.client.ok(&HubRequest::Release { character }).await {
            warn!(character, "release refused: {e}");
        }
    }

    pub async fn handoff(
        &self,
        character: CharacterId,
        state: CharacterState,
        to_zone: ZoneId,
        web: bool,
    ) -> Result<ZoneTicket, String> {
        let to = to_zone.clone();
        match self
            .client
            .request(&HubRequest::Handoff {
                character,
                state,
                to_zone,
                web,
            })
            .await
        {
            Ok(HubResponse::Ticket(t)) => Ok(t),
            Ok(other) => Err(unexpected(&other)),
            Err(HubClientError::Refused(e)) => {
                info!(character, zone = %to, "no way through: {e}");
                Err(words::travel(&to, &e))
            }
            Err(e) => Err(Self::trouble("travel", &e.to_string())),
        }
    }

    /// One request about a stall (ECONOMY.md 7); the error is what the player is told.
    async fn stall(&self, op: ZoneEconOp) -> Result<EconReply, String> {
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(r)) => Ok(r),
            Ok(other) => Err(unexpected(&other)),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Taken => w(W::SaidStallTileTakenText).to_string(),
                HubError::Full => w(W::SaidStallOverfullText).to_string(),
                HubError::NotFound => w(W::SaidStallNoneText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "stall"),
            }),
            Err(e) => Err(Self::trouble("stall", &e.to_string())),
        }
    }

    /// Open a stall for a character standing on tile `(tile_x, tile_y)`.
    pub async fn stall_open(
        &self,
        character: CharacterId,
        tile_x: i32,
        tile_y: i32,
    ) -> Result<StallSummary, String> {
        match self
            .stall(ZoneEconOp::StallOpen {
                character,
                tile_x,
                tile_y,
            })
            .await?
        {
            EconReply::Stall(s) => Ok(s),
            other => Err(unexpected(&other)),
        }
    }

    pub async fn stall_close(&self, character: CharacterId) -> Result<(), String> {
        self.stall(ZoneEconOp::StallClose { character })
            .await
            .map(|_| ())
    }

    /// Buy a listing for a character the zone saw standing at that stall, at the price it
    /// was shown (ITEMS.md 5). The words of a refusal are for the buyer.
    pub async fn stall_buy(
        &self,
        character: CharacterId,
        stall: i64,
        listing: i64,
        price: i64,
    ) -> Result<GearReading, String> {
        let op = ZoneEconOp::StallBuy {
            character,
            stall,
            listing,
            price,
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Gear(reading))) => Ok(reading),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::NotFound => w(W::SaidNotForSaleText).to_string(),
                HubError::Insufficient => w(W::SaidNoCoinPlainText).to_string(),
                HubError::Full => w(W::SaidBagFullText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "buy"),
            }),
            other => Err(Self::trouble("buy", &format!("{other:?}"))),
        }
    }

    /// Buy one of a material from the smith for a character the zone saw standing by
    /// him, at the price it was shown (ITEMS.md 6.6); the new part's id.
    pub async fn smith_buy(
        &self,
        character: CharacterId,
        material: &str,
        price: i64,
    ) -> Result<i64, String> {
        let op = ZoneEconOp::SmithBuy {
            character,
            material: material.to_string(),
            price,
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Id(id))) => Ok(id),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Insufficient => w(W::SaidNoCoinPlainText).to_string(),
                HubError::Full => w(W::SaidBagFullText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "buy"),
            }),
            other => Err(Self::trouble("buy", &format!("{other:?}"))),
        }
    }

    /// Move the Essence into the weapon in hand of a character the zone saw by the smith,
    /// for the fee it was shown (SKILLS.md 4); the gear reading after.
    pub async fn infuse(&self, character: CharacterId, fee: i64) -> Result<GearReading, String> {
        let op = ZoneEconOp::Infuse { character, fee };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Gear(reading))) => Ok(reading),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Insufficient => w(W::SaidNoCoinPlainText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "infuse"),
            }),
            other => Err(Self::trouble("infuse", &format!("{other:?}"))),
        }
    }

    /// The rite's card for a character the zone saw at an altar (START.md 3.2), and the
    /// number of the build it shows: what a bind must name. `Err`: the words for the
    /// player. Asked again at will: looking changes nothing.
    pub async fn rite_view(&self, character: CharacterId) -> Result<(RiteCard, u64), String> {
        let op = ZoneEconOp::RiteView { character };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Rite { card, build_seq })) => Ok((card, build_seq)),
            Err(HubClientError::Refused(e)) => Err(Self::rite_words(e, "rite card")),
            other => {
                warn!("the hub on a rite card: {other:?}");
                Err(w(W::SaidNoAnswerText).to_string())
            }
        }
    }

    /// The rite, for a character the zone saw at an altar, alive and out of a fight
    /// (START.md 3.2): its build, the one of the card numbered `build_seq`, is bound,
    /// and its Essence wakes in the carried weapon `item` (none: bound without one).
    /// `Err`: the words for the player.
    ///
    /// Asked once and never repeated by itself: a second bind is answered "done", not
    /// with what the first one did. Where no answer came the rite may be done all the
    /// same, and the words say how to learn it: the card, asked again, shows `bound`.
    pub async fn bind(
        &self,
        character: CharacterId,
        item: Option<i64>,
        build_seq: u64,
    ) -> Result<BindAnswer, String> {
        let op = ZoneEconOp::Bind {
            character,
            item,
            build_seq,
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Bound { form, reading })) => {
                Ok(BindAnswer { form, reading })
            }
            Err(HubClientError::Refused(e)) => Err(Self::rite_words(e, "bind")),
            other => {
                warn!(character, "the hub on a bind, which may be done: {other:?}");
                Err(w(W::SaidRiteNoAnswerText).to_string())
            }
        }
    }

    /// What a player is told when the hub refused a request of the rite: the hub's own
    /// sentence, or the table's for a refusal that is not about the rite.
    fn rite_words(e: HubError, what: &str) -> String {
        match e {
            HubError::Invalid(sentence) => sentence,
            // The hub does not have the character in this zone: it is on its way
            // somewhere, or its ghost has only just come back.
            HubError::Unauthorized => w(W::SaidBetweenPlacesText).to_string(),
            HubError::Busy => w(W::SaidTryAgainText).to_string(),
            other => {
                warn!("the hub on a {what}: {other}");
                w(W::SaidServerTroubleText).to_string()
            }
        }
    }

    /// Make a craft at the forge for a character the zone saw standing at one, for the
    /// fee it was shown (ITEMS.md 6.6); the new item's id.
    pub async fn forge(
        &self,
        character: CharacterId,
        template: &str,
        components: &[i64],
        fee: i64,
    ) -> Result<i64, String> {
        let op = ZoneEconOp::Forge {
            character,
            template: template.to_string(),
            components: components.to_vec(),
            fee,
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Id(id))) => Ok(id),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::NotFound => w(W::SaidForgePartGoneText).to_string(),
                HubError::Insufficient => w(W::SaidNoCoinFeePlainText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "craft"),
            }),
            other => Err(Self::trouble("craft", &format!("{other:?}"))),
        }
    }

    /// What a player is told when the hub refused for a reason that is not about the
    /// thing asked for; the reason itself goes to the zone's log, not to the player.
    fn words(e: &HubError, what: &str) -> String {
        match e {
            // The hub does not have the character in this zone: it is on its way
            // somewhere, or its ghost has only just come back.
            HubError::Unauthorized => w(W::SaidBetweenPlacesText).to_string(),
            HubError::Busy => w(W::SaidTryAgainText).to_string(),
            other => Self::trouble(what, &other.to_string()),
        }
    }

    fn trouble(what: &str, detail: &str) -> String {
        warn!("the hub on a {what}: {detail}");
        w(W::SaidNoAnswerText).to_string()
    }

    /// Put an item on (`on`) or take it off for a character playing here (ITEMS.md 2):
    /// what its worn items do from now on. The words of a refusal are for the player.
    pub async fn wear(
        &self,
        character: CharacterId,
        item: i64,
        on: bool,
        place: Option<u8>,
    ) -> Result<GearReading, String> {
        let op = match (on, place) {
            (true, Some(place)) => ZoneEconOp::WearIn {
                character,
                item,
                place,
            },
            (true, None) => ZoneEconOp::Wear { character, item },
            (false, _) => ZoneEconOp::TakeOff { character, item },
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Gear(reading))) => Ok(reading),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::NotFound => w(W::SaidWearNotThereText).to_string(),
                HubError::Invalid(why) => why,
                other => Self::words(&other, "wear"),
            }),
            other => Err(Self::trouble("wear", &format!("{other:?}"))),
        }
    }

    /// A character playing here spent `quantity` of a stack (MODES.md 11.2); the hub's
    /// books follow, and its reading after is what the body carries.
    pub async fn consume(
        &self,
        character: CharacterId,
        item: i64,
        quantity: u32,
    ) -> Result<GearReading, String> {
        let op = ZoneEconOp::Consume {
            character,
            item,
            quantity,
        };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Gear(reading))) => Ok(reading),
            Err(HubClientError::Refused(e)) => Err(Self::words(&e, "consume")),
            other => Err(Self::trouble("consume", &format!("{other:?}"))),
        }
    }

    /// A character got up at the dungeon's door: its bandages are filled (START.md 5).
    pub async fn risen(&self, character: CharacterId) -> Result<GearReading, String> {
        let op = ZoneEconOp::Risen { character };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Gear(reading))) => Ok(reading),
            Err(HubClientError::Refused(e)) => Err(Self::words(&e, "risen")),
            other => Err(Self::trouble("risen", &format!("{other:?}"))),
        }
    }

    /// Something about the party of a character playing here (PARTY.md 3.2). The words
    /// of a refusal are for the player.
    pub async fn party(&self, op: ZonePartyOp) -> Result<PartyReply, String> {
        match self.client.request(&HubRequest::ZoneParty(op)).await {
            Ok(HubResponse::Party(reply)) => Ok(reply),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Invalid(why) => why,
                other => Self::words(&other, "party"),
            }),
            other => Err(Self::trouble("party", &format!("{other:?}"))),
        }
    }

    /// Open a trade between two characters the zone saw stand together and both ask
    /// (PARTY.md 6): the hub's id of it.
    pub async fn trade_open(&self, a: CharacterId, b: CharacterId) -> Result<i64, String> {
        let op = ZoneEconOp::TradeOpen { a, b };
        match self.client.request(&HubRequest::ZoneEcon(op)).await {
            Ok(HubResponse::Econ(EconReply::Id(trade))) => Ok(trade),
            Err(HubClientError::Refused(e)) => Err(match e {
                HubError::Invalid(why) => why,
                other => Self::words(&other, "trade"),
            }),
            other => Err(Self::trouble("trade", &format!("{other:?}"))),
        }
    }

    /// Everything one kill gives, once (ECONOMY.md 9): the report is repeated until the
    /// hub answers, and the hub pays a `reference` only once. `Ok(false)`: paid before.
    pub async fn grant_kill(
        &self,
        reference: i64,
        components: Vec<(CharacterId, String)>,
        coin: Vec<(CharacterId, i64)>,
    ) -> Result<bool, String> {
        let op = ZoneEconOp::GrantKill {
            reference,
            components,
            coin,
        };
        let mut wait = Duration::from_millis(250);
        let mut last = String::new();
        for _ in 0..KILL_REPORT_TRIES {
            match self.client.request(&HubRequest::ZoneEcon(op.clone())).await {
                Ok(HubResponse::Econ(EconReply::Ids(_))) => return Ok(true),
                Ok(HubResponse::Econ(EconReply::Done)) => return Ok(false),
                Ok(other) => return Err(unexpected(&other)),
                // Busy is the database asking for a repeat; a lost answer is why the report
                // may be repeated at all. Any other refusal will not change by asking again.
                Err(HubClientError::Refused(e)) if e != gm_hub_proto::protocol::HubError::Busy => {
                    return Err(e.to_string());
                }
                Err(e) => last = e.to_string(),
            }
            tokio::time::sleep(wait).await;
            wait *= 2;
        }
        Err(last)
    }

    /// A character of this zone passed a trial (COMPANIONS.md 11, START.md 5): what the
    /// hub made of it. The report is repeated until the hub answers, as a kill's is (the
    /// hub records a pass once and pays its stage once, whoever asks how often): a pass
    /// is not lost to a hub that was busy or away for a moment, nor to one error of its
    /// database. `first` and `paid` are this pass's, also where the hub wrote it at an
    /// earlier report whose answer was lost. `Err`: the hub refused it (a trial of
    /// another map, a character it does not know here), or never answered.
    pub async fn trial(
        &self,
        character: CharacterId,
        trial: String,
        secs: u32,
    ) -> Result<TrialPass, String> {
        let request = HubRequest::Trial {
            character,
            trial,
            secs,
        };
        let mut wait = Duration::from_millis(250);
        let mut last = String::new();
        let began = Instant::now();
        for _ in 0..KILL_REPORT_TRIES {
            match self.client.request(&request).await {
                Ok(HubResponse::Passed(pass)) => return Ok(this_pass(pass, began.elapsed())),
                Ok(other) => return Err(unexpected(&other)),
                Err(HubClientError::Refused(e))
                    if !matches!(e, HubError::Busy | HubError::Internal) =>
                {
                    return Err(e.to_string());
                }
                Err(e) => last = e.to_string(),
            }
            tokio::time::sleep(wait).await;
            wait *= 2;
        }
        Err(last)
    }

    /// Every open stall of this zone.
    pub async fn stalls(&self) -> Result<Vec<StallSummary>, String> {
        match self.stall(ZoneEconOp::Stalls).await? {
            EconReply::Stalls(s) => Ok(s),
            other => Err(unexpected(&other)),
        }
    }

    /// The way into this zone is shut for `left`, and for `least` at any moment until it is
    /// said to be open again (`None`): the hub is told at once, and by every heartbeat.
    pub fn set_closing(&self, left: Option<(Duration, Duration)>) {
        let until = left.map(|(left, least)| (Instant::now() + left, least));
        *self.closing.lock().unwrap() = until;
        self.changed.notify_one();
    }

    fn closing_ms(&self) -> Option<u32> {
        let (at, least) = (*self.closing.lock().unwrap())?;
        let left = at.saturating_duration_since(Instant::now()).max(least);
        Some(left.as_millis().min(u32::MAX.into()) as u32)
    }

    /// The zone stands behind a door (HUB.md 3.5, `--behind-a-door`): the hub gives it by
    /// name only to a character whose saved place is in it. Said once, after the hello.
    pub async fn behind_a_door(&self) -> anyhow::Result<()> {
        self.client
            .ok(&HubRequest::ZoneBehindADoor)
            .await
            .map_err(|e| anyhow::anyhow!("{e}"))
    }
    /// Heartbeat every 5 s with the latest player count and tick time, and at once when the
    /// way in opens or shuts, for as long as the connection lives (`lost` says when it does
    /// not).
    ///
    /// (A zone behind a door says so once, before this: [`HubLink::behind_a_door`].)
    pub fn spawn_heartbeat(self: &Arc<Self>, stats: Arc<Mutex<(u32, f32)>>) {
        let link = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = tokio::time::sleep(Duration::from_secs(5)) => {}
                    _ = link.changed.notified() => {}
                }
                let (players, tick_mean_us) = *stats.lock().unwrap();
                let beat = HubRequest::Heartbeat {
                    players,
                    tick_mean_us,
                    closing: link.closing_ms(),
                };
                match link.client.ok(&beat).await {
                    Ok(()) => {}
                    // The hub answered, and refused: the connection is there.
                    Err(HubClientError::Refused(e)) => warn!("the hub refused a heartbeat: {e}"),
                    Err(e) => {
                        warn!("hub heartbeat failed; the hub connection is gone: {e}");
                        break;
                    }
                }
            }
        });
    }

    /// Resolves when the connection to the hub is gone for good (the hub stopped or
    /// restarted, or was not heard for the idle timeout), with the transport's reason.
    /// Nothing connects again: a hub that starts anew has another key and another
    /// certificate, and does not know this zone or who plays in it. A zone that stayed
    /// up after this would save nothing and report nothing, to nobody's knowledge; the
    /// tick loop ends on it instead (`zone::run_with_web`), and whoever runs the stack
    /// starts it again whole (`scripts/dev/play.sh run`).
    pub async fn lost(&self) -> String {
        self.client.closed().await
    }

    /// A client's aim numbers since the last report (ANTICHEAT.md 4.3). The nonce makes a
    /// repeated report count once; three tries, then the numbers of this stretch are lost.
    pub async fn aim(&self, character: CharacterId, stats: gm_hub_proto::protocol::AimStats) {
        self.aim_tries(character, stats, 3).await
    }

    /// The same with one try and a short patience: for a zone that is stopping.
    pub async fn aim_once(&self, character: CharacterId, stats: gm_hub_proto::protocol::AimStats) {
        if tokio::time::timeout(LAST_WORDS, self.aim_tries(character, stats, 1))
            .await
            .is_err()
        {
            warn!(
                character,
                "aim numbers not reported: the hub did not answer"
            );
        }
    }

    async fn aim_tries(
        &self,
        character: CharacterId,
        stats: gm_hub_proto::protocol::AimStats,
        tries: u32,
    ) {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos() as u64)
            ^ (character as u64).rotate_left(40);
        let req = HubRequest::ZoneAim {
            nonce,
            character,
            stats,
        };
        for attempt in 0..tries {
            match self.client.request(&req).await {
                Ok(_) => return,
                Err(HubClientError::Refused(e)) => {
                    warn!(character, "the hub refused aim numbers: {e}");
                    return;
                }
                Err(e) if attempt + 1 == tries => {
                    warn!(character, "aim numbers not reported: {e}")
                }
                Err(_) => tokio::time::sleep(Duration::from_secs(2 << attempt)).await,
            }
        }
    }

    /// Upload a replay (ANTICHEAT.md 3.3): once a minute for an hour, then the file stays
    /// where the zone wrote it (the next zone started on that directory sends it).
    pub async fn replay(&self, w: crate::recorder::Written) {
        self.replay_tries(w, 60).await
    }

    /// The same with one try and a short patience: for a zone that is stopping.
    pub async fn replay_once(&self, w: crate::recorder::Written) {
        let file = w.path.clone();
        if tokio::time::timeout(LAST_WORDS, self.replay_tries(w, 1))
            .await
            .is_err()
        {
            warn!(file = %file.display(), "replay not uploaded, it stays on disk: the hub did not answer");
        }
    }

    async fn replay_tries(&self, w: crate::recorder::Written, tries: u32) {
        let summary = gm_hub_proto::protocol::ReplaySummary {
            started_unix: w.header.started_unix,
            seconds: w.seconds,
            reported: w.header.reason == gm_replay::Reason::Report,
            reports: w.header.reports.clone(),
            kills: w.kills,
            damage: w.damage,
            participants: w
                .participants
                .iter()
                .filter(|(who, _)| who.character != 0)
                .map(|(who, aim)| (who.character, aim.clone()))
                .collect(),
        };
        let req = HubRequest::ZoneReplay {
            summary,
            len: w.bytes.len() as u32,
        };
        for attempt in 0..tries {
            match self.client.upload(&req, &w.bytes).await {
                Ok(HubResponse::ReplayStored { id }) => {
                    info!(replay = id, file = %w.path.display(), "replay stored at the hub");
                    // The hub has it: the zone's copy has done its work.
                    let _ = std::fs::remove_file(&w.path);
                    return;
                }
                Ok(other) => {
                    warn!("unexpected hub answer to a replay: {other:?}");
                    return;
                }
                Err(HubClientError::Refused(e)) => {
                    // Set aside under another name: the next zone started on this
                    // directory does not offer it again.
                    warn!(file = %w.path.display(), "the hub refused a replay: {e}");
                    let _ = std::fs::rename(&w.path, w.path.with_extension("refused"));
                    return;
                }
                Err(e) if attempt + 1 == tries => {
                    warn!(file = %w.path.display(), "replay not uploaded, it stays on disk: {e}")
                }
                Err(_) => tokio::time::sleep(Duration::from_secs(60)).await,
            }
        }
    }

    /// Open a player's report at the hub (ANTICHEAT.md 5): its id, within the reporter's
    /// limits.
    pub async fn report(
        &self,
        reporter: CharacterId,
        target: CharacterId,
        reason: gm_net::control::ReportReason,
    ) -> Result<i64, String> {
        match self
            .client
            .request(&HubRequest::ZoneReport {
                reporter,
                target,
                reason,
            })
            .await
        {
            Ok(HubResponse::ReportOpened { id }) => Ok(id),
            Ok(other) => Err(unexpected(&other)),
            Err(HubClientError::Refused(HubError::Taken)) => Err(w(W::SaidReportTwiceText).into()),
            Err(HubClientError::Refused(HubError::Busy)) => Err(w(W::SaidReportManyText).into()),
            Err(HubClientError::Refused(HubError::Invalid(why))) => Err(why),
            Err(HubClientError::Refused(e)) => Err(Self::words(&e, "report")),
            Err(e) => Err(Self::trouble("report", &e.to_string())),
        }
    }

    /// Forward hub notices to the tick loop.
    pub fn spawn_notice_reader(self: &Arc<Self>, tx: mpsc::Sender<ClientEvent>) {
        let link = self.clone();
        tokio::spawn(async move {
            while let Some(notice) = link.client.notice().await {
                let ev = match notice {
                    HubNotice::Claimed { character } => ClientEvent::HubClaimed { character },
                    HubNotice::Kick { character, reason } => {
                        ClientEvent::HubKick { character, reason }
                    }
                    HubNotice::ModelRevoked { model } => ClientEvent::HubModelRevoked { model },
                    HubNotice::StallClosed { stall } => ClientEvent::HubStallClosed { stall },
                    // What a character carries changed without this zone's hand (MODES.md
                    // 11.2): taken as any reading of its gear is, nobody waiting for it.
                    HubNotice::Gear { character, reading } => ClientEvent::Worn {
                        id: 0,
                        character,
                        item: 0,
                        result: Ok(reading),
                        tell: false,
                    },
                    HubNotice::HireEnded { hirer, hire } => {
                        ClientEvent::HubHireEnded { hirer, hire }
                    }
                    HubNotice::Party(news) => ClientEvent::HubParty(news),
                    HubNotice::Invited { to, from } => ClientEvent::HubInvited { to, from },
                    HubNotice::Declined { to, by } => ClientEvent::HubDeclined { to, by },
                    HubNotice::Heard {
                        to,
                        channel,
                        from,
                        text,
                    } => ClientEvent::HubHeard {
                        to,
                        channel,
                        from,
                        text,
                    },
                };
                if tx.send(ev).await.is_err() {
                    break;
                }
            }
        });
    }
}
