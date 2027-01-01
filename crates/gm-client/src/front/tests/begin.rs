//! Where to begin (CLIENT.md 4.2, HUB.md 3.12): what Play asks when the hub runs more than
//! one place to begin in, and what it sends.

use super::*;

/// A zone as the hub lists it: its id, and the map it plays.
fn place(id: &str, map: &str) -> ZoneSummary {
    ZoneSummary {
        id: id.into(),
        map: map.into(),
        players: 3,
        max_players: 64,
        web: true,
        min_trust: 0,
        requires: Vec::new(),
        addr: "127.0.0.1:4433".parse().unwrap(),
        cert_hash: 0,
        up_secs: 60,
    }
}

/// The hub that runs the valley beside today's Town: two zones play the map `town`.
fn both(run: &Run) {
    let mut dungeon = place("dungeon", "dungeon");
    dungeon.requires = vec!["yard".into()];
    *run.hub.zones.borrow_mut() = vec![
        place("arena", "arena"),
        dungeon,
        place("monastery_valley", "town"),
        place("town", "town"),
    ];
}

/// The zone the last entry asked for.
fn entered(run: &Run) -> Option<String> {
    run.hub.asked().into_iter().rev().find_map(|r| match r {
        PlayerRequest::Enter { zone, .. } => Some(zone),
        _ => None,
    })
}

#[test]
fn with_two_places_to_begin_in_play_asks_where_and_enters_the_one_picked() {
    let ticket = Ok(PlayerResponse::Ticket(ticket("town", 5)));
    let mut run = Run::logged_in(vec![character(5, "Aldric", None)], vec![ticket]);
    both(&run);
    run.click("#roster.play");
    assert_eq!(run.front.screen, Screen::Begin);
    assert_eq!(entered(&run), None, "nothing is entered before the choice");
    assert!(run.says("Where do you begin?"), "{:?}", run.said());
    // The places by their names, each with what it is to one about to begin there (the
    // card's own pair of lines, not the places' own); no zone that plays another map.
    assert!(
        run.says("Monastery Valley") && run.says("Town"),
        "{:?}",
        run.said()
    );
    for line in [
        "Open land and a monastery. Your journey begins in the open.",
        "A walled town and its Yard. Your journey begins inside the walls.",
    ] {
        assert!(run.reads(line), "{line}: {:?}", run.said());
    }
    assert!(
        !run.reads("beyond the West Pass") && !run.reads("Where you train, trade"),
        "{:?}",
        run.said()
    );
    assert!(
        !run.says("Dungeon") && !run.says("Arena"),
        "{:?}",
        run.said()
    );
    run.tidy();
    // One that has been nowhere stands on the first: the valley. The Town is picked.
    assert_eq!(run.state.focus(), Some("begin.place.0"));
    run.click("#begin.place.1");
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Enter { name, ticket }] if name == "Aldric" && ticket.zone == "town"),
        "{actions:?}"
    );
    assert_eq!(run.front.screen, Screen::Entering);
    assert_eq!(entered(&run).as_deref(), Some("town"));
}

#[test]
fn a_place_the_card_has_no_line_for_says_its_own_line() {
    let mut run = Run::logged_in(vec![character(5, "Aldric", None)], Vec::new());
    both(&run);
    run.hub.zones.borrow_mut().push(place("high_moor", "town"));
    run.click("#roster.play");
    assert_eq!(run.front.screen, Screen::Begin);
    assert!(run.says("High Moor"), "{:?}", run.said());
    let own = gm_words::find("place", "high_moor", "line").expect("the place's own line");
    assert!(run.reads(own), "{own}: {:?}", run.said());
    run.tidy();
}

#[test]
fn the_place_a_character_was_last_in_is_the_one_enter_takes() {
    let ticket = Ok(PlayerResponse::Ticket(ticket("monastery_valley", 5)));
    let was = character(5, "Aldric", Some("monastery_valley"));
    let mut run = Run::logged_in(vec![was], vec![ticket]);
    both(&run);
    run.click("#roster.play");
    assert_eq!(run.front.screen, Screen::Begin);
    assert_eq!(run.state.focus(), Some("begin.place.0"));
    // Down and up again: the arrows go from one place to the next, round the ends.
    run.key(Key::Down);
    assert_eq!(run.state.focus(), Some("begin.place.1"));
    run.key(Key::Down);
    assert_eq!(run.state.focus(), Some("begin.place.0"));
    run.key(Key::Enter);
    run.settle();
    assert_eq!(entered(&run).as_deref(), Some("monastery_valley"));
    assert_eq!(run.front.screen, Screen::Entering);
    // One last seen in the Town stands on the Town.
    let was = character(5, "Aldric", Some("town"));
    let mut run = Run::logged_in(vec![was], Vec::new());
    both(&run);
    run.click("#roster.play");
    assert_eq!(run.state.focus(), Some("begin.place.1"));
}

#[test]
fn with_one_place_to_begin_in_nothing_is_asked() {
    let ticket = || Ok(PlayerResponse::Ticket(ticket("town", 5)));
    // The hub of every day: one zone plays the first stage's map.
    let mut run = Run::logged_in(vec![character(5, "Aldric", None)], vec![ticket()]);
    *run.hub.zones.borrow_mut() = vec![place("dungeon", "dungeon"), place("town", "town")];
    run.click("#roster.play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Entering);
    assert_eq!(entered(&run).as_deref(), Some(""), "the hub says where");
    assert_eq!(run.hub.listed.get(), 1, "the zones were asked for once");
    // One that was last in the Dungeon goes back there, whatever else is up.
    let was = character(5, "Aldric", Some("dungeon"));
    let mut run = Run::logged_in(vec![was], vec![ticket()]);
    both(&run);
    run.click("#roster.play");
    run.settle();
    assert_eq!(run.front.screen, Screen::Entering);
    assert_eq!(entered(&run).as_deref(), Some(""));
}

#[test]
fn back_and_escape_lead_to_the_characters_and_nothing_was_entered() {
    let mut run = Run::logged_in(vec![character(5, "Aldric", None)], Vec::new());
    both(&run);
    for leave in ["back", "escape"] {
        run.click("#roster.play");
        assert_eq!(run.front.screen, Screen::Begin);
        match leave {
            "back" => assert_eq!(run.click("#begin.back"), Action::None),
            _ => assert_eq!(run.key(Key::Escape), Action::None),
        }
        assert_eq!(run.front.screen, Screen::Characters, "{leave}");
        assert!(run.on("roster.play"), "{leave}: {}", run.state.dump());
    }
    assert_eq!(entered(&run), None);
}

#[test]
fn a_new_character_is_asked_where_it_begins_too() {
    let mut run = Run::logged_in(
        Vec::new(),
        vec![
            Ok(PlayerResponse::Name(NameAnswer::Free)),
            Ok(PlayerResponse::Character(character(9, "Vesna", None))),
            Ok(PlayerResponse::Ticket(ticket("monastery_valley", 9))),
        ],
    );
    both(&run);
    run.click("#create.body.elder");
    run.click("#create.next");
    run.click("#create.next");
    run.field("#create.name", "Vesna");
    run.settle();
    run.click("#create.begin");
    run.settle();
    assert_eq!(run.front.screen, Screen::Begin);
    run.click("#begin.place.0");
    let actions = run.settle();
    assert!(
        matches!(&actions[..], [Action::Enter { name, ticket }] if name == "Vesna" && ticket.zone == "monastery_valley"),
        "{actions:?}"
    );
    assert_eq!(entered(&run).as_deref(), Some("monastery_valley"));
}
