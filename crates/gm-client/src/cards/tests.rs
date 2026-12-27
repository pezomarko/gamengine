//! The cards on the real faces and the real skin at every frame, and what they say.

use gm_core::build::{Build, ContentPack, Kit, Reward, Worn, opens};
use gm_core::vocab::{Ability, DamageType, Guard, Mode, Status, Trigger, Verb};
use gm_net::control::{
    Acts, Advice, Delivery, Did, OfSide, PartMix, TrialFailure, TrialResult, Wash,
};
use gm_words::{W, lint, part, w};

use super::death::{Blows, By, Last, Own, Rise, Row, Who};
use super::*;
use crate::keys::{Action, Platform, Style as Keys};
use crate::notice::{HudLayout, Notices};
use crate::ui::tests::{Recorder, SIZES, tidy};
use crate::ui::{Key, PANEL_HIGH, UiInput, UiState};

/// The game's own content, as the zones compile it.
pub(super) fn pack() -> ContentPack {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
    gm_content::load_dir(std::path::Path::new(dir), crate::describe::RATE).expect("the content")
}

pub(super) fn hands(time: f32, keys: Keys, platform: Platform) -> Frame<'static> {
    Frame {
        time,
        keys,
        platform,
        playing: true,
        covered: false,
        typing: false,
        idle: false,
        here: "dungeon",
        tally: None,
    }
}

/// One frame of a card in its slot, after it was up for `up` seconds, with what a person
/// did in it; the record and what it asked for.
pub(super) fn frame_of(
    cards: &mut Cards,
    card: Card,
    size: (f32, f32),
    touch: bool,
    f: &Frame<'_>,
    input: &UiInput,
    state: &mut UiState,
) -> (Recorder, CardAction) {
    let mut canvas = Recorder::with_bundle(size.0, size.1);
    let name = cards.name(card).expect("the card is held");
    let mut ui = Ui::begin(&mut canvas, state, input, name, PANEL_HIGH);
    ui.touch = touch;
    let at = HudLayout::of(size, ui.scale, touch);
    let action = cards.frame(&mut ui, card, at.card, f);
    ui.end();
    (canvas, action)
}

fn result(key: &str, passed: bool) -> TrialResult {
    let of_side = |name: &str, damage, guarded, healed| OfSide {
        name: name.to_string(),
        companion: name != "Vesna",
        did: Did {
            damage,
            guarded,
            healed,
            helped: 0,
        },
    };
    // (Of 200 points of work the player's 82, or none.)
    let own = if passed { (57, 25) } else { (0, 0) };
    TrialResult {
        key: key.to_string(),
        passed,
        first: passed,
        secs: 35,
        own_part: if passed { 410 } else { 0 },
        need: 100,
        mix: if passed {
            PartMix {
                fought: 700,
                guarded: 300,
                ..PartMix::default()
            }
        } else {
            PartMix::default()
        },
        acts: Acts::of(if passed { [9, 4, 0, 0] } else { [0; 4] }, ASKED),
        last_blow: false,
        party_deaths: 0,
        own_side: 0,
        side: vec![
            of_side("Vesna", own.0, own.1, 0),
            of_side("Ironclad", 30, 32, 0),
            of_side("Frostweaver", 44, 0, 0),
            of_side("Mender", 0, 0, 12),
        ],
        reward: Reward::default(),
        failure: (!passed).then_some(TrialFailure::OwnShare { have: 0, need: 100 }),
        role: 3,
        wash: Wash::NotAsked,
        back: None,
    }
}

/// How many of a kind of act make a stage one's own, here.
const ASKED: gm_core::trial::Acts = gm_core::trial::Acts {
    struck: 8,
    guarded: 8,
    mended: 8,
};

fn passed_before(pack: &ContentPack, key: &str) -> Vec<String> {
    pack.stages
        .iter()
        .map(|s| s.trial.clone())
        .take_while(|t| t != key)
        .collect()
}

/// `back`: when the zone says its keepers stand there again.
fn facts(pack: &ContentPack, r: &TrialResult, back: Option<u16>) -> result::Facts {
    facts_with(pack, r, back, None)
}

fn facts_with(
    pack: &ContentPack,
    r: &TrialResult,
    back: Option<u16>,
    dropped: Option<&pay::Dropped>,
) -> result::Facts {
    let passed = passed_before(pack, &r.key);
    let r = &TrialResult { back, ..r.clone() };
    let around = result::Around {
        pack,
        passed: &passed,
        here: "dungeon",
        now: 0.0,
        dropped,
        kit: Some("item/kit".to_string()),
        held: Some(3),
    };
    result::Facts::of(r, &around).expect("a stage's verdict")
}

fn index(pack: &ContentPack, key: &str) -> u16 {
    pack.abilities
        .iter()
        .position(|a| a.key == key)
        .unwrap_or_else(|| panic!("{key}")) as u16
}

/// The kit of a new body of `key`, a weapon's spell in it: its own skill is the first
/// active, the spell the second.
fn kit(pack: &ContentPack, body: &str, mode: Mode, spell: &str) -> Kit {
    let n = pack
        .bodies
        .iter()
        .position(|b| b.key == body)
        .expect("a body");
    let floors = pack.bodies[n].floors;
    let build = Build::of_body(pack, n as u16, mode, floors, Default::default(), Vec::new());
    let worn = Worn {
        spell: Some(index(pack, spell)),
        ..Worn::default()
    };
    Kit::from_build(&build.expect("a build"), &worn, pack)
}

fn guard(pack: &ContentPack, off_hand: Option<&str>) -> Option<Guard> {
    let n = pack.bodies.iter().position(|b| b.key == "thief").unwrap();
    let floors = pack.bodies[n].floors;
    let (n, mode) = (n as u16, Mode::Action);
    let build = Build::of_body(pack, n, mode, floors, Default::default(), Vec::new());
    let worn = Worn {
        guard: off_hand.map(|key| index(pack, key)),
        ..Worn::default()
    };
    let kit = Kit::from_build(&build.expect("a build"), &worn, pack);
    kit.guard_verb().cloned()
}

fn ability(pack: &ContentPack, key: &str) -> Ability {
    pack.abilities[index(pack, key) as usize].ability.clone()
}

fn own(style: Keys, platform: Platform) -> Own<'static> {
    Own {
        cleanse: None,
        guard: None,
        kit: None,
        style,
        platform,
    }
}

fn unlocked(pack: &ContentPack, cell: u8, key: Option<&str>) -> unlock::Facts {
    let kit = kit(pack, "elder", Mode::Rpg, "firebolt");
    let ability = key.map(|key| index(pack, key));
    let icon = |key: &str| Some(format!("ability/{key}"));
    unlock::Facts::of(cell, ability, pack, &kit, icon).expect("a cell")
}

/// Hold a card as the app does: the notices give the handle.
fn hold(body: Body) -> (Cards, Card, Notices) {
    let (mut cards, mut notices) = (Cards::default(), Notices::default());
    let card = notices.card("card", crate::notice::CARD_RESULT, "");
    cards.hold(card, body);
    (cards, card, notices)
}

fn death_facts() -> death::Facts {
    let who = Who::creature("warden", "Warden");
    let row = |who: &str, what: &str, amount: String, last: bool| Row {
        who: who.to_string(),
        what: what.to_string(),
        icon: Some("ability/maul".to_string()),
        amount,
        last,
    };
    death::Facts {
        said: death::sentence_of(Some(&who), Some("Overhead Smash"), false),
        rows: vec![
            row(
                "The Warden",
                "Overhead Smash",
                death::amount(62, Some(DamageType::Blunt), false),
                true,
            ),
            row("Venomer", "Bleeding", death::amount(3, None, true), false),
            row("Cutthroat", "", death::amount(21, None, false), false),
        ],
        tries: death::tries(
            Advice::Guard,
            Last {
                of: &[&ability(&pack(), "maul")],
                ..Last::default()
            },
            Some(&who),
            Own {
                guard: guard(&pack(), None).as_ref(),
                ..own(Keys::Rpg, Platform::Native)
            },
        ),
        zone: "dungeon".to_string(),
        rise: Rise::In(2.4),
        unbound: true,
        bandages: true,
    }
}

