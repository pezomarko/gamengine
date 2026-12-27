//! Postgres through sqlx (HUB.md 4). Every character move is one transaction; the schema's
//! check constraint keeps "exactly one place" true even if a code path is wrong.

use std::time::Duration;

use gm_core::build::Build;
use gm_words::{W, w};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{AssertSqlSafe, Postgres, Row, Transaction};

use gm_hub_proto::protocol::{
    AccountId, CharacterId, CharacterState, CharacterSummary, HubError, LocationSummary,
    MAX_CHARACTERS_PER_ACCOUNT, PLACE_NAMES, PLACES, TRANSIT_ABANDON_SECS, ZoneId,
};

#[derive(Clone)]
pub struct Db {
    pool: PgPool,
}

/// A character row as the hub reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct CharacterRow {
    pub id: CharacterId,
    pub account_id: AccountId,
    pub name: String,
    pub build: Build,
    pub location_kind: String,
    pub location_zone: Option<String>,
    pub transit_to: Option<String>,
    pub transit_age_secs: Option<f64>,
    /// The zone whose map `position` is on; `None` = no saved position.
    pub pos_zone: Option<String>,
    /// The last zone entered that stands behind no door (HUB.md 3.12): where a traveller
    /// sent to a map that two zones play goes.
    pub home_zone: Option<String>,
    pub position: [f32; 3],
    pub yaw: f32,
    pub viewport: i16,
    pub play_seconds: i32,
    /// The model the character wears (MODELS.md 6.1), whatever its status.
    pub model: Option<Vec<u8>>,
    /// The templates worn in its three places (ITEMS.md 2), empty for nothing.
    pub worn: [String; PLACES],
    /// The trials it has passed, by key (START.md 5): its journey.
    pub passed: Vec<String>,
    /// The number of `build` (MATRIX.md 25.2): every write of the build raises it.
    pub build_seq: u64,
}

impl CharacterRow {
    pub fn summary(&self) -> CharacterSummary {
        CharacterSummary {
            id: self.id,
            name: self.name.clone(),
            build: self.build.clone(),
            location: match (
                self.location_kind.as_str(),
                &self.location_zone,
                &self.transit_to,
            ) {
                ("zone", Some(z), _) => LocationSummary::Zone(z.clone()),
                ("transit", Some(from), Some(to)) => LocationSummary::Transit {
                    from: from.clone(),
                    to: to.clone(),
                },
                _ => LocationSummary::Offline,
            },
            last_zone: self.pos_zone.clone(),
            play_seconds: self.play_seconds.max(0) as u32,
            model: self.model.clone().and_then(|m| m.try_into().ok()),
            worn: self.worn.clone(),
            journey: self.journey(),
        }
    }

    /// Where it stands on its journey (START.md 5): bound when the rite is passed.
    pub fn journey(&self) -> gm_hub_proto::protocol::Journey {
        gm_hub_proto::protocol::Journey {
            bound: self.bound(),
            passed: self.passed.clone(),
        }
    }

    /// The rite has fixed its build (MATRIX.md 25).
    pub fn bound(&self) -> bool {
        self.passed.iter().any(|t| t == gm_net::control::RITE)
    }

    pub fn state(&self) -> CharacterState {
        CharacterState {
            build: self.build.clone(),
            zone: self.pos_zone.clone(),
            position: self.position,
            yaw: self.yaw,
            viewport: self.viewport.clamp(0, 255) as u8,
            play_seconds: self.play_seconds.max(0) as u32,
        }
    }
}

/// What `Db::retire_places` did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retired {
    /// The places of so many characters were cleared, and the mark written.
    Cleared(u64),
    /// The mark stood: done before, nothing cleared.
    Before,
    /// So many characters play in the zone or are on the way into it: nothing done.
    Playing(u64),
}

fn internal(e: sqlx::Error) -> HubError {
    tracing::error!("database: {e}");
    HubError::Internal
}

