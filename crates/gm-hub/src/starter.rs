//! The starter kit (START.md 4, ECONOMY.md 9.1): what a new character owns from its first
//! second. Its body's own things (`bodies.toml`), the healing kits, the purse and, in the
//! FPS mode, a firearm with its shot (`journey.toml`), out of the source under the reason
//! `starter`. One transaction gives whatever is owed and marks it given on the
//! character's row, which it holds from its first statement: asked twice, at once or
//! years apart, it gives once. The made things are marked (`items.starter`) and stay with
//! the character (ECONOMY.md 9.2); the stacks are not. A preset's character (every bot) and
//! one the rite has bound are owed nothing.

use gm_content::items::{ItemContent, Place};
use gm_core::build::{Build, ContentPack};
use gm_core::vocab::Mode;
use sqlx::Row;
use tracing::{info, warn};

use crate::economy::{
    Component, EconError, Economy, Holding, Tx, character_holder, check_parts, create_item_n, fits,
    has_room, internal, lock_holders, material_layer, move_coin, recount_offers, singleton,
};
use crate::hub::{HubConfig, firearm_props, shooter_props};

/// The reason in the coin ledger and the item log.
pub const REASON: &str = "starter";

/// Who is owed something: an unbound character with a body of its own that has had no
/// kit, or that is of the FPS mode and has had no firearm. A preset is a body too
/// (BODIES.md 7.5), told apart by the abilities slotted on it: a player's build has had
/// none since MATRIX.md 20, and every preset has some (a test below holds it to that).
const OWED: &str = "jsonb_typeof(c.build->'body') = 'number' and c.build->'actives' = '[]' \
     and (c.starter_at is null or (c.build->>'mode' in ('fps', 'gun') and not c.starter_fps)) \
     and not exists (select 1 from trials t where t.character_id = c.id and t.trial = 'rite')";

/// What a grant reads of the content: the pack's bodies and `[start]`, the items, and
/// which weapons each mode's hands take (`economy::fits`).
pub struct Starter<'a> {
    pub(crate) pack: &'a ContentPack,
    pub(crate) items: &'a ItemContent,
    firearms: Vec<String>,
    shooters: Vec<String>,
}

/// What one call gave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Granted {
    /// The body's things, the kits and the purse.
    pub kit: bool,
    /// The FPS mode's firearm and its shot.
    pub fps: bool,
}

/// A thing to make, and the place it is for.
struct Piece<'a> {
    template: &'a str,
    place: Place,
    /// The FPS mode's firearm: it takes the right hand from a weapon that mode does not
    /// hold. The body's own things go only where nothing is.
    firearm: bool,
}

impl<'a> Starter<'a> {
    pub fn of(cfg: &'a HubConfig) -> Starter<'a> {
        Starter {
            pack: &cfg.content,
            items: &cfg.items,
            firearms: firearm_props(cfg),
            shooters: shooter_props(cfg),
        }
    }

    /// Whether the hands of `mode` take `template` in `place`.
    pub(crate) fn fits(&self, mode: Mode, template: &str, place: Place) -> bool {
        let holding = Holding {
            mode,
            firearms: &self.firearms,
            shooters: &self.shooters,
        };
        fits(self.items, holding, template, Some(place)).is_ok()
    }

    /// The made things owed to a character of `build`.
    fn pieces(&self, build: &Build, owed: Granted) -> Result<Vec<Piece<'a>>, EconError> {
        let body = build
            .body
            .and_then(|i| self.pack.bodies.get(i as usize))
            .ok_or(EconError::NotFound)?;
        let s = &body.start;
        let own = [
            (s.weapon.as_str(), Place::Weapon),
            (s.off.as_str(), Place::Off),
            (s.chest.as_str(), Place::Armour),
            (s.head.as_str(), Place::Head),
            (s.legs.as_str(), Place::Legs),
        ];
        let mut out = Vec::new();
        if owed.kit {
            out.extend(own.map(|(template, place)| Piece {
                template,
                place,
                firearm: false,
            }));
        }
        if owed.fps {
            out.push(Piece {
                template: &self.pack.start.fps_weapon,
                place: Place::Weapon,
                firearm: true,
            });
        }
        out.retain(|p| !p.template.is_empty());
        Ok(out)
    }

    /// The stacks owed: the template and how many.
    fn stacks(&self, owed: Granted) -> Vec<(&'a str, u32)> {
        let start = &self.pack.start;
        let mut out = Vec::new();
        if owed.kit {
            out.push((KIT, start.kits as u32));
        }
        if owed.fps {
            out.push((start.fps_ammo.as_str(), start.fps_rounds as u32));
        }
        out.retain(|(template, n)| !template.is_empty() && *n > 0);
        out
    }
}

/// The healing kit's template (`gm-content` checks that it is a stack of three or more).
const KIT: &str = "kit";

