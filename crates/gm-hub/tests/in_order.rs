//! One order, on the hub's books (START.md 5, "In order"): a fought stage's pass is written
//! only when every fought stage before it is behind the character. One that comes too early
//! leaves no trace of itself: no pass, no coin, no thing, no cell, no Essence. Needs
//! `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it it is skipped.

use std::path::Path;

use gm_core::build::{ContentPack, Reward};
use gm_core::tick::TickRate;
use gm_hub::Db;
use gm_hub::economy::Economy;
use gm_hub::ladder::Passed;

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

/// The tests that wipe the database run one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Books {
    db: Db,
    econ: Economy,
    pack: ContentPack,
    items: gm_content::items::ItemContent,
}

async fn setup() -> Option<Books> {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return None;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let pack = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let econ = Economy::new(db.pool().clone())
        .with_stacks(&items)
        .with_ladder(&pack);
    Some(Books {
        db,
        econ,
        pack,
        items,
    })
}

impl Books {
    async fn account(&self, name: &str, bot: bool) -> i64 {
        sqlx::query_scalar(
            "insert into accounts (email, password_hash, bot) values ($1, 'x', $2) returning id",
        )
        .bind(name)
        .bind(bot)
        .fetch_one(self.db.pool())
        .await
        .unwrap()
    }

    /// A character of `account` with a sword in hand, which an Essence can wake in.
    async fn character(&self, account: i64, name: &str) -> i64 {
        let id: i64 = sqlx::query_scalar(
            "insert into characters (account_id, name, name_key, build) \
             values ($1, $2, lower($2), '{}'::jsonb) returning id",
        )
        .bind(account)
        .bind(name)
        .fetch_one(self.db.pool())
        .await
        .unwrap();
        let parts = ["core/iron".to_string(), "frame/oak".to_string()];
        let sword = self.econ.grant_item(id, "sword", &parts, None).await;
        sqlx::query("insert into worn (character_id, slot, item_id) values ($1, 'weapon', $2)")
            .bind(id)
            .bind(sword.unwrap())
            .execute(self.db.pool())
            .await
            .unwrap();
        id
    }

    /// A zone's report, of a fight whose every pass would wake the Essence.
    async fn pass(&self, character: i64, trial: &str) -> Passed {
        let form_of = |template: &str| (template == "sword").then(|| "break_armor".to_string());
        self.econ
            .pass_trial(character, trial, "dungeon", 30, |_| None, form_of)
            .await
            .unwrap()
    }

    /// Everything a pass could have left behind of a character.
    async fn trace(&self, character: i64) -> (Vec<String>, i64, i64, i64, Option<String>, u8) {
        let count = |sql: &'static str| {
            let rows = sqlx::query_scalar::<_, i64>(sql).bind(character);
            async move { rows.fetch_one(self.db.pool()).await.unwrap() }
        };
        let passes =
            sqlx::query_scalar("select trial from trials where character_id = $1 order by 1")
                .bind(character)
                .fetch_all(self.db.pool())
                .await
                .unwrap();
        let essence = sqlx::query_scalar("select essence_form from characters where id = $1")
            .bind(character)
            .fetch_one(self.db.pool())
            .await
            .unwrap();
        (
            passes,
            count(
                "select count(*) from coin_ledger l join holders h on h.id = l.to_holder \
                 where h.character_id = $1",
            )
            .await,
            count(
                "select count(*) from item_moves m join holders h on h.id = m.to_holder \
                 where h.character_id = $1",
            )
            .await,
            count("select count(*) from journey_paid where character_id = $1").await,
            essence,
            self.econ.gear(character, &self.items).await.unwrap().locked,
        )
    }

    /// The fought stages' trials, in the journey's order.
    fn fought(&self) -> Vec<String> {
        let stages = self.pack.stages.iter();
        let fought = stages.filter(|s| self.pack.fought(s));
        fought.map(|s| s.trial.clone()).collect()
    }
}

