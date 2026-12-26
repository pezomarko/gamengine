//! Many squads in one zone take turns to look for their places (COMPANIONS.md 14): sixteen
//! leaders who came in one tick had all their companions look in one tick, for ever after.

mod common;

use common::rooms::Scene;
use gm_core::tick::TickRate;
use gm_core::vocab::EntityId;

/// `leaders` who come in one tick, two companions each, and stand: who looked for its place
/// in each of the first `ticks`.
fn looks(leaders: usize, ticks: usize) -> (Vec<EntityId>, Vec<Vec<EntityId>>) {
    let mut s = Scene::new(TickRate::COMBAT, &[]);
    let humans: Vec<EntityId> = (0..leaders)
        .map(|i| s.human(i as f32 * 150.0, 0, 0))
        .collect();
    let all = humans.iter().flat_map(|&h| s.squad(h)).collect();
    let told = (0..ticks).map(|_| {
        s.step(&[]);
        let members = humans.iter().flat_map(|&h| s.director.squad(h));
        members
            .filter(|m| m.mind.looked())
            .map(|m| m.id)
            .collect::<Vec<_>>()
    });
    let told = told.collect();
    (all, told)
}

#[test]
fn a_crowd_of_squads_takes_turns_and_everybody_has_one() {
    // (Sixteen leaders; and more companions than eight ticks of six have room for.)
    for (leaders, most) in [(16, 6), (40, 10)] {
        let (all, told) = looks(leaders, 64);
        assert_eq!(all.len(), 2 * leaders);
        let worst = told.iter().map(Vec::len).max();
        assert_eq!(worst, Some(most), "{leaders} leaders: {told:?}");
        for id in all {
            let at: Vec<usize> = (0..64).filter(|&t| told[t].contains(&id)).collect();
            assert!(at[0] < 8, "{id} of {leaders} leaders looks first at {at:?}");
            for w in at.windows(2) {
                let apart = w[1] - w[0];
                assert!((8..16).contains(&apart), "{id} looks at {at:?}");
            }
            assert!(at.last() > Some(&48), "{id} looks no more: {at:?}");
        }
    }
}

#[test]
fn two_squads_are_never_held_up() {
    let (all, told) = looks(3, 64);
    assert_eq!(all.len(), 6, "as many as two squads of three");
    for (t, who) in told.iter().enumerate() {
        let due = if t % 8 == 0 { 6 } else { 0 };
        assert_eq!(who.len(), due, "tick {t}: {told:?}");
    }
}