/// Every card this package draws, with a name for a failure to say.
fn every_card(pack: &ContentPack) -> Vec<(String, Body)> {
    let mut out: Vec<(String, Body)> = Vec::new();
    let mut add = |name: &str, facts: result::Facts| {
        let mut open = facts.clone();
        open.open = true;
        out.push((name.to_string(), Body::Result(Box::new(facts))));
        if !open.shares.is_empty() {
            out.push((format!("{name}, unfolded"), Body::Result(Box::new(open))));
        }
    };
    for stage in &pack.stages {
        let mut won = result(&stage.trial, true);
        won.reward = stage.reward;
        let mut f = facts(pack, &won, None);
        if stage.opens & opens::SPELL != 0 {
            f.unlock = Some(unlocked(pack, opens::SPELL, Some("firebolt")));
        } else if stage.opens & opens::SECOND != 0 {
            f.unlock = Some(unlocked(pack, opens::SECOND, Some("staff_sweep")));
        }
        add(&format!("{} passed", stage.key), f);
        let lost = facts(pack, &result(&stage.trial, false), Some(600));
        add(&format!("{} not passed", stage.key), lost);
    }
    let mut empty = facts(pack, &result("gate", true), None);
    empty.unlock = Some(unlocked(pack, opens::SPELL, None));
    add("a cell the weapon brings nothing to", empty);
    let waiting = death_facts();
    let mut held = death_facts();
    held.rise = Rise::AfterFight;
    let mut up = death_facts();
    up.rise = Rise::Up;
    let mut bare = death_facts();
    bare.rows.clear();
    bare.unbound = false;
    bare.zone = "arena".to_string();
    bare.said = death::sentence_of(None, None, false);
    for (name, facts) in [
        ("a death", waiting),
        ("a death in a fight that goes on", held),
        ("a death, up again", up),
        ("a death by nothing seen", bare),
    ] {
        out.push((name.to_string(), Body::Death(Box::new(facts))));
    }
    let mut refused = rite_facts(pack, "elder", &["wand", "staff"], None, false);
    refused.refuse(w(W::SaidRiteWeaponGoneText).to_string());
    let all = ["staff", "greataxe", "greatsword", "warhammer"];
    for (name, facts) in [
        (
            "the rite",
            rite_facts(pack, "elder", &["wand"], None, false),
        ),
        (
            "the rite, of four weapons",
            rite_facts(pack, "sorceress", &all, None, false),
        ),
        ("the rite, refused", refused),
        ("the rite, and the other weapons", {
            let mut facts = rite_facts(pack, "elder", &["wand"], None, false);
            facts.others_up = true;
            facts
        }),
        ("the late waking, and the other weapons", {
            let mut facts = rite_facts(pack, "veteran", &["crossbow"], None, true);
            facts.others_up = true;
            facts
        }),
        (
            "the rite of a gun",
            rite_facts(pack, "veteran", &[], None, false),
        ),
        (
            "the rite of one awake",
            rite_facts(pack, "soldier", &[], Some("earthshaker"), false),
        ),
        (
            "the late waking",
            rite_facts(pack, "veteran", &["crossbow", "sword"], None, true),
        ),
    ] {
        out.push((name.to_string(), Body::Rite(Box::new(facts))));
    }
    out.push(("the squad lent".to_string(), Body::Squad(lent())));
    // A squad of five (COMPANIONS.md 3.2), of the ones with the longest lines.
    let mut five = lent();
    for (key, role) in [("musketeer", "Striker"), ("shaman", "Healer")] {
        five.mates.push(squad::Mate::of(key, role, None));
    }
    out.push(("a squad of five".to_string(), Body::Squad(five)));
    out
}

/// What the hub says the weapons that are not carried would wake.
fn others(carried: &[&str]) -> Vec<gm_net::control::RiteOther> {
    let all = [
        ("sword", "break_armor"),
        ("greatsword", "will_of_steel"),
        ("dagger", "shadow_slash"),
        ("hammer", "earthshaker"),
        ("staff", "seal_of_silence"),
        ("axe", "primal_rage"),
        ("spear", "tail_wind"),
        ("bow", "arrow_rain"),
        ("wand", "sanctuary"),
        ("crossbow", "venom_bolt"),
    ];
    all.into_iter()
        .filter(|(weapon, _)| !carried.contains(weapon))
        .map(|(template, form)| gm_net::control::RiteOther {
            template: template.to_string(),
            form: form.to_string(),
        })
        .collect()
}

/// The three the dungeon lends (scripts/dev/play.sh).
fn lent() -> squad::Facts {
    let mates = [
        ("ironclad", "Vanguard"),
        ("mender", "Healer"),
        ("frostweaver", "Striker"),
    ];
    squad::Facts {
        mates: mates
            .map(|(key, role)| squad::Mate::of(key, role, None))
            .into(),
    }
}

/// B-5: "Who are they, do I pay them, can I lose them, are they players?"
#[test]
fn the_squad_s_card_answers_what_a_newcomer_asks() {
    let (mut cards, card, mut notices) = hold(Body::Squad(lent()));
    assert_eq!(cards.name(card), Some("squad"));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 10.0, UiInput::default(), &mut state);
    for mate in &lent().mates {
        assert!(state.shows(&mate.name) && !mate.line.is_empty(), "{mate:?}");
        assert!(state.shows(&mate.role), "{mate:?}");
    }
    let said = texts(&state).join(" ");
    for answer in [
        "garrison",
        "not players",
        "cost you nothing",
        "stands up again",
        "your blows wound them too",
    ] {
        assert!(said.contains(answer), "{answer:?} in {said:?}");
    }
    one_frame(&mut cards, card, 10.6, UiInput::default(), &mut state);
    let now = pressed(Key::Enter);
    assert_eq!(
        one_frame(&mut cards, card, 10.7, now, &mut state),
        CardAction::Done
    );
    notices.answer(card);
    assert!(notices.card_up().is_none());
}

/// The hub's card for a new character of `body` with its suggested build, carrying these
/// weapons.
fn rite_facts(
    pack: &ContentPack,
    body: &str,
    weapons: &[&str],
    essence: Option<&str>,
    bound: bool,
) -> rite::Facts {
    let n = pack
        .bodies
        .iter()
        .position(|b| b.key == body)
        .expect("a body");
    let two = gm_core::matrix::Aspects::two(
        gm_core::matrix::Element::Electric,
        gm_core::matrix::Element::Ground,
    );
    let build = Build::of_body(
        pack,
        n as u16,
        Mode::Fps,
        pack.bodies[n].floors,
        two,
        Vec::new(),
    );
    let card = gm_net::control::RiteCard {
        ready: true,
        bound,
        build: build.expect("a build"),
        forms: weapons
            .iter()
            .enumerate()
            .map(|(i, weapon)| gm_net::control::RiteForm {
                item: 100 + i as i64,
                template: weapon.to_string(),
                form: "seal_of_silence".to_string(),
                in_hand: i == 0,
            })
            .collect(),
        others: match essence {
            Some(_) => Vec::new(),
            None => others(weapons),
        },
        in_hand_takes_none: weapons.is_empty(),
        essence: essence.map(str::to_string),
    };
    let around = rite::Around {
        pack,
        rate: crate::describe::RATE,
        name: "Vesna",
        portrait: None,
        in_hand: "Wand".to_string(),
        key: Some(keys::Action::Skill(3)),
    };
    rite::Facts::of(&card, &around, |key| Some(format!("ability/{key}")))
}

/// The rite's page ties the words round the Essence together and says what the signature
/// costs, the wait read from the content (PLAY-B, B-34, B-36).
#[test]
fn the_rite_says_what_the_signature_is_and_when_it_is_back() {
    let pack = pack();
    let facts = rite_facts(&pack, "sorceress", &["staff"], None, false);
    let form = facts.forms.first().expect("a staff wakes one");
    let def = pack.abilities.iter().find(|a| a.key == "seal_of_silence");
    let back = crate::describe::cooldown(def.unwrap(), crate::describe::RATE).unwrap();
    assert!(form.line.starts_with("Your signature. "), "{}", form.line);
    // (The wait beside the name, where the eye is, and not at the end of the line.)
    assert_eq!(form.again, format!("Ready again after {back}, hit or miss"));
}

#[test]
fn every_card_is_whole_and_legible_in_every_frame() {
    let pack = pack();
    for (size, touch) in SIZES
        .map(|s| (s, false))
        .into_iter()
        .chain([((1560.0, 720.0), true)])
    {
        for (name, body) in every_card(&pack) {
            let (mut cards, card, _notices) = hold(body);
            let platform = if touch {
                Platform::Touch
            } else {
                Platform::Native
            };
            let mut state = UiState::default();
            let input = UiInput::default();
            for time in [1.0, 2.0] {
                let f = hands(time, Keys::Rpg, platform);
                let (canvas, _) = frame_of(&mut cards, card, size, touch, &f, &input, &mut state);
                assert!(
                    state.clipped.is_empty(),
                    "{name} at {size:?}: cut {:?}",
                    state.clipped
                );
                println!("{name} at {size:?}");
                tidy(&canvas, &state, PANEL_HIGH);
            }
        }
    }
}

/// Whatever sits in the cell a stage opens, its name and its line fit the card and the
/// banner of a 720p frame.
#[test]
fn every_ability_fits_the_card_and_the_banner() {
    let pack = pack();
    let size = (1280.0, 720.0);
    for def in &pack.abilities {
        let mut f = facts(&pack, &result("gate", true), None);
        let unlock = unlocked(&pack, opens::SPELL, Some(&def.key));
        let banner = unlock.banner("The Yard is behind you. You get 1 silver.".into(), {
            "Next: The Antechamber.".into()
        });
        f.unlock = Some(unlock);
        let (mut cards, card, mut notices) = hold(Body::Result(Box::new(f)));
        let mut state = UiState::default();
        let input = UiInput::default();
        let at = hands(1.0, Keys::Rpg, Platform::Native);
        let (canvas, _) = frame_of(&mut cards, card, size, false, &at, &input, &mut state);
        assert!(state.clipped.is_empty(), "{}: {:?}", def.key, state.clipped);
        tidy(&canvas, &state, PANEL_HIGH);
        notices.answer(card);
        notices.unlock("unlock", banner);
        let mut canvas = Recorder::with_bundle(size.0, size.1);
        let (state, _) = crate::notice::tests::lanes_on(
            &mut canvas,
            &mut notices,
            &crate::notice::tests::open(1.0),
            false,
        );
        let seen = state.find_id("notice.banner").expect("the banner").rect;
        // Under half of a 720p frame's width and a quarter of its height.
        assert!(
            seen.w <= 0.48 * size.0 && seen.h <= 0.25 * size.1,
            "{}: the banner is {seen:?}",
            def.key
        );
    }
}

fn texts(state: &UiState) -> Vec<&str> {
    state.seen.iter().map(|s| s.text.as_str()).collect()
}

