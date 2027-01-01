//! What the fight's effects draw, pinned (FEEL.md 4): for each effect of
//! before the recipes (a wind-up's wedge, a slash, a bolt of another and of one's own, an
//! area, its burst, a spark, the light on a struck body, the rings, a bullet's mark, the
//! shadows, a shut room's edge, the numbers) the vertices `fx.rs` makes over the effect's
//! life at fixed times, by their bits. "Drawn as today" means these numbers: they were
//! taken on `main` 673404b5, before the effects became content, and a row that names no
//! recipe is drawn to them.
//!
//! Two parts. The stage is how a case asks the effects for a frame; it follows the effects'
//! own interface (since the recipes: the committed bundle's, a bolt's ink by its damage's
//! kind, an area's ability). The cases and their numbers do not move.

use glam::Vec3;
use gm_core::geom::Capsule;
use gm_core::sim::anim;
use gm_core::vocab::DamageType;

use super::*;

/// The stage: one set of effects, an eye, and every vertex of the frames drawn so far.
struct Stage {
    fx: Effects,
    mesh: FxMesh,
    eye: Vec3,
    out: Vec<FxVertex>,
    world: gm_core::collide::BoxWorld,
}

/// A bolt as the zone's snapshot has it: nobody's known ability (another body's), or the
/// own kit's, by its radius and its damage.
#[derive(Clone, Copy)]
enum Bolt {
    Unknown,
    Own(f32, DamageType),
}

/// What a bolt of a kind of damage is drawn by, as the frame tells it: the projectile's own
/// recipe (no row of the pin names one), in that damage's ink.
fn ink_of(dtype: DamageType) -> By {
    By {
        of: Of::Unknown,
        damage: Some(dtype),
        side: Side::Own,
    }
}

impl Stage {
    fn new(eye: Vec3) -> Stage {
        Stage {
            fx: Effects::shipped(),
            mesh: FxMesh::default(),
            eye,
            out: Vec::new(),
            world: gm_core::collide::BoxWorld::floor(),
        }
    }

    /// A frame begins, `dt` after the one before.
    fn begin(&mut self, dt: f32) {
        self.fx.begin(dt);
    }

    /// A body of the frame: where it stands, what it does, the blow it acts.
    #[allow(clippy::too_many_arguments)]
    fn body(
        &mut self,
        key: u32,
        feet: Vec3,
        chest: f32,
        yaw: f32,
        stance: u8,
        swing: Option<Swing>,
        side: Side,
    ) {
        let f = Fighter {
            key,
            feet,
            chest,
            yaw,
            anim: stance,
            swing,
            side,
            health: None,
        };
        self.fx.fighter(&f, &mut self.mesh);
    }

    /// A bolt of the zone's snapshot.
    fn bolt(&mut self, id: u32, pos: Vec3, vel: Vec3, bolt: Bolt) {
        let (radius, ink) = match bolt {
            Bolt::Unknown => (3.0, BOLT),
            Bolt::Own(radius, dtype) => (radius, ink_of(dtype)),
        };
        self.fx
            .projectile(id, pos, vel, radius, ink, self.eye, &mut self.mesh);
    }

    /// The own body lets a bolt go.
    #[allow(clippy::too_many_arguments)]
    fn launch(
        &mut self,
        tick: u32,
        from: Vec3,
        vel: Vec3,
        fall: f32,
        radius: f32,
        life: f32,
        dtype: DamageType,
    ) {
        self.fx.launch(Shot {
            tick,
            from,
            vel,
            fall,
            radius,
            life,
            pierce: 0,
            ink: ink_of(dtype),
        });
    }

    /// The own bolts fly on among `bodies`.
    fn fly(&mut self, bodies: &[(u32, Capsule)]) {
        self.fx.fly(&self.world, bodies);
    }

    /// An area of the zone's snapshot.
    fn area(&mut self, id: u32, pos: Vec3, radius: f32, harmful: bool) {
        self.fx.area(
            id,
            (pos, 0.0),
            radius,
            None,
            harmful,
            (Of::Unknown, None),
            &mut self.mesh,
        );
    }

    /// The frame ends: what is in the air is drawn, and the frame's vertices are kept.
    fn end(&mut self) {
        self.fx.draw(self.eye, &mut self.mesh);
        self.fx.end();
        self.out.append(&mut self.mesh.verts);
    }
}

