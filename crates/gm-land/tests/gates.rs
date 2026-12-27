//! A gate that opens by the journey (docs/WORLD.md, "A gate that opens by the journey"): a
//! `gm_gate` of the land's places, whose bar, while the gate is shut to a character, is a wall
//! to that character's body alone. The zone's mover meets it as the land's world wrapped with
//! the body's bars (`gm_core::sim`'s `gated`), the client's prediction as its own wards
//! (`gm_net::client::ClientState::set_wards`): the same steps to the bit, held at the bar
//! while it is shut and through it once it is open.

use glam::Vec3;
use gm_bsp::entity::parse_entities;
use gm_core::collide::{Aabb, Composite, EntityWorld};
use gm_core::movement::{MoveInput, MoveVars, PlayerState, player_move};
use gm_land::file::TileData;
use gm_land::gate::shut_bars;
use gm_land::{LandWorld, Parts, Tile};

/// Level ground about the origin, and a gate across the way east, 300 units off: a bar 16
/// deep and 512 wide, standing on the ground; it opens to the bound that passed `spring`.
/// Its leaves are props of the places, shut across the way and open beside it: a land's
/// world makes no solid of a place (the land's build makes none of a gate's leaves either,
/// gm-tools' `Builder::props`, review RV13), so only the bar stops a body.
fn land() -> LandWorld {
    let tiles = (-1..=0)
        .flat_map(|x| (-1..=0).map(move |y| [x, y]))
        .map(|at| (Tile::flat(at, 8192, 128, 0).unwrap(), TileData::default()))
        .collect();
    let places = parse_entities(
        r#"{ "classname" "gm_gate" "key" "pass" "needs" "spring" "origin" "300 0 72" "size" "16 512 144" }
        { "classname" "gm_prop" "model" "gate_leaf" "origin" "300 -32 0" "angle" "90" "when" "locked:pass" }
        { "classname" "gm_prop" "model" "gate_leaf" "origin" "300 32 0" "angle" "90" "when" "locked:pass" }
        { "classname" "gm_prop" "model" "gate_leaf" "origin" "364 -256 0" "angle" "0" "when" "open:pass" }"#,
    )
    .unwrap();
    LandWorld::from_parts(Parts {
        tiles,
        places,
        ..Parts::default()
    })
    .unwrap()
}

/// A body runs east for four seconds from the origin, as the zone moves it and as its
/// client predicts it, with the bars of the gates shut to it; the two must agree to the bit.
fn run(w: &LandWorld, bars: &[Aabb], dt: f32, jump: bool) -> PlayerState {
    let gated = Composite {
        world: w,
        solids: &[],
        own: None,
        wards: bars,
    };
    let zone = EntityWorld {
        world: &gated,
        solids: &[],
        ignore: 1,
        passes: &[],
        own: None,
        grid: None,
        wards: &[],
    };
    let client = EntityWorld {
        world: w,
        solids: &[],
        ignore: 1,
        passes: &[],
        own: None,
        grid: None,
        wards: bars,
    };
    let input = MoveInput {
        forward: 1.0,
        jump,
        ..Default::default()
    };
    let at = Vec3::new(0.0, 0.0, 40.0);
    let (mut a, mut b) = (PlayerState::new(at), PlayerState::new(at));
    for _ in 0..(4.0 / dt) as usize {
        player_move(&zone, &MoveVars::QUAKE, &mut a, &input, dt);
        player_move(&client, &MoveVars::QUAKE, &mut b, &input, dt);
        assert_eq!((a.origin, a.velocity), (b.origin, b.velocity));
    }
    a
}

#[test]
fn a_shut_gate_holds_whom_it_is_shut_to_and_the_prediction_agrees() {
    let w = land();
    assert_eq!(w.gates().len(), 1);
    let gate = &w.gates()[0];
    let to = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    for dt in [1.0 / 64.0, 1.0 / 20.0] {
        for jump in [false, true] {
            // Unbound, and bound without the Spring: held at the bar's west face.
            for (passed, bound) in [(to(&[]), false), (to(&["rite"]), true)] {
                let bars = shut_bars(w.gates(), &passed, bound);
                assert_eq!(bars, [gate.bar]);
                let end = run(&w, &bars, dt, jump);
                let face = gate.bar.mins.x - end.origin.x;
                assert!((16.0..=17.0).contains(&face), "{face} {end:?}");
            }
            // Bound with the Spring: through it, as if it were not there.
            let bars = shut_bars(w.gates(), &to(&["rite", "spring"]), true);
            assert!(bars.is_empty());
            let end = run(&w, &bars, dt, jump);
            assert!(end.origin.x > gate.bar.maxs.x + 400.0, "{end:?}");
        }
    }
}
