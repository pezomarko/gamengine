//! What the tests that need a database share: the database, and the bots' accounts in it.

/// The Postgres the tests may wipe, `GM_TEST_DATABASE_URL`. A test that has none asks nothing
/// and passes: at a desk that is said and is well, in a lane (GitHub sets `CI`) it would be
/// green for nothing, so there it fails. (The nightly dungeon job had none from 2026-10-15 to
/// 2026-12-24, and the companions' run "passed" every night in no time.)
#[allow(dead_code)]
pub fn database_url() -> Option<String> {
    let url = std::env::var("GM_TEST_DATABASE_URL").ok();
    if url.is_none() {
        assert!(
            std::env::var_os("CI").is_none(),
            "the lane gives this test no database: set GM_TEST_DATABASE_URL in its job"
        );
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
    }
    url
}

/// A test's stand-in zone says that it lives, as a zone does every five seconds, for as long as
/// the test runs. The hub sends nobody to a zone it has not heard of for fifteen (HUB.md 2),
/// and on a busy machine a test takes longer than that.
#[allow(dead_code)]
pub fn beats(zone: &gm_hub::HubClient) {
    let zone = zone.clone();
    let beat = gm_hub::protocol::HubRequest::Heartbeat {
        players: 0,
        tick_mean_us: 0.0,
        closing: None,
    };
    tokio::spawn(async move {
        while zone.ok(&beat).await.is_ok() {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    });
}

/// `name` is a bot's account from here on, made with this password if it is not there: a
/// preset is made for an account an operator marked as a bot's and for no other (HUB.md 2.1).
/// What `gm-hub --bot-accounts` does, on the test's own database, for the names the tests use.
#[allow(dead_code)]
pub async fn mark(name: &str, password: &str) {
    let url = database_url().expect("the test's database");
    let db = gm_hub::Db::connect(&url).await.expect("database");
    let hash = gm_hub::hub::hash_password(password).expect("a hash");
    db.make_bots(&[gm_hub::names::account_key(name)], &hash)
        .await
        .expect("a bot's account");
}