/// How many vertices, and FNV-1a over their bits in order.
fn pinned(verts: &[FxVertex]) -> (usize, u64) {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for v in verts {
        for x in v.pos.iter().chain(&v.color) {
            for byte in x.to_bits().to_le_bytes() {
                hash = (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    (verts.len(), hash)
}

/// Numbers as vertices, so that one hash holds them: three a vertex's place.
fn as_verts(numbers: &[f32]) -> Vec<FxVertex> {
    numbers
        .chunks(3)
        .map(|c| FxVertex {
            pos: [c[0], *c.get(1).unwrap_or(&0.0), *c.get(2).unwrap_or(&0.0)],
            color: [0.0; 4],
        })
        .collect()
}

const SIXTIETH: f32 = 1.0 / 60.0;
const EYE: Vec3 = Vec3::new(-180.5, -260.25, 71.0);
/// Frame times as a loaded machine gives them.
const UNEVEN: [f32; 7] = [0.016, 0.0167, 0.033, 0.008, 0.021, 0.0125, 0.05];

/// The blows the cases swing: the sword (its 60 ms under the least a blade passes in),
/// the hammer, the fists, the thrust (a rim at its widest), a long sweep, and three no row
/// has: a reach under the thinnest rim's, no wind-up at all, a whole turn.
const SWORD: Swing = Swing {
    reach: 72.0,
    arc_deg: 90.0,
    windup: 0.15,
    active: 0.06,
};
const HAMMER: Swing = Swing {
    reach: 76.0,
    arc_deg: 80.0,
    windup: 0.3,
    active: 0.08,
};
const FISTS: Swing = Swing {
    reach: 48.0,
    arc_deg: 60.0,
    windup: 0.09,
    active: 0.045,
};
const THRUST: Swing = Swing {
    reach: 84.0,
    arc_deg: 30.0,
    windup: 0.2,
    active: 0.05,
};
const LONG: Swing = Swing {
    reach: 96.0,
    arc_deg: 140.0,
    windup: 0.25,
    active: 0.2,
};
const SHORT: Swing = Swing {
    reach: 20.0,
    arc_deg: 45.0,
    windup: 0.0,
    active: 0.0,
};
const ROUND: Swing = Swing {
    reach: 64.0,
    arc_deg: 360.0,
    windup: 0.4,
    active: 0.1,
};

const SIDES: [Side; 3] = [Side::Own, Side::Friend, Side::Foe];

/// A wind-up's wedge: each side's sword, from the frame before it to past its end.
fn wedge() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let feet = Vec3::new(37.25, -412.5, 16.125);
    for (i, side) in SIDES.into_iter().enumerate() {
        let key = 10 + i as u32;
        for n in 0..14 {
            let stance = if n == 0 { anim::IDLE } else { anim::WINDUP };
            s.begin(SIXTIETH);
            s.body(key, feet, chest_of(false), 137.3, stance, Some(SWORD), side);
            s.end();
        }
    }
    s.out
}

/// The same for every shape of blow, at uneven frame times, crouched and a boss's size,
/// on a floor below nothing and above.
fn wedge_shapes() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let blows = [HAMMER, FISTS, THRUST, LONG, SHORT, ROUND];
    for (i, swing) in blows.into_iter().enumerate() {
        let key = 20 + i as u32;
        let feet = Vec3::new(-64.5 + 31.0 * i as f32, 12.75, -24.0 + 9.5 * i as f32);
        let chest = chest_of(i % 2 == 1) * (1.0 + 0.3 * (i % 3) as f32);
        let yaw = 271.9 - 67.3 * i as f32;
        for n in 0..24 {
            s.begin(UNEVEN[n % UNEVEN.len()]);
            s.body(
                key,
                feet,
                chest,
                yaw,
                anim::WINDUP,
                Some(swing),
                SIDES[i % 3],
            );
            s.end();
        }
    }
    s.out
}

/// A slash: each side's sword wound up, swung, recovered, and the body standing until
/// nothing of it is left.
fn slash() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let feet = Vec3::new(100.0, 50.0, 0.0);
    for (i, side) in SIDES.into_iter().enumerate() {
        let key = 30 + i as u32;
        for n in 0..40 {
            let stance = match n {
                0..3 => anim::WINDUP,
                3..7 => anim::SWING,
                7..25 => anim::RECOVER,
                _ => anim::IDLE,
            };
            s.begin(SIXTIETH);
            s.body(key, feet, chest_of(false), 90.0, stance, Some(SWORD), side);
            s.end();
        }
    }
    s.out
}

/// The slashes of every shape of blow at uneven frame times; a swing no frame drew (a
/// wind-up, then its recovery); two bodies at once, the second striking while the first's
/// slash is in the air; a second blow of one body over its first.
fn slash_shapes() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let blows = [HAMMER, FISTS, THRUST, LONG, SHORT, ROUND];
    for (i, swing) in blows.into_iter().enumerate() {
        let key = 40 + i as u32;
        let feet = Vec3::new(-64.5 + 31.0 * i as f32, 12.75, -24.0 + 9.5 * i as f32);
        let chest = chest_of(i % 2 == 0) * (1.0 + 0.25 * (i % 3) as f32);
        let yaw = 12.5 + 53.1 * i as f32;
        for n in 0..36 {
            let stance = match n {
                0..2 => anim::WINDUP,
                2..5 => anim::SWING,
                5..9 => anim::RECOVER,
                _ => anim::IDLE,
            };
            s.begin(UNEVEN[(n + i) % UNEVEN.len()]);
            s.body(key, feet, chest, yaw, stance, Some(swing), SIDES[i % 3]);
            s.end();
        }
    }
    // Unseen: the wind-up one frame, the recovery the next.
    for n in 0..30 {
        let stance = match n {
            0..4 => anim::WINDUP,
            4..10 => anim::RECOVER,
            _ => anim::IDLE,
        };
        s.begin(SIXTIETH);
        s.body(
            50,
            Vec3::new(5.0, -7.0, 3.0),
            chest_of(false),
            200.0,
            stance,
            Some(HAMMER),
            Side::Foe,
        );
        s.end();
    }
    // Two at once, and a second blow over the first.
    for n in 0..60 {
        let first = match n % 20 {
            0..3 => anim::WINDUP,
            3..6 => anim::SWING,
            _ => anim::RECOVER,
        };
        let second = match n {
            8..12 => anim::WINDUP,
            12..15 => anim::SWING,
            15..30 => anim::RECOVER,
            _ => anim::IDLE,
        };
        s.begin(SIXTIETH);
        if n < 44 {
            s.body(
                51,
                Vec3::new(-40.0, 90.0, 0.0),
                chest_of(false),
                315.0,
                first,
                Some(SWORD),
                Side::Own,
            );
        }
        s.body(
            52,
            Vec3::new(60.0, 110.0, 8.0),
            chest_of(true),
            135.0,
            second,
            Some(LONG),
            Side::Friend,
        );
        s.end();
    }
    s.out
}