/// Every pass ahead of the one that is due, at every step of the way: refused, naming the
/// stage that comes first, and not a row of it anywhere. The one that is due is then
/// written and paid as ever.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_early_pass_writes_nothing_and_the_order_is_as_it_was() {
    let _database = DATABASE.lock().await;
    let Some(books) = setup().await else { return };
    let account = books.account("vesna", false).await;
    let me = books.character(account, "Vesna").await;
    let fought = books.fought();
    assert_eq!(fought, ["yard", "gate", "hall", "antechamber", "warden"]);
    let mut paid = Vec::new();
    for (i, due) in fought.iter().enumerate() {
        let before = books.trace(me).await;
        let mut early: Vec<&str> = fought[i + 1..].iter().map(String::as_str).collect();
        if due != "warden" {
            // The Warden's role trials are of the same fight.
            early.extend(["warden_leader", "warden_vanguard", "warden_striker"]);
        }
        for trial in early {
            let passed = books.pass(me, trial).await;
            let refused = Passed {
                waits_for: Some(due.clone()),
                ..Passed::default()
            };
            assert_eq!(passed, refused, "{trial} before {due}");
        }
        assert_eq!(books.trace(me).await, before, "something of it was written");
        let passed = books.pass(me, due).await;
        assert!(passed.first && passed.waits_for.is_none(), "{due}");
        paid.push((due.as_str(), passed.paid.coin));
        // Reported again it is the pass it was.
        let again = books.pass(me, due).await;
        assert!(!again.first && again.waits_for.is_none(), "{due} again");
        assert_eq!(again.paid, passed.paid);
    }
    assert_eq!(
        paid,
        [
            ("yard", 1),
            ("gate", 0),
            ("hall", 2),
            ("antechamber", 0),
            ("warden", 0)
        ]
    );
    // An act has no turn: the first blow comes when it comes.
    let arrival = books.pass(me, "arrival").await;
    assert!(arrival.first && arrival.waits_for.is_none());
    assert!(books.pass(me, "warden_leader").await.first);
    assert_eq!(books.econ.audit().await.unwrap(), 0);
}

/// The order is a character's own: an account's second walks it from the start, whatever
/// the first has behind it; so does a bot's, but for what an operator wrote for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn everybody_walks_it_for_himself() {
    let _database = DATABASE.lock().await;
    let Some(books) = setup().await else { return };
    let account = books.account("two", false).await;
    let first = books.character(account, "First").await;
    for trial in books.fought() {
        assert!(books.pass(first, &trial).await.first);
    }
    let second = books.character(account, "Second").await;
    let early = books.pass(second, "warden").await;
    assert_eq!(early.waits_for.as_deref(), Some("yard"));
    assert_eq!(early.paid, Reward::default());
    let yard = books.pass(second, "yard").await;
    assert_eq!((yard.first, yard.paid.coin), (true, 0));
    assert_eq!(yard.coin_went_to.as_deref(), Some("First"));

    // The stack's bots (HUB.md 2.1): the journey `play.sh` writes for them is behind them,
    // and one nothing was written for is asked like anybody.
    let bots = books.account("bots", true).await;
    let passed = books.character(bots, "Passed").await;
    sqlx::query(
        "insert into trials (character_id, trial, zone, secs) \
         select $1, t, 'play.sh', 0 from unnest($2::text[]) t",
    )
    .bind(passed)
    .bind(
        [
            "arrival",
            "yard",
            "gate",
            "hall",
            "antechamber",
            "warden",
            "rite",
        ]
        .map(String::from),
    )
    .execute(books.db.pool())
    .await
    .unwrap();
    let again = books.pass(passed, "warden").await;
    assert!(!again.first && again.waits_for.is_none());
    assert!(books.pass(passed, "warden_leader").await.first);
    let bare = books.character(bots, "Bare").await;
    let early = books.pass(bare, "gate").await;
    assert_eq!(early.waits_for.as_deref(), Some("yard"));
}
