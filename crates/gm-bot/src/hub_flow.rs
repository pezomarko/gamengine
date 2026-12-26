//! A bot that plays through the hub (HUB.md): register or log in, pick or create a character,
//! enter a zone with a ticket, travel when told, log out. Used by the handoff acceptance test
//! and by `gm-bot --hub`.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gm_bsp::Bsp;
use gm_core::tick::TickRate;
use gm_hub_proto::protocol::{
    BodyChoice, BuildChoice, EconOp, EconReply, HubRequest, HubResponse, PLACE_NONE, SessionId,
    ZoneTicket,
};
use gm_hub_proto::{HubClient, HubClientError};
use gm_net::transport::client_config;
use quinn::rustls::pki_types::CertificateDer;
use tracing::info;

use crate::bot::{BotConfig, BotExit, BotReport, run_bot_with_token};
use crate::brain::Behaviour;
use crate::world::{Land, World};

#[derive(Clone, Debug)]
pub struct HubFlowConfig {
    pub hub: SocketAddr,
    pub hub_cert_der: Vec<u8>,
    pub email: String,
    pub password: String,
    /// Register first (the account may already exist: then log in).
    pub register: bool,
    pub character: String,
    /// Preset for a character that does not exist yet.
    pub preset: String,
    pub zone: String,
    /// After this many seconds in the first zone, ask to travel to `travel_to`.
    pub travel_after: Option<Duration>,
    pub travel_to: Option<String>,
    /// Where `<map>.bsp` files live (the bot predicts against the zone's map).
    pub maps_dir: PathBuf,
    /// A land a zone may run on (docs/WORLD.md 5), by the name a zone's `Welcome` gives it
    /// (its directory's): in that zone the bot stands on the land, with the ways and the
    /// leash it was given, instead of loading a map of that name.
    pub land: Option<(String, Arc<Land>)>,
    pub bot: BotConfig,
    /// Total play time before logging out; zero = do not enter a zone at all.
    pub play: Duration,
    /// List the character for hire at this price first (ECONOMY.md 11).
    pub list_for_hire: Option<i64>,
    /// Hire this many avatars from the tavern, in its order, before entering (the character
    /// pays; slots it has already filled are not hired again).
    pub hire: usize,
    /// Keep the stall: whatever the character carries that can be worn and is not, is put
    /// up for sale at this price as it comes to hand (ITEMS.md 7).
    pub sell_at: Option<Ask>,
    /// In a trade the zone opened: offer one thing the character carries, and accept when
    /// the other side offers this much coin or more (PARTY.md 9).
    pub trade_for: Option<Ask>,
}

/// What a bot asks for a thing it sells: one number whatever the thing is (a gate's), or
/// what the content says the thing is worth (the play stack's sellers: ECONOMY.md 12.2,
/// the one price ladder; `ItemContent::worth`).
#[derive(Clone, Debug)]
pub enum Ask {
    Silver(i64),
    Ladder(std::sync::Arc<gm_content::items::ItemContent>),
}

impl Ask {
    /// The ask for `item`; `None`: the ladder has no price for it, and it is not sold.
    pub fn of(&self, item: &gm_hub_proto::protocol::ItemSummary) -> Option<i64> {
        match self {
            Ask::Silver(price) => Some(*price),
            Ask::Ladder(items) => {
                let parts = item.components.iter().map(|(_, m)| m.as_str());
                items.worth(&item.template, parts, item.quantity)
            }
        }
    }
}

/// A character made as the creation screen makes one (START.md 3): the body, and what the
/// content suggests with it.
#[derive(Clone, Debug, Default)]
pub struct Newborn {
    /// The body's key (`soldier`, `elder`, ...).
    pub body: String,
    /// The control style; `None`: the one the body is offered first.
    pub mode: Option<gm_core::vocab::Mode>,
}

