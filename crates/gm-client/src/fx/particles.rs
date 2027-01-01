//! A layer of particles drawn (LOOK.md 13.14, `shape = "particles"`): each particle where
//! `gm_model::fx::Layer::particle` has it at the beat's time (its lot's way out of the
//! anchor, inside the row's arc or all round; nothing kept between frames), as a shard
//! lying along its way, a mote or a puff facing the eye, a spike standing in the ground, a
//! bolt broken at its joints, an arrow in flight or stuck, a vine (`vine.rs`). Unlit
//! triangles of the effects' one draw, like every other shape.

use glam::Vec3;
use gm_model::fx::{BOLT_PARTS, Each, Layer, Row, lot};

use super::{FxMesh, Rgba};

impl FxMesh {
    /// A thin diamond from `tail` to `head` that faces `eye`, `half` either side at its
    /// waist, seven tenths of the way to its head: a shard flying head first.
    pub fn shard(&mut self, tail: Vec3, head: Vec3, half: f32, eye: Vec3, inks: [Rgba; 2]) {
        let along = head - tail;
        let side = along.cross(eye - head);
        if side.length_squared() < 1e-9 {
            return;
        }
        let side = side.normalize() * half;
        let waist = tail + along * 0.7;
        let [tail_ink, head_ink] = inks;
        self.tri((tail, tail_ink), (waist - side, head_ink), (head, head_ink));
        self.tri((tail, tail_ink), (head, head_ink), (waist + side, head_ink));
    }

    /// A tongue of flame from `foot` along `way` that faces `eye`, `half` either side a
    /// quarter up it: the first colour in its heart, the second all round.
    pub fn flame(&mut self, foot: Vec3, way: Vec3, half: f32, eye: Vec3, inks: [Rgba; 2]) {
        let side = way.cross(eye - foot).normalize_or_zero() * half;
        let heart = foot + way * 0.25;
        let [hot, edge] = inks;
        let round = [foot, heart - side, foot + way, heart + side];
        for i in 0..4 {
            self.tri((heart, hot), (round[i], edge), (round[(i + 1) % 4], edge));
        }
    }

    /// A diamond at `at` that faces `eye`, `half` across and `long` along its own axis,
    /// turned `turn` turns in the plane it faces the eye in: the first colour in its
    /// middle, the second at its four points.
    pub fn mote(
        &mut self,
        at: Vec3,
        (half, long): (f32, f32),
        turn: f32,
        eye: Vec3,
        inks: [Rgba; 2],
    ) {
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
        let up = right.cross(to).normalize_or(Vec3::Z);
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        let across = (right * cos + up * sin) * half;
        let along = (up * cos - right * sin) * long;
        let [middle, point] = inks;
        for (p, q) in [
            (across, along),
            (along, -across),
            (-across, -along),
            (-along, across),
        ] {
            self.tri((at, middle), (at + p, point), (at + q, point));
        }
    }

    /// A six-sided round of radius `r` at `at` that faces `eye`, turned `turn` turns: the
    /// first colour in its middle, the second at its rim.
    pub fn puff(&mut self, at: Vec3, r: f32, turn: f32, eye: Vec3, inks: [Rgba; 2]) {
        let to = (eye - at).normalize_or(Vec3::X);
        let right = to.cross(Vec3::Z).normalize_or(Vec3::Y);
        let up = right.cross(to).normalize_or(Vec3::Z);
        // (One turn's sine and cosine, and a sixth of a turn on for each next corner.)
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        let (first, sixth) = ((right * cos + up * sin) * r, (up * cos - right * sin) * r);
        let corner = |k: usize| {
            let (c, s) = SIXTHS[k % 6];
            at + first * c + sixth * s
        };
        let [middle, rim] = inks;
        for k in 0..6 {
            self.tri((at, middle), (corner(k), rim), (corner(k + 1), rim));
        }
    }

    /// A spike from `foot`, `half` either side there, to its point at `tip`, facing `eye`:
    /// the half on its right in the shade.
    pub fn spike(&mut self, foot: Vec3, tip: Vec3, half: f32, eye: Vec3, inks: [Rgba; 2]) {
        let side = (tip - foot).cross(eye - foot).normalize_or_zero() * half;
        let shade = |c: Rgba| [c[0] * SHADE, c[1] * SHADE, c[2] * SHADE, c[3]];
        let [low, high] = inks;
        self.tri((foot - side, low), (foot, low), (tip, high));
        self.tri(
            (foot, shade(low)),
            (foot + side, shade(low)),
            (tip, shade(high)),
        );
    }

    /// A broken streak from `tail` to `head`, `half` either side: its joints and its fork are
    /// pushed aside by `lots` (from 0 to under 1 for each number asked), in the plane that
    /// faces `eye`.
    pub fn bolt(
        &mut self,
        (tail, head): (Vec3, Vec3),
        half: f32,
        eye: Vec3,
        inks: [Rgba; 2],
        lots: impl Fn(u8) -> f32,
    ) {
        let along = head - tail;
        let side = along.cross(eye - head).normalize_or_zero() * along.length();
        let parts = BOLT_PARTS as f32;
        let joint = |i: u8| {
            let ends = i == 0 || i == BOLT_PARTS;
            let aside = if ends { 0.0 } else { lots(i) - 0.5 };
            tail + along * (i as f32 / parts) + side * (aside * BENT)
        };
        let ink = |u: f32| std::array::from_fn(|c| inks[0][c] + (inks[1][c] - inks[0][c]) * u);
        for i in 0..BOLT_PARTS {
            let (u, v) = (i as f32 / parts, (i + 1) as f32 / parts);
            self.streak(joint(i), joint(i + 1), half, eye, ink(u), ink(v));
        }
        // (The fork leaves a joint in the middle, to either side.)
        let at = 2 + (lots(20) * (BOLT_PARTS - 5) as f32) as u8;
        let to = if lots(21) < 0.5 { -1.0 } else { 1.0 };
        let (root, u) = (joint(at), at as f32 / parts);
        let knee = root + along * 0.12 + side * (to * (0.05 + 0.08 * lots(22)));
        let end = knee + along * 0.12 + side * (to * (0.08 * lots(23) - 0.01));
        self.streak(root, knee, half * 0.7, eye, ink(u), ink(u));
        self.streak(knee, end, half * 0.5, eye, ink(u), ink(1.0));
    }
}