fn one_frame(
    cards: &mut Cards,
    card: Card,
    time: f32,
    input: UiInput,
    state: &mut UiState,
) -> CardAction {
    let f = hands(time, Keys::Rpg, Platform::Native);
    frame_of(cards, card, (1280.0, 720.0), false, &f, &input, state).1
}

/// B-14, and every card there is or will be (`every_card`): a key drawn on a thing of a card
/// that is on asks for something, and a click on the same thing for the same.
#[test]
fn every_key_drawn_on_a_card_does_what_its_button_does() {
    let pack = pack();
    let mut tried = std::collections::BTreeMap::new();
    for (name, body) in every_card(&pack) {
        let first = |time: f32| {
            let (mut cards, card, notices) = hold(body.clone());
            let mut state = UiState::default();
            one_frame(&mut cards, card, time, UiInput::default(), &mut state);
            one_frame(&mut cards, card, time + 1.0, UiInput::default(), &mut state);
            (cards, card, notices, state)
        };
        let (.., state) = first(1.0);
        for cap in state
            .caps
            .iter()
            .filter(|c| c.heard == crate::ui::Heard::Here)
        {
            let on = |s: &&crate::ui::Seen| s.id.is_some() && s.rect.meet(cap.rect).is_some();
            let button = state.seen.iter().find(on).expect("a button under the cap");
            let id = button.id.as_ref().unwrap().as_str().to_string();
            if button.off {
                continue;
            }
            let (mut cards, card, _notices, mut st) = first(1.0);
            let press = crate::ui::tests::cap(&cap.cap);
            let by_key = one_frame(&mut cards, card, 2.1, press, &mut st);
            let (mut cards, card, _notices, mut st) = first(1.0);
            let press = click(&st, &id);
            let by_hand = one_frame(&mut cards, card, 2.1, press, &mut st);
            assert_ne!(by_key, CardAction::None, "{name}: {} on {id}", cap.cap);
            assert_eq!(by_key, by_hand, "{name}: {} on {id}", cap.cap);
            tried.insert((id, cap.cap.clone()), by_key);
        }
    }
    let want = [
        (
            "death.build",
            "C",
            CardAction::Open(keys::Action::OpenCharacter),
        ),
        ("death.close", "Esc", CardAction::Done),
        ("death.up", "Enter", CardAction::Done),
        ("result.go", "Enter", CardAction::Done),
        (
            "result.journey",
            "J",
            CardAction::Open(keys::Action::OpenJourney),
        ),
        ("rite.not_yet", "Esc", CardAction::Done),
        ("squad.go", "Enter", CardAction::Done),
    ];
    let tried: Vec<_> = tried
        .iter()
        .map(|((id, cap), action)| (id.as_str(), cap.as_str(), *action))
        .collect();
    assert_eq!(tried, want);
}

/// B-13: a card's title is in the game's own letter whatever its length, smaller where it is
/// long and never in another face; so is a banner's that names a stage or a place.
#[test]
fn a_cards_title_keeps_the_games_letter_at_every_length() {
    let pack = pack();
    for size in [(1280.0, 720.0), (1920.0, 1080.0), (2560.0, 1440.0)] {
        for (name, body) in every_card(&pack) {
            let title = match &body {
                Body::Result(facts) => facts.title.clone(),
                Body::Death(_) => w(W::DeathTitle).to_string(),
                Body::Rite(_) => w(W::RiteTitle).to_string(),
                Body::Squad(_) => w(W::SquadcardTitle).to_string(),
            };
            let (mut cards, card, _notices) = hold(body);
            let mut state = UiState::default();
            let f = hands(1.0, Keys::Action, Platform::Native);
            let input = UiInput::default();
            frame_of(&mut cards, card, size, false, &f, &input, &mut state);
            let seen = state.seen.iter().find(|s| s.text == title);
            let style = seen.unwrap_or_else(|| panic!("{name}: no {title:?}")).style;
            assert!(
                matches!(style, Style::Display | Style::Title),
                "{name} at {size:?}: {title:?} in {style:?}"
            );
        }
    }
}

fn pressed(key: Key) -> UiInput {
    UiInput {
        keys: vec![key],
        ..UiInput::default()
    }
}

/// A press and a release at a widget, as a UI script does it.
pub(super) fn click(state: &UiState, id: &str) -> UiInput {
    UiInput {
        cursor: state
            .find_id(id)
            .unwrap_or_else(|| panic!("no {id}"))
            .rect
            .centre(),
        pressed: true,
        released: true,
        ..UiInput::default()
    }
}

#[test]
fn a_pass_says_what_happened_that_it_counts_what_one_got_and_what_is_next() {
    let pack = pack();
    let mut f = facts(&pack, &result("gate", true), None);
    f.unlock = Some(unlocked(&pack, opens::SPELL, Some("firebolt")));
    let n = pack.stages.len();
    assert_eq!(f.over, format!("Stage 3 of {n} \u{b7} done"));
    assert_eq!(f.title, "The Gate is open");
    assert_eq!(
        f.tiles,
        [
            ("35 s".to_string(), "The fight".to_string()),
            ("Nobody died".to_string(), "You and your side".to_string()),
            ("41%".to_string(), "Your part of the fight".to_string()),
        ]
    );
    assert_eq!(f.why, part::it_counts([700, 300, 0, 0]));
    assert_eq!(f.next.as_ref().map(|n| n.0.as_str()), Some("The Hall"));
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    // (Put away, it lights the cell it told of.)
    assert_eq!(cards.opened(card), Some(opens::SPELL));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    let said = texts(&state);
    for words in ["Weapon skill unlocked", "Firebolt", "4", "Next: The Hall."] {
        assert!(said.contains(&words), "{words:?} is not in {said:?}");
    }
}

/// The numbers are the zone's and the trial's: nothing is asked of a stage whose trial asks
/// nothing, and no part is shown there.
#[test]
fn a_stage_that_asks_nothing_shows_no_part_and_no_rule() {
    let pack = pack();
    for stage in &pack.stages {
        let asks = pack
            .trials
            .iter()
            .any(|t| t.key == stage.trial && t.own > 0);
        let f = facts(&pack, &result(&stage.trial, true), None);
        let part = f.tiles.iter().any(|(_, of)| of == w(W::StagecardPartOf));
        assert_eq!(part, asks, "{}", stage.key);
        assert_eq!(!f.why.is_empty(), asks, "{}", stage.key);
    }
    // The last blow makes a stage one's own whatever the part: the card says which it was.
    let mut by_blow = result("gate", true);
    by_blow.own_part = 0;
    by_blow.acts = Acts::of([1, 0, 0, 0], ASKED);
    by_blow.last_blow = true;
    assert_eq!(facts(&pack, &by_blow, None).why, w(W::StagecardBlowCounts));
    // So does the wash where a stage asks for one: poisoned there, one may have no part.
    let mut washed = result("antechamber", true);
    washed.own_part = 0;
    washed.mix = PartMix::default();
    washed.wash = Wash::Done;
    assert_eq!(facts(&pack, &washed, None).why, w(W::StagecardWashCounts));
}

/// Every pass says what it paid, in the zone's numbers, or why it paid nothing: a player is
/// never left to look into the purse.
#[test]
fn every_pass_says_what_it_paid_or_why_not() {
    let pack = pack();
    let mut hall = result("hall", true);
    hall.reward = Reward {
        coin: 2,
        kits: 3,
        ammo: true,
    };
    let said = |r: &TrialResult| facts(&pack, r, None).pay.sentences();
    assert_eq!(
        said(&hall),
        [
            "You get 2 silver and 3 bandages.",
            "Your shot is full again."
        ]
    );
    // One bandage was missing of the three; then none was.
    hall.reward = Reward {
        coin: 2,
        kits: 1,
        ammo: false,
    };
    assert_eq!(said(&hall), ["You get 2 silver and 1 bandage."]);
    hall.reward.kits = 0;
    assert_eq!(
        said(&hall),
        ["You get 2 silver.", "Your bandages were full already."]
    );
    let stage = pack.stage_of("hall").expect("a stage").1;
    let unknown = pay::Pay::of(&hall, stage, None, None).sentences();
    assert_eq!(unknown[1], w(W::StagecardKitsNone));
    // The account's coin went to its other character: the zone's sentence comes next.
    hall.reward = Reward {
        coin: 0,
        kits: 3,
        ammo: false,
    };
    let mut elsewhere = facts(&pack, &hall, None).pay;
    assert!(elsewhere.owed);
    elsewhere.told("The coin for this went to Brann: a stage pays an account once.");
    assert!(!elsewhere.owed);
    assert_eq!(
        elsewhere.sentences(),
        [
            "You get 3 bandages.",
            "The coin for this went to Brann: a stage pays an account once."
        ]
    );
    // A stage that pays nothing says so, and where it leads or what it opened.
    let warden = facts(&pack, &result("warden", true), None);
    assert_eq!(warden.gives, "The Rite may be performed.");
    assert_eq!(warden.pay.sentences(), ["This stage pays no coin."]);
    // Unless the fight itself gave some.
    let stage = pack.stage_of("warden").expect("a stage").1;
    let gave = pay::Dropped {
        list: "Iron and 2 silver".to_string(),
        ..pay::Dropped::default()
    };
    let pay = pay::Pay::of(&result("warden", true), stage, Some(&gave), None);
    assert_eq!(pay.sentences(), ["From the fight: Iron and 2 silver."]);
    // Again: nothing, and why.
    let mut again = result("yard", true);
    again.first = false;
    let stage = pack.stage_of("yard").expect("a stage").1;
    assert_eq!(
        pay::Pay::of(&again, stage, None, None).sentences(),
        ["Passed before, so it pays nothing."]
    );
    // Whatever the stage and whatever the zone paid of it: never silence, never a 0.
    for stage in &pack.stages {
        for reward in [stage.reward, Reward::default()] {
            let mut r = result(&stage.trial, true);
            r.reward = reward;
            let pay = facts(&pack, &r, None).pay;
            let said = pay.sentences();
            assert!(pay.owed || !said.is_empty(), "{}", stage.key);
            for line in said {
                assert!(!line.contains(" 0 "), "{line}");
                let found = lint::drawn(&line, &lint::shipped());
                assert!(found.is_empty(), "{line:?}: {found:?}");
            }
        }
    }
}