fn row_to_character(r: &sqlx::postgres::PgRow) -> Result<CharacterRow, HubError> {
    let build_json: serde_json::Value = r.try_get("build").map_err(internal)?;
    let build: Build = serde_json::from_value(build_json).map_err(|e| {
        tracing::error!("stored build does not parse: {e}");
        HubError::Internal
    })?;
    Ok(CharacterRow {
        id: r.try_get("id").map_err(internal)?,
        account_id: r.try_get("account_id").map_err(internal)?,
        name: r.try_get("name").map_err(internal)?,
        build,
        location_kind: r.try_get("location_kind").map_err(internal)?,
        location_zone: r.try_get("location_zone").map_err(internal)?,
        transit_to: r.try_get("transit_to").map_err(internal)?,
        transit_age_secs: r.try_get("transit_age_secs").map_err(internal)?,
        pos_zone: r.try_get("pos_zone").map_err(internal)?,
        home_zone: r.try_get("home_zone").map_err(internal)?,
        position: [
            r.try_get("pos_x").map_err(internal)?,
            r.try_get("pos_y").map_err(internal)?,
            r.try_get("pos_z").map_err(internal)?,
        ],
        yaw: r.try_get("yaw").map_err(internal)?,
        viewport: r.try_get("viewport").map_err(internal)?,
        play_seconds: r.try_get("play_seconds").map_err(internal)?,
        model: r.try_get("model").map_err(internal)?,
        build_seq: r.try_get::<i64, _>("build_seq").map_err(internal)?.max(0) as u64,
        worn: {
            // One column a place (EQUIPMENT.md 5), named `worn_<place>`.
            let mut worn: [String; PLACES] = Default::default();
            for (i, name) in PLACE_NAMES.iter().enumerate() {
                worn[i] = r
                    .try_get::<Option<String>, _>(format!("worn_{name}").as_str())
                    .map_err(internal)?
                    .unwrap_or_default();
            }
            worn
        },
        passed: r.try_get("passed").map_err(internal)?,
    })
}

/// A character's columns, with the template worn in each place as `worn_<place>` (a
/// scalar subquery a place, EQUIPMENT.md 5: twelve of them).
fn character_columns() -> String {
    let mut cols = String::from(
        "id, account_id, name, build, build_seq, location_kind, location_zone, transit_to, \
         extract(epoch from (now() - transit_since))::float8 as transit_age_secs, \
         pos_zone, home_zone, pos_x, pos_y, pos_z, yaw, viewport, play_seconds, model, \
         array(select t.trial from trials t where t.character_id = characters.id \
         order by t.trial) as passed",
    );
    for name in PLACE_NAMES {
        cols.push_str(&format!(
            ", (select i.template from worn w join items i on i.id = w.item_id \
             where w.character_id = characters.id and w.slot = '{name}') as worn_{name}"
        ));
    }
    cols
}

impl Db {
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    pub async fn connect(url: &str) -> anyhow::Result<Db> {
        let pool = PgPoolOptions::new()
            .max_connections(16)
            .acquire_timeout(Duration::from_secs(10))
            .connect(url)
            .await?;
        Ok(Db { pool })
    }

