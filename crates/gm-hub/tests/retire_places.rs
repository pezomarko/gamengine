//! The Town's saved places at the switch-over (HUB.md 3.11, 2026-12-27; review RV8, finding
//! 1): `Db::retire_places("town")`, `gm-hub --retire-places town`. Today's characters keep
//! coordinates of the Town's map under `town`; on the land served under the same id those lie
//! in the City. The command clears every place saved in `town` once, so that such a character
//! enters where one that has been nowhere does, and keeps everything else; it refuses while
//! anybody plays there, and a second run clears nothing the land has saved since.
//! Needs `GM_TEST_DATABASE_URL` (a Postgres the test may wipe); without it the test is skipped.

mod bots;

use gm_hub::Db;
use gm_hub::db::Retired;

/// A character of its own account, saved at `at` in `zone` (offline).
async fn saved(db: &Db, name: &str, zone: &str, at: [f32; 3]) -> i64 {
    let account: i64 = sqlx::query_scalar(
        "insert into accounts (email, password_hash) values ($1, 'x') returning id",
    )
    .bind(format!("{}@test", name.to_lowercase()))
    .fetch_one(db.pool())
    .await
    .unwrap();
    let id: i64 = sqlx::query_scalar(
        "insert into characters (account_id, name, name_key, build) \
         values ($1, $2, lower($2), '{}'::jsonb) returning id",
    )
    .bind(account)
    .bind(name)
    .fetch_one(db.pool())
    .await
    .unwrap();
    assert!(db.place(id, zone, at, 90.0).await.unwrap());
    id
}

/// Its saved place: the zone and the coordinates.
async fn place_of(db: &Db, id: i64) -> (Option<String>, [f32; 3]) {
    let (zone, x, y, z): (Option<String>, f32, f32, f32) =
        sqlx::query_as("select pos_zone, pos_x, pos_y, pos_z from characters where id = $1")
            .bind(id)
            .fetch_one(db.pool())
            .await
            .unwrap();
    (zone, [x, y, z])
}

/// Everything of its row but its place and the time it was written.
async fn the_rest(db: &Db, id: i64) -> serde_json::Value {
    sqlx::query_scalar(
        "select to_jsonb(c) - 'pos_zone' - 'pos_x' - 'pos_y' - 'pos_z' - 'yaw' - 'updated' \
         from characters c where id = $1",
    )
    .bind(id)
    .fetch_one(db.pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn the_town_s_places_are_retired_once_and_nothing_else() {
    let Some(url) = bots::database_url() else {
        return;
    };
    let db = Db::connect(&url).await.expect("database");
    db.migrate().await.expect("migrations");
    db.wipe().await.expect("wipe");
    let town = "town".to_string();
    // A newcomer mid-journey in the Yard (the Town's map), one bound at the tavern, one in the
    // Dungeon, one on a land served under another id, and one playing in the Town.
    let newcomer = saved(&db, "Nova", "town", [-192.0, -1452.0, 40.0]).await;
    db.trial_pass(newcomer, "arrival", &town, 4).await.unwrap();
    let bound = saved(&db, "Bran", "town", [640.0, 520.0, 40.0]).await;
    for trial in ["arrival", "yard", "rite"] {
        db.trial_pass(bound, trial, &town, 30).await.unwrap();
    }
    let delver = saved(&db, "Dara", "dungeon", [-1960.0, 0.0, 60.0]).await;
    let walker = saved(&db, "Wade", "country", [50080.0, 92960.0, 7800.0]).await;
    let player = saved(&db, "Pia", "town", [0.0, -320.0, 40.0]).await;
    let rest = |id| the_rest(&db, id);
    let before = [
        rest(newcomer).await,
        rest(bound).await,
        rest(delver).await,
        rest(walker).await,
    ];
    sqlx::query(
        "update characters set location_kind = 'zone', location_zone = 'town' where id = $1",
    )
    .bind(player)
    .execute(db.pool())
    .await
    .unwrap();
    // Refused while somebody plays there: nothing cleared, no mark.
    assert_eq!(db.retire_places("town").await.unwrap(), Retired::Playing(1));
    assert_eq!(place_of(&db, newcomer).await.0.as_deref(), Some("town"));
    sqlx::query(
        "update characters set location_kind = 'offline', location_zone = null where id = $1",
    )
    .bind(player)
    .execute(db.pool())
    .await
    .unwrap();
    // The run: the three places in `town` are cleared; the Dungeon's and the land's stand.
    assert_eq!(db.retire_places("town").await.unwrap(), Retired::Cleared(3));
    for id in [newcomer, bound, player] {
        assert_eq!(place_of(&db, id).await.0, None, "{id}");
    }
    assert_eq!(
        place_of(&db, delver).await,
        (Some("dungeon".into()), [-1960.0, 0.0, 60.0])
    );
    assert_eq!(
        place_of(&db, walker).await,
        (Some("country".into()), [50080.0, 92960.0, 7800.0])
    );
    // Everything else of every row is what it was: the journey, the bind, the bag.
    let after = [
        rest(newcomer).await,
        rest(bound).await,
        rest(delver).await,
        rest(walker).await,
    ];
    assert_eq!(before, after);
    let trials: i64 = sqlx::query_scalar("select count(*) from trials")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(trials, 4, "the journey's passes stand");
    // The land saves a place under `town` since (the newcomer at the Gateway); a second run
    // clears nothing.
    let (gateway, yaw) = first_spawn();
    assert!(db.place(newcomer, "town", gateway, yaw).await.unwrap());
    assert_eq!(db.retire_places("town").await.unwrap(), Retired::Before);
    assert_eq!(
        place_of(&db, newcomer).await,
        (Some("town".into()), gateway)
    );
}

/// The valley's first `first` spawn, where a newcomer arrives on the land, and its yaw: the
/// land's table of spawns (inside the monastery's wall since 2026-12-31, docs/WORLD.md 16).
fn first_spawn() -> ([f32; 3], f32) {
    let table = include_str!("../../../assets/land/valley/spawns.csv");
    let mut rows = table.lines().map(|l| l.split(',').collect::<Vec<_>>());
    let head = rows.next().expect("the table's head");
    let col = |name: &str| head.iter().position(|h| *h == name).expect(name);
    let row = rows
        .find(|r| r[col("first")] == "1")
        .expect("a first spawn");
    let num = |name: &str| row[col(name)].parse::<f32>().expect(name);
    ([num("x_u"), num("y_u"), num("z_u")], num("angle"))
}