/// Another body's bolt, of which nothing more is known: first seen, flying, turning down,
/// standing still, and two at once; seen from the side and end-on.
fn bolt_of_another() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    for n in 0..24u32 {
        s.begin(SIXTIETH);
        let t = n as f32 * SIXTIETH;
        let vel = Vec3::new(1400.0, 0.0, -40.0 * t);
        s.bolt(
            70,
            Vec3::new(-200.0, 150.0, 40.0) + vel * t,
            vel,
            Bolt::Unknown,
        );
        if n >= 6 {
            // At the eye, nearly end-on, slow enough for the shortest streak.
            let vel = (EYE - Vec3::new(300.0, 300.0, 40.0)).normalize() * 150.0;
            let from = Vec3::new(300.0, 300.0, 40.0);
            s.bolt(71, from + vel * (t - 0.1), vel, Bolt::Unknown);
        }
        if (10..14).contains(&n) {
            s.bolt(72, Vec3::new(30.0, 90.0, 50.0), Vec3::ZERO, Bolt::Unknown);
        }
        s.end();
    }
    s.out
}

/// The zone's bolt of a shot of one's own that the prediction did not draw: in its
/// damage's colour and at its own size, every kind of damage, sizes under and over the
/// least a streak and a head are drawn at.
fn bolt_of_ones_own() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let radii = [1.5, 2.2, 3.0, 4.0, 6.0, 12.0, 2.0, 2.5, 5.0];
    for n in 0..8u32 {
        s.begin(SIXTIETH);
        let t = n as f32 * SIXTIETH;
        for (i, dtype) in DamageType::ALL.into_iter().enumerate() {
            let vel = Vec3::new(900.0 + 150.0 * i as f32, 60.0 * i as f32, 0.0);
            let from = Vec3::new(-300.0, -100.0 + 40.0 * i as f32, 44.0);
            s.bolt(
                80 + i as u32,
                from + vel * t,
                vel,
                Bolt::Own(radii[i], dtype),
            );
        }
        s.end();
    }
    s.out
}

