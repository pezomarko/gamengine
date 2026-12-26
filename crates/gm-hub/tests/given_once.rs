//! What the journey gives, it gives once (ECONOMY.md 9.2; the review of 2026-12-24, E-01 and
//! E-06): before the Yard nothing leaves a character; a stage's coin is paid once an account;
//! the tavern's burn is never nothing. Needs `GM_TEST_DATABASE_URL`; without it the tests are
//! skipped.

mod bots;

use std::path::Path;
use std::time::Duration;

use gm_core::build::{Reward, locked};
use gm_core::tick::TickRate;
use gm_hub::Db;
use gm_hub::economy::{EconError, Economy, TradeStatus};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
/// `said.yard_first` of the words table.
const YARD_FIRST: &str = "That opens after the Yard. Beat the Sparring Master there first.";

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A wiped database and an economy that knows the shipped content's stacks and stages, as the
/// hub's does; `None` without `GM_TEST_DATABASE_URL`.
async fn setup() -> Option<Economy> {
    let url = bots::database_url()?;
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let pack = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let mut econ = Economy::new(db.pool().clone())
        .with_stacks(&items)
        .with_ladder(&pack);
    econ.trade_cooldown = Duration::ZERO;
    econ.trades_need_a_zone = false;
    Some(econ)
}

async fn account(econ: &Economy, name: &str) -> i64 {
    sqlx::query_scalar("insert into accounts (email, password_hash) values ($1, 'x') returning id")
        .bind(name.to_lowercase())
        .fetch_one(econ.pool())
        .await
        .unwrap()
}

/// A character of `account`, which has passed nothing.
async fn character(econ: &Economy, account: i64, name: &str) -> i64 {
    sqlx::query_scalar(
        "insert into characters (account_id, name, name_key, build) \
         values ($1, $2, lower($2), '{}'::jsonb) returning id",
    )
    .bind(account)
    .bind(name)
    .fetch_one(econ.pool())
    .await
    .unwrap()
}

/// A character of an account of its own.
async fn alone(econ: &Economy, name: &str) -> i64 {
    let account = account(econ, name).await;
    character(econ, account, name).await
}

async fn pass(econ: &Economy, character: i64, trial: &str) -> gm_hub::ladder::Passed {
    econ.pass_trial(character, trial, "town", 30, |_| None)
        .await
        .unwrap()
}

/// What a character carries: its silver, and each thing's template and count.
async fn carries(econ: &Economy, character: i64) -> (i64, Vec<(String, u32)>) {
    let (coin, items) = econ.inventory(character).await.unwrap();
    let mut things: Vec<_> = items
        .into_iter()
        .map(|i| (i.template, i.quantity))
        .collect();
    things.sort();
    (coin, things)
}