/// What each did stands in the table by its kinds: a tank and a healer find their work in it,
/// and support has a column where anybody gave some.
#[test]
fn a_tank_and_a_healer_find_their_work_in_the_table() {
    let pack = pack();
    let shown = |r: &TrialResult| -> Vec<String> {
        let mut f = facts(&pack, r, None);
        f.open = true;
        let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
        let mut state = UiState::default();
        one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
        texts(&state).into_iter().map(str::to_string).collect()
    };
    let mut r = result("gate", true);
    r.side[0].did = Did {
        damage: 0,
        guarded: 47,
        healed: 35,
        helped: 0,
    };
    let said = shown(&r);
    for words in [
        "Damage", "Guarding", "Healing", "Part", "You", "47", "35", "41%",
    ] {
        assert!(
            said.iter().any(|s| s == words),
            "{words:?} is not in {said:?}"
        );
    }
    assert!(!said.iter().any(|s| s == "Helping"), "{said:?}");
    assert!(
        !said.iter().any(|s| s.starts_with("You wounded")),
        "{said:?}"
    );
    r.side[0].did.helped = 9;
    // (B-48: what he did to his own side stands under his row, and is no work of his.)
    r.own_side = 28;
    let said = shown(&r);
    assert!(said.iter().any(|s| s == "Helping") && said.iter().any(|s| s == "9"));
    let own = said
        .iter()
        .position(|s| s == "You wounded your own side: 28");
    let at = |words: &str| said.iter().position(|s| s == words);
    assert!(at("You") < own && own < at("Ironclad"), "{said:?}");
    assert!(said.iter().any(|s| s == "41%"), "{said:?}");
}

/// The rule stands over the table: his own row, whatever it holds, and what would have made the
/// stage his, on one card.
#[test]
fn what_makes_it_his_stands_over_who_did_what() {
    let pack = pack();
    let mut r = result("gate", false);
    (r.own_part, r.acts) = (31, Acts::of([5, 0, 0, 0], ASKED));
    r.side[0].did.damage = 6;
    r.own_side = 28;
    let mut f = facts(&pack, &r, None);
    f.open = true;
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    let said = texts(&state).join(" ");
    let at = |words: &str| {
        said.find(words)
            .unwrap_or_else(|| panic!("no {words:?}: {said}"))
    };
    assert!(at("8 make it yours.") < at("You wounded your own side: 28"));
    assert!(at("You wounded your own side: 28") < at("Ironclad"));
}

#[test]
fn a_fight_that_did_not_count_says_why_what_to_do_and_when_it_can_be_had_again() {
    let pack = pack();
    let f = facts(&pack, &result("gate", false), Some(600));
    assert_eq!(f.title, "The Gate: not yet");
    let nothing = part::Own::default();
    assert_eq!(f.why, nothing.why_not(true));
    assert_eq!(f.how, [part::what_counts(3)]);
    // Nothing of one's own is no "0%".
    assert_eq!(f.tiles.len(), 2, "{:?}", f.tiles);
    // He did something, and less than is asked: how much, and how much makes it his.
    let mut some = result("gate", false);
    some.own_part = 42;
    some.failure = Some(TrialFailure::OwnShare {
        have: 42,
        need: 100,
    });
    let f2 = facts(&pack, &some, Some(600));
    assert_eq!(
        f2.why,
        "Your squad carried this one. Your part 4%. A tenth makes it yours."
    );
    assert_eq!(f2.tiles[2].0, "4%");
    // Or how often, and how often is enough, where he is nearer to that; and once it is
    // enough the card says that this is what made it his.
    some.own_part = 31;
    some.acts = Acts::of([0, 0, 5, 0], ASKED);
    assert_eq!(
        facts(&pack, &some, None).why,
        "Your squad carried this one. You healed 5 times. 8 make it yours."
    );
    let mut heals = result("gate", true);
    heals.own_part = 77;
    heals.acts = Acts::of([0, 0, 9, 0], ASKED);
    assert_eq!(
        facts(&pack, &heals, None).why,
        "You healed 9 times. That makes it yours."
    );
    assert!(f.next.is_none() && f.pay == pay::Pay::default());
    // His squad had won it before he was in it; a healer reads what a healer does.
    let mut late = result("hall", false);
    late.failure = Some(TrialFailure::NotThere);
    late.role = 0;
    let f = facts(&pack, &late, None);
    assert_eq!(f.why, nothing.why_not(false));
    assert_eq!(f.how, [part::what_counts(0)]);
    // A pass the hub has not written, because an earlier stage comes first (START.md 5, "In
    // order"): the card names that stage.
    let (hall, _) = pack.stage_of("hall").expect("the Hall");
    let mut early = result("warden", false);
    early.failure = Some(TrialFailure::OutOfTurn { first: hall as u8 });
    let f = facts(&pack, &early, None);
    assert_eq!(f.why, gm_words::order::out_of_turn("hall"));
    assert!(f.how.is_empty(), "{:?}", f.how);
    // Every other way a trial can fail has a sentence a player may read.
    use gm_net::control::RoleLens;
    let mut all = vec![
        TrialFailure::TooSlow {
            secs: 400,
            limit: 300,
        },
        TrialFailure::Deaths {
            deaths: 2,
            limit: 1,
        },
        TrialFailure::Humans {
            humans: 2,
            limit: 1,
        },
        TrialFailure::Practised,
    ];
    for lens in [
        RoleLens::Damage,
        RoleLens::Tank,
        RoleLens::Healing,
        RoleLens::Command,
    ] {
        all.push(TrialFailure::Role {
            lens,
            have: 120,
            need: 500,
        });
    }
    for failure in all {
        let line = result::why_not(failure);
        let found = lint::drawn(&line, &lint::shipped());
        assert!(!line.is_empty() && found.is_empty(), "{line:?}: {found:?}");
    }
}

/// When its keepers stand again is the zone's word, counted down while the card is read: ten
/// minutes are not waited for, under one the button is "Try again".
#[test]
fn a_fight_can_be_had_again_when_the_zone_says() {
    let pack = pack();
    let f = facts(&pack, &result("gate", false), Some(90));
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    let mut at = |time: f32| {
        one_frame(&mut cards, card, time, UiInput::default(), &mut state);
        let go = state.find_id("result.go").expect("the button").text.clone();
        let said = texts(&state)
            .into_iter()
            .find(|t| t.starts_with("They stand"));
        (go, said.map(str::to_string).unwrap_or_default())
    };
    at(0.0);
    let [on, again] = [W::StagecardGoOn, W::StagecardAgain].map(|id| w(id).to_string());
    assert_eq!(at(2.0), (on, part::back_in(88)));
    assert_eq!(at(40.0), (again.clone(), part::back_in(50)));
    assert_eq!(
        at(95.0),
        (again.clone(), w(W::StagecardBackNow).to_string())
    );
    // The dungeon's stand again when it is made new, and not while anybody is inside: the
    // card says that this raid cannot give it any more and when the dungeon is new (the
    // sentence is longer than the card is wide: its lines, read together).
    let f = facts(&pack, &result("gate", false), None);
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 2.0, UiInput::default(), &mut state);
    let read = texts(&state).join(" ");
    assert!(read.contains(w(W::StagecardBackNew)), "{read}");
    assert!(read.contains(gm_words::order::new_when()), "{read}");
    assert!(!state.shows(&again));
    // The Yard's master never left.
    let f = facts(&pack, &result("yard", false), None);
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 2.0, UiInput::default(), &mut state);
    assert!(state.shows(w(W::StagecardBackNow)) && state.shows(&again));
}

/// The blow that won the fight is no answer: for half a second nothing presses, then Enter,
/// Escape and the gold button all do.
#[test]
fn a_card_is_answered_by_its_button_enter_and_escape_and_not_by_the_last_blow() {
    let pack = pack();
    for answer in ["key", "escape", "click"] {
        let f = facts(&pack, &result("gate", true), None);
        let (mut cards, card, mut notices) = hold(Body::Result(Box::new(f)));
        let mut state = UiState::default();
        one_frame(&mut cards, card, 10.0, UiInput::default(), &mut state);
        assert!(state.find_id("result.go").is_some_and(|b| b.off));
        let input = |state: &UiState| match answer {
            "key" => pressed(Key::Enter),
            "escape" => pressed(Key::Escape),
            _ => click(state, "result.go"),
        };
        let early = input(&state);
        assert_eq!(
            one_frame(&mut cards, card, 10.2, early, &mut state),
            CardAction::None
        );
        one_frame(&mut cards, card, 10.6, UiInput::default(), &mut state);
        assert!(state.find_id("result.go").is_some_and(|b| !b.off));
        let now = input(&state);
        assert_eq!(
            one_frame(&mut cards, card, 10.7, now, &mut state),
            CardAction::Done,
            "{answer}"
        );
        cards.forget(card);
        notices.answer(card);
        assert!(cards.name(card).is_none() && notices.card_up().is_none());
    }
}

