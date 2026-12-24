//! A preset is made for an account an operator marked as a bot's and for no other (HUB.md
//! 2.1): what `gm-hub --bot-accounts` does, on the test's own database, for the names the
//! tests use.

/// `name` is a bot's account from here on, made with this password if it is not there.
pub async fn mark(name: &str, password: &str) {
    let url = std::env::var("GM_TEST_DATABASE_URL").expect("the test's database");
    let db = gm_hub::Db::connect(&url).await.expect("database");
    let hash = gm_hub::hub::hash_password(password).expect("a hash");
    db.make_bots(&[gm_hub::names::account_key(name)], &hash)
        .await
        .expect("a bot's account");
}