    /// Embedded migrations, in order; refuses an unknown newer schema.
    pub async fn migrate(&self) -> anyhow::Result<()> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        Ok(())
    }

    /// Drop every row (tests).
    pub async fn wipe(&self) -> anyhow::Result<()> {
        sqlx::query("truncate party_invites, party_members, parties, worn, mod_log, bans, reputation, reports, flags, aim_reports, aim_weeks, replay_participants, replays, kills, trials, model_events, model_holders, models, item_moves, coin_ledger, trade_items, trades, listings, buy_orders, stalls, contract_sellers, contracts, guild_members, guilds, hires, hire_listings, item_components, items, holders, characters, accounts, zones_log, hub_marks restart identity cascade")
            .execute(&self.pool)
            .await?;
        // The cascade empties `holders` too; the two singletons come back at zero.
        sqlx::query("insert into holders (kind) values ('source'), ('sink')")
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn create_account(
        &self,
        email: &str,
        password_hash: &str,
    ) -> Result<AccountId, HubError> {
        let r =
            sqlx::query("insert into accounts (email, password_hash) values ($1, $2) returning id")
                .bind(email)
                .bind(password_hash)
                .fetch_one(&self.pool)
                .await;
        match r {
            Ok(row) => row.try_get("id").map_err(internal),
            Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(HubError::Taken),
            Err(e) => Err(internal(e)),
        }
    }

    /// These accounts are bots' (HUB.md 2.1), with this password: made where they are not
    /// there, marked, all of them or none. An operator's command and nothing else.
    pub async fn make_bots(&self, emails: &[String], password_hash: &str) -> Result<(), HubError> {
        sqlx::query(
            "insert into accounts (email, password_hash, bot) \
             select distinct e, $2, true from unnest($1::text[]) as e \
             on conflict (email) do update set bot = true, password_hash = excluded.password_hash",
        )
        .bind(emails)
        .bind(password_hash)
        .execute(&self.pool)
        .await
        .map_err(internal)?;
        Ok(())
    }

    /// Whether an operator marked the account as a bot's.
    pub async fn is_bot(&self, account: AccountId) -> Result<bool, HubError> {
        sqlx::query_scalar("select bot from accounts where id = $1")
            .bind(account)
            .fetch_one(&self.pool)
            .await
            .map_err(internal)
    }

    /// `(id, password_hash, bot)` for an email.
    pub async fn account_by_email(
        &self,
        email: &str,
    ) -> Result<Option<(AccountId, String, bool)>, HubError> {
        let row = sqlx::query("select id, password_hash, bot from accounts where email = $1")
            .bind(email)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.map(|r| {
            Ok((
                r.try_get("id").map_err(internal)?,
                r.try_get("password_hash").map_err(internal)?,
                r.try_get("bot").map_err(internal)?,
            ))
        })
        .transpose()
    }

    pub async fn characters_of(&self, account: AccountId) -> Result<Vec<CharacterRow>, HubError> {
        let rows = sqlx::query(AssertSqlSafe(format!(
            "select {} from characters where account_id = $1 order by id",
            character_columns()
        )))
        .bind(account)
        .fetch_all(&self.pool)
        .await
        .map_err(internal)?;
        rows.iter().map(row_to_character).collect()
    }

    /// Characters that are in `zone`: what its room is counted by. Whoever is on the way
    /// is not counted: a ticket nobody uses would hold a seat, for as long as somebody
    /// cared to ask for one. Two that race for the last seat are told apart at the zone's
    /// own door, which gives back the one it cannot take (`release`).
    /// Characters in `zone`, not counting `except` (the one asking: a character whose last
    /// stay the zone has not yet given back is its own room, and `begin_enter` says Busy
    /// for it, which a client retries; Full it would not).
    pub async fn zone_population(
        &self,
        zone: &ZoneId,
        except: CharacterId,
    ) -> Result<i64, HubError> {
        sqlx::query(
            "select count(*) as n from characters where location_kind = 'zone' and location_zone = $1 and id <> $2",
        )
        .bind(zone)
        .bind(except)
        .fetch_one(&self.pool)
        .await
        .map_err(internal)?
        .try_get("n")
        .map_err(internal)
    }

    /// `zone` has no body for a character it claimed: the character is offline again, as
    /// it came. Nothing else is written: it never stood there.
    pub async fn release(&self, id: CharacterId, zone: &ZoneId) -> Result<bool, HubError> {
        Ok(sqlx::query(
            "update characters set location_kind = 'offline', location_zone = null, transit_to = null, \
             transit_since = null, updated = now() where id = $1 and location_kind = 'zone' and location_zone = $2",
        )
        .bind(id)
        .bind(zone)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected()
            > 0)
    }

    /// Transits whose ticket can no longer be used go offline: the client never arrived.
    /// (A handoff that was not claimed is put right by the zone it left, sooner than this.)
    pub async fn sweep_transits(&self, older_than_secs: u64) -> Result<u64, HubError> {
        Ok(sqlx::query(
            "update characters set location_kind = 'offline', location_zone = null, transit_to = null, \
             transit_since = null, updated = now() where location_kind = 'transit' \
             and extract(epoch from (now() - transit_since)) > $1",
        )
        .bind(older_than_secs as f64)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected())
    }

    pub async fn character(&self, id: CharacterId) -> Result<Option<CharacterRow>, HubError> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "select {} from characters where id = $1",
            character_columns()
        )))
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(internal)?;
        row.as_ref().map(row_to_character).transpose()
    }

    /// A character by its name exactly as written (an operator's commands).
    pub async fn character_by_name(&self, name: &str) -> Result<Option<CharacterId>, HubError> {
        let row = sqlx::query("select id from characters where name = $1")
            .bind(name)
            .fetch_optional(&self.pool)
            .await
            .map_err(internal)?;
        row.map(|r| r.try_get("id").map_err(internal)).transpose()
    }

    /// The saved places of a zone whose map is retired, cleared once (an operator's command,
    /// the switch-over's: HUB.md 3.11): every character whose place is in `zone` has none
    /// after it, and enters where a character that has been nowhere does; its journey, its
    /// bag, its coin and its bind are its own still. The first run writes the mark
    /// `places_retired:<zone>` in the same transaction; a run after it clears nothing (what
    /// the land saved under the same id since is a land's place). Refused, with nothing
    /// written, while anybody plays in the zone or is on the way into it.
    pub async fn retire_places(&self, zone: &str) -> Result<Retired, HubError> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        let playing: i64 = sqlx::query_scalar(
            "select count(*) from characters where location_zone = $1 or transit_to = $1",
        )
        .bind(zone)
        .fetch_one(&mut *tx)
        .await
        .map_err(internal)?;
        if playing > 0 {
            return Ok(Retired::Playing(playing as u64));
        }
        let marked = sqlx::query("insert into hub_marks (key) values ($1) on conflict do nothing")
            .bind(format!("places_retired:{zone}"))
            .execute(&mut *tx)
            .await
            .map_err(internal)?
            .rows_affected();
        if marked == 0 {
            return Ok(Retired::Before);
        }
        let cleared = sqlx::query(
            "update characters set pos_zone = null, pos_x = 0, pos_y = 0, pos_z = 0, yaw = 0, \
             updated = now() where pos_zone = $1",
        )
        .bind(zone)
        .execute(&mut *tx)
        .await
        .map_err(internal)?
        .rows_affected();
        tx.commit().await.map_err(internal)?;
        Ok(Retired::Cleared(cleared))
    }

    /// Where an offline character stands when it next enters (an operator's command): its
    /// saved position, in `zone`. `false`: it is not offline, and nothing was changed.
    pub async fn place(
        &self,
        id: CharacterId,
        zone: &str,
        at: [f32; 3],
        yaw: f32,
    ) -> Result<bool, HubError> {
        let n = sqlx::query(
            "update characters set pos_zone = $2, pos_x = $3, pos_y = $4, pos_z = $5, yaw = $6, \
             updated = now() where id = $1 and location_kind = 'offline'",
        )
        .bind(id)
        .bind(zone)
        .bind(at[0])
        .bind(at[1])
        .bind(at[2])
        .bind(yaw)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected();
        Ok(n == 1)
    }

    /// `name_key` is the name's skeleton (`gm_hub_proto::names`): unique, so that no two
    /// names can be told apart only by a second look.
    pub async fn create_character(
        &self,
        account: AccountId,
        name: &str,
        name_key: &str,
        build: &Build,
    ) -> Result<CharacterRow, HubError> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        // Lock the account so concurrent creations cannot pass the cap together.
        sqlx::query("select id from accounts where id = $1 for update")
            .bind(account)
            .execute(&mut *tx)
            .await
            .map_err(internal)?;
        let count: i64 = sqlx::query("select count(*) from characters where account_id = $1")
            .bind(account)
            .fetch_one(&mut *tx)
            .await
            .map_err(internal)?
            .try_get(0)
            .map_err(internal)?;
        if count >= MAX_CHARACTERS_PER_ACCOUNT {
            return Err(HubError::Invalid(w(W::UiCharactersRoom).into()));
        }
        let build_json = serde_json::to_value(build).map_err(|_| HubError::Internal)?;
        let inserted = sqlx::query(AssertSqlSafe(format!(
            "insert into characters (account_id, name, name_key, build) values ($1, $2, $3, $4) returning {}", character_columns())))
        .bind(account)
        .bind(name)
        .bind(name_key)
        .bind(build_json)
        .fetch_one(&mut *tx)
        .await;
        let row = match inserted {
            Ok(r) => row_to_character(&r)?,
            Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
                return Err(HubError::Taken);
            }
            Err(e) => return Err(internal(e)),
        };
        tx.commit().await.map_err(internal)?;
        Ok(row)
    }

    /// Whether a character has this name or one that looks like it at a glance (its
    /// skeleton, `name_key`): what `create_character` would answer `Taken` to.
    pub async fn name_taken(&self, name: &str, name_key: &str) -> Result<bool, HubError> {
        sqlx::query_scalar(
            "select exists (select 1 from characters where name_key = $1 or lower(name) = lower($2))",
        )
        .bind(name_key)
        .bind(name)
        .fetch_one(&self.pool)
        .await
        .map_err(internal)
    }

    /// `SetBuild` (MATRIX.md 25): the build of a character playing in `zone`, changed while
    /// the rite has not bound it and its body is still `body`. One statement, so that a
    /// rite performed meanwhile wins. `false`: nothing was written (it is bound, it is not
    /// in that zone any more, or its body is another).
    pub async fn set_build_unbound(
        &self,
        id: CharacterId,
        zone: &ZoneId,
        body: u16,
        build: &Build,
    ) -> Result<bool, HubError> {
        let build_json = serde_json::to_value(build).map_err(|_| HubError::Internal)?;
        let n = sqlx::query(
            "update characters set build = $3, updated = now() \
             where id = $1 and location_kind = 'zone' and location_zone = $2 \
             and build->'body' = to_jsonb($4::int) \
             and not exists (select 1 from trials t where t.character_id = characters.id \
             and t.trial = $5)",
        )
        .bind(id)
        .bind(zone)
        .bind(build_json)
        .bind(body as i32)
        .bind(gm_net::control::RITE)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected();
        Ok(n == 1)
    }

    /// Change the build of an offline character (the repair at `Enter`, MATRIX.md 9.1).
    pub async fn set_build(
        &self,
        account: AccountId,
        id: CharacterId,
        build: &Build,
    ) -> Result<(), HubError> {
        let build_json = serde_json::to_value(build).map_err(|_| HubError::Internal)?;
        let n = sqlx::query(
            "update characters set build = $1, updated = now() where id = $2 and account_id = $3 and location_kind = 'offline'",
        )
        .bind(build_json)
        .bind(id)
        .bind(account)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected();
        if n == 0 {
            Err(HubError::NotFound)
        } else {
            Ok(())
        }
    }

    async fn lock_character(
        tx: &mut Transaction<'_, Postgres>,
        id: CharacterId,
    ) -> Result<CharacterRow, HubError> {
        let row = sqlx::query(AssertSqlSafe(format!(
            "select {} from characters where id = $1 for update",
            character_columns()
        )))
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(internal)?
        .ok_or(HubError::NotFound)?;
        row_to_character(&row)
    }

    /// `Enter` (HUB.md 3): the character must be offline, or in a transit older than the
    /// abandon age (then it is moved straight to the zone at its spawn). Marks the character
    /// in transit to `zone` from `offline`; the zone's `Claim` finishes the move.
    pub async fn begin_enter(
        &self,
        account: AccountId,
        id: CharacterId,
        zone: &ZoneId,
    ) -> Result<CharacterRow, HubError> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        let row = Self::lock_character(&mut tx, id).await?;
        if row.account_id != account {
            return Err(HubError::NotFound);
        }
        let abandoned = row.location_kind == "transit"
            && row.transit_age_secs.unwrap_or(0.0) > TRANSIT_ABANDON_SECS as f64;
        if row.location_kind != "offline" && !abandoned {
            return Err(HubError::Busy);
        }
        // A fresh entry has no position in the target zone: spawn there.
        sqlx::query(
            "update characters set location_kind = 'transit', location_zone = $2, transit_to = $2, \
             transit_since = now(), updated = now() where id = $1",
        )
        .bind(id)
        .bind(zone)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
        tx.commit().await.map_err(internal)?;
        Ok(row)
    }

    /// The character's home is `zone` from now on (HUB.md 3.12): it is on its way into a
    /// zone that stands behind no door.
    pub async fn set_home(&self, id: CharacterId, zone: &ZoneId) -> Result<(), HubError> {
        sqlx::query(
            "update characters set home_zone = $2 where id = $1 and home_zone is distinct from $2",
        )
        .bind(id)
        .bind(zone)
        .execute(&self.pool)
        .await
        .map_err(internal)?;
        Ok(())
    }

    /// `Claim` by `zone`: the character must be in transit to that zone. Returns the row as
    /// it was (the state the zone loads) and whether the position belongs to this zone.
    pub async fn claim(&self, id: CharacterId, zone: &ZoneId) -> Result<CharacterRow, HubError> {
        let mut tx = self.pool.begin().await.map_err(internal)?;
        let row = Self::lock_character(&mut tx, id).await?;
        if row.location_kind != "transit" || row.transit_to.as_deref() != Some(zone.as_str()) {
            return Err(HubError::Busy);
        }
        sqlx::query(
            "update characters set location_kind = 'zone', location_zone = $2, transit_to = null, \
             transit_since = null, updated = now() where id = $1",
        )
        .bind(id)
        .bind(zone)
        .execute(&mut *tx)
        .await
        .map_err(internal)?;
        tx.commit().await.map_err(internal)?;
        Ok(row)
    }

    /// `Save` by `zone`: only the zone the character is in may write (HUB.md 3.2). With
    /// `leaving` the character goes offline. The build is not a save's to write
    /// (MATRIX.md 25, since 2026-12-23): `state.build` is ignored, so that what a body
    /// wore in a team zone is never the character's.
    pub async fn save(
        &self,
        id: CharacterId,
        zone: &ZoneId,
        state: &CharacterState,
        leaving: bool,
    ) -> Result<(), HubError> {
        // The zone the character is in may write; so may the origin of a transit that the
        // target never claimed (the ghost timed out). Streams are unordered: a periodic save
        // sent just before a handoff may arrive after it, so only a transit older than 5 s
        // can be reverted (the ghost timeout is 10 s).
        let n = if leaving {
            sqlx::query(
                "update characters set pos_zone = $2, pos_x = $3, pos_y = $4, pos_z = $5, yaw = $6, viewport = $7, \
                 play_seconds = $8, location_kind = 'offline', location_zone = null, transit_to = null, \
                 transit_since = null, updated = now() where id = $1 and location_zone = $2 \
                 and (location_kind = 'zone' or (location_kind = 'transit' \
                 and extract(epoch from (now() - transit_since)) > 5))",
            )
        } else {
            sqlx::query(
                "update characters set pos_zone = $2, pos_x = $3, pos_y = $4, pos_z = $5, yaw = $6, viewport = $7, \
                 play_seconds = $8, location_kind = 'zone', transit_to = null, transit_since = null, \
                 updated = now() where id = $1 and location_zone = $2 and (location_kind = 'zone' or (location_kind = 'transit' \
                 and extract(epoch from (now() - transit_since)) > 5))",
            )
        }
        .bind(id)
        .bind(zone)
        .bind(state.position[0])
        .bind(state.position[1])
        .bind(state.position[2])
        .bind(state.yaw)
        .bind(state.viewport as i16)
        .bind(state.play_seconds as i32)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected();
        if n == 0 {
            Err(HubError::NotFound)
        } else {
            Ok(())
        }
    }

    /// `Handoff` by `from`: saves the state (not the build: `save`) and marks the
    /// character in transit to `to`.
    pub async fn begin_handoff(
        &self,
        id: CharacterId,
        from: &ZoneId,
        to: &ZoneId,
        state: &CharacterState,
    ) -> Result<(), HubError> {
        let n = sqlx::query(
            "update characters set pos_zone = $2, pos_x = $4, pos_y = $5, pos_z = $6, yaw = $7, viewport = $8, \
             play_seconds = $9, location_kind = 'transit', location_zone = $2, transit_to = $3, transit_since = now(), \
             updated = now() where id = $1 and location_kind = 'zone' and location_zone = $2",
        )
        .bind(id)
        .bind(from)
        .bind(to)
        .bind(state.position[0])
        .bind(state.position[1])
        .bind(state.position[2])
        .bind(state.yaw)
        .bind(state.viewport as i16)
        .bind(state.play_seconds as i32)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected();
        if n == 0 {
            Err(HubError::NotFound)
        } else {
            Ok(())
        }
    }

    /// The zone a character is in right now (for `Logout` kicks).
    pub async fn zone_of(&self, id: CharacterId) -> Result<Option<ZoneId>, HubError> {
        let row = sqlx::query(
            "select location_zone from characters where id = $1 and location_kind = 'zone'",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(internal)?;
        row.map(|r| r.try_get("location_zone").map_err(internal))
            .transpose()
    }

    /// Whether a character plays in `zone`, is on its way out of it, or was in it last
    /// (its saved place belongs to it): whom a zone may still report a pass for
    /// (`HubRequest::Trial`: a pass in the moment of leaving is a pass).
    pub async fn in_or_last_in(&self, id: CharacterId, zone: &ZoneId) -> Result<bool, HubError> {
        let row = sqlx::query(
            "select 1 as one from characters where id = $1 and (location_zone = $2 or pos_zone = $2)",
        )
        .bind(id)
        .bind(zone)
        .fetch_optional(&self.pool)
        .await
        .map_err(internal)?;
        Ok(row.is_some())
    }

    /// The account's transits go offline at `Logout`; characters in a zone are saved and taken
    /// offline by that zone when it handles the kick.
    pub async fn offline_not_in_zone(
        &self,
        account: AccountId,
    ) -> Result<Vec<CharacterId>, HubError> {
        let rows = sqlx::query(
            "update characters set location_kind = 'offline', location_zone = null, transit_to = null, \
             transit_since = null, updated = now() where account_id = $1 and location_kind = 'transit' returning id",
        )
        .bind(account)
        .fetch_all(&self.pool)
        .await
        .map_err(internal)?;
        rows.iter()
            .map(|r| r.try_get("id").map_err(internal))
            .collect()
    }

    /// Everyone in `zone` goes offline (the zone stopped or crashed and reconnected).
    pub async fn offline_zone(&self, zone: &ZoneId) -> Result<u64, HubError> {
        // The rows in ascending order, as every lock on several characters' rows takes
        // them (a trade's accept, a party's change): a zone that goes down in the middle
        // of one does not deadlock with it.
        Ok(sqlx::query(
            "update characters set location_kind = 'offline', location_zone = null, transit_to = null, \
             transit_since = null, updated = now() where id in (select id from characters \
             where location_kind = 'zone' and location_zone = $1 order by id for update)",
        )
        .bind(zone)
        .execute(&self.pool)
        .await
        .map_err(internal)?
        .rows_affected())
    }

    /// A character passed a trial (COMPANIONS.md 11): recorded once, the fastest time kept
    /// (a row a migration gave has no time, a null, which `least` passes by).
    pub async fn trial_pass(
        &self,
        character: CharacterId,
        trial: &str,
        zone: &ZoneId,
        secs: u32,
    ) -> Result<(), HubError> {
        sqlx::query(
            "insert into trials (character_id, trial, zone, secs) values ($1, $2, $3, $4) \
             on conflict (character_id, trial) do update set secs = least(trials.secs, excluded.secs)",
        )
        .bind(character)
        .bind(trial)
        .bind(zone)
        .bind(secs.min(i32::MAX as u32) as i32)
        .execute(&self.pool)
        .await
        .map_err(internal)?;
        Ok(())
    }

    /// The trials a character has passed, with its best time in seconds (0: none was
    /// recorded, as for a pass a migration gave).
    pub async fn trials_of(&self, character: CharacterId) -> Result<Vec<(String, u32)>, HubError> {
        let rows =
            sqlx::query("select trial, secs from trials where character_id = $1 order by trial")
                .bind(character)
                .fetch_all(&self.pool)
                .await
                .map_err(internal)?;
        rows.iter()
            .map(|r| {
                Ok((
                    r.try_get("trial").map_err(internal)?,
                    r.try_get::<Option<i32>, _>("secs")
                        .map_err(internal)?
                        .unwrap_or(0)
                        .max(0) as u32,
                ))
            })
            .collect()
    }

    pub async fn log(&self, zone: &str, event: &str, detail: &str) {
        let _ = sqlx::query("insert into zones_log (zone, event, detail) values ($1, $2, $3)")
            .bind(zone)
            .bind(event)
            .bind(detail)
            .execute(&self.pool)
            .await;
    }
}