impl FxMesh {
    /// An arrow from its nock at `tail` to its point at `head`: the shaft `half` either side
    /// facing `eye`, the head a little wider, and two vanes across one another over the
    /// last fifth of it.
    pub fn arrow(&mut self, tail: Vec3, head: Vec3, half: f32, eye: Vec3, inks: [Rgba; 2]) {
        let along = head - tail;
        let long = along.length();
        let side = along.cross(eye - head).normalize_or_zero();
        if long < 1e-3 || side == Vec3::ZERO {
            return;
        }
        let [shaft, vane] = inks;
        let neck = head - along * (HEAD / long).min(0.5);
        self.streak(tail, neck, half, eye, shaft, shaft);
        let wide = side * (half * 2.2);
        self.tri((neck - wide, shaft), (head, shaft), (neck + wide, shaft));
        let across = along.cross(Vec3::Z).normalize_or(Vec3::Y);
        let dim = |c: Rgba| [c[0] * SHADE, c[1] * SHADE, c[2] * SHADE, c[3]];
        for (out, ink) in [
            (across, vane),
            (across.cross(along).normalize_or_zero(), dim(vane)),
        ] {
            let out = out * (half * VANE);
            let (from, to) = (tail + along * 0.03, tail + along * 0.22);
            self.quad(
                (from + out, ink),
                (to + out * 0.5, ink),
                (to - out * 0.5, ink),
                (from - out, ink),
            );
        }
    }
}

/// How long an arrow's head is, in units, and how far its vanes stand out, in half-widths
/// of the shaft.
const HEAD: f32 = 3.0;
const VANE: f32 = 3.2;

/// How dark a spike's shaded half is, and how far aside a bolt's joints are pushed: a share
/// of its length, from the one side to the other.
const SHADE: f32 = 0.55;
const BENT: f32 = 0.13;

/// The cosine and the sine of each sixth of a turn: a puff's corners.
const SIXTHS: [(f32, f32); 6] = [
    (1.0, 0.0),
    (0.5, 0.866_025_4),
    (-0.5, 0.866_025_4),
    (-1.0, 0.0),
    (-0.5, -0.866_025_4),
    (0.5, -0.866_025_4),
];

/// Where a layer of particles is drawn from: its anchor, the forward and the left of the
/// frame its ways are told in (the body's facing, an area's own), and the eye.
#[derive(Clone, Copy)]
pub struct From<'a> {
    pub at: Vec3,
    pub fwd: Vec3,
    pub left: Vec3,
    pub eye: Vec3,
    /// How much of what the beat draws has gone (`Place::gone`): what stands in the ground
    /// sinks into it, everything else thins.
    pub gone: f32,
    /// The way a bolt flew, for what it leaves `behind`: each begins where the bolt was as it
    /// was born, `at` from there.
    pub path: Option<&'a super::wake::Path>,
    /// How a bolt flies, for what stands on it: an arrow with no way of its own lies along it.
    pub flies: Vec3,
}

/// The way of the particle `k` at the beat's time `t`, swayed as the layer says: to and fro in
/// a direction and at a moment of its own.
fn swayed(l: &Layer, k: u8, t: f32, way: Vec3) -> Vec3 {
    let [far, often] = l.sway;
    if far == 0.0 {
        return way;
    }
    let tau = std::f32::consts::TAU;
    let across = way.cross(Vec3::Z).normalize_or(Vec3::X);
    let over = across.cross(way);
    let (sin, cos) = (lot(l.seed, k, 0, 10) * tau).sin_cos();
    let bent = far.to_radians().tan() * ((t * often + lot(l.seed, k, 0, 11)) * tau).sin();
    (way + (across * cos + over * sin) * bent).normalize_or(way)
}

/// How much is drawn of what is `far` from the eye, of a layer that is `clear` so near it.
fn cleared(clear: f32, far: f32) -> f32 {
    if clear <= 0.0 {
        return 1.0;
    }
    ((far - clear) / (clear * 0.5)).clamp(0.0, 1.0)
}

