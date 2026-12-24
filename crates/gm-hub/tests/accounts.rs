//! What an account may be called, over the hub protocol (HUB.md 4): a plain name and an
//! address, one account whatever the capitals, a sentence for each refusal, and one answer
//! to every login that fails. Needs `GM_TEST_DATABASE_URL`; without it the tests are skipped.

use std::path::Path;

use gm_core::tick::TickRate;
use gm_hub::protocol::{AccountId, HubError, HubRequest, HubResponse};
use gm_hub::{Db, HubClient, HubClientError, HubConfig, HubKey};
use gm_net::transport::{Identity, hub_server_config};

const CONTENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");

/// The tests share one database: one at a time.
static DATABASE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Stand {
    db: Db,
    addr: std::net::SocketAddr,
    cert: Vec<u8>,
}

/// A wiped database and a hub on it; `None` without `GM_TEST_DATABASE_URL`.
async fn stand_up(auth_per_minute: f64) -> Option<Stand> {
    let Ok(url) = std::env::var("GM_TEST_DATABASE_URL") else {
        eprintln!("SKIPPED: set GM_TEST_DATABASE_URL to a Postgres this test may wipe");
        return None;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let content = gm_content::load_dir(Path::new(CONTENT), TickRate::COMBAT).expect("content");
    let items = gm_content::items::load_items(Path::new(CONTENT)).expect("items");
    let identity = Identity::generate(&[gm_hub::HUB_SERVER_NAME, "localhost"]).unwrap();
    let cert = identity.cert_der().to_vec();
    let endpoint = quinn::Endpoint::server(
        hub_server_config(&identity).unwrap(),
        "127.0.0.1:0".parse().unwrap(),
    )
    .unwrap();
    let addr = endpoint.local_addr().unwrap();
    let cfg = HubConfig {
        zone_secret: "accounts-test-secret".into(),
        content,
        key: HubKey::generate(),
        session_secs: 3600,
        auth_per_minute,
        accounts_per_day: 5,
        econ_per_second: 1000.0,
        party_sweep: std::time::Duration::from_millis(300),
        party_away: std::time::Duration::from_secs(2),
        items,
        looks: gm_content::looks::Looks::load_dir(Path::new(CONTENT)).expect("looks"),
        max_coin_grant: 500,
        models_dir: std::env::temp_dir().join(format!("gm-hub-accounts-{}", std::process::id())),
        ingest: gm_hub::IngestMode::InProcess(gm_ingest::in_process),
        ingest_timeout: gm_hub::models::INGEST_TIMEOUT,
        start_zone: None,
        blurbs: Vec::new(),
    };
    tokio::spawn(gm_hub::run(
        cfg,
        db.clone(),
        endpoint,
        std::future::pending(),
    ));
    Some(Stand { db, addr, cert })
}

const PASSWORD: &str = "correct horse battery";

/// The account a request opened a session of, or why not.
async fn ask(client: &HubClient, req: HubRequest) -> Result<AccountId, HubError> {
    match client.request(&req).await {
        Ok(HubResponse::Session { account, .. }) => Ok(account),
        Err(HubClientError::Refused(e)) => Err(e),
        other => panic!("{other:?}"),
    }
}

async fn register(client: &HubClient, name: &str) -> Result<AccountId, HubError> {
    let (email, password) = (name.into(), PASSWORD.into());
    ask(client, HubRequest::Register { email, password }).await
}

async fn login(client: &HubClient, name: &str, password: &str) -> Result<AccountId, HubError> {
    let (email, password) = (name.into(), password.into());
    ask(client, HubRequest::Login { email, password }).await
}

async fn connect(stand: &Stand) -> HubClient {
    HubClient::connect_with_cert(stand.addr, stand.cert.clone())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plain_name_and_an_address_are_accounts_whatever_the_capitals() {
    let _one = DATABASE.lock().await;
    let Some(stand) = stand_up(1000.0).await else {
        return;
    };
    let client = connect(&stand).await;
    let plain = register(&client, " Pezo ").await.unwrap();
    let address = register(&client, "Walker3@GM.test").await.unwrap();
    let long = register(&client, "action-sorceress-235959@stage.test")
        .await
        .unwrap();
    assert!(plain != address && address != long);
    for (name, account) in [
        ("pezo", plain),
        ("PEZO", plain),
        ("walker3@gm.test", address),
        (" WALKER3@gm.TEST", address),
        ("action-sorceress-235959@stage.test", long),
    ] {
        assert_eq!(login(&client, name, PASSWORD).await, Ok(account), "{name}");
        assert_eq!(
            register(&client, name).await,
            Err(HubError::Taken),
            "{name}"
        );
    }
    // The part before the @ is another name.
    assert!(register(&client, "walker3").await.is_ok());

    // A row of before the rule, which no plain name could be: found as it is.
    sqlx::query("update accounts set email = $1 where id = $2")
        .bind("željko o'neil+x@example.com".replace(' ', ""))
        .bind(address)
        .execute(stand.db.pool())
        .await
        .unwrap();
    assert_eq!(
        login(&client, "Željkoo'neil+x@example.com", PASSWORD).await,
        Ok(address)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_name_is_told_what_is_wrong_with_it() {
    let _one = DATABASE.lock().await;
    let Some(stand) = stand_up(1000.0).await else {
        return;
    };
    let client = connect(&stand).await;
    let address = format!("{}@example.com", "a".repeat(250));
    for (name, says) in [
        ("ab", "An account name needs at least 3 characters."),
        (
            &*"a".repeat(33),
            "That account name is too long: 32 characters at most.",
        ),
        (
            &*address,
            "That account name is too long: 254 characters at most.",
        ),
        (
            "two words",
            "An account name has no spaces in it. Use . _ or - instead.",
        ),
        (
            "a+b",
            "An account name cannot have + in it. Use letters a to z, digits and . _ - @",
        ),
        (
            "nul\0",
            "An account name cannot have \\u{0} in it. Use letters a to z, digits and . _ - @",
        ),
    ] {
        assert_eq!(
            register(&client, name).await,
            Err(HubError::Invalid(says.into())),
            "{name:?}"
        );
    }
    let rows: i64 = sqlx::query_scalar("select count(*) from accounts")
        .fetch_one(stand.db.pool())
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_login_says_the_same_whatever_was_wrong() {
    let _one = DATABASE.lock().await;
    let Some(stand) = stand_up(1000.0).await else {
        return;
    };
    let client = connect(&stand).await;
    register(&client, "pezo").await.unwrap();
    let endless = "a".repeat(4000);
    for name in [
        "pezo",
        "nobody",
        "no@body.test",
        "",
        "ab",
        "two words",
        "a+b",
        "nul\0",
        &*endless,
    ] {
        assert_eq!(
            login(&client, name, "not the password").await,
            Err(HubError::Credentials),
            "{name:?}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_that_cannot_be_is_a_try_like_any_other() {
    let _one = DATABASE.lock().await;
    let Some(stand) = stand_up(2.0).await else {
        return;
    };
    let client = connect(&stand).await;
    let mut answers = Vec::new();
    for _ in 0..4 {
        answers.push(login(&client, "two words", PASSWORD).await);
    }
    assert_eq!(answers[0], Err(HubError::Credentials));
    assert_eq!(answers[3], Err(HubError::Busy), "{answers:?}");
}

/// An address makes so many accounts a day and no more, however slowly it asks (ECONOMY.md
/// 9.2: whatever an account is given is given again to the next one). Only an account that
/// was made counts: not a name that is taken, nor one that cannot be; and whoever has one
/// logs in as ever.
#[tokio::test(flavor = "multi_thread")]
async fn an_address_makes_so_many_accounts_a_day() {
    let _one = DATABASE.lock().await;
    let Some(stand) = stand_up(1000.0).await else {
        return;
    };
    let client = connect(&stand).await;
    assert!(register(&client, "walker1").await.is_ok());
    for n in 2..=5 {
        assert_eq!(register(&client, "walker1").await, Err(HubError::Taken));
        assert!(register(&client, "a name").await.is_err());
        assert!(
            register(&client, &format!("walker{n}")).await.is_ok(),
            "{n}"
        );
    }
    let more = "Too many new accounts were made from here today. Try again tomorrow.";
    let more = Err(HubError::Invalid(more.into()));
    // From another connection as well: it is the address that is counted.
    assert_eq!(register(&client, "walker6").await, more);
    assert_eq!(register(&connect(&stand).await, "walker6").await, more);
    assert!(login(&client, "walker1", PASSWORD).await.is_ok());
    let made: i64 = sqlx::query_scalar("select count(*) from accounts")
        .fetch_one(stand.db.pool())
        .await
        .unwrap();
    assert_eq!(made, 5);
}