/// A squad runs on into the next room: the card does not take the keys there. Its news is a
/// banner, once, and again with the skill when that is told of; then the card, once.
#[test]
fn a_result_waits_for_calm_and_its_news_is_said_meanwhile() {
    use super::later::{Later, Now, Tell};
    let pack = pack();
    let gate = facts(&pack, &result("gate", true), None);
    let mut later = Later::default();
    later.wait(gate.clone());
    // The last blow has only just fallen: nothing is said that a card says at once after.
    assert!(later.step(Now::Soon).is_empty());
    let news = |tells: Vec<Tell>| match tells.as_slice() {
        [Tell::News(id, banner)] => (id.clone(), (**banner).clone()),
        other => panic!("one line of news, not {other:?}"),
    };
    let (id, plain) = news(later.step(Now::Busy));
    assert_eq!(
        (id.as_str(), plain.name.as_str()),
        ("result.gate", "The Gate is open")
    );
    assert_eq!(plain.line, w(W::StagecardNoCoin));
    assert!(later.step(Now::Busy).is_empty(), "said once");
    let skill = unlocked(&pack, opens::SPELL, Some("firebolt"));
    assert!(later.unlocked("gate", &skill) && !later.unlocked("hall", &skill));
    let (_, banner) = news(later.step(Now::Busy));
    assert_eq!(banner.name, "Firebolt");
    assert_eq!(banner.done, "The Gate is open. This stage pays no coin.");
    assert_eq!(banner.next, "Next: The Hall.");
    let cards = later.step(Now::Calm);
    let whole = result::Facts {
        unlock: Some(skill.clone()),
        ..gate
    };
    assert_eq!(cards, [Tell::Card(Box::new(whole))]);
    assert!(later.step(Now::Calm).is_empty());
    // Fought again before it was calm, and passed: the pass is the card, with its skill.
    later.wait(facts(&pack, &result("gate", false), None));
    assert!(
        !later.unlocked("gate", &skill),
        "a fight not passed opens nothing"
    );
    later.wait(facts(&pack, &result("gate", true), None));
    assert!(later.unlocked("gate", &skill));
    let cards = later.step(Now::Calm);
    assert!(
        matches!(cards.as_slice(), [Tell::Card(f)] if f.passed && f.unlock.is_some()),
        "{cards:?}"
    );
    // A fight that did not count: its news is why.
    later.wait(facts(&pack, &result("gate", false), None));
    let (_, lost) = news(later.step(Now::Busy));
    assert_eq!(
        (lost.name.as_str(), lost.line.as_str()),
        (
            "The Gate: not yet",
            part::Own::default().why_not(true).as_str()
        )
    );
}

/// B-6 and B-27: one table, the player's row the first, always, at nothing as well; every
/// row's kinds are all of its work, and the parts add up to a hundred and say of the player
/// what the card says above.
#[test]
fn who_did_what_begins_with_the_player_and_adds_up() {
    let pack = pack();
    let shares = |r: &TrialResult| facts(&pack, r, None).shares;
    let names = |r: &TrialResult| -> Vec<(String, u32)> {
        shares(r).iter().map(|s| (s.name.clone(), s.part)).collect()
    };
    let row = |name: &str, part: u32| (name.to_string(), part);
    let won = result("gate", true);
    let rows = shares(&won);
    assert!(rows[0].own && rows[1..].iter().all(|s| !s.own));
    assert_eq!(rows[0].did, won.side[0].did);
    assert_eq!(
        names(&won),
        [
            row("You", 41),
            row("Ironclad", 31),
            row("Frostweaver", 22),
            row("Mender", 6)
        ]
    );
    // He stood by, and it says so.
    let lost = result("gate", false);
    assert_eq!(names(&lost)[0], row("You", 0));
    // The Warden of PLAY-B: 3% of the work, which was half blows taken.
    let mut warden = result("warden", true);
    warden.own_part = 34;
    warden.side[0].did = Did {
        damage: 21,
        guarded: 29,
        healed: 0,
        helped: 9,
    };
    warden.side[1].did.damage = 675;
    warden.side[2].did.damage = 780;
    warden.side[3].did.healed = 190;
    assert_eq!(names(&warden)[0], row("You", 3));
    // The tile over the table and the row in it round alike.
    warden.own_part = 48;
    let tile = &facts(&pack, &warden, None).tiles[2].0;
    assert_eq!((tile.as_str(), &names(&warden)[0]), ("4%", &row("You", 4)));
    // Whatever the numbers are, the column adds up, and the own part is the card's own.
    for own in [0, 1, 4, 5, 34, 48, 333, 995, 1000] {
        for work in [[1, 1, 1], [0, 0, 7], [5, 90, 13], [1000, 1, 1]] {
            let mut r = result("gate", true);
            r.own_part = own;
            for (of, work) in r.side[1..].iter_mut().zip(work) {
                of.did = Did {
                    damage: work,
                    ..Did::default()
                };
            }
            let rows = names(&r);
            let sum: u32 = rows.iter().map(|(_, part)| part).sum();
            assert_eq!(
                (rows[0].1, sum),
                (part::whole(own).into(), 100),
                "{own} {work:?}"
            );
        }
    }
    // A full party: the five who did the most beside him.
    let mut many = result("gate", true);
    let one = many.side[1].clone();
    many.side.extend(std::iter::repeat_n(one, 12));
    assert_eq!(names(&many).len(), 6);
    // Alone there is nobody to tell apart.
    let mut alone = result("yard", true);
    alone.side.truncate(1);
    assert!(shares(&alone).is_empty());
}

/// B-26: what the fight gave stands on the card by its own picture and name, with what it is
/// good for under it; in a banner and in the log it is a sentence.
#[test]
fn what_the_fight_gave_has_its_pictures() {
    let pack = pack();
    let icon = |key: &str| Some(format!("material/{key}"));
    let dropped = pay::Dropped {
        list: "Iron, Ash and 2 silver".to_string(),
        things: vec![
            ("Iron".to_string(), icon("iron")),
            ("Ash".to_string(), icon("ash")),
        ],
        coin: 2,
    };
    let f = facts_with(&pack, &result("warden", true), None, Some(&dropped));
    let said = "From the fight: Iron, Ash and 2 silver.";
    assert!(
        f.pay.sentences().iter().any(|s| s == said),
        "{:?}",
        f.pay.sentences()
    );
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    let shown = texts(&state);
    for words in [
        w(W::StagecardDroppedHead),
        "Iron",
        "Ash",
        "2 silver",
        w(W::StagecardDroppedFor),
    ] {
        assert!(shown.contains(&words), "{words:?} is not in {shown:?}");
    }
    assert!(!shown.contains(&said), "once, not twice: {shown:?}");
}

#[test]
fn who_did_what_unfolds_and_folds_and_moves_nothing() {
    let pack = pack();
    let mut f = facts(&pack, &result("gate", true), None);
    f.unlock = Some(unlocked(&pack, opens::SPELL, Some("firebolt")));
    let (mut cards, card, _notices) = hold(Body::Result(Box::new(f)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 2.0, UiInput::default(), &mut state);
    let go = state.find_id("result.go").expect("the button").rect;
    assert!(!texts(&state).contains(&"Mender"));
    let press = click(&state, "result.who");
    let asked = one_frame(&mut cards, card, 2.1, press, &mut state);
    assert_eq!(asked, CardAction::None);
    one_frame(&mut cards, card, 2.2, UiInput::default(), &mut state);
    let said = texts(&state);
    assert!(
        said.contains(&"Mender") && said.contains(&"12") && said.contains(&"6%"),
        "{said:?}"
    );
    assert!(!said.contains(&"Firebolt"));
    assert_eq!(state.find_id("result.go").expect("the button").rect, go);
    // Enter is still what the gold button says it is.
    assert_eq!(state.focus(), Some("result.go"));
    let press = click(&state, "result.who");
    one_frame(&mut cards, card, 2.3, press, &mut state);
    one_frame(&mut cards, card, 2.4, UiInput::default(), &mut state);
    assert!(texts(&state).contains(&"Firebolt"));
}

/// "Journey" beside the gold button opens the map, on the stage the card is about
/// (`App::card_act`).
#[test]
fn a_result_s_card_opens_the_journey_on_its_stage() {
    let pack = pack();
    let body = Body::Result(Box::new(facts(&pack, &result("gate", true), None)));
    let (mut cards, card, _notices) = hold(body);
    let mut state = UiState::default();
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 2.0, UiInput::default(), &mut state);
    let press = click(&state, "result.journey");
    let asked = one_frame(&mut cards, card, 2.1, press, &mut state);
    assert_eq!(asked, CardAction::Open(crate::keys::Action::OpenJourney));
    assert_eq!(cards.stage_of(card), Some("gate"));
    let (dead, card, _notices) = hold(Body::Death(Box::new(death_facts())));
    assert_eq!(dead.stage_of(card), None);
}