impl Economy {
    /// Give a character what it is still owed of the starter kit, all of it or nothing.
    /// `Full`: its bag has no room for it; nothing is marked, and the next entry asks
    /// again.
    pub async fn grant_starter(
        &self,
        character: i64,
        starter: &Starter<'_>,
    ) -> Result<Granted, EconError> {
        // Nearly every entry ends here, without a lock.
        let asked =
            format!("select exists (select 1 from characters c where c.id = $1 and {OWED})");
        let owing: bool = sqlx::query_scalar(sqlx::AssertSqlSafe(asked.as_str()))
            .bind(character)
            .fetch_one(self.pool())
            .await
            .map_err(internal)?;
        if !owing {
            return Ok(Granted::default());
        }
        let mut tx = self.begin().await?;
        // The character's row first (ECONOMY.md 5's order), held to the end: whoever
        // asks at the same time waits here and then finds it given.
        let row = sqlx::query("select build from characters where id = $1 for no key update")
            .bind(character)
            .fetch_optional(&mut *tx)
            .await
            .map_err(internal)?
            .ok_or(EconError::NotFound)?;
        let build: Build = serde_json::from_value(row.try_get("build").map_err(internal)?)
            .map_err(|e| {
                tracing::error!(character, "stored build does not parse: {e}");
                EconError::Internal
            })?;
        let owed = self.grant_owed(&mut tx, character, starter, &build).await?;
        tx.commit().await.map_err(internal)?;
        Ok(owed)
    }

    /// With the character's row held by `tx` and `build` the build on it: whatever it is
    /// still owed is given and marked, in that transaction (`grant_starter`; and a change
    /// of build, which holds the row for its own reasons: `hands.rs`). `Full`: the bag has
    /// no room, nothing was written, and the caller decides what that means.
    pub(crate) async fn grant_owed(
        &self,
        tx: &mut Tx<'_>,
        character: i64,
        starter: &Starter<'_>,
        build: &Build,
    ) -> Result<Granted, EconError> {
        // The rite and the flags, read with the row in hand (a reading before the lock
        // may have waited behind another grant).
        let asked = format!(
            "select c.starter_at is null as no_kit, c.starter_fps from characters c \
             where c.id = $1 and {OWED}"
        );
        let Some(row) = sqlx::query(sqlx::AssertSqlSafe(asked.as_str()))
            .bind(character)
            .fetch_optional(&mut **tx)
            .await
            .map_err(internal)?
        else {
            return Ok(Granted::default());
        };
        let owed = Granted {
            kit: row.try_get("no_kit").map_err(internal)?,
            fps: build.mode == Mode::Fps
                && !row.try_get::<bool, _>("starter_fps").map_err(internal)?,
        };
        if owed == Granted::default() {
            return Ok(owed);
        }
        self.give(tx, character, starter, build, owed).await?;
        sqlx::query(
            "update characters set starter_at = coalesce(starter_at, now()), \
             starter_fps = starter_fps or $2 where id = $1",
        )
        .bind(character)
        .bind(owed.fps)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
        info!(
            character,
            kit = owed.kit,
            fps = owed.fps,
            "starter kit granted"
        );
        Ok(owed)
    }

    /// The items, the stacks and the purse of `owed`, into the bag and the hands.
    async fn give(
        &self,
        tx: &mut Tx<'_>,
        character: i64,
        starter: &Starter<'_>,
        build: &Build,
        owed: Granted,
    ) -> Result<(), EconError> {
        let start = &starter.pack.start;
        let pieces = starter.pieces(build, owed)?;
        let stacks = starter.stacks(owed);
        let mut parts = Vec::with_capacity(start.make.len());
        for m in &start.make {
            parts.push(Component {
                layer: material_layer(m)?.to_string(),
                material: m.clone(),
            });
        }
        let source = singleton(tx, "source").await?;
        let inv = character_holder(tx, character).await?;
        lock_holders(tx, &[inv]).await?;
        // A place for each made thing, and for a stack only where none of its kind is
        // carried: one that is takes the new ones up (`stack_up`).
        let mut places = pieces.len() as i64;
        for (template, _) in &stacks {
            let carried: bool = sqlx::query_scalar(
                "select exists (select 1 from items where holder_id = $1 and template = $2)",
            )
            .bind(inv)
            .bind(template)
            .fetch_one(&mut **tx)
            .await
            .map_err(internal)?;
            places += i64::from(!carried);
        }
        if !has_room(tx, inv, places).await? {
            return Err(EconError::Full);
        }
        for p in &pieces {
            check_parts(&parts, p.template, starter.items.layers(p.template))?;
            let item = create_item_n(tx, inv, p.template, &parts, 1).await?;
            // It stays with its character (ECONOMY.md 9.2; migration 0027).
            sqlx::query("update items set starter = true where id = $1")
                .bind(item)
                .execute(&mut **tx)
                .await
                .map_err(internal)?;
            moved(tx, item, source, inv, 0).await?;
            put_on(tx, character, starter, build.mode, p, item).await?;
        }
        for (template, n) in stacks {
            self.stack_up(tx, source, inv, template, n).await?;
        }
        if owed.kit {
            move_coin(tx, source, inv, start.purse as i64, REASON, character).await?;
        }
        Ok(())
    }