/// Every way coin or a thing leaves a character for somebody else, asked by one that carries
/// what each needs: refused in one sentence before the Yard, nothing moved and the purse
/// whole; the smith and the forge open all the while; and each open once the Yard is passed.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn before_the_yard_nothing_leaves_a_character() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    // Somebody past the Yard, with a stall that sells and buys, a contract to be carried and
    // itself for hire: the other end of every door.
    let other = alone(&econ, "Ana").await;
    pass(&econ, other, "yard").await;
    econ.grant_coin(other, 100, 0).await.unwrap();
    let stall = econ.stall_open(other, "town", 0, 0).await.unwrap();
    let oak = [(other, "frame/oak".to_string())];
    let oak = econ.grant_components("town", &oak, 0).await.unwrap()[0];
    let listing = econ.stall_list(other, "town", oak, 2).await.unwrap();
    let order = econ.buy_order_post(other, "core/tin", 1, 5).await.unwrap();
    let carry = econ.contract_post(other, "dungeon", 5, 2).await.unwrap();
    econ.hire_list(other, 2).await.unwrap();

    // One made a moment ago, of another account: 20 silver, a part, a made thing, kits.
    let new = alone(&econ, "Bran").await;
    econ.grant_coin(new, 20, 0).await.unwrap();
    let part = [(new, "core/tin".to_string())];
    let part = econ.grant_components("town", &part, 0).await.unwrap()[0];
    let made = ["core/tin".to_string(), "frame/oak".to_string()];
    let sword = econ.grant_item(new, "sword", &made, None).await.unwrap();
    let kits = econ.grant_stack(new, "kit", 3).await.unwrap();
    econ.stall_open(new, "town", 9, 9).await.unwrap();
    let guild = econ.guild_create("Lovers of Oak", new).await.unwrap();
    let chest = econ.chest_create(guild, 0, 8).await.unwrap();
    let trade = econ.trade_open(new, other).await.unwrap();

    let econ = &econ;
    let doors = |hired: bool| async move {
        let mut said: Vec<(&str, Result<(), EconError>)> = Vec::new();
        let hire = econ.hire(new, other, 3, Some(2), |_| true).await;
        said.push(("hire", hire.map(|_| ())));
        let offer = econ.trade_offer_item(trade, new, sword).await;
        said.push(("offer in a trade", offer));
        let coin = econ.trade_set_coin(trade, new, 2).await;
        said.push(("coin in a trade", coin));
        let stored = econ.storage_deposit(new, kits).await;
        said.push(("storage", stored));
        let bought = econ.stall_buy(new, "town", stall, listing, 2).await;
        said.push(("buy at a stall", bought));
        let posted = econ.buy_order_post(new, "core/iron", 1, 2).await;
        said.push(("post an order", posted.map(|_| ())));
        let filled = econ.buy_order_fill(new, order, part).await;
        said.push(("fill an order", filled));
        let wanted = econ.contract_post(new, "dungeon", 1, 0).await;
        said.push(("post a contract", wanted.map(|_| ())));
        let carried = econ.contract_accept(new, carry, &[new]).await;
        said.push(("accept a contract", carried));
        if !hired {
            // (Asked before the Yard only: the thing is in the trade afterwards.)
            let listed = econ.stall_list(new, "town", sword, 1).await;
            said.push(("list at a stall", listed.map(|_| ())));
            let chested = econ.chest_deposit(new, chest, part).await;
            said.push(("a guild's chest", chested));
            let dropped = econ.drop_item(new, part, "town").await;
            said.push(("the ground", dropped));
        }
        said
    };

    let before = carries(econ, new).await;
    let shut = Err(EconError::State(YARD_FIRST.into()));
    let open: Vec<_> = doors(false)
        .await
        .into_iter()
        .filter(|(_, r)| *r != shut)
        .collect();
    assert!(
        open.is_empty(),
        "open to one who has not passed the Yard: {open:?}"
    );
    assert_eq!(carries(econ, new).await, before);
    // Its side of the trade is empty, and stays so: no coin is no coin; it may be given to.
    econ.trade_set_coin(trade, new, 0).await.unwrap();
    econ.trade_set_coin(trade, other, 3).await.unwrap();
    let version = econ.trade_version(trade).await.unwrap();
    econ.trade_accept(trade, new, version).await.unwrap();
    let gift = econ.trade_accept(trade, other, version).await;
    assert_eq!(gift, Ok(TradeStatus::Committed));
    assert_eq!(carries(econ, new).await.0, 23);

    // The smith and the forge are no other person: open.
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let mount = econ.smith_buy(new, "frame/oak", 5).await.unwrap();
    let fee = items
        .craft_fee("dagger", ["core/tin", "frame/oak"])
        .unwrap();
    let dagger = econ.forge(new, "dagger", &[part, mount], &items, fee).await;
    let dagger = dagger.unwrap();
    econ.decompose(new, dagger).await.unwrap();

    // Past the Yard every door is open. (Another trade: that one is done; another part: that
    // one is forged.)
    pass(econ, new, "yard").await;
    econ.grant_coin(new, 20, 0).await.unwrap();
    let trade = econ.trade_open(new, other).await.unwrap();
    let part = [(new, "core/tin".to_string())];
    let part = econ.grant_components("town", &part, 0).await.unwrap()[0];
    econ.hire(new, other, 3, Some(2), |_| true).await.unwrap();
    econ.trade_offer_item(trade, new, sword).await.unwrap();
    econ.trade_set_coin(trade, new, 2).await.unwrap();
    econ.storage_deposit(new, kits).await.unwrap();
    econ.stall_buy(new, "town", stall, listing, 2)
        .await
        .unwrap();
    econ.buy_order_post(new, "core/iron", 1, 2).await.unwrap();
    econ.buy_order_fill(new, order, part).await.unwrap();
    econ.contract_post(new, "dungeon", 1, 0).await.unwrap();
    econ.contract_accept(new, carry, &[new]).await.unwrap();
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// The stack's own bots (the accounts an operator marked, HUB.md 2.1) have walked nowhere:
/// the Yard is not asked of them, whatever the account is called.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_bot_is_not_asked_for_the_yard() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    let mara = account(&econ, "mara@example.test").await;
    let seller = character(&econ, mara, "Mara").await;
    econ.stall_open(seller, "town", 0, 0).await.unwrap();
    let kits = econ.grant_stack(seller, "kit", 1).await.unwrap();
    let shut = Err(EconError::State(YARD_FIRST.into()));
    assert_eq!(econ.stall_list(seller, "town", kits, 1).await, shut);
    sqlx::query("update accounts set bot = true where id = $1")
        .bind(mara)
        .execute(econ.pool())
        .await
        .unwrap();
    assert!(econ.stall_list(seller, "town", kits, 1).await.is_ok());
}