/// The key of a new skill is the one its cell has: the actives are packed, so a body
/// without a skill of its own has its weapon's one key earlier.
#[test]
fn an_unlock_names_the_key_of_the_cell_the_skill_sits_in() {
    let pack = pack();
    let icon = |_: &str| None;
    let spell = index(&pack, "firebolt");
    let with = kit(&pack, "elder", Mode::Rpg, "firebolt");
    let f = unlock::Facts::of(opens::SPELL, Some(spell), &pack, &with, icon).unwrap();
    assert_eq!(f.action, Some(keys::Action::Skill(2)));
    assert_eq!(
        (f.name.as_str(), f.over.as_str()),
        ("Firebolt", "Weapon skill unlocked")
    );
    let worn = Worn {
        spell: Some(spell),
        ..Worn::default()
    };
    let mut preset = pack.builds[0].build.clone();
    preset.body = None;
    preset.actives.clear();
    let bare = Kit::from_build(&preset, &worn, &pack);
    let f = unlock::Facts::of(opens::SPELL, Some(spell), &pack, &bare, icon).unwrap();
    assert_eq!(f.action, Some(keys::Action::Skill(1)));
    // The gun's hands have the second move on a number, the others on the right button.
    let sweep = index(&pack, "staff_sweep");
    for (mode, action) in [
        (Mode::Action, keys::Action::Second),
        (Mode::Rpg, keys::Action::Second),
        (Mode::Fps, keys::Action::Weapon(2)),
    ] {
        let kit = kit(&pack, "elder", mode, "firebolt");
        let f = unlock::Facts::of(opens::SECOND, Some(sweep), &pack, &kit, icon).unwrap();
        assert_eq!(f.action, Some(action), "{mode:?}");
        assert!(!keys::cap(action, mode, Platform::Native).is_empty());
    }
    // Nothing for the weapon in hand: it says so and names no key. The arena is no cell.
    let f = unlock::Facts::of(opens::SPELL, None, &pack, &with, icon).unwrap();
    assert_eq!((f.action, f.line.as_str()), (None, w(W::UnlockNothing)));
    assert!(unlock::Facts::of(opens::ARENA, None, &pack, &with, icon).is_none());
}

/// The banner says the cell's name once (the review of 2026-12-24 found it twice).
#[test]
fn the_banner_says_the_cell_once_and_its_key_as_a_cap() {
    let pack = pack();
    let mut notices = Notices::default();
    let facts = unlocked(&pack, opens::SECOND, Some("staff_sweep"));
    notices.unlock(
        "unlock",
        facts.banner("The Yard is behind you.".into(), String::new()),
    );
    let mut canvas = Recorder::with_bundle(1920.0, 1080.0);
    let mut f = crate::notice::tests::open(0.0);
    f.keys = Keys::Rpg;
    let (state, _) = crate::notice::tests::lanes_on(&mut canvas, &mut notices, &f, false);
    let times = texts(&state)
        .iter()
        .filter(|t| t.contains("Second move"))
        .count();
    assert_eq!(times, 1, "{:?}", texts(&state));
    assert!(state.shows("Sweep") && state.shows("2"));
    let seen = state.find_id("notice.banner").expect("the banner").rect;
    assert!(
        seen.w <= 0.32 * 1920.0 && seen.h <= 0.16 * 1080.0,
        "a banner comes while one plays: {seen:?}"
    );
    assert_eq!(notices.take_said().len(), 1);
}

// ---------- the own death ----------

#[test]
fn the_last_blows_are_kept_with_what_they_were_and_ticks_are_one_row() {
    let mut log = Blows::default();
    log.acting(7, 40, 1.0);
    log.took(7, 12, &[], 1.2);
    // A bleed of seven's: three ticks, one row, in the place of the last.
    let bleed = [(Status::Bleed, 7, 3)];
    for tick in 0..3 {
        log.took(7, 3, &bleed, 2.0 + tick as f32);
    }
    // A blow of a body last seen acting long ago: nobody knows of what.
    log.took(9, 21, &bleed, 9.0);
    log.took(9, 0, &bleed, 9.1);
    let rows: Vec<_> = log
        .last()
        .map(|b| (b.from, b.by, b.amount, b.times))
        .collect();
    assert_eq!(
        rows,
        [
            (9, By::Unseen, 21, 1),
            (7, By::Effect(Status::Bleed), 3, 3),
            (7, By::Ability(40), 12, 1),
        ]
    );
    for n in 0..40 {
        log.took(9, 5 + n, &[], 10.0);
    }
    assert_eq!(log.last().count(), death::ROWS);
    log.clear();
    assert_eq!(log.last().count(), 0);
}

#[test]
fn who_struck_and_left_keeps_the_name_in_this_life() {
    let mut log = Blows::default();
    log.struck_by(7, Some(death::Who::person("Ironclad")));
    log.took(7, 11, &[], 1.0);
    log.struck_by(7, None);
    log.took(7, 3, &[(Status::Bleed, 7, 3)], 4.0);
    assert_eq!(log.who(7).map(|who| who.name).as_deref(), Some("Ironclad"));
    assert_eq!(log.who(9), None);
    log.clear();
    assert_eq!(log.who(7), None);
}

/// A blow is told as it lands. What the last frame drew is a render delay older (two ticks
/// at 20 Hz) and a frame: together a dagger's whole wind-up where frames are slow. So a blow
/// has its name from what the zone's newest snapshots say its body is at, not from the
/// picture, which was still at the blow before.
#[test]
fn a_blow_has_its_name_from_the_newest_word_and_not_from_the_picture() {
    use gm_core::build::Sheet;
    use gm_core::collide::BoxWorld;
    use gm_core::sim::anim;
    use gm_net::snapshot::{EntityState, Snapshot, SpawnInfo, flags};
    let (pack, rate) = (pack(), gm_core::tick::TickRate::TOWN);
    let own = Sheet::new(pack.build("ironclad").unwrap().clone(), &pack, 1);
    let mut c = gm_net::client::ClientState::new(1, rate, own);
    let body = |id, anim, acting| EntityState {
        id,
        spawn: SpawnInfo::Player {
            frame: 1,
            team: id as u8,
            aspects: 1,
        },
        pos: Default::default(),
        yaw: 0,
        pitch: 0,
        vel: None,
        anim,
        acting,
        health: Some(100),
        flags: flags::ALIVE | flags::ON_GROUND,
        status: 0,
    };
    let (first, second) = (index(&pack, "dagger"), index(&pack, "throwing_knife"));
    // The cut, then from tick 109 the knife. The last frame had heard tick 110; its hit is
    // told with tick 111's snapshot in and before another frame is drawn.
    let hear = |c: &mut gm_net::client::ClientState, tick| {
        let (anim, act) = match tick {
            ..=104 => (anim::WINDUP, first + 1),
            105..=108 => (anim::RECOVER, first + 1),
            _ => (anim::WINDUP, second + 1),
        };
        let mut snap = Snapshot::new(tick);
        snap.entities = vec![body(1, 0, 0), body(7, anim, act)];
        snap.normalize(None);
        c.on_snapshot(&BoxWorld::floor(), &snap.encode(None))
            .expect("a snapshot");
    };
    (100..=110).for_each(|tick| hear(&mut c, tick));
    let drawn = c.others_at(c.render_tick(0.0))[0].acting;
    assert_eq!(drawn, first + 1, "the picture is still at the cut");
    hear(&mut c, 111);
    let mut log = Blows::default();
    log.told(7, &c, 5.0);
    log.took(7, 9, &[], 5.0);
    let blow = log.last().next().expect("a blow");
    assert_eq!(
        (blow.by, blow.acts.as_slice()),
        (By::Ability(second), &[second, first][..])
    );
    // Three seconds on, still at the knife: that is not forgotten, the cut is. And a body the
    // zone told nothing of has no name for its blow.
    (112..=171).for_each(|tick| hear(&mut c, tick));
    log.told(7, &c, 8.0);
    log.took(7, 9, &[], 8.0);
    assert_eq!(log.last().next().expect("a blow").acts, [second]);
    log.told(8, &c, 8.0);
    log.took(8, 9, &[], 8.0);
    assert_eq!(log.last().next().expect("a blow").by, By::Unseen);
}

/// The killing blow is of the ability that deals what the zone says it was, among those its
/// body was at: a slow frame saw a cutthroat already at the stab after the cut that killed
/// (2026-12-24: "Rising Stab, 4 Slash damage").
#[test]
fn the_killing_blow_is_of_an_ability_that_can_have_dealt_it() {
    let pack = pack();
    let mut log = Blows::default();
    log.acting(7, 1, 1.0);
    log.acting(7, 2, 1.1);
    log.acting(7, 1, 1.2);
    log.acting(7, 3, 1.3);
    log.took(7, 4, &[], 1.4);
    let blow = log.last().next().expect("a blow");
    assert_eq!(
        (blow.by, blow.acts.as_slice()),
        (By::Ability(3), &[3, 1, 2][..])
    );
    let def = |key: &str| &pack.abilities[index(&pack, key) as usize];
    use gm_net::control::Delivery;
    for (key, by, kind, can) in [
        ("dagger", Delivery::Melee, DamageType::Slash, true),
        ("dagger", Delivery::Melee, DamageType::Pierce, false),
        ("dagger", Delivery::Projectile, DamageType::Slash, false),
        (
            "throwing_knife",
            Delivery::Projectile,
            DamageType::Pierce,
            true,
        ),
        ("throwing_knife", Delivery::Melee, DamageType::Pierce, false),
        // A spell takes its caster's element.
        ("firebolt", Delivery::Projectile, DamageType::Water, true),
        ("firebolt", Delivery::Projectile, DamageType::Blunt, false),
    ] {
        assert_eq!(
            death::can_be(&def(key).ability, by, kind),
            can,
            "{key} {by:?} {kind:?}"
        );
    }
}