/// The own bolt drawn from the hand: straight and falling, to the end of its time, into a
/// body, and one the zone's word bends and ends short.
fn bolt_from_the_hand() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let body = Capsule {
        a: Vec3::new(300.0, 0.0, 16.0),
        b: Vec3::new(300.0, 0.0, 56.0),
        radius: 16.0,
    };
    for n in 0..80u32 {
        s.begin(SIXTIETH);
        match n {
            0 => s.launch(
                5,
                Vec3::new(0.0, -280.0, 40.0),
                Vec3::new(0.0, 1200.0, 0.0),
                0.0,
                4.0,
                0.4,
                DamageType::Fire,
            ),
            4 => s.launch(
                9,
                Vec3::new(0.0, 0.0, 44.0),
                Vec3::new(1400.0, 0.0, 60.0),
                80.0,
                3.0,
                3.0,
                DamageType::Electric,
            ),
            9 => s.launch(
                14,
                Vec3::new(16.0, -4.0, 44.0),
                Vec3::new(700.0, 500.0, 120.0),
                800.0,
                6.0,
                1.5,
                DamageType::Slash,
            ),
            30 => s.launch(
                35,
                Vec3::new(-50.0, 20.0, 40.0),
                Vec3::new(-900.0, 0.0, 0.0),
                0.0,
                12.0,
                0.4,
                DamageType::Water,
            ),
            _ => {}
        }
        if n == 36 {
            s.fx.heard(35, 400, Vec3::new(-150.0, 26.0, 40.0), None);
        }
        if n == 44 {
            let last = Vec3::new(-290.0, 34.0, 40.0);
            s.fx.heard(35, 400, last, Some((last, 0.0)));
        }
        s.fly(&[(3, body)]);
        s.end();
    }
    s.out
}

/// An area that hurts and one that helps, every size of rim, each from its first frame
/// (its burst) until its ring has run out twice; one gone after a frame, whose burst stays;
/// one seen again after a frame away. (The smallest is 2 units: one under the least rim's
/// own width, 1.5, which no row has, had its rim drawn inside out.)
fn area() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let radii = [128.0, 64.0, 20.0, 40.0, 96.0, 2.0];
    for n in 0..140u32 {
        s.begin(SIXTIETH);
        for (i, r) in radii.into_iter().enumerate() {
            if n >= 3 * i as u32 && n < 100 + 5 * i as u32 {
                let at = Vec3::new(80.0 * i as f32 - 200.0, 160.0 - 55.5 * i as f32, 0.25);
                s.area(90 + i as u32, at, r, i % 2 == 0);
            }
        }
        if n == 20 {
            s.area(97, Vec3::new(-90.0, 40.0, 12.0), 72.0, false);
        }
        if n != 50 && (40..60).contains(&n) {
            s.area(98, Vec3::new(10.0, -40.0, 0.0), 48.0, true);
        }
        s.end();
    }
    s.out
}

/// A spark for each word of a blow (another's on another, the own hand's, one on the own
/// body), from its frame until it is gone, at uneven times; with the eye over it.
fn spark() -> Vec<FxVertex> {
    let mut out = Vec::new();
    for eye in [EYE, Vec3::new(100.0, 50.0, 400.0)] {
        let mut s = Stage::new(eye);
        for n in 0..30usize {
            s.begin(UNEVEN[n % UNEVEN.len()] * 0.5);
            match n {
                1 => s.fx.seen_hit(Vec3::new(100.0, 50.0, 30.0), 8, 12),
                3 => s.fx.hit(Vec3::new(-20.5, 71.0, 44.0), 7, 20, 0, Some(true)),
                4 => s.fx.taken(
                    Vec3::new(0.0, -280.0, 32.0),
                    Vec3::new(0.0, -280.0, 58.0),
                    12,
                ),
                9 => s.fx.seen_hit(Vec3::new(100.0, 50.0, 30.0), 8, 0),
                10 => s.fx.hit(Vec3::new(64.0, 64.0, 64.0), 7, 0, 14, None),
                _ => {}
            }
            s.end();
        }
        out.append(&mut s.out);
    }
    out
}

