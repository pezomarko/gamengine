use super::*;
use gm_content::looks::Looks;
use gm_model::atlas::Atlas;

/// The content a zone serves, the looks it reads and the bundle a client draws with.
struct Game {
    pack: ContentPack,
    looks: Looks,
    manifest: Manifest,
    /// The atlas and the icon sheet of the thinnest density.
    pictures: [Atlas; 2],
}

fn game() -> Game {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let read = |file: &str| {
        std::fs::read(assets.join("built/content").join(file))
            .unwrap_or_else(|e| panic!("{file}: {e}"))
    };
    let atlas = |file: &str| Atlas::decode(&read(file)).expect("a sheet of pictures");
    let content = assets.join("content");
    Game {
        pack: gm_content::load_dir(&content, TickRate::COMBAT).expect("the pack"),
        looks: Looks::load_dir(&content).expect("the looks"),
        manifest: Manifest::decode(&read("manifest.gmc")).expect("the manifest"),
        pictures: [atlas("ui.gma"), atlas("icons.gma")],
    }
}

impl Game {
    /// What a client shows of somebody the zone announced so.
    fn face(&self, seen: Announced) -> Option<&str> {
        self.manifest
            .face(who_is(Some(&self.pack), &self.looks.props, seen))
    }

    /// The zone's word for a look, by its key.
    fn in_look(&self, key: &str) -> Look {
        let body = self.looks.prop_index(key);
        assert_ne!(body, Look::NONE, "`{key}` is no look of the content");
        Look {
            body,
            ..Look::EMPTY
        }
    }

    fn body(&self, key: &str) -> Option<u16> {
        let at = self.pack.bodies.iter().position(|b| b.key == key);
        Some(at.unwrap_or_else(|| panic!("no body `{key}`")) as u16)
    }

    /// The texels of a picture, wherever it is.
    fn picture(&self, key: &str) -> Vec<u8> {
        let found = self.pictures.iter().find_map(|a| Some((a, a.icon(key)?)));
        let (a, cell) = found.unwrap_or_else(|| panic!("`{key}` is in no sheet"));
        let row = |y: u16| {
            let at = (y as usize * a.w as usize + cell.x as usize) * 4;
            a.texels[at..at + cell.w as usize * 4].iter().copied()
        };
        (cell.y..cell.y + cell.h).flat_map(row).collect()
    }
}

/// The faults of the review of 2026-12-24: the Warden and the dummy had the brute's face
/// (a colossus of no body), the sparring master, the smith and the shield-bearer the
/// soldier's. Each creature has the face of the model it is drawn as, by the look the
/// zone names and by its kind alone.
#[test]
fn every_creature_has_the_face_of_its_own_model() {
    let game = game();
    for (def, creature) in game.pack.creatures.iter().enumerate() {
        let kind = Some(BodyKind::Creature { def: def as u16 });
        let row = game.looks.creatures.iter().find(|c| c.key == creature.key);
        let model = row.and_then(|c| c.worn.model.as_deref());
        let model = model.unwrap_or_else(|| panic!("{} names no model", creature.key));
        let own = format!("portrait/{model}");
        let look = game.in_look(model);
        for look in [look, Look::EMPTY] {
            let seen = Announced {
                look,
                kind,
                ..Announced::default()
            };
            assert_eq!(game.face(seen), Some(own.as_str()), "{}", creature.key);
        }
    }
}

/// A trader is a character of some body, drawn as the look the zone gives: the face is the
/// look's. Without it (a zone that was told no looks) it is the body's.
#[test]
fn every_trader_has_a_face_of_their_own() {
    let game = game();
    assert!(game.looks.named.len() >= 5, "the five traders' looks");
    let trader = |look| Announced {
        look,
        kind: Some(BodyKind::Human),
        body: game.body("brute"),
        frame: None,
    };
    for named in &game.looks.named {
        let own = format!("portrait/{}", named.model);
        let seen = trader(game.in_look(&named.model));
        assert_eq!(game.face(seen), Some(own.as_str()));
    }
    assert_eq!(game.face(trader(Look::EMPTY)), Some("portrait/brute"));
    // And nobody calls them by the body they are not seen to be: "Armour Seller Marta,
    // Brute" stood under her face for the evening the two rules first met.
    let brute = game.body("brute").unwrap();
    let named = |look| body_in(&game.pack, &game.looks.props, look, brute);
    assert!(named(game.in_look("armourer")).is_none());
    assert_eq!(named(Look::EMPTY).map(|b| b.key.as_str()), Some("brute"));
}

/// The squad's rows: one lent wears the look its preset names, or its body's; one hired is
/// a character, whose body the face is of.
#[test]
fn a_companion_has_the_face_of_the_look_it_is_lent_in_or_of_its_body() {
    let game = game();
    let kind = Some(BodyKind::Companion { owner: 7 });
    let of = |look, body| {
        game.face(Announced {
            look,
            kind,
            body: game.body(body),
            frame: None,
        })
    };
    let ironclad = game.in_look("ironclad");
    assert_eq!(of(ironclad, "brute"), Some("portrait/ironclad"));
    assert_eq!(of(Look::EMPTY, "brute"), Some("portrait/brute"));
    assert_eq!(of(Look::EMPTY, "elder"), Some("portrait/elder"));
    assert_eq!(of(Look::EMPTY, "sorceress"), Some("portrait/sorceress"));
}

/// Every face the bundle names is there to be drawn, and no two people share one.
#[test]
fn every_look_s_picture_is_its_own() {
    let game = game();
    let mut faces: HashMap<Vec<u8>, &str> = HashMap::new();
    for a in &game.manifest.avatars {
        let icon = game.manifest.portrait(&a.key);
        let icon = icon.unwrap_or_else(|| panic!("{} has no face", a.key));
        if let Some(other) = faces.insert(game.picture(icon), &a.key) {
            panic!("{} has the face of {other}", a.key);
        }
    }
    // The bodies' are drawn before a sheet has come (creation, the characters): they are
    // the atlas's. The others are met in the world and are the sheet's (CONTENT.md 8.3).
    for a in &game.manifest.avatars {
        let key = format!("portrait/{}", a.key);
        let [atlas, sheet] = &game.pictures;
        assert_eq!(atlas.icon(&key).is_some(), !a.named, "{key}");
        assert_eq!(sheet.icon(&key).is_some(), a.named, "{key}");
    }
}

/// Of a stranger the client knows nothing about, it shows nothing.
#[test]
fn nobody_known_has_no_face() {
    let game = game();
    assert_eq!(game.face(Announced::default()), None);
    let out_of_range = Announced {
        kind: Some(BodyKind::Creature { def: u16::MAX }),
        body: Some(u16::MAX),
        ..Announced::default()
    };
    assert_eq!(game.face(out_of_range), None);
}
