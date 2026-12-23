use super::*;
use crate::ui::tests::{Recorder, tidy};
use crate::ui::{UiInput, UiState};
use gm_core::sim::test_content;

fn frame(
    page: &mut CharacterPage,
    st: &mut UiState,
    input: &UiInput,
    v: &CharacterView<'_>,
) -> CharacterAction {
    let mut canvas = Recorder::new(1280.0, 720.0);
    let mut ui = Ui::begin(&mut canvas, st, input, page.name(), 300.0);
    let action = page.frame(&mut ui, v);
    ui.end();
    action
}

fn click(
    page: &mut CharacterPage,
    st: &mut UiState,
    text: &str,
    v: &CharacterView<'_>,
) -> CharacterAction {
    frame(page, st, &UiInput::default(), v);
    let at = st
        .find(text)
        .unwrap_or_else(|| panic!("nothing says {text:?}"))
        .rect
        .centre();
    click_at(page, st, at, v)
}

fn click_at(
    page: &mut CharacterPage,
    st: &mut UiState,
    at: (f32, f32),
    v: &CharacterView<'_>,
) -> CharacterAction {
    let press = UiInput {
        cursor: at,
        pressed: true,
        down: true,
        ..Default::default()
    };
    frame(page, st, &press, v);
    let release = UiInput {
        cursor: at,
        released: true,
        ..Default::default()
    };
    frame(page, st, &release, v)
}

#[test]
fn the_page_is_whole_at_every_size() {
    let pack = test_content::pack(TickRate::TOWN);
    let own = pack.builds[0].build.clone();
    let v = CharacterView {
        pack: &pack,
        own: &own,
        worn: &Worn::NONE,
        rate: TickRate::TOWN,
    };
    for size in crate::ui::tests::SIZES {
        let (mut page, mut st) = (CharacterPage, UiState::default());
        let mut canvas = Recorder::new(size.0, size.1);
        let input = UiInput::default();
        let mut ui = Ui::begin(&mut canvas, &mut st, &input, page.name(), 300.0);
        page.frame(&mut ui, &v);
        ui.end();
        tidy(&canvas, &st, 300.0);
        assert!(st.clipped.is_empty(), "at {size:?}: {:?}", st.clipped);
    }
}

/// The page reads the build and offers nothing to change (MATRIX.md 20): the
/// points, the elements, the hands, and Close.
#[test]
fn the_page_reads_and_never_edits() {
    let pack = test_content::pack(TickRate::TOWN);
    let own = pack.builds[1].build.clone();
    let v = CharacterView {
        pack: &pack,
        own: &own,
        worn: &Worn::NONE,
        rate: TickRate::TOWN,
    };
    let (mut page, mut st) = (CharacterPage, UiState::default());
    frame(&mut page, &mut st, &UiInput::default(), &v);
    assert!(st.shows("30 of 30 points"), "{:?}", st.seen);
    assert!(st.shows("water"), "{:?}", st.seen);
    assert!(st.shows("STR"), "{:?}", st.seen);
    assert!(st.shows("empty hands: Sword"), "{:?}", st.seen);
    assert!(st.find("+").is_none(), "{:?}", st.seen);
    assert!(st.find("Wear it").is_none(), "{:?}", st.seen);
    assert_eq!(
        click(&mut page, &mut st, "Close", &v),
        CharacterAction::Close
    );
}

#[test]
fn what_cannot_be_taken_is_off_and_says_why() {
    let pack = test_content::pack(TickRate::TOWN);
    let by = |key: &str| pack.find(key).unwrap_or_else(|| panic!("no {key}"));
    let ironclad = pack.build("ironclad").expect("ironclad").clone();
    let blade = pack.build("blade").expect("blade").clone();
    let musketeer = pack.build("musketeer").expect("musketeer").clone();
    // A firearm in an action build; a sword and a guard in an FPS build.
    assert_eq!(
        why_not(&pack, &blade, Slot::Primary, by("musket")).as_deref(),
        Some("a firearm: only an FPS build holds one")
    );
    assert_eq!(
        why_not(&pack, &musketeer, Slot::Primary, by("sword")).as_deref(),
        Some("an FPS build's weapon shoots: a firearm or a bow")
    );
    assert_eq!(
        why_not(&pack, &musketeer, Slot::Guard, by("parry")).as_deref(),
        Some("an FPS build has no guard")
    );
    // An aspect the build lacks; what is in the kit already is fine. (The nova and
    // the stomp are the staff's second moves since BODIES.md 3.6: secondaries.)
    assert_eq!(
        why_not(&pack, &ironclad, Slot::Active, by("frost_nova")).as_deref(),
        Some("needs the water aspect")
    );
    assert_eq!(why_not(&pack, &ironclad, Slot::Active, by("fortify")), None);
    assert_eq!(
        why_not(&pack, &ironclad, Slot::Primary, ironclad.primary),
        None
    );
}