#[test]
fn a_death_is_said_plainly_with_what_is_known() {
    let cutthroat = Who::creature("cutthroat", "Cutthroat");
    assert_eq!(
        death::sentence_of(Some(&cutthroat), Some("Throwing Knife"), false),
        "A cutthroat killed you with Throwing Knife."
    );
    assert_eq!(
        death::sentence_of(Some(&cutthroat), None, false),
        "A cutthroat killed you."
    );
    let venomer = Who::creature("venomer", "Venomer");
    assert_eq!(
        death::sentence_of(Some(&venomer), Some("Bleeding"), true),
        "Bleeding killed you. A venomer put it on you."
    );
    assert_eq!(death::sentence_of(None, None, false), w(W::DeathByUnknown));
    assert_eq!(
        death::sentence_of(Some(&Who::person("Mirela")), None, false),
        "Mirela killed you."
    );
}

/// The first death seen in a client was a line in the dungeon: a player is of a team in
/// every zone, and the team was asked.
#[test]
fn a_death_is_a_card_wherever_the_journey_is_walked() {
    let pack = pack();
    for stage in &pack.stages {
        assert!(death::is_a_card(&pack.stages, &stage.zone), "{}", stage.key);
    }
    assert!(!death::is_a_card(&pack.stages, "arena"));
}

/// One or two lines, never none; a key only where the style has it; under a finger none.
#[test]
fn what_to_try_is_never_nothing_and_names_only_keys_one_has() {
    let pack = pack();
    let guards = [None, guard(&pack, None), guard(&pack, Some("shield_wall"))];
    let creatures: Vec<Who> = pack
        .creatures
        .iter()
        .map(|c| Who::creature(&c.key, &c.name))
        .collect();
    let advices = [
        Advice::None,
        Advice::UseKit,
        Advice::Guard,
        Advice::DodgeHeavy,
        Advice::StepOut,
        Advice::Cleanse,
        Advice::CloseIn,
    ];
    let person = Who::person("Mirela");
    let maul = ability(&pack, "maul");
    let last = Last {
        effect: Some(Status::Bleed),
        of: &[&maul],
    };
    for who in creatures.iter().chain([&person]) {
        for advice in advices {
            for style in [Keys::Action, Keys::Rpg, Keys::Fps] {
                for platform in [Platform::Native, Platform::Browser, Platform::Touch] {
                    let cleanses = [None, Some("Purify")].into_iter();
                    let hands = cleanses.flat_map(|c| guards.iter().map(move |g| (c, g.as_ref())));
                    for (cleanse, guard) in hands {
                        let own = Own {
                            cleanse,
                            guard,
                            kit: guard.map(|_| Action::Item(3)),
                            ..own(style, platform)
                        };
                        let lines = death::tries(advice, last, Some(who), own);
                        assert!((1..=2).contains(&lines.len()), "{lines:?}");
                        for line in &lines {
                            let drawn = crate::words::caps(line, style, platform);
                            let found = lint::drawn(&drawn, &lint::shipped());
                            assert!(found.is_empty(), "{drawn:?}: {found:?}");
                            assert!(!drawn.contains('{'), "{style:?} {platform:?}: {drawn:?}");
                            assert!(platform != Platform::Touch || !line.contains("{k."));
                        }
                    }
                }
            }
        }
    }
    let venomer = creatures.iter().find(|w| w.name == "Venomer").unwrap();
    let washes = Own {
        cleanse: Some("Purify"),
        ..own(Keys::Rpg, Platform::Native)
    };
    let own = death::tries(Advice::Cleanse, last, Some(venomer), washes);
    assert!(own[0].starts_with("Your Purify"), "{own:?}");
}

#[test]
fn a_guard_is_advised_the_way_its_own_words_say() {
    let pack = pack();
    let maul = ability(&pack, "maul");
    let last = Last {
        of: &[&maul],
        ..Last::default()
    };
    for (off_hand, key) in [
        (None, "parry"),
        (Some("shield_wall"), "shield_wall"),
        (Some("brace"), "brace"),
    ] {
        let guard = guard(&pack, off_hand);
        let says = gm_words::find("ability", key, "line").expect("its words");
        let taps = says.starts_with("Tap just before a blow lands");
        assert!(taps || says.starts_with("Hold "), "{says}");
        for (style, platform) in [
            (Keys::Action, Platform::Native),
            (Keys::Rpg, Platform::Browser),
            (Keys::Action, Platform::Touch),
            (Keys::Rpg, Platform::Touch),
        ] {
            let tries = |guard| {
                let own = Own {
                    guard,
                    ..own(style, platform)
                };
                death::tries(Advice::Guard, last, None, own).remove(0)
            };
            let line = tries(guard.as_ref());
            let said = [" Hold ", " Tap ", " just before it lands."].map(|s| line.contains(s));
            assert_eq!(said, [!taps, taps, taps], "{says} {platform:?}: {line}");
            assert_eq!(line.contains("{k.guard}"), platform != Platform::Touch);
            assert_eq!(tries(None), w(W::TeachDodgeText));
        }
    }
}

fn deliveries(blow: &Ability) -> Vec<(Delivery, DamageType, Option<Status>)> {
    let kinds = [
        DamageType::Slash,
        DamageType::Pierce,
        DamageType::Blunt,
        DamageType::Ground,
        DamageType::Grass,
    ];
    let mut out = Vec::new();
    for by in [Delivery::Melee, Delivery::Projectile, Delivery::Area] {
        let kind = kinds.into_iter().find(|k| death::can_be(blow, by, *k));
        out.extend(kind.map(|kind| (by, kind, None)));
    }
    let left = blow.steps.iter().filter_map(|step| match &step.verb {
        Verb::Projectile(bolt) => bolt.on_hit.iter().find_map(|t| match t {
            Trigger::Status(s) if s.status == Status::Venom => Some(s.status),
            _ => None,
        }),
        _ => None,
    });
    out.extend(left.map(|status| (Delivery::Dot, DamageType::Grass, Some(status))));
    out
}

#[test]
fn no_creature_s_blow_is_answered_with_what_is_not_true_of_it() {
    let pack = pack();
    let guards = [None, guard(&pack, None), guard(&pack, Some("shield_wall"))];
    let mut said = std::collections::BTreeSet::new();
    let killers = pack.creatures.iter().filter(|c| !c.npc && c.spares == 0.0);
    for creature in killers {
        let who = Who::creature(&creature.key, &creature.name);
        let kit = Kit::from_build(&creature.build, &Worn::default(), &pack).abilities;
        for blow in &kit {
            let arcs = || {
                blow.steps.iter().filter_map(|step| match &step.verb {
                    Verb::MeleeArc(arc) => Some(arc),
                    _ => None,
                })
            };
            let areas = || {
                blow.steps.iter().filter_map(|step| match &step.verb {
                    Verb::AreaEffect(area) => Some(area),
                    _ => None,
                })
            };
            for (by, kind, effect) in deliveries(blow) {
                let advice = match by {
                    Delivery::Melee if blow.heavy => Advice::DodgeHeavy,
                    Delivery::Melee => Advice::Guard,
                    Delivery::Projectile => Advice::CloseIn,
                    Delivery::Area => Advice::StepOut,
                    Delivery::Dot => Advice::Cleanse,
                };
                for seen in [Some(blow), None] {
                    let of = death::blows_of(seen, &kit, by, kind);
                    for guard in &guards {
                        let own = Own {
                            guard: guard.as_ref(),
                            ..own(Keys::Rpg, Platform::Browser)
                        };
                        let lines = death::tries(advice, Last { effect, of: &of }, Some(&who), own);
                        let of_it = format!("{} {by:?} {seen:?} {lines:?}", creature.key);
                        assert!((1..=2).contains(&lines.len()), "{of_it}");
                        let has = |key: W| lines.iter().any(|l| l == w(key));
                        let parries = matches!(guard, Some(Guard::Parry(_)));
                        if has(W::AdviceNoParry) {
                            assert!(parries && arcs().all(|arc| arc.parryable), "{of_it}");
                        }
                        if has(W::AdviceUnparried) {
                            assert!(parries && arcs().all(|arc| !arc.parryable), "{of_it}");
                        }
                        if has(W::AdviceStoodInRing) {
                            assert!(areas().all(|area| area.delay > 0), "{of_it}");
                        }
                        if has(W::AdviceHitAllRound) {
                            assert!(areas().all(|area| area.delay == 0), "{of_it}");
                        }
                        let venom = lines.iter().any(|l| l.contains("venom killed you"));
                        assert_eq!(venom, effect == Some(Status::Venom), "{of_it}");
                        if seen.is_some() {
                            said.extend(lines);
                        }
                    }
                }
            }
        }
    }
    for key in [
        W::AdviceNoParry,
        W::AdviceUnparried,
        W::AdviceStoodInRing,
        W::AdviceHitAllRound,
        W::CreatureVenomerTipVenom,
    ] {
        assert!(said.contains(w(key)), "nobody is told {:?}", w(key));
    }
}

#[test]
fn an_ordinary_blow_is_not_called_a_heavy_one() {
    let pack = pack();
    let parry = guard(&pack, None);
    for guard in [None, parry.as_ref()] {
        for platform in [Platform::Native, Platform::Browser, Platform::Touch] {
            let own = Own {
                guard,
                ..own(Keys::Fps, platform)
            };
            let first = |advice| death::tries(advice, Last::default(), None, own).remove(0);
            assert_eq!(first(Advice::Guard), w(W::TeachDodgeText));
            assert_eq!(first(Advice::DodgeHeavy), w(W::AdviceDodgeHeavy));
        }
    }
}

