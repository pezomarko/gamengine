//! Who the zone says a body of the director's is drawn as (CONTENT.md 3.2).

use super::*;
use gm_core::build::Sheet;
use gm_core::sim::{Driver, Spawn};

fn content() -> (gm_content::looks::Looks, ContentPack) {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content");
    (
        gm_content::looks::Looks::load_dir(&dir).expect("the looks"),
        gm_content::load_dir(&dir, TickRate::COMBAT).expect("the pack"),
    )
}

fn zone(pack: &ContentPack) -> Zone {
    let spawn = Spawn {
        origin: Vec3::ZERO,
        yaw: 0.0,
        team: 1,
    };
    Zone::new(TickRate::COMBAT, 1, vec![spawn], pack.clone())
}

/// The names of what a look holds in each hand, and of whose look it is.
fn said(looks: &gm_content::looks::Looks, look: Look) -> [Option<&str>; 3] {
    [look.held, look.off, look.body].map(|i| looks.props.get(i as usize).map(String::as_str))
}

#[test]
fn a_creature_is_announced_by_its_row() {
    let (looks, pack) = content();
    let mut zone = zone(&pack);
    let mut of = |key: &str| {
        let def = pack.creatures.iter().position(|c| c.key == key).unwrap();
        let sheet = Sheet::creature(&pack.creatures[def], &pack, 2);
        let id = zone.add_body(sheet, Vec3::ZERO, 0.0, Driver::Mind);
        let kind = gm_ai::BodyKind::Creature { def: def as u16 };
        directed_look(&looks, &pack, &zone, id, kind)
    };
    let bearer = of("shieldbearer");
    // (Every creature has a model of its own since the cast: CONTENT.md 7.3.)
    assert_eq!(
        said(&looks, bearer),
        [Some("mace"), Some("tower_shield"), Some("shieldbearer")]
    );
    assert!(!bearer.sheathed);
    assert_eq!(said(&looks, of("cutthroat"))[2], Some("cutthroat"));
    // The sentinel is one of the Warden's men: the shield-bearer's look.
    assert_eq!(said(&looks, of("sentinel"))[2], Some("shieldbearer"));
    let warden = of("warden");
    assert_eq!(said(&looks, warden), [Some("maul"), None, Some("warden")]);
    // The Warden's people stand ready; the sparring master is at ease until somebody
    // comes at him (`sheathes`, LOOK.md 6.7).
    assert!(!warden.sheathed);
    let master = of("yard_master");
    assert_eq!(
        said(&looks, master),
        [Some("practice_sword"), Some("buckler"), Some("yard_master")]
    );
    assert!(master.sheathed);
    assert_eq!(
        said(&looks, of("venomer")),
        [Some("thorn_staff"), None, Some("venomer")]
    );
    // A dummy holds nothing, whatever its primary is; the smith his primary's hammer, and
    // what his row says he wears.
    assert_eq!(said(&looks, of("dummy")), [None, None, Some("dummy")]);
    let smith = of("smith");
    assert_eq!(said(&looks, smith)[0], Some("hammer"));
    assert_eq!(smith.worn[0], looks.worn(Some("cuirass")));
}

#[test]
fn a_lent_companion_holds_what_its_preset_says() {
    let (looks, pack) = content();
    let mut zone = zone(&pack);
    let mut of = |build: Build| {
        let sheet = Sheet::new(build, &pack, 1);
        let id = zone.add_body(sheet, Vec3::ZERO, 0.0, Driver::Mind);
        directed_look(
            &looks,
            &pack,
            &zone,
            id,
            gm_ai::BodyKind::Companion { owner: 7 },
        )
    };
    let ironclad = pack.build("ironclad").unwrap().clone();
    let lent = of(ironclad.clone());
    assert_eq!(
        said(&looks, lent),
        [Some("greatsword"), Some("tower_shield"), Some("ironclad")]
    );
    // A lent companion is announced at ease, as its commander stands at the door.
    assert!(lent.sheathed);
    assert_eq!(
        said(&looks, of(pack.build("mender").unwrap().clone())),
        [Some("wand"), Some("focus"), None]
    );
    // Not a preset's build any more (a hired character's own): its primary's prop.
    let mut own = ironclad;
    own.attributes.str_ -= 1;
    assert_eq!(said(&looks, of(own)), [Some("greatsword"), None, None]);
}

/// Somebody hired bears their own name and has their own face: of the lent Ironclad's build
/// they hold what it holds, and are drawn as the body they are.
#[test]
fn a_hired_companion_is_drawn_as_its_own_body() {
    let (looks, pack) = content();
    let mut zone = zone(&pack);
    let sheet = Sheet::new(pack.build("ironclad").unwrap().clone(), &pack, 1);
    let id = zone.add_body(sheet, Vec3::ZERO, 0.0, Driver::Mind);
    let kind = gm_ai::BodyKind::Companion { owner: 7 };
    let look = directed_look_as(&looks, &pack, &zone, id, (kind, true), None);
    assert_eq!(
        said(&looks, look),
        [Some("greatsword"), Some("tower_shield"), None]
    );
    let body = zone.player(id).and_then(|p| p.body()).expect("a body");
    assert_eq!(pack.bodies[body as usize].key, "brute");
}