/// A stage's coin is paid once an account: the first character to pass is paid; the second
/// passes, has the cell the stage opens, the kits and the shot, and no coin, and is told who
/// had it; another account is paid its own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stage_s_coin_is_paid_once_an_account() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    let reward = |trial: &str| {
        econ.ladder
            .iter()
            .find(|s| s.trial == trial)
            .unwrap()
            .reward
    };
    let (yard, hall) = (reward("yard"), reward("hall"));
    assert!(
        yard.coin > 0 && hall.coin > 0 && hall.kits > 0,
        "stages that pay"
    );
    let one = account(&econ, "one").await;
    let first = character(&econ, one, "Ana").await;
    let second = character(&econ, one, "Bran").await;
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");

    let paid = pass(&econ, first, "yard").await;
    assert_eq!((paid.first, paid.paid), (true, yard));
    assert_eq!(paid.coin_went_to, None);
    let paid = pass(&econ, second, "yard").await;
    let nothing = Reward::default();
    assert_eq!(
        (paid.first, paid.paid),
        (true, nothing),
        "the account was paid"
    );
    assert_eq!(paid.coin_went_to.as_deref(), Some("Ana"));
    // The report again, its first answer lost: the same is said.
    let again = pass(&econ, second, "yard").await;
    assert_eq!((again.first, again.paid), (false, nothing));
    assert_eq!(again.coin_went_to.as_deref(), Some("Ana"));
    assert_eq!(carries(&econ, second).await.0, 0);
    // What the stage opens is the character's own all the same.
    let cells = econ.gear(second, &items).await.unwrap().locked;
    assert_eq!(cells & locked::SECOND, 0);

    // The Hall's kits are each one's: only the coin is the account's.
    let kits = |r: Reward| Reward { coin: 0, ..r };
    for who in [first, second] {
        assert_eq!(pass(&econ, who, "gate").await.paid, nothing);
    }
    assert_eq!(pass(&econ, first, "hall").await.paid, hall_of(hall));
    assert_eq!(pass(&econ, second, "hall").await.paid, kits(hall_of(hall)));
    let had = carries(&econ, second).await;
    assert_eq!(had, (0, vec![("kit".to_string(), hall.kits as u32)]));

    // Another account's character is paid; and of two that pass in one moment, one.
    let two = account(&econ, "two").await;
    let (mira, luka) = (
        character(&econ, two, "Mira").await,
        character(&econ, two, "Luka").await,
    );
    let both = tokio::join!(pass(&econ, mira, "yard"), pass(&econ, luka, "yard"));
    assert!(both.0.first && both.1.first);
    assert_eq!(both.0.paid.coin + both.1.paid.coin, yard.coin);
    let told = [both.0.coin_went_to, both.1.coin_went_to];
    let had = if both.0.paid.coin > 0 { "Mira" } else { "Luka" };
    assert_eq!(told.iter().flatten().collect::<Vec<_>>(), [had]);

    let ledger: Vec<(i64, i64)> = sqlx::query_as(
        "select c.account_id, l.ref from coin_ledger l join holders h on h.id = l.to_holder \
         join characters c on c.id = h.character_id where l.reason = 'journey' order by 1, 2",
    )
    .fetch_all(econ.pool())
    .await
    .unwrap();
    assert_eq!(ledger, [(one, 2), (one, 4), (two, 2)]);
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// What the Hall pays a character that carries nothing and holds no firearm.
fn hall_of(reward: Reward) -> Reward {
    Reward {
        ammo: false,
        ..reward
    }
}

/// The tavern's burn is thirty per cent rounded up: no hire is free of it, however small.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_hire_is_free_of_the_burn() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    let hirer = alone(&econ, "Ana").await;
    pass(&econ, hirer, "yard").await;
    econ.grant_coin(hirer, 1_000, 0).await.unwrap();
    for (i, (price, burns)) in [(1, 1), (2, 1), (3, 1), (4, 2), (9, 3), (10, 3), (150, 45)]
        .into_iter()
        .enumerate()
    {
        let avatar = alone(&econ, &format!("Avatar{i}")).await;
        econ.hire_list(avatar, price).await.unwrap();
        let (_, burned) = econ
            .hire(hirer, avatar, 16, Some(price), |_| true)
            .await
            .unwrap();
        assert_eq!(burned, burns, "of {price}");
        assert_eq!(carries(&econ, avatar).await.0, price - burns);
    }
    assert_eq!(econ.audit().await.unwrap(), 0);
}