/// The particles of the layer `l` at the beat's time `t`, out of `from`, in the layer's two
/// colours `rgb` (each times its alpha and the particle's own fade).
pub fn draw(mesh: &mut FxMesh, l: &Layer, row: &Row, t: f32, from: &From, rgb: [[f32; 3]; 2]) {
    if l.spent(row, t) {
        return;
    }
    let From {
        at,
        fwd,
        left,
        eye,
        gone,
        path,
        flies,
    } = *from;
    let stays = 1.0 - gone;
    let rooted = matches!(
        l.each,
        Each::Spike | Each::Vine | Each::Briar | Each::Crystal | Each::Slab
    );
    let thins = if rooted { 1.0 } else { stays };
    for k in super::solid::order(l, row, t, from) {
        let Some(p) = l.particle(k, row, t) else {
            continue;
        };
        if p.fade <= 0.0 {
            continue;
        }
        let (sin_yaw, cos_yaw) = p.yaw.to_radians().sin_cos();
        let (sin_pitch, cos_pitch) = p.pitch.to_radians().sin_cos();
        let (sin_way, cos_way) = p.way.to_radians().sin_cos();
        let way = (fwd * cos_way + left * sin_way) * cos_pitch + Vec3::Z * sin_pitch;
        let way = swayed(l, k, t, way);
        let at = match path {
            None => at,
            Some(path) => match path.at(t - p.age) {
                Some(there) => there + at,
                None => continue,
            },
        };
        let base = at + (fwd * cos_yaw + left * sin_yaw) * p.base;
        let place = |(out, fall): (f32, f32)| base + way * out - Vec3::Z * fall;
        let pos = place((p.out, p.fall));
        let seen = cleared(l.clear, pos.distance(eye));
        if seen <= 0.0 {
            continue;
        }
        let ink = |i: usize| -> Rgba {
            let c = rgb[i];
            [
                c[0],
                c[1],
                c[2],
                (p.fade * thins * seen * l.alpha[i]).clamp(0.0, 1.0),
            ]
        };
        let inks = [ink(0), ink(1)];
        match l.each {
            Each::Shard => {
                let along = (pos - place(p.was)).normalize_or(way);
                mesh.shard(pos - along * p.length, pos, p.r, eye, inks);
            }
            Each::Mote => {
                let long = if p.length > 0.0 { p.length } else { p.r };
                mesh.mote(pos, (p.r, long), p.turn, eye, inks);
            }
            Each::Flame => {
                let along = (pos - place(p.was)).normalize_or(way);
                mesh.flame(pos, along * p.length, p.r, eye, inks);
            }
            // (Stuck, it stands as it came in.)
            Each::Arrow => {
                let still = flies.normalize_or(-way);
                let along = (pos - place(p.was)).normalize_or(still);
                mesh.arrow(pos - along * p.length, pos, p.r, eye, inks);
            }
            Each::Puff => mesh.puff(pos, p.r, p.turn, eye, inks),
            Each::Wisp => super::wisp::draw(mesh, (l, k), row, t, from, p.r, inks),
            Each::Thorn => {
                let thorn = super::thorn::Thorn {
                    foot: base,
                    way: way * (p.out - p.fall),
                    half: p.r,
                    bend: p.length,
                    turn: p.turn,
                };
                mesh.thorn(&thorn, eye, inks);
            }
            // (It sinks back the way it came.)
            Each::Spike if p.out > p.fall => {
                let tall = (p.out - p.fall) * stays;
                mesh.spike(base, base + way * tall, p.r, eye, inks);
            }
            Each::Spike => {}
            Each::Crystal => {
                let tall = (p.out - p.fall) * stays;
                mesh.crystal(base, way * tall, p.r, p.turn, eye, inks);
            }
            Each::Slab => {
                let lots = |i: u8| lot(l.seed, k, 0, 40 + i);
                let slab = super::solid::Slab {
                    at: pos - Vec3::Z * (p.length * gone),
                    ground: base.z,
                    to: (base - at).truncate().normalize_or(glam::Vec2::X),
                    tall: p.length,
                    half: p.r,
                };
                mesh.slab(&slab, eye, inks, lots);
            }
            Each::Rock | Each::Chip => {
                let lots = |i: u8| lot(l.seed, k, 0, 40 + i);
                let rock = super::rock::Rock {
                    at: pos,
                    half: p.r,
                    long: p.length,
                    turned: super::rock::tumbled((fwd, left), p.turn, lots),
                };
                match l.each {
                    Each::Rock => mesh.rock(&rock, eye, inks, lots),
                    _ => mesh.chip(&rock, eye, inks, lots),
                }
            }
            Each::Vine | Each::Briar => {
                let vine = super::vine::Vine {
                    foot: base,
                    way,
                    grown: (p.out - p.fall) * stays,
                    winding: p.length,
                    coil: l.coil,
                    half: p.r,
                    turn: p.turn,
                    hand: if k % 2 == 0 { 1.0 } else { -1.0 },
                };
                match l.each {
                    Each::Briar => mesh.briar(&vine, eye, inks),
                    _ => mesh.vine(&vine, eye, inks),
                }
            }
            Each::Bolt => {
                let lots = |i: u8| lot(l.seed, k, p.bent + 1, 32 + i);
                mesh.bolt((pos - way * p.length, pos), p.r, eye, inks, lots);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gm_core::sim::{anim, test_content};
    use gm_core::tick::TickRate;
    use gm_core::vocab::{Shape, Verb};

    use super::super::recipes::tests::{EYE, at, book_of, drawn, ink_of, place};
    use super::super::recipes::{Of, Pass, shipped_manifest};
    use super::super::{Effects, Fighter, FxMesh, FxVertex, Side};
    use super::*;

    /// A layer of particles of an area's release, with `more` said of it.
    fn layer(more: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        let mut l = vec![
            ("shape", "particles"),
            ("at", "impact"),
            ("ink", "fire | fire.C"),
            ("life", "0.4"),
        ];
        l.extend(more.iter().copied());
        l
    }

    fn frame(l: &[(&'static str, &'static str)], t: f32) -> Vec<FxVertex> {
        let (book, look) = book_of("release", Some("0.6"), &[l]);
        drawn(&book, look, t, 0.6, Pass::Unposed)
    }

    /// LOOK.md 13.14: a shard lies along its way out of the anchor, inside the row's arc
    /// about the facing, its head as far out as `out` says at its age, its tail `length`
    /// behind it in the first colour, its waist `r` either side.
    #[test]
    fn a_shard_lies_along_its_way_inside_the_row_s_arc() {
        let shards = layer(&[
            ("each", "shard"),
            ("arc", "row"),
            ("n", "8"),
            ("out", "10 -> reach"),
            ("length", "6"),
            ("r", "1"),
            ("alpha", "0 | 0.8"),
            ("fade", "1 -> 0"),
            ("seed", "7"),
        ]);
        let verts = frame(&shards, 0.2);
        assert_eq!(verts.len(), 8 * 6, "two triangles a shard");
        let anchor = place().at;
        let fire = 3;
        for s in verts.chunks(6) {
            // (tail, waist, head), (tail, head, waist)
            let (tail, waist, head, other) = (at(&s[0]), at(&s[1]), at(&s[2]), at(&s[5]));
            assert_eq!((at(&s[3]), at(&s[4])), (tail, head));
            let way = head - anchor;
            // Half-way through its life: half-way from 10 to the row's reach of 72, level.
            assert!(
                (way.length() - 41.0).abs() < 1e-3 && way.z.abs() < 1e-3,
                "{way:?}"
            );
            // The place faces +Y (yaw 90) and the row's arc is 90 degrees: within 45 of it.
            let off = way.x.atan2(way.y).to_degrees();
            assert!(off.abs() <= 45.0, "{off} degrees off the facing");
            let along = head - tail;
            assert!((along.length() - 6.0).abs() < 1e-3);
            assert!(
                along.normalize().dot(way.normalize()) > 0.9999,
                "along its way"
            );
            // Its waist: seven tenths of the way to its head, `r` either side, facing the eye.
            let middle = tail + along * 0.7;
            for w in [waist, other] {
                assert!(((w - middle).length() - 1.0).abs() < 1e-3);
                assert!((w - middle).dot(along).abs() < 1e-3);
                assert!((w - middle).dot(EYE - head).abs() < 1e-2);
            }
            // The tail in the first colour at its alpha, the rest in the second; both
            // times the particle's fade, half-way down.
            assert_eq!(s[0].color, [0.3, 0.25, 0.5, 0.0]);
            assert_eq!(
                ink_of(fire, 0),
                [s[2].color[0], s[2].color[1], s[2].color[2]]
            );
            assert!((s[2].color[3] - 0.4).abs() < 1e-6 && s[1].color == s[2].color);
        }
        // The ways differ, and fill the arc.
        let offs: Vec<f32> = verts
            .chunks(6)
            .map(|s| {
                (at(&s[2]) - anchor)
                    .x
                    .atan2((at(&s[2]) - anchor).y)
                    .to_degrees()
            })
            .collect();
        let (lo, hi) = offs.iter().fold((90.0_f32, -90.0_f32), |(lo, hi), o| {
            (lo.min(*o), hi.max(*o))
        });
        assert!(lo < -25.0 && hi > 25.0, "{offs:?}");
        // The frame of a seed, wherever it is drawn: its first shard's head.
        let first = at(&verts[2]) - anchor;
        assert!(
            (first - Vec3::from(FIRST_HEAD)).length() < 1e-2,
            "{first:?}"
        );
        // Born one after another over `born`: not all of them are there at once; and
        // after the last has lived, none.
        let mut later = shards.clone();
        later.push(("born", "0.3"));
        let some = frame(&later, 0.1).len() / 6;
        assert!((2..=4).contains(&some), "{some} born in the first third");
        assert!(frame(&later, 0.71).is_empty());
        // A shard longer than it is far out grows out of its anchor: no tail behind it.
        let mut long = shards.clone();
        long.retain(|(field, _)| *field != "length");
        long.push(("length", "30"));
        let v = frame(&long, 0.0);
        assert_eq!(v.len(), 8 * 6);
        for s in v.chunks(6) {
            let (tail, head) = (at(&s[0]) - anchor, at(&s[2]) - anchor);
            assert!(tail.length() < 1e-3 && (head.length() - 10.0).abs() < 1e-3);
        }
        // A shard that sinks points down its way.
        let mut sinking = shards.clone();
        sinking.push(("fall", "0 -> 30 in"));
        let v = frame(&sinking, 0.3);
        assert!(
            v.chunks(6)
                .all(|s| at(&s[2]).z < at(&s[0]).z && at(&s[2]).z < anchor.z)
        );
    }

    /// LOOK.md 13.14: spikes stand all over the round inside `base`, on the ground, each half
    /// in the shade, and one that has sunk is not drawn; a `base` that grows over the births
    /// is a ring that runs outward. A bolt goes from its tail to its head by its joints, in
    /// the same shape for `BOLT_LAG` and in another after it.
    #[test]
    fn a_spike_stands_on_the_disc_and_a_bolt_is_broken() {
        let spikes = layer(&[
            ("each", "spike"),
            ("n", "24"),
            ("base", "50"),
            ("spread", "disc"),
            ("pitch", "70 | 90"),
            ("out", "20"),
            ("fall", "0 -> 40"),
            ("r", "2"),
        ]);
        let anchor = place().at;
        let verts = frame(&spikes, 0.0);
        assert_eq!(verts.len(), 24 * 6);
        let feet: Vec<Vec3> = verts.chunks(6).map(|s| at(&s[1]) - anchor).collect();
        assert!(feet.iter().all(|f| f.z.abs() < 1e-3 && f.length() < 50.01));
        let inner = feet.iter().filter(|f| f.length() < 25.0).count();
        assert!((4..=8).contains(&inner), "a quarter of them: {inner}");
        for s in verts.chunks(6) {
            assert!(at(&s[2]).z - at(&s[1]).z > 18.0, "it stands");
            assert!(s[3].color[0] < s[0].color[0], "a half in the shade");
        }
        assert!(frame(&spikes, 0.3).is_empty(), "sunk");
        let ring = layer(&[
            ("each", "mote"),
            ("n", "24"),
            ("base", "0 -> 60 over 0.3"),
            ("born", "0.3"),
            ("out", "0"),
            ("r", "1"),
        ]);
        let front = |t: f32| {
            let v = frame(&ring, t);
            let far = v.iter().map(|v| (at(v) - anchor).truncate().length());
            far.fold(0.0_f32, f32::max)
        };
        let (soon, late) = (front(0.1), front(0.29));
        assert!((14.0..=22.0).contains(&soon) && (50.0..=62.0).contains(&late));

        let bolts = layer(&[
            ("each", "bolt"),
            ("n", "1"),
            ("out", "60"),
            ("length", "60"),
            ("r", "0.5"),
        ]);
        let shape = |t: f32| -> Vec<Vec3> { frame(&bolts, t).iter().map(at).collect() };
        let bolt = shape(0.0);
        assert_eq!(bolt.len(), Each::Bolt.vertices());
        let way = bolt.iter().map(|p| (*p - anchor).length());
        let (near, far) = way.fold((f32::MAX, 0.0_f32), |(lo, hi), d| (lo.min(d), hi.max(d)));
        assert!(near < 1.0 && (59.0..=61.0).contains(&far), "{near} {far}");
        assert_eq!(bolt, shape(0.05));
        assert_ne!(bolt, shape(0.15));
    }

    /// (Filled from a run: the first shard's head from its anchor, seed 7 at 0.2 s.)
    const FIRST_HEAD: [f32; 3] = [24.931393, 32.548817, 0.0];

    /// A mote is a diamond facing the eye, `r` across and `length` long, turned by its lot
    /// and its spin; a puff a six-sided round of radius `r`; all round, they leave every way.
    #[test]
    fn a_mote_and_a_puff_face_the_eye() {
        let motes = layer(&[
            ("each", "mote"),
            ("n", "6"),
            ("out", "20"),
            ("r", "2"),
            ("length", "5"),
            ("spin", "1"),
            ("alpha", "1 | 0.5"),
        ]);
        let verts = frame(&motes, 0.1);
        assert_eq!(verts.len(), 6 * 12, "four triangles a mote");
        let anchor = place().at;
        let mut ways = Vec::new();
        for m in verts.chunks(12) {
            let (c, across, along) = (at(&m[0]), at(&m[1]) - at(&m[0]), at(&m[2]) - at(&m[0]));
            assert!(((c - anchor).length() - 20.0).abs() < 1e-3 && (c.z - anchor.z).abs() < 1e-3);
            assert!((across.length() - 2.0).abs() < 1e-3 && (along.length() - 5.0).abs() < 1e-3);
            let to = (EYE - c).normalize();
            assert!(across.dot(to).abs() < 1e-3 && along.dot(to).abs() < 1e-3);
            assert!(across.dot(along).abs() < 1e-3);
            assert_eq!((m[0].color[3], m[1].color[3]), (1.0, 0.5));
            ways.push(
                (c - anchor)
                    .y
                    .atan2((c - anchor).x)
                    .to_degrees()
                    .rem_euclid(360.0),
            );
        }
        ways.sort_by(f32::total_cmp);
        // All round: no two the same way, and no half of the round left empty.
        assert!(ways.windows(2).all(|w| w[1] - w[0] > 10.0), "{ways:?}");
        assert!(ways.windows(2).all(|w| w[1] - w[0] < 180.0) && ways[0] + 360.0 - ways[5] < 180.0);
        // It turns: a moment later its points are elsewhere round its middle.
        let later = frame(&motes, 0.2);
        let turned = |v: &[FxVertex]| (at(&v[1]) - at(&v[0])).normalize();
        assert!(turned(&verts).dot(turned(&later)) < 0.9);
        let puffs = layer(&[
            ("each", "puff"),
            ("n", "5"),
            ("out", "0 -> 30"),
            ("r", "4 -> 12"),
            ("alpha", "0.4 | 0"),
            ("pitch", "20 | 60"),
        ]);
        let verts = frame(&puffs, 0.2);
        assert_eq!(verts.len(), 5 * 18, "six triangles a puff");
        for p in verts.chunks(18) {
            let c = at(&p[0]);
            // Half-way through: 15 out along a way that rises 20 to 60 degrees, radius 8.
            assert!(((c - anchor).length() - 15.0).abs() < 1e-3);
            let rise = ((c.z - anchor.z) / 15.0).asin().to_degrees();
            assert!((20.0 - 1e-3..=60.0 + 1e-3).contains(&rise), "{rise}");
            for tri in p.chunks(3) {
                assert_eq!(
                    (at(&tri[0]), tri[0].color[3], tri[1].color[3]),
                    (c, 0.4, 0.0)
                );
                for rim in &tri[1..] {
                    assert!(((at(rim) - c).length() - 8.0).abs() < 1e-3);
                    assert!((at(rim) - c).dot((EYE - c).normalize()).abs() < 1e-3);
                }
            }
        }
    }

    /// The effects of a client that knows the committed bundle's recipes and a pack whose
    /// `chill_wave` is a cone of `length` and `half` degrees either side let go from the
    /// feet; and that row as a body acts it.
    fn breather(length: f32, half: f32) -> (Effects, Of) {
        caster("chill_wave", length, half)
    }

    /// The same for the row `key`.
    fn caster(key: &str, length: f32, half: f32) -> (Effects, Of) {
        let mut pack = test_content::pack(TickRate::COMBAT);
        let i = pack.find("stomp").expect("an area of the test pack") as usize;
        pack.abilities[i].key = key.into();
        match &mut pack.abilities[i].ability.steps[0].verb {
            Verb::AreaEffect(area) => {
                area.shape = Shape::Cone {
                    length,
                    half_angle_deg: half,
                }
            }
            other => panic!("the stomp is an area, not {other:?}"),
        }
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        (fx, Of::acting(i as u16 + 1))
    }

    /// Every frame of Frost Breath's release as a client draws it for an area of the zone:
    /// a cone of `length` and `half` degrees either side, cast the way `YAW` from `FEET`
    /// on level ground, by the committed bundle's recipe (the row's own `fx`); by a body
    /// the frame does not know, so from between its hands as they rest.
    fn breath(length: f32, half: f32) -> Vec<Vec<FxVertex>> {
        released("chill_wave", length, half)
    }

    /// The same for the row `key`.
    fn released(key: &str, length: f32, half: f32) -> Vec<Vec<FxVertex>> {
        let (mut fx, of) = caster(key, length, half);
        (0..56)
            .map(|n| {
                let mut mesh = FxMesh::default();
                fx.begin(1.0 / 64.0);
                // (The zone's area is there for its one pulse; what it left is the moment's.)
                if n < 2 {
                    fx.area(9, (FEET, YAW), length, None, true, (of, None), &mut mesh);
                }
                fx.draw(EYE, &mut mesh);
                fx.end();
                mesh.verts
            })
            .collect()
    }

    /// One frame of `fx` for the body `key` on the pose `points`: what was drawn.
    fn posed_frame(fx: &mut Effects, key: u32, points: Option<&[Vec3]>) -> Vec<FxVertex> {
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / 64.0);
        fx.draw(EYE, &mut mesh);
        for k in fx.posing() {
            assert_eq!(k, key);
            fx.posed(k, points, EYE, &mut mesh);
        }
        fx.end();
        mesh.verts
    }

    /// The middle of what was drawn.
    fn middle(verts: &[FxVertex]) -> Vec3 {
        verts.iter().map(at).sum::<Vec3>() / verts.len().max(1) as f32
    }

    /// The breath leaves from between the two hands of the body that breathes it, as its
    /// pose has them in that frame (a tall body's higher than a boy's), and stays where it
    /// was let go while the body moves on; its far end is the row's reach from the FEET,
    /// however far before the body the hands are held.
    #[test]
    fn the_breath_leaves_from_between_the_hands_and_reaches_as_the_row() {
        let way = Vec3::new(YAW.to_radians().cos(), YAW.to_radians().sin(), 0.0);
        let left = Vec3::new(-way.y, way.x, 0.0);
        for (ahead, up) in [(12.5_f32, 34.2_f32), (18.8, 43.6), (40.0, 60.0)] {
            let mid = FEET + way * ahead + Vec3::Z * up;
            let points = [mid + left * 9.0, mid - left * 9.0];
            let (mut fx, of) = breather(200.0, 35.0);
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / 64.0);
            fx.area(9, (FEET, YAW), 200.0, None, true, (of, Some(7)), &mut mesh);
            fx.draw(EYE, &mut mesh);
            assert!(mesh.verts.is_empty(), "nothing before the body is posed");
            assert_eq!(fx.posing(), [7]);
            fx.posed(7, Some(&points), EYE, &mut mesh);
            fx.end();
            // Its first frame: everything is at the hands still.
            let far = |v: &FxVertex| (at(v) - mid).length();
            let most = mesh.verts.iter().map(far).fold(0.0, f32::max);
            assert!(
                !mesh.verts.is_empty() && most < 30.0,
                "{most} from the hands"
            );
            // The body walks on: the breath stays where it was let go.
            let moved = [points[0] + way * 50.0, points[1] + way * 50.0];
            let (mut farthest, mut nearest) = (0.0_f32, f32::MAX);
            for _ in 0..40 {
                for v in posed_frame(&mut fx, 7, Some(&moved)) {
                    let along = (at(&v) - FEET).dot(way);
                    farthest = farthest.max(along);
                    nearest = nearest.min(along);
                }
            }
            assert!(
                nearest > ahead - 20.0,
                "{nearest} behind the hands at {ahead}"
            );
            assert!(
                (180.0..=204.0).contains(&farthest),
                "hands {ahead} ahead: the front at {farthest}, not the row's 200"
            );
        }
        // A body that is not posed (out of the models' reach): from its hands at rest.
        let (mut fx, of) = breather(200.0, 35.0);
        let mut none = FxMesh::default();
        fx.begin(1.0 / 64.0);
        fx.area(9, (FEET, YAW), 200.0, None, true, (of, Some(7)), &mut none);
        fx.posed(7, None, EYE, &mut none);
        fx.end();
        let rest = middle(&none.verts) - FEET;
        assert!((10.0..25.0).contains(&rest.dot(way)) && (35.0..50.0).contains(&rest.z));
        assert!(rest.dot(left).abs() < 3.0, "between the hands: {rest:?}");
        // And a body the frame was not told: the same, with nobody to pose.
        let first = &breath(200.0, 35.0)[0];
        assert!((middle(first) - FEET - rest).length() < 1e-3);
    }

    /// The caster sees the breath at once: its own prediction lets it go (`let_go`), and
    /// the zone's area of it, a round trip later, makes no second one; a cast the zone
    /// stopped before that takes what was drawn away; and an early one nothing came for
    /// is forgotten, so the next cast's area is released as any.
    #[test]
    fn the_own_breath_is_let_go_once() {
        let count = |fx: &Effects| fx.moments.iter().map(Vec::len).sum::<usize>();
        let (mut fx, of) = breather(200.0, 35.0);
        fx.begin(1.0 / 64.0);
        fx.let_go(7, of, (FEET, YAW), 200.0, true);
        fx.end();
        let made = count(&fx);
        assert!(made > 0, "the release is in the air on the predicted tick");
        let alone: Vec<usize> = {
            let (mut fx, of) = breather(200.0, 35.0);
            fx.begin(1.0 / 64.0);
            fx.let_go(7, of, (FEET, YAW), 200.0, true);
            fx.end();
            (0..20)
                .map(|_| posed_frame(&mut fx, 7, None).len())
                .collect()
        };
        // Eight frames later the zone's area comes, for two frames: nothing more is drawn
        // than without it, and nothing waits any longer.
        for (n, want) in alone.iter().enumerate() {
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / 64.0);
            if n == 8 || n == 9 {
                fx.area(9, (FEET, YAW), 200.0, None, true, (of, Some(7)), &mut mesh);
            }
            fx.draw(EYE, &mut mesh);
            fx.posed(7, None, EYE, &mut mesh);
            fx.end();
            assert_eq!(mesh.verts.len(), *want, "frame {n}");
            assert_eq!(count(&fx), made, "frame {n}: no second release");
            assert_eq!(fx.let_go.is_empty(), n >= 8);
        }
        assert!(fx.moments.iter().flatten().all(|m| m.early.is_none()));
        // Another body's area of the same row is its own.
        let mut mesh = FxMesh::default();
        fx.begin(1.0 / 64.0);
        fx.let_go(7, of, (FEET, YAW), 200.0, true);
        fx.area(10, (FEET, YAW), 200.0, None, true, (of, Some(8)), &mut mesh);
        fx.end();
        assert_eq!(count(&fx), made * 3);
        assert_eq!(fx.let_go.len(), 1);
        // The zone stopped the cast: the early release goes, the other body's stays.
        fx.not_let_go(7, of);
        assert_eq!(count(&fx), made * 2);
        assert!(fx.let_go.is_empty());
        fx.not_let_go(7, of);
        assert_eq!(count(&fx), made * 2, "nothing of what the zone did show");
        // An early release no area came for (the area was out of sight) is forgotten.
        fx.begin(1.0 / 64.0);
        fx.let_go(7, of, (FEET, YAW), 200.0, true);
        fx.end();
        for _ in 0..80 {
            fx.begin(1.0 / 64.0);
            fx.end();
        }
        assert!(fx.let_go.is_empty() && count(&fx) == 0);
        fx.begin(1.0 / 64.0);
        fx.area(11, (FEET, YAW), 200.0, None, true, (of, Some(7)), &mut mesh);
        fx.end();
        assert_eq!(count(&fx), made, "the next cast's area is released as any");
    }

    const FEET: Vec3 = Vec3::new(100.0, 50.0, 8.0);
    const YAW: f32 = 30.0;

    /// How far a vertex is from where the area lies, level; and how far outside the cone's
    /// two sides it is (0 inside).
    fn in_the_cone(v: &FxVertex, half: f32) -> (f32, f32) {
        let rel = (at(v) - FEET).truncate();
        let off = (rel.y.atan2(rel.x).to_degrees() - YAW + 540.0).rem_euclid(360.0) - 180.0;
        let outside = match off.abs() - half {
            over if over <= 0.0 => 0.0,
            over if over >= 90.0 => rel.length(),
            over => rel.length() * over.to_radians().sin(),
        };
        (rel.length(), outside)
    }

    /// The director, 2026-12-27: "real particles and animation, like [a] cone of ice
    /// particles, going out defined range and disappearing", and no "ground trigonometry".
    /// The row's recipe draws a cone of particles as wide as the row's cone and as long
    /// as its length, whatever they are (the recipe scales by the row and repeats none of
    /// its numbers): nothing lies on the floor at any moment, nothing is red, the front
    /// is at the cone's end in about 0.3 s, and by 0.75 s nothing is left.
    #[test]
    fn frost_breath_is_a_cone_of_particles_and_nothing_on_the_floor() {
        for (length, half) in [(200.0_f32, 35.0_f32), (120.0, 20.0), (256.0, 55.0)] {
            let frames = breath(length, half);
            let (mut farthest, mut most, mut front_at) = (0.0_f32, 0, None);
            for (n, verts) in frames.iter().enumerate() {
                most = most.max(verts.len());
                for tri in verts.chunks(3) {
                    // No triangle lies flat, and none is at the floor or under it.
                    let z = [tri[0].pos[2], tri[1].pos[2], tri[2].pos[2]];
                    let low = z.into_iter().fold(f32::MAX, f32::min);
                    assert!(low > FEET.z + 1.0, "{length}: a vertex {low} at the floor");
                    let flat = (z[0] - z[1]).abs() < 1e-3 && (z[1] - z[2]).abs() < 1e-3;
                    assert!(!flat, "{length}: a flat triangle at {z:?}");
                }
                for v in verts {
                    // The water's inks: more blue than red, and never the harm's orange.
                    assert!(v.color[2] > v.color[0] && v.color[2] >= v.color[1]);
                    let (far, outside) = in_the_cone(v, half);
                    // Inside the cone but for a puff's own size, a share of the length.
                    assert!(
                        outside <= length * 0.2,
                        "{length}/{half}: {outside} outside"
                    );
                    assert!(far <= length * 1.02, "{length}: a vertex {far} out");
                    farthest = farthest.max(far);
                    if far > length * 0.9 && front_at.is_none() {
                        front_at = Some(n as f32 / 64.0);
                    }
                }
            }
            // The farthest reach is the cone's length within a tenth, there in about 0.3 s.
            assert!(farthest >= length * 0.9, "{length}: reached {farthest}");
            let front_at = front_at.expect("a front");
            assert!(
                (0.15..=0.35).contains(&front_at),
                "{length}: the front at {front_at} s"
            );
            // A frame's vertices at most (LOOK.md 13.14: the recipe's count), many of them
            // in the air at 0.3 s, thinning after, none left by 0.75 s.
            assert!(most <= MOST_VERTICES, "{most} vertices in a frame");
            let at = |secs: f32| frames[(secs * 64.0) as usize].len();
            assert!(
                at(0.3) > 1200 && at(0.6) < at(0.3) / 2,
                "{} {}",
                at(0.3),
                at(0.6)
            );
            assert!(at(0.8) == 0 && frames[55].is_empty());
        }
        // The narrower cone is drawn narrower: what is seen is what hits.
        let wide = |half: f32| {
            let frames = breath(200.0, half);
            frames[19]
                .iter()
                .map(|v| in_the_cone(v, 0.0).1)
                .fold(0.0, f32::max)
        };
        assert!(wide(20.0) < wide(35.0) * 0.75);
    }

    /// Flame Burst (2026-12-28, the second row finished as Frost Breath was): the row's cone
    /// in fire. No triangle flat or at the floor, no vertex bluer than it is red, the front
    /// at the cone's end in about 0.3 s, nothing left by 0.85 s; and what burns out RISES,
    /// where the ice sinks.
    #[test]
    fn flame_burst_is_a_cone_of_fire_that_rises() {
        let high = |verts: &[FxVertex]| middle(verts).z - FEET.z;
        for (length, half) in [(220.0_f32, 30.0_f32), (120.0, 20.0)] {
            let frames = released("flame_burst", length, half);
            let mut front_at = None;
            for (n, verts) in frames.iter().enumerate() {
                assert!(verts.len() <= MOST_VERTICES, "{} vertices", verts.len());
                for tri in verts.chunks(3) {
                    let z = [tri[0].pos[2], tri[1].pos[2], tri[2].pos[2]];
                    let low = z.into_iter().fold(f32::MAX, f32::min);
                    assert!(low > FEET.z + 1.0, "{length}: a vertex {low} at the floor");
                    let flat = (z[0] - z[1]).abs() < 1e-3 && (z[1] - z[2]).abs() < 1e-3;
                    assert!(!flat, "{length}: a flat triangle at {z:?}");
                }
                for v in verts {
                    assert!(v.color[0] > v.color[2], "{:?}", v.color);
                    let (far, outside) = in_the_cone(v, half);
                    assert!(outside <= length * 0.2 && far <= length * 1.02);
                    if far > length * 0.9 && front_at.is_none() {
                        front_at = Some(n as f32 / 64.0);
                    }
                }
            }
            let front_at = front_at.expect("a front");
            assert!((0.15..=0.35).contains(&front_at), "{length}: {front_at} s");
            assert!(frames[55].is_empty(), "{length}: gone by 0.85 s");
            let (at_first, at_last) = (high(&frames[2]), high(&frames[44]));
            assert!(at_last > at_first + 12.0, "{at_first} then {at_last}");
        }
        let ice = breath(200.0, 35.0);
        assert!(high(&ice[44]) < high(&released("flame_burst", 200.0, 35.0)[44]) - 12.0);
    }

    /// The most vertices a frame of the release may have: every particle of its layers
    /// (3,432 in ice and 3,408 in fire as the recipes stand: LOOK.md 13.14).
    const MOST_VERTICES: usize = 3600;

    /// Every other area, another row's cone too, is drawn as it was: by its verb's recipe,
    /// flat on the floor where it lies (a row is taken one at a time: FEEL.md 4).
    #[test]
    fn another_row_s_area_lies_on_the_floor_as_before() {
        let pack = test_content::pack(TickRate::COMBAT);
        let stomp = pack.find("stomp").expect("an area of the test pack");
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        for of in [Of::Unknown, Of::acting(stomp + 1)] {
            let mut mesh = FxMesh::default();
            fx.begin(1.0 / 64.0);
            fx.area(9, (FEET, YAW), 128.0, None, true, (of, None), &mut mesh);
            fx.draw(EYE, &mut mesh);
            fx.end();
            let on_the_floor = |v: &&FxVertex| (v.pos[2] - FEET.z).abs() < 2.0;
            let flat = mesh.verts.iter().filter(on_the_floor).count();
            assert!(flat >= 96 && flat * 2 > mesh.verts.len(), "{flat}");
        }
    }

    /// LOOK.md 13.14, Arrow Rain: the arrows that go up are the body's own, made as its
    /// wind-up ends and from its bow hand; the area's release is the rain, a second later, and
    /// draws none of them. In between nothing is in the air and nothing is on the floor.
    #[test]
    fn arrows_go_up_from_the_bow_and_come_down_a_second_later() {
        let pack = test_content::pack(TickRate::COMBAT);
        let of = Of::acting(pack.find("arrow_rain").expect("the row") + 1);
        let mut fx = Effects::default();
        fx.know(Some(&shipped_manifest()), Some(&pack));
        let there = FEET + Vec3::new(300.0, 0.0, 0.0);
        let hand = FEET + Vec3::new(10.0, 6.0, 60.0);
        let dt = 1.0 / 64.0;
        let mut seen = vec![];
        for n in 0..200 {
            let mut mesh = FxMesh::default();
            let t = n as f32 * dt;
            fx.begin(dt);
            fx.acting(7, of, 0.4);
            fx.fighter(
                &Fighter {
                    key: 7,
                    feet: FEET,
                    chest: 40.0,
                    yaw: 0.0,
                    anim: if t < 0.9 { anim::CAST } else { anim::IDLE },
                    swing: None,
                    side: Side::Own,
                    health: Some(100),
                },
                &mut mesh,
            );
            if (0.4..5.4).contains(&t) {
                fx.area(9, (there, 0.0), 160.0, None, true, (of, Some(7)), &mut mesh);
            }
            fx.draw(EYE, &mut mesh);
            for key in fx.posing() {
                fx.posed(key, Some(&[hand; 8]), EYE, &mut mesh);
            }
            fx.end();
            if !mesh.verts.is_empty() {
                seen.push(t);
            }
        }
        let some = |from: f32, to: f32| seen.iter().any(|t| (from..to).contains(t));
        assert!((0.38..0.46).contains(&seen[0]), "{}", seen[0]);
        assert!(some(0.6, 0.7) && !some(0.98, 1.1) && some(1.14, 1.2));
        let after = seen.iter().filter(|t| **t > 1.2).count();
        assert!(after > 120, "it goes on raining: {after} frames");
    }
}