#[test]
fn the_bandages_key_is_the_one_of_the_cell_they_are_in() {
    let said = |kit, style, platform| {
        let own = Own {
            kit,
            ..own(style, platform)
        };
        let line = death::tries(Advice::UseKit, Last::default(), None, own).remove(0);
        crate::words::caps(&line, style, platform)
    };
    for (cell, cap) in [(1, "F"), (2, "8"), (3, "9"), (4, "0")] {
        for style in [Keys::Action, Keys::Rpg, Keys::Fps] {
            let line = said(Some(Action::Item(cell)), style, Platform::Browser);
            assert_eq!(line, format!("You still had bandages. {cap} uses one."));
        }
    }
    for (cell, platform) in [
        (Some(Action::Item(3)), Platform::Touch),
        (None, Platform::Touch),
        (None, Platform::Native),
    ] {
        let line = said(cell, Keys::Rpg, platform);
        assert_eq!(line, w(W::AdviceNeverHealedTouch));
    }
}

/// Who falls in the Dungeon with nothing before him but the rite is told of the altar in the
/// Town (B-29): nobody else is, and not where he is already.
#[test]
fn a_winner_who_falls_is_told_of_the_towns_altar() {
    let pack = pack();
    let mut passed: Vec<String> = pack.stages.iter().map(|s| s.trial.clone()).collect();
    assert_eq!(passed.pop().as_deref(), Some(gm_net::control::RITE));
    assert!(death::at_the_rite(&pack, "dungeon", &passed));
    assert!(!death::at_the_rite(&pack, "town", &passed));
    let warden = passed.pop();
    assert!(!death::at_the_rite(&pack, "dungeon", &passed));
    passed.extend(warden);
    passed.push(gm_net::control::RITE.into());
    assert!(!death::at_the_rite(&pack, "dungeon", &passed));
}

/// Getting up is the zone's timer: the button is off until one stands and says when; the
/// card can be put away before, to watch the fight.
#[test]
fn get_up_is_off_with_its_reason_until_one_is_up() {
    let (mut cards, card, _notices) = hold(Body::Death(Box::new(death_facts())));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 0.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    let go = state.find_id("death.up").expect("the button");
    assert!(
        go.off && go.text.contains("You get up in 3 s."),
        "{}",
        go.text
    );
    assert!(state.shows("In 3 s."));
    assert_eq!(
        one_frame(&mut cards, card, 1.1, pressed(Key::Enter), &mut state),
        CardAction::None
    );
    cards.death().expect("the card").rise = Rise::AfterFight;
    one_frame(&mut cards, card, 1.2, UiInput::default(), &mut state);
    assert!(state.shows(w(W::DeathWaitFight)));
    let press = click(&state, "death.close");
    assert_eq!(
        one_frame(&mut cards, card, 1.3, press, &mut state),
        CardAction::Done
    );
    cards.death().expect("the card").rise = Rise::Up;
    one_frame(&mut cards, card, 1.4, UiInput::default(), &mut state);
    assert!(state.find_id("death.up").is_some_and(|b| !b.off));
    assert!(state.find_id("death.close").is_none());
    let press = click(&state, "death.build");
    // (The button pressed keeps the keyboard: what follows is another life of the card.)
    assert_eq!(
        one_frame(&mut cards, card, 1.5, press, &mut state),
        CardAction::Open(keys::Action::OpenCharacter)
    );
    let mut state = UiState::default();
    assert_eq!(
        one_frame(&mut cards, card, 1.6, pressed(Key::Enter), &mut state),
        CardAction::Done
    );
    // The bound have nothing to change: no such button.
    cards.death().expect("the card").unbound = false;
    one_frame(&mut cards, card, 1.7, UiInput::default(), &mut state);
    assert!(state.find_id("death.build").is_none());
}

// ---------- the rite ----------

/// "Bind this build" is off until the box is ticked, and then asks for the weapon picked;
/// the card stays until the altar has answered.
#[test]
fn binding_is_off_until_the_box_is_ticked() {
    let pack = pack();
    let facts = rite_facts(&pack, "elder", &["wand", "staff"], None, false);
    let (mut cards, card, _notices) = hold(Body::Rite(Box::new(facts)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 0.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    let bind = state.find_id("rite.bind").expect("the button");
    assert!(
        bind.off && bind.text.contains(w(W::RiteTickFirst)),
        "{}",
        bind.text
    );
    assert!(state.find_id("rite.tick").is_some_and(|b| !b.picked));
    let press = click(&state, "rite.bind");
    assert_eq!(
        one_frame(&mut cards, card, 1.1, press, &mut state),
        CardAction::None
    );
    // Another weapon, the box, the button.
    let press = click(&state, "rite.weapon.staff");
    one_frame(&mut cards, card, 1.2, press, &mut state);
    one_frame(&mut cards, card, 1.3, UiInput::default(), &mut state);
    let press = click(&state, "rite.tick");
    one_frame(&mut cards, card, 1.4, press, &mut state);
    one_frame(&mut cards, card, 1.5, UiInput::default(), &mut state);
    assert!(state.find_id("rite.bind").is_some_and(|b| !b.off));
    assert!(state.find_id("rite.tick").is_some_and(|b| b.picked));
    let press = click(&state, "rite.bind");
    assert_eq!(
        one_frame(&mut cards, card, 1.6, press, &mut state),
        CardAction::Bind(Some(101))
    );
    // Asked: neither button does anything until the answer, and the card is still there.
    one_frame(&mut cards, card, 1.7, UiInput::default(), &mut state);
    for id in ["rite.bind", "rite.not_yet"] {
        let b = state.find_id(id).expect("the button");
        assert!(b.off && b.text.contains(w(W::RiteAsking)), "{}", b.text);
    }
    assert_eq!(
        one_frame(&mut cards, card, 1.8, pressed(Key::Escape), &mut state),
        CardAction::None
    );
    // Refused: said on the card, and the box is to be ticked again.
    let why = w(W::SaidRiteWeaponGoneText);
    cards.rite().expect("the card").1.refuse(why.to_string());
    one_frame(&mut cards, card, 1.9, UiInput::default(), &mut state);
    assert!(state.shows(why));
    assert!(state.find_id("rite.bind").is_some_and(|b| b.off));
}

/// The keyboard starts on "Not yet": Enter and Escape both put the card away and ask for
/// nothing, ticked or not.
#[test]
fn not_yet_changes_nothing_and_is_where_the_keyboard_starts() {
    let pack = pack();
    for (ticked, answer) in [
        (false, Key::Enter),
        (false, Key::Escape),
        (true, Key::Enter),
        (true, Key::Escape),
    ] {
        let mut facts = rite_facts(&pack, "elder", &["wand"], None, false);
        facts.ticked = ticked;
        let (mut cards, card, _notices) = hold(Body::Rite(Box::new(facts)));
        let mut state = UiState::default();
        one_frame(&mut cards, card, 0.0, UiInput::default(), &mut state);
        one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
        assert_eq!(state.focus(), Some("rite.not_yet"));
        assert_eq!(
            one_frame(&mut cards, card, 1.1, pressed(answer), &mut state),
            CardAction::Done,
            "{answer:?}, ticked: {ticked}"
        );
    }
}

/// What is bound is said in plain words, from the hub's copy of the build; two weapons of a
/// kind are one choice, and a hand that holds none binds without.
#[test]
fn the_rite_s_card_says_the_build_and_the_forms() {
    let pack = pack();
    let f = rite_facts(&pack, "elder", &["wand", "wand", "staff"], None, false);
    let n = pack.stages.len();
    assert_eq!(f.over, format!("Stage {n} of {n}"));
    assert_eq!((f.name.as_str(), f.body.as_str()), ("Vesna", "Elder"));
    assert_eq!(f.rows[0].value, "First Person");
    assert_eq!(f.rows[1].value, "Electric \u{b7} Ground");
    assert!(
        f.rows[2].value.starts_with("Strength "),
        "{}",
        f.rows[2].value
    );
    assert!(
        f.rows[2].under[0].contains("Weapon damage "),
        "{:?}",
        f.rows[2].under
    );
    let weapons: Vec<_> = f
        .forms
        .iter()
        .map(|f| (f.item, f.weapon.as_str()))
        .collect();
    assert_eq!(weapons, [(100, "Wand"), (102, "Staff")]);
    assert_eq!(f.forms[0].name, "Seal of Silence");
    let mut gun = rite_facts(&pack, "veteran", &[], None, false);
    gun.ticked = true;
    let (mut cards, card, _notices) = hold(Body::Rite(Box::new(gun)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 0.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    assert!(
        texts(&state)
            .iter()
            .any(|t| t.starts_with("A gun holds no Essence"))
    );
    // Nothing is said of a weapon it would stay in.
    let says = |state: &UiState, words: W| texts(state).iter().any(|t| t.contains(w(words)));
    assert!(says(&state, W::RiteAfter2None) && !says(&state, W::RiteAfter2));
    let press = click(&state, "rite.bind");
    assert_eq!(
        one_frame(&mut cards, card, 1.1, press, &mut state),
        CardAction::Bind(None)
    );
    // The waking later is of one whose build is fixed: nobody is asked whether he keeps it,
    // or sent away to change it.
    let late = rite_facts(&pack, "veteran", &["bow"], None, true);
    let (mut cards, card, _notices) = hold(Body::Rite(Box::new(late)));
    let mut state = UiState::default();
    one_frame(&mut cards, card, 0.0, UiInput::default(), &mut state);
    one_frame(&mut cards, card, 1.0, UiInput::default(), &mut state);
    assert!(says(&state, W::RiteLateTick) && says(&state, W::RiteLateNotYetLine));
    assert!(!says(&state, W::RiteTick) && !says(&state, W::RiteNotYetLine));
}