/// Who gets up at the dungeon's door has the bandages he used again, up to what a character
/// starts with (START.md 5, 2026-12-25), and no more than he used: nothing for what he gave
/// away, nothing twice, nothing for a bound character, and no coin.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_dungeon_s_door_gives_back_the_bandages_that_were_used() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    let kits = async |id: i64| {
        let (_, things) = carries(&econ, id).await;
        things
            .iter()
            .find(|(t, _)| t == "kit")
            .map_or(0, |(_, n)| *n)
    };
    let uses = async |id: i64, n: u32| {
        let stack: i64 = sqlx::query_scalar(
            "select i.id from items i join holders h on h.id = i.holder_id \
             where h.character_id = $1 and i.template = 'kit'",
        )
        .bind(id)
        .fetch_one(econ.pool())
        .await
        .unwrap();
        econ.consume(id, stack, n).await.unwrap();
    };
    let ana = alone(&econ, "Ana").await;
    let purse = carries(&econ, ana).await.0;
    econ.grant_stack(ana, "kit", 3).await.unwrap();
    assert_eq!(
        econ.risen_at_the_door(ana, 3).await.unwrap(),
        0,
        "none used"
    );
    uses(ana, 2).await;
    assert_eq!(econ.risen_at_the_door(ana, 3).await.unwrap(), 2);
    assert_eq!(kits(ana).await, 3);
    uses(ana, 3).await;
    assert_eq!(econ.risen_at_the_door(ana, 3).await.unwrap(), 3);
    assert_eq!(econ.risen_at_the_door(ana, 3).await.unwrap(), 0, "once");
    // The Hall's refill is for the same ones: not both.
    for before in ["yard", "gate"] {
        pass(&econ, ana, before).await;
    }
    uses(ana, 3).await;
    pass(&econ, ana, "hall").await;
    assert_eq!(kits(ana).await, 3);
    let took = sqlx::query("delete from items where template = 'kit'");
    took.execute(econ.pool()).await.unwrap();
    assert_eq!(
        econ.risen_at_the_door(ana, 3).await.unwrap(),
        0,
        "gone, and not by his use"
    );
    // One who bought more than he started with is filled no further than that.
    let bran = alone(&econ, "Bran").await;
    econ.grant_stack(bran, "kit", 5).await.unwrap();
    uses(bran, 4).await;
    assert_eq!(econ.risen_at_the_door(bran, 3).await.unwrap(), 2);
    // Bound: the start is behind him.
    let mira = alone(&econ, "Mira").await;
    econ.grant_stack(mira, "kit", 3).await.unwrap();
    uses(mira, 1).await;
    sqlx::query("insert into trials (character_id, trial, zone, secs) values ($1, 'rite', 'x', 0)")
        .bind(mira)
        .execute(econ.pool())
        .await
        .unwrap();
    assert_eq!(econ.risen_at_the_door(mira, 3).await.unwrap(), 0);
    assert_eq!(carries(&econ, bran).await.0, purse);
}

/// The Hall's things are a refill, not a gift (ECONOMY.md 12.1): the kits up to the stage's
/// three, the shot of the firearm in hand up to one full stack; who carries that much is
/// given none, and nothing is taken.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_hall_refills_and_adds_nothing_beyond() {
    let _database = DATABASE.lock().await;
    let Some(econ) = setup().await else { return };
    let hall = econ.ladder.iter().find(|s| s.trial == "hall").unwrap();
    assert_eq!((hall.reward.kits, hall.reward.ammo), (3, true));
    let coin = hall.reward.coin;
    let musket = ["core/tin".to_string(), "frame/oak".to_string()];
    let ammo_of = |template: &str| (template == "musket").then(|| "ball".to_string());
    // What each comes with, what it is given, what it leaves with: kits and balls.
    for (name, came, given, left) in [
        ("Ana", (3, 30), (0, false), (3, 30)),
        ("Bran", (1, 12), (2, true), (3, 30)),
        ("Mira", (0, 0), (3, true), (3, 30)),
        ("Luka", (5, 29), (0, true), (5, 30)),
    ] {
        let id = alone(&econ, name).await;
        for (stack, n) in [("kit", came.0), ("ball", came.1)] {
            if n > 0 {
                econ.grant_stack(id, stack, n).await.unwrap();
            }
        }
        let gun = econ.grant_item(id, "musket", &musket, None).await.unwrap();
        sqlx::query("insert into worn (character_id, slot, item_id) values ($1, 'weapon', $2)")
            .bind(id)
            .bind(gun)
            .execute(econ.pool())
            .await
            .unwrap();
        for before in ["yard", "gate"] {
            pass(&econ, id, before).await;
        }
        let passed = econ
            .pass_trial(id, "hall", "dungeon", 60, ammo_of)
            .await
            .unwrap();
        let (kits, ammo) = given;
        assert_eq!(passed.paid, Reward { coin, kits, ammo }, "{name}");
        let (_, things) = carries(&econ, id).await;
        let count = |t: &str| things.iter().find(|(x, _)| x == t).map_or(0, |(_, n)| *n);
        assert_eq!((count("kit"), count("ball")), left, "{name}");
    }
    assert_eq!(econ.audit().await.unwrap(), 0);
}