impl Newborn {
    /// The body's suggested spread and element, no actives (a player's have none).
    fn choice(&self, pack: &gm_core::build::ContentPack) -> anyhow::Result<BodyChoice> {
        let def = pack.bodies.iter().find(|b| b.key == self.body);
        let def = def.ok_or_else(|| {
            let keys: Vec<&str> = pack.bodies.iter().map(|b| b.key.as_str()).collect();
            anyhow::anyhow!("no body {:?}: {}", self.body, keys.join(", "))
        })?;
        Ok(BodyChoice {
            body: def.key.clone(),
            mode: self.mode.unwrap_or(def.mode),
            attributes: def.suggested,
            aspects: def.element.map_or(
                gm_core::matrix::Aspects::NONE,
                gm_core::matrix::Aspects::one,
            ),
            actives: Vec::new(),
        })
    }
}

/// A task that ends when this is dropped.
struct Keeper(tokio::task::JoinHandle<()>);

impl Drop for Keeper {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Timings of the round trip (HUB.md 5).
#[derive(Clone, Debug, Default)]
pub struct HubFlowReport {
    pub login_ms: f64,
    pub enter_ms: f64,
    pub travel_ms: f64,
    pub logout_ms: f64,
    pub zones: Vec<String>,
    pub reports: Vec<BotReport>,
    pub character: i64,
    /// The names of the avatars in the character's squad when it entered (COMPANIONS.md
    /// 3.3), and what it held and had passed when it logged out.
    pub squad: Vec<String>,
    pub coin: i64,
    pub items: Vec<String>,
    pub trials: Vec<String>,
}

fn load_map(dir: &Path, map: &str) -> anyhow::Result<Arc<Bsp>> {
    let path = dir.join(format!("{map}.bsp"));
    Ok(Arc::new(Bsp::load(&path).map_err(|e| {
        anyhow::anyhow!("loading {}: {e}", path.display())
    })?))
}

/// Register or log in. The hub hashes eight passwords at a time and answers `Busy` to the
/// ninth (HUB.md 3): a swarm waits its turn.
async fn login(hub: &HubClient, cfg: &HubFlowConfig) -> anyhow::Result<SessionId> {
    let mut register = cfg.register;
    for attempt in 0..200u32 {
        let req = if register {
            HubRequest::Register {
                email: cfg.email.clone(),
                password: cfg.password.clone(),
            }
        } else {
            HubRequest::Login {
                email: cfg.email.clone(),
                password: cfg.password.clone(),
            }
        };
        match hub.request(&req).await {
            Ok(HubResponse::Session { session, .. }) => return Ok(session),
            Ok(other) => anyhow::bail!("unexpected login answer {other:?}"),
            Err(HubClientError::Refused(gm_hub_proto::protocol::HubError::Taken)) if register => {
                register = false;
            }
            Err(HubClientError::Refused(gm_hub_proto::protocol::HubError::Busy)) => {
                tokio::time::sleep(Duration::from_millis(100 + (attempt % 7) as u64 * 40)).await;
            }
            Err(e) => return Err(e.into()),
        }
    }
    anyhow::bail!("the hub stayed busy")
}

/// Connect to the zone a ticket names and play until the bot exits.
async fn play_ticket(
    ticket: &ZoneTicket,
    cfg: &HubFlowConfig,
    name: &str,
    run_for: Duration,
) -> anyhow::Result<(BotReport, BotExit, String)> {
    let bind: SocketAddr = if ticket.addr.is_ipv4() {
        "0.0.0.0:0".parse().unwrap()
    } else {
        "[::]:0".parse().unwrap()
    };
    let mut endpoint = quinn::Endpoint::client(bind)?;
    endpoint.set_default_client_config(client_config(&[CertificateDer::from(
        ticket.cert_der.clone(),
    )])?);
    let token = bitcode::encode(&ticket.token);
    let bot = BotConfig {
        name: name.to_string(),
        ..cfg.bot.clone()
    };
    let maps_dir = cfg.maps_dir.clone();
    let land = cfg.land.clone();
    let (report, exit, map) = run_bot_with_token(
        &endpoint,
        ticket.addr,
        bot,
        token,
        move |map| match &land {
            Some((name, land)) if name == map => Ok(World::Land(land.clone())),
            _ => load_map(&maps_dir, map).map(World::Map),
        },
        tokio::time::sleep(run_for),
    )
    .await?;
    endpoint.wait_idle().await;
    Ok((report, exit, map))
}

/// The whole trip: login → zone → (travel →) logout.
pub async fn run_hub_flow(cfg: HubFlowConfig) -> anyhow::Result<HubFlowReport> {
    flow(cfg, None).await
}

/// The same trip by a character that, if it does not exist yet, is made of a body instead
/// of `cfg.preset`: a player's own.
pub async fn run_newcomer_flow(
    cfg: HubFlowConfig,
    newborn: Newborn,
) -> anyhow::Result<HubFlowReport> {
    flow(cfg, Some(newborn)).await
}

async fn flow(cfg: HubFlowConfig, newborn: Option<Newborn>) -> anyhow::Result<HubFlowReport> {
    let mut out = HubFlowReport::default();
    let t0 = Instant::now();
    let hub = HubClient::connect_with_cert(cfg.hub, cfg.hub_cert_der.clone()).await?;
    let session = login(&hub, &cfg).await?;
    out.login_ms = t0.elapsed().as_secs_f64() * 1000.0;

    let characters = match hub.request(&HubRequest::Characters { session }).await? {
        HubResponse::Characters(c) => c,
        other => anyhow::bail!("unexpected characters answer {other:?}"),
    };
    let character = match characters.iter().find(|c| c.name == cfg.character) {
        Some(c) => c.id,
        None => {
            let build = match &newborn {
                None => BuildChoice::Preset(cfg.preset.clone()),
                Some(n) => match hub.request(&HubRequest::Content { session }).await? {
                    HubResponse::Content { pack, .. } => BuildChoice::Body(n.choice(&pack)?),
                    other => anyhow::bail!("unexpected content answer {other:?}"),
                },
            };
            match hub
                .request(&HubRequest::CreateCharacter {
                    session,
                    name: cfg.character.clone(),
                    build,
                })
                .await?
            {
                HubResponse::Character(c) => c.id,
                other => anyhow::bail!("unexpected create answer {other:?}"),
            }
        }
    };
    out.character = character;
    let econ = |op: EconOp| HubRequest::Econ {
        session,
        character,
        op,
    };
    if let Some(price) = cfg.list_for_hire {
        hub.request(&econ(EconOp::HireList { price })).await?;
        info!(character = %cfg.character, price, "listed for hire");
    }
    if cfg.hire > 0 {
        let have = match hub.request(&econ(EconOp::Squad)).await? {
            HubResponse::Econ(EconReply::Squad(s)) => s,
            other => anyhow::bail!("unexpected squad answer {other:?}"),
        };
        let tavern = match hub.request(&econ(EconOp::Tavern)).await? {
            HubResponse::Econ(EconReply::Tavern(t)) => t,
            other => anyhow::bail!("unexpected tavern answer {other:?}"),
        };
        let mut hired = have.len();
        for entry in tavern {
            if hired >= cfg.hire {
                break;
            }
            if have.iter().any(|h| h.character == entry.character) {
                continue;
            }
            // Its own account's avatars and a full squad are refused; the next one then.
            match hub
                .request(&econ(EconOp::Hire {
                    avatar: entry.character,
                    price: entry.price,
                }))
                .await
            {
                Ok(_) => {
                    info!(avatar = %entry.name, price = entry.price, "hired");
                    hired += 1;
                }
                Err(HubClientError::Refused(why)) => {
                    info!(avatar = %entry.name, "not hired: {why}");
                }
                Err(e) => return Err(e.into()),
            }
        }
    }
    if let HubResponse::Econ(EconReply::Squad(s)) = hub.request(&econ(EconOp::Squad)).await? {
        out.squad = s.into_iter().map(|h| h.name).collect();
    }
    if cfg.play.is_zero() {
        hub.ok(&HubRequest::Logout { session }).await?;
        hub.close();
        return Ok(out);
    }

    let t1 = Instant::now();
    let ticket = match hub
        .request(&HubRequest::Enter {
            session,
            character,
            zone: cfg.zone.clone(),
        })
        .await?
    {
        HubResponse::Ticket(t) => t,
        other => anyhow::bail!("unexpected enter answer {other:?}"),
    };
    info!(zone = %ticket.zone, addr = %ticket.addr, "ticket");
    // A keeper lists what it carries. Nothing can be listed before the stall stands, and
    // things come to hand later: it looks twice a second, for as long as it plays. What
    // was refused is tried again only every ten seconds (a thing that can never be listed
    // must not spend the account's requests), and the task ends with this function
    // however that ends.
    let _keeper = cfg.sell_at.clone().map(|ask_for| {
        let hub = hub.clone();
        Keeper(tokio::spawn(async move {
            let ask = |op: EconOp| HubRequest::Econ {
                session,
                character,
                op,
            };
            let mut refused: std::collections::HashMap<i64, Instant> =
                std::collections::HashMap::new();
            loop {
                tokio::time::sleep(Duration::from_millis(500)).await;
                let Ok(HubResponse::Econ(EconReply::Holder { items, .. })) =
                    hub.request(&ask(EconOp::Inventory)).await
                else {
                    continue;
                };
                // What can be worn, and every stack (MODES.md 11.4: the quartermaster),
                // the cheapest first; what the ladder has no price for is not sold.
                let mut wares: Vec<(i64, &gm_hub_proto::protocol::ItemSummary)> = items
                    .iter()
                    .filter(|i| !i.worn && (i.place != PLACE_NONE || i.cap > 0))
                    .filter_map(|i| Some((ask_for.of(i)?, i)))
                    .collect();
                wares.sort_by_key(|(price, item)| (*price, item.id));
                for (price, item) in wares {
                    if refused
                        .get(&item.id)
                        .is_some_and(|at| at.elapsed() < Duration::from_secs(10))
                    {
                        continue;
                    }
                    let list = EconOp::StallList {
                        item: item.id,
                        price,
                    };
                    match hub.request(&ask(list)).await {
                        Ok(HubResponse::Econ(EconReply::Id(listing))) => {
                            info!(item = item.id, template = %item.template, listing, price, "listed");
                        }
                        other => {
                            tracing::debug!(item = item.id, "not listed yet: {other:?}");
                            refused.insert(item.id, Instant::now());
                        }
                    }
                }
            }
        }))
    });
    // A trader sells in the window the zone opens: one thing it carries, for the coin it
    // wants. It looks at the trade twice a second, as a person's window does once.
    let (trades_tx, mut trades_rx) = tokio::sync::mpsc::unbounded_channel::<i64>();
    let _trader = cfg.trade_for.clone().map(|ask_for| {
        let hub = hub.clone();
        Keeper(tokio::spawn(async move {
            let ask = |op: EconOp| HubRequest::Econ {
                session,
                character,
                op,
            };
            while let Some(trade) = trades_rx.recv().await {
                let mut offered = false;
                // What it wants for the thing it offered; nothing accepts before that.
                let mut want = i64::MAX;
                for _ in 0..240 {
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    let Ok(HubResponse::Econ(EconReply::TradeView {
                        state,
                        version,
                        wait_ms,
                        mine,
                        theirs,
                        ..
                    })) = hub.request(&ask(EconOp::TradeView { trade })).await
                    else {
                        continue;
                    };
                    if state != gm_hub_proto::protocol::TRADE_OPEN {
                        let how = if state == gm_hub_proto::protocol::TRADE_COMMITTED {
                            "committed"
                        } else {
                            "called off"
                        };
                        info!(trade, how, "trade over");
                        break;
                    }
                    if !offered {
                        // The newest thing it carries (whoever runs the bot knows which
                        // that is), a part or a made thing before any stack (a kill's
                        // bandage is newer than its parts); until the hub has taken the
                        // offer, nothing is accepted, and a bot with nothing to offer
                        // accepts nothing.
                        if let Ok(HubResponse::Econ(EconReply::Holder { items, .. })) =
                            hub.request(&ask(EconOp::Inventory)).await
                            && let Some((price, item)) = items
                                .iter()
                                .filter(|i| !i.worn)
                                .filter_map(|i| Some((ask_for.of(i)?, i)))
                                .max_by_key(|(_, i)| (i.cap == 0, i.id))
                        {
                            let offer = EconOp::TradeOfferItem {
                                trade,
                                item: item.id,
                            };
                            offered = hub.request(&ask(offer)).await.is_ok();
                            want = price;
                            info!(trade, item = item.id, template = %item.template, done = offered, "offered");
                        } else {
                            info!(trade, "nothing to offer");
                        }
                        continue;
                    }
                    if theirs.coin >= want && wait_ms == 0 && !mine.accepted && !mine.items.is_empty() {
                        let accept = EconOp::TradeAccept { trade, version };
                        let answer = hub.request(&ask(accept)).await;
                        info!(trade, coin = theirs.coin, "accepted: {answer:?}");
                    }
                }
            }
        }))
    });
    let name = cfg.character.clone();
    let mut remaining = cfg.play;
    let first_run = cfg.travel_after.unwrap_or(cfg.play).min(cfg.play);
    let new = matches!(cfg.bot.behaviour, Behaviour::Journey | Behaviour::Home);
    let mut bot_cfg = cfg.clone();
    bot_cfg.bot.social.trades = Some(trades_tx);
    bot_cfg.bot.travel_to = cfg.travel_to.clone();
    bot_cfg.bot.travel_after_ticks = cfg
        .travel_after
        // (A newcomer travels when it is done: for it this is the most it may take.)
        .filter(|_| !new)
        .map(|d| (d.as_secs_f64() * TickRate::COMBAT.hz() as f64) as u32)
        .unwrap_or(0);
    let (report, exit, map) =
        play_ticket(&ticket, &bot_cfg, &name, first_run + Duration::from_secs(5)).await?;
    out.enter_ms = t1.elapsed().as_secs_f64() * 1000.0 - first_run.as_secs_f64() * 1000.0;
    out.enter_ms = out.enter_ms.max(0.0);
    out.zones.push(format!("{}:{}", ticket.zone, map));
    out.reports.push(report);
    // (A newcomer leaves when it is done; the time it was allowed here is not added to what
    // it has in the next zone.)
    remaining = remaining.saturating_sub(if !new {
        first_run
    } else if cfg.travel_after.is_none() {
        t1.elapsed()
    } else {
        t1.elapsed().max(first_run)
    });
    // (Once by its own asking; and once more when a zone takes it home, START.md 5.)
    let mut exit = exit;
    while let BotExit::Travel(next) = exit {
        let t2 = Instant::now();
        let mut no_travel = bot_cfg.clone();
        no_travel.bot.travel_to = None;
        no_travel.bot.travel_after_ticks = 0;
        let (report, then, map) = play_ticket(&next, &no_travel, &name, remaining).await?;
        out.travel_ms = t2.elapsed().as_secs_f64() * 1000.0 - remaining.as_secs_f64() * 1000.0;
        out.travel_ms = out.travel_ms.max(0.0);
        out.zones.push(format!("{}:{}", next.zone, map));
        out.reports.push(report);
        remaining = remaining.saturating_sub(t2.elapsed());
        exit = then;
    }
    drop(_keeper);
    drop(_trader);
    // What the trip left the character with.
    if let HubResponse::Econ(EconReply::Holder { coin, items }) =
        hub.request(&econ(EconOp::Inventory)).await?
    {
        out.coin = coin;
        out.items = items
            .into_iter()
            // A material is named `layer/name` already.
            .flat_map(|i| i.components.into_iter().map(|(_, material)| material))
            .collect();
    }
    if let HubResponse::Trials(t) = hub
        .request(&HubRequest::Trials { session, character })
        .await?
    {
        out.trials = t.into_iter().map(|(key, _)| key).collect();
    }
    let t3 = Instant::now();
    hub.ok(&HubRequest::Logout { session }).await?;
    out.logout_ms = t3.elapsed().as_secs_f64() * 1000.0;
    hub.close();
    Ok(out)
}