#[test]
fn a_body_that_rests_draws_when_the_sheath_pass_says_so() {
    let (looks, pack) = content();
    let mut zone = zone(&pack);
    let sheet = Sheet::new(pack.build("ironclad").unwrap().clone(), &pack, 1);
    let id = zone.add_body(sheet, Vec3::ZERO, 0.0, Driver::Mind);
    let kind = gm_ai::BodyKind::Companion { owner: 7 };
    let look = |sheaths: &HashMap<EntityId, bool>| {
        directed_look_as(&looks, &pack, &zone, id, (kind, false), Some(sheaths))
    };
    let mut sheaths = HashMap::new();
    assert!(look(&sheaths).sheathed, "not judged yet: at ease");
    sheaths.insert(id, false);
    assert!(!look(&sheaths).sheathed, "in a fight: drawn");
    sheaths.insert(id, true);
    assert!(look(&sheaths).sheathed);
    // The pass's rule is the player's: armed from the tick it acts or is hit, for the
    // fight lock.
    let p = zone.player(id).unwrap();
    let mut armed = Some(100);
    assert!(!sheathed_now(p, &mut armed, 150, 640));
    assert!(sheathed_now(p, &mut armed, 800, 640));
    // A creature that does not rest is never sheathed, whatever the map says.
    let def = pack
        .creatures
        .iter()
        .position(|c| c.key == "warden")
        .unwrap();
    let sheet = Sheet::creature(&pack.creatures[def], &pack, 2);
    let warden = zone.add_body(sheet, Vec3::ZERO, 0.0, Driver::Mind);
    sheaths.insert(warden, true);
    let kind = gm_ai::BodyKind::Creature { def: def as u16 };
    assert!(
        !directed_look_as(&looks, &pack, &zone, warden, (kind, false), Some(&sheaths)).sheathed
    );
}

/// The gun mode's hand (MODES.md 3.7, LOOK.md 6.4, 2026-12-25): the prop of the weapon
/// switched to on `1 2 3`; a second move that names no prop of its own (the Kick, Mend,
/// Dispel, a thrown knife) keeps the primary's weapon in the hand, and one that names one
/// (the pistol) holds its own. Every kit of the content's that holds such a move.
#[test]
fn the_gun_mode_s_hand_keeps_its_weapon_through_a_move_without_one() {
    let (looks, pack) = content();
    let mut zone = zone(&pack);
    let musketeer = pack.build("musketeer").unwrap().clone();
    let index = |key: &str| {
        pack.find(key)
            .unwrap_or_else(|| panic!("{key} in the pack"))
    };
    // (the primary, the second move, what the hand holds on 1, on 2 and on 3)
    let kits = [
        // The Sorceress with her staff: Firebolt, the Kick, the knife (her kit, 2026-12-24).
        (
            "firebolt",
            "kick",
            [Some("staff"), Some("staff"), Some("dagger")],
        ),
        // The Soldier with his musket: the Kick too.
        (
            "musket",
            "kick",
            [Some("musket"), Some("musket"), Some("dagger")],
        ),
        // A focus worn brings Mend, a wand alone Dispel, a dagger its thrown knife.
        ("wand", "mend", [Some("wand"), Some("wand"), Some("dagger")]),
        (
            "wand",
            "dispel",
            [Some("wand"), Some("wand"), Some("dagger")],
        ),
        ("knife_hands", "throwing_knife", [Some("dagger"); 3]),
        // The musketeer's pistol is a weapon of its own.
        (
            "musket",
            "pistol",
            [Some("musket"), Some("pistol"), Some("dagger")],
        ),
        // Bare hands of magic name nothing: the Kick finds nothing to keep.
        ("fire_blow", "kick", [None, None, Some("dagger")]),
    ];
    for (primary, secondary, hands) in kits {
        let mut build = musketeer.clone();
        build.primary = index(primary);
        build.secondary = index(secondary);
        let id = zone.add_body(Sheet::new(build, &pack, 1), Vec3::ZERO, 0.0, Driver::Mind);
        for (key, want) in hands.iter().enumerate() {
            zone.player_mut(id).expect("a body").mover.held = key as u8;
            let look = look_of(&looks, &zone, &BTreeMap::new(), &HashMap::new(), id);
            assert_eq!(
                said(&looks, look)[0],
                *want,
                "{primary} and {secondary}, key {}",
                key + 1
            );
            assert_eq!([look.off, look.body], [Look::NONE; 2]);
            assert!(!look.sheathed);
        }
    }
}

#[test]
fn a_character_is_nobody_else_and_a_keeper_carries_its_weapon_on_its_back() {
    let (looks, _) = content();
    let mut worn: [String; gm_hub_proto::protocol::PLACES] = Default::default();
    worn[0] = "sword".into();
    worn[2] = "cuirass".into();
    let look = worn_look(&looks, &worn, true);
    assert_eq!(said(&looks, look), [Some("sword"), None, None]);
    assert_eq!(look.worn[0], looks.worn(Some("cuirass")));
    assert!(look.sheathed);
}