/// The light on a struck body, frame by frame: every body a word took health from, the
/// own one too; none for a blow all blocked.
fn flash() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let mut lit = Vec::new();
    for n in 0..16usize {
        s.begin(UNEVEN[n % UNEVEN.len()]);
        match n {
            1 => s.fx.seen_hit(Vec3::ZERO, 8, 12),
            2 => s.fx.hit(Vec3::ZERO, 7, 20, 0, None),
            3 => s.fx.taken(Vec3::ZERO, Vec3::Z, 5),
            4 => s.fx.hit(Vec3::ZERO, 9, 0, 14, None),
            6 => s.fx.seen_hit(Vec3::ZERO, 8, 1),
            _ => {}
        }
        for key in [7, 8, 9, crate::avatars::OWN] {
            lit.push(s.fx.flash(key));
        }
        lit.push(s.fx.own_hurt);
        s.end();
    }
    as_verts(&lit)
}

/// The rings at a body's feet: whose it is, and its elements (one, two, none).
fn rings() -> Vec<FxVertex> {
    let mut mesh = FxMesh::default();
    let feet = Vec3::new(-60.25, 80.5, 3.0);
    for ring in [Ring::Own, Ring::Ally, Ring::Foe, Ring::Chosen] {
        side_ring(&mut mesh, feet, ring);
    }
    for aspects in [1, 2, 4, 8, 16, 32, 0b11, 0b10_0100, 0b11_1111, 0] {
        aspect_ring(&mut mesh, feet + Vec3::X * aspects as f32, 73.4, aspects);
    }
    mesh.verts
}

/// A bullet's marks on a floor, a wall and a slope, fresh and fading, and the oldest gone.
fn marks() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    for n in 0..92usize {
        s.begin(0.25);
        if n < 3 {
            let normal = [Vec3::Z, Vec3::NEG_Y, Vec3::new(0.3, -0.5, 0.8)][n];
            s.fx.impact(Vec3::new(40.0 * n as f32, 200.0, 30.0), normal);
        }
        if n % 22 == 2 {
            s.end();
        } else {
            s.fx.end();
        }
    }
    s.out
}

/// The shadows of bodies on the ground, over it, too high for one, far from the eye, and
/// a boss's.
fn shadows() -> Vec<FxVertex> {
    let world = gm_core::collide::BoxWorld::floor();
    let feet = [
        (Vec3::new(0.0, -280.0, 0.0), 1.0),
        (Vec3::new(100.0, 50.0, 40.0), 1.0),
        (Vec3::new(10.0, 50.0, 200.0), 1.0),
        (Vec3::new(0.0, 1800.0, 0.0), 1.3),
        (Vec3::new(-33.3, 12.1, 8.0), 2.0),
    ];
    let mut mesh = FxMesh::default();
    blobs(&world, &feet, EYE, &mut mesh);
    mesh.verts
}

/// A shut room's edge before whoever it stops, at three moments.
fn room_edge() -> Vec<FxVertex> {
    let room = gm_core::collide::Aabb::new(
        Vec3::new(100.0, -400.0, 0.0),
        Vec3::new(900.0, 400.0, 256.0),
    );
    let mut mesh = FxMesh::default();
    for (x, y, time) in [(84.0, 0.0, 1.0), (40.0, 390.0, 2.5), (-100.0, -30.0, 7.25)] {
        ward(&mut mesh, &room, Vec3::new(x, y, 0.0), time);
    }
    mesh.verts
}

