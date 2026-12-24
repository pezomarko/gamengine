//! Accounts and sessions (HUB.md 2): registering, logging in and out; and the accounts
//! that are bots' (HUB.md 2.1).

use gm_hub_proto::names::{ADDRESS_MOST, account_key, check_account};

use super::*;
use crate::words;

/// The end of a bot's account's name (HUB.md 2.1). It makes nobody a bot, the mark on the
/// account does: these names are kept from everybody outside this machine, and the
/// operator's command takes no other.
const BOTS_DOMAIN: &str = "@bots.test";

/// `gm-hub --bot-accounts`: these accounts are bots', and `password` is theirs. One that is
/// not there is made. A name outside the bots' domain is refused, and nothing is done: it
/// would shut a person out of the account.
pub async fn bot_accounts(db: &Db, names: &[String], password: &str) -> anyhow::Result<()> {
    let mut keys = Vec::with_capacity(names.len());
    for name in names {
        let key = check_account(name).map_err(|why| anyhow::anyhow!("{name:?}: {why:?}"))?;
        anyhow::ensure!(
            key.ends_with(BOTS_DOMAIN),
            "{name:?} is not a name in {BOTS_DOMAIN}"
        );
        keys.push(key);
    }
    anyhow::ensure!(
        password.len() >= 8,
        "the bots' password has 8 characters or more"
    );
    db.make_bots(&keys, &hash_password(password)?).await?;
    Ok(())
}

/// A password as it is kept (HUB.md 3.8).
pub fn hash_password(password: &str) -> Result<String, HubError> {
    let mut salt = [0u8; 16];
    rand::fill(&mut salt);
    Argon2::default()
        .hash_password_with_salt(password.as_bytes(), &salt)
        .map(|h: PasswordHash| h.to_string())
        .map_err(|_| HubError::Internal)
}

/// `HubRequest::Register`.
pub(super) async fn register(
    hub: &Arc<Hub>,
    remote: SocketAddr,
    email: String,
    password: String,
) -> Result<HubResponse, HubError> {
    if !hub.auth_allowed(remote.ip()) {
        return Err(HubError::Busy);
    }
    let email = check_account(&email).map_err(|fault| HubError::Invalid(words::account(fault)))?;
    if password.chars().count() < 8 || password.len() > 256 {
        return Err(HubError::Invalid(
            gm_words::w(gm_words::W::SaidPasswordLengthText).into(),
        ));
    }
    // Before anybody is looked up: the answer does not say whose names are taken.
    if email.ends_with(BOTS_DOMAIN) && !own_machine(remote.ip()) {
        return Err(HubError::Credentials);
    }
    let _permit = hub.hashing.try_acquire().map_err(|_| HubError::Busy)?;
    if !hub.account_allowed(remote.ip()) {
        info!(%remote, "an address made its accounts for today");
        return Err(HubError::Invalid(
            gm_words::w(gm_words::W::SaidAccountTooManyText).into(),
        ));
    }
    let made = make_account(hub, &email, password).await;
    if made.is_err() {
        hub.account_not_made(remote.ip());
    }
    let account = made?;
    let session = hub.new_session(account);
    info!(%email, account, "registered");
    Ok(HubResponse::Session { session, account })
}

/// The account `email` with the hash of `password`.
async fn make_account(
    hub: &Arc<Hub>,
    email: &str,
    password: String,
) -> Result<AccountId, HubError> {
    let hash = tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|_| HubError::Internal)??;
    hub.db.create_account(email, &hash).await
}

/// `HubRequest::Login`.
pub(super) async fn login(
    hub: &Arc<Hub>,
    remote: SocketAddr,
    email: String,
    password: String,
) -> Result<HubResponse, HubError> {
    if !hub.auth_allowed(remote.ip()) {
        return Err(HubError::Busy);
    }
    // No rule but the lookup: a name that could not be registered is a name nobody has.
    // A name nobody registered costs what a wrong password costs: the answer's
    // time does not say which accounts exist.
    let email = account_key(&email);
    // (Neither is ever stored, and Postgres refuses a text with a NUL.)
    let found = if email.len() > ADDRESS_MOST || email.contains('\0') {
        None
    } else {
        hub.db.account_by_email(&email).await?
    };
    // A bot's account is nobody's outside this machine, whatever the password (HUB.md 2.1).
    let (account, hash) = match found {
        Some((account, hash, bot)) if !bot || own_machine(remote.ip()) => (Some(account), hash),
        _ => (None, hub.decoy_hash.clone()),
    };
    let _permit = hub.hashing.try_acquire().map_err(|_| HubError::Busy)?;
    let ok = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .map_err(|_| HubError::Internal)?;
    let Some(account) = account.filter(|_| ok) else {
        return Err(HubError::Credentials);
    };
    // A banned account is told why and until when (ANTICHEAT.md 6), after the
    // password: the reason is the account's own business.
    hub.conduct.check(account).await?;
    let session = hub.new_session(account);
    // A ban that landed between the check and the session ends the session.
    if let Err(e) = hub.conduct.check(account).await {
        hub.state
            .lock()
            .unwrap()
            .sessions
            .retain(|_, s| s.account != account);
        return Err(e);
    }
    Ok(HubResponse::Session { session, account })
}

/// `HubRequest::Logout`.
pub(super) async fn logout(hub: &Arc<Hub>, session: SessionId) -> Result<HubResponse, HubError> {
    let account = hub.session_account(session)?;
    let others = {
        let mut st = hub.state.lock().unwrap();
        st.sessions.remove(&session);
        st.sessions.values().any(|s| s.account == account)
    };
    // The account is logged in somewhere else too: that client's play goes on.
    if others {
        return Ok(HubResponse::Ok);
    }
    // Characters still in a zone are kicked there and go offline here.
    let rows = hub.db.characters_of(account).await?;
    let in_zone: Vec<(CharacterId, ZoneId)> = rows
        .iter()
        .filter(|r| r.location_kind == "zone")
        .filter_map(|r| r.location_zone.clone().map(|z| (r.id, z)))
        .collect();
    // Characters in a live zone are saved and taken offline by that zone when it
    // handles the kick; everything else (transits, orphans) goes offline here.
    hub.db.offline_not_in_zone(account).await?;
    for (character, zone) in in_zone {
        hub.notify(
            &zone,
            HubNotice::Kick {
                character,
                reason: "logged out".into(),
            },
        )
        .await;
    }
    Ok(HubResponse::Ok)
}