    /// `n` more of a stack, onto the one carried and no further than its cap (a character
    /// from before the kit may carry some).
    async fn stack_up(
        &self,
        tx: &mut Tx<'_>,
        source: i64,
        inv: i64,
        template: &str,
        n: u32,
    ) -> Result<(), EconError> {
        let (cap, _) = *self
            .stacks
            .get(template)
            .ok_or_else(|| EconError::Invalid(format!("{template:?} is not a stack")))?;
        let there: Option<(i64, i32)> = sqlx::query_as(
            "select id, quantity from items where holder_id = $1 and template = $2 \
             order by id limit 1",
        )
        .bind(inv)
        .bind(template)
        .fetch_optional(&mut **tx)
        .await
        .map_err(internal)?;
        let have = there.map_or(0, |(_, q)| q.max(0) as u32);
        let more = n.min(cap.saturating_sub(have));
        if more == 0 {
            return Ok(());
        }
        // Before the row's lock: trades before items (`recount_offers`).
        recount_offers(tx, &[inv], template).await?;
        let item = match there {
            Some((id, _)) => {
                sqlx::query("update items set quantity = quantity + $2 where id = $1")
                    .bind(id)
                    .bind(more as i32)
                    .execute(&mut **tx)
                    .await
                    .map_err(internal)?;
                id
            }
            None => create_item_n(tx, inv, template, &[], more).await?,
        };
        moved(tx, item, source, inv, more as i64).await
    }

    /// The sweep at the hub's start: every character of before the kit that is owed one.
    /// Returns how many were given something. One that cannot be served is logged and
    /// left to its next entry.
    pub async fn sweep_starters(&self, starter: &Starter<'_>) -> Result<u64, EconError> {
        let ids: Vec<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "select c.id from characters c where {OWED} order by c.id"
        )))
        .fetch_all(self.pool())
        .await
        .map_err(internal)?;
        let mut given = 0;
        for id in ids {
            match self.grant_starter(id, starter).await {
                Ok(g) if g != Granted::default() => given += 1,
                Ok(_) => {}
                Err(e) => warn!(character = id, "the starter kit was not granted: {e}"),
            }
        }
        Ok(given)
    }
}

/// The item log's row; `n` is a stack's quantity, as under `grant`.
async fn moved(tx: &mut Tx<'_>, item: i64, from: i64, to: i64, n: i64) -> Result<(), EconError> {
    sqlx::query(
        "insert into item_moves (item_id, from_holder, to_holder, reason, ref) \
         values ($1, $2, $3, $4, $5)",
    )
    .bind(item)
    .bind(from)
    .bind(to)
    .bind(REASON)
    .bind(n)
    .execute(&mut **tx)
    .await
    .map_err(internal)?;
    Ok(())
}

/// Put a new thing on where the kit says, or leave it in the bag: when the mode's hands do
/// not take it, or something is worn there already. The rules are `Economy::wear`'s.
async fn put_on(
    tx: &mut Tx<'_>,
    character: i64,
    starter: &Starter<'_>,
    mode: Mode,
    piece: &Piece<'_>,
    item: i64,
) -> Result<(), EconError> {
    let (template, place) = (piece.template, piece.place);
    if !starter.items.may_wear_in(template, place) || !starter.fits(mode, template, place) {
        return Ok(());
    }
    let worn: Vec<(String, String)> = sqlx::query_as(
        "select w.slot, i.template from worn w join items i on i.id = w.item_id \
         where w.character_id = $1",
    )
    .bind(character)
    .fetch_all(&mut **tx)
    .await
    .map_err(internal)?;
    let in_place = |p: Place| {
        worn.iter()
            .find(|(slot, _)| slot == p.name())
            .map(|(_, t)| t.as_str())
    };
    let both = place == Place::Weapon && starter.items.two_handed(template);
    let mut off = Vec::new();
    if piece.firearm {
        match in_place(place) {
            Some(held) if starter.fits(mode, held, place) => return Ok(()),
            Some(_) => off.push(place),
            None => {}
        }
        if both {
            off.push(Place::Off);
        }
    } else {
        let under_two_hander = place == Place::Off
            && in_place(Place::Weapon).is_some_and(|t| starter.items.two_handed(t));
        if in_place(place).is_some() || (both && in_place(Place::Off).is_some()) || under_two_hander
        {
            return Ok(());
        }
    }
    for p in off {
        sqlx::query("delete from worn where character_id = $1 and slot = $2")
            .bind(character)
            .bind(p.name())
            .execute(&mut **tx)
            .await
            .map_err(internal)?;
    }
    sqlx::query("insert into worn (character_id, slot, item_id) values ($1, $2, $3)")
        .bind(character)
        .bind(place.name())
        .bind(item)
        .execute(&mut **tx)
        .await
        .map_err(internal)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    /// What `OWED` tells a preset's character by.
    #[test]
    fn every_preset_has_abilities_of_its_own() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let rate = gm_core::tick::TickRate::COMBAT;
        let pack = gm_content::load_dir(std::path::Path::new(dir), rate).expect("content");
        for b in &pack.builds {
            assert!(!b.build.actives.is_empty(), "{}", b.name);
        }
    }
}