/// The numbers over bodies: where, how far floated, in what ink, at uneven times.
fn numbers() -> Vec<FxVertex> {
    let mut s = Stage::new(EYE);
    let mut said = Vec::new();
    for n in 0..40usize {
        s.begin(UNEVEN[n % UNEVEN.len()] * 2.0);
        match n {
            0 => s.fx.hit(Vec3::new(100.0, 0.0, 70.0), 2, 30, 0, Some(false)),
            2 => s.fx.taken(Vec3::ZERO, Vec3::Z * 58.0, 30),
            3 => s.fx.hit(Vec3::new(100.0, 0.0, 70.0), 2, 0, 12, None),
            5 => s.fx.seen_hit(Vec3::new(1.0, 2.0, 3.0), 4, 17),
            6 => s.fx.healed(Vec3::new(100.0, 0.0, 90.0), 8, false),
            7 => s.fx.healed(Vec3::new(100.0, 0.0, 90.0), 9, true),
            _ => {}
        }
        for p in s.fx.numbers() {
            said.extend([p.at.x, p.at.y, p.at.z, p.lift]);
            said.extend(p.ink);
            said.push(p.text.len() as f32);
        }
        s.end();
    }
    as_verts(&said)
}

/// Every case with the vertices it draws.
fn cases() -> Vec<(&'static str, Vec<FxVertex>)> {
    vec![
        ("wedge", wedge()),
        ("wedge, every shape", wedge_shapes()),
        ("slash", slash()),
        ("slash, every shape", slash_shapes()),
        ("bolt of another", bolt_of_another()),
        ("bolt of one's own", bolt_of_ones_own()),
        ("bolt from the hand", bolt_from_the_hand()),
        ("area and burst", area()),
        ("spark", spark()),
        ("flash", flash()),
        ("rings", rings()),
        ("marks", marks()),
        ("shadows", shadows()),
        ("room's edge", room_edge()),
        ("numbers", numbers()),
    ]
}

/// The pin: each case's count of vertices and the hash of their bits, on `main` 673404b5.
/// Three were taken again on 2026-12-27, when this was merged with the `main` of that day
/// (30c6c7c5): this test alone on that `main`, over its hand-written effects, gave these
/// numbers for the two slashes (a slash is a frame old as it is made, FEEL.md 3.2: 27,756
/// and 109,836 vertices before) and for the bolt from the hand (2,550 before), and the
/// other twelve as they stood; the recipes give the same fifteen.
/// The area was taken again on 2027-01-01, when its disc on the floor became dust and sparks along
/// its edge (LOOK.md 13.14; 638,064 vertices before).
const PINNED: [(&str, usize, u64); 15] = [
    ("wedge", 8_676, 12_969_046_026_002_117_147),
    ("wedge, every shape", 43_200, 17_450_904_270_472_653_133),
    ("slash", 27_072, 12_714_091_893_818_602_954),
    ("slash, every shape", 105_720, 9_880_946_402_556_271_828),
    ("bolt of another", 1_344, 5_831_222_274_634_741_776),
    ("bolt of one's own", 2_106, 3_314_930_502_960_954_304),
    ("bolt from the hand", 2_874, 1_506_101_223_394_767_192),
    ("area and burst", 615_552, 13_557_458_857_949_312_673),
    ("spark", 9_600, 12_881_431_615_291_740_131),
    ("flash", 27, 9_778_474_845_447_562_063),
    ("rings", 6_552, 6_745_304_022_537_880_261),
    ("marks", 720, 9_658_868_504_253_100_781),
    ("shadows", 288, 15_526_662_935_654_025_505),
    ("room's edge", 2_928, 4_187_930_215_388_799_390),
    ("numbers", 447, 5_211_828_275_207_995_199),
];

/// FEEL.md 4: an ability whose row names no recipe is drawn as it was before the effects
/// became content, to the bit. Every case is checked, and every one that moved is named.
#[test]
fn every_effect_draws_what_it_drew() {
    let drawn: Vec<(&str, usize, u64)> = cases()
        .into_iter()
        .map(|(name, verts)| {
            let (count, hash) = pinned(&verts);
            (name, count, hash)
        })
        .collect();
    let moved: Vec<String> = drawn
        .iter()
        .zip(PINNED)
        .filter(|(d, p)| **d != *p)
        .map(|(d, p)| format!("    {d:?}, // pinned {p:?}"))
        .collect();
    assert!(
        moved.is_empty(),
        "these effects no longer draw what they drew:\n{}",
        moved.join("\n")
    );
    // Nothing is pinned to nothing: every case draws.
    assert!(drawn.iter().all(|d| d.1 > 0), "{drawn:?}");
}
