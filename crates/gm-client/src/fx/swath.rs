//! The swath a swung weapon leaves in the air (LOOK.md 13.14, `shape = "swath"`): a ribbon
//! through where its far end has been in the last frames, as the pose had it, so that it lies
//! behind the head whatever the clip, the body and the weapon. Between its frames the ribbon
//! is rounded, for a slow frame draws a swing in four places.

use glam::Vec3;

use super::{FxMesh, Rgba};

/// Where a body's right palm and the far end of what it holds were drawn, and how long ago.
#[derive(Clone, Copy, Debug)]
pub struct Swung {
    pub age: f32,
    pub palm: Vec3,
    pub tip: Vec3,
    /// Remembered for what comes (a wind-up watched for its strike's `lead`, `Effects::watched`)
    /// and not drawn by a swath that asks for no lead.
    pub quiet: bool,
}

/// How long it is remembered, whatever a layer asks.
pub const KEPT_SECS: f32 = 0.6;

/// How a swath is drawn: for how long each part of it stays, half its width toward the eye,
/// and from which share of the way from the palm to the head the weapon sweeps it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swath {
    pub life: f32,
    pub half: f32,
    pub from: f32,
    /// How far its inner side has drawn up to the head at the end of its life.
    pub narrows: f32,
    /// Over which share of its life its band grows from a point at the head to its whole breadth.
    pub pointed: f32,
    /// The most of how far its head has come from its tail, across the line of sight, that it is
    /// broad across its way as the eye sees it (its band's two halves, and of its depth what lies
    /// across), as a share (0: unbounded): a sweep just begun is a sliver and not a sheet, its
    /// tail is a point, and where the weapon goes straight away from the eye it is no fan.
    pub slim: f32,
    /// The share of its depth beside the head that carries the head's light (0: all of it,
    /// falling evenly to the inner side): a bright edge with a thin sheet behind it.
    pub keen: f32,
    /// Over how much of the head's way from where it begins it grows from a point to its whole
    /// breadth, in units.
    pub swells: f32,
    /// By which share of its life the head's colour is the first of these, and at its end the
    /// second: none keeps its own.
    pub cools: Option<(f32, [[f32; 3]; 2])>,
}

impl Swath {
    /// The most of its depth where its head has gone so far since its tail.
    fn most(&self, gone: f32) -> f32 {
        match self.slim > 0.0 {
            true => self.slim * gone,
            false => f32::INFINITY,
        }
    }

    /// How much of its depth and of its band is drawn where its head has gone so far since its
    /// tail, `across` being what it would show across its way as the weapon and its recipe make
    /// it: all of it, or as much as is no broader than its share of that way.
    fn slimmed(&self, gone: f32, across: f32) -> f32 {
        match self.slim > 0.0 && across > 0.0 {
            true => (self.slim * gone / across).min(1.0),
            false => 1.0,
        }
    }

    /// The head's colour where so much of its life is left.
    fn head_ink(&self, own: Rgba, left: f32) -> Rgba {
        let Some((by, [main, edge])) = self.cools else {
            return own;
        };
        let gone = 1.0 - left;
        let own3 = [own[0], own[1], own[2]];
        let (a, b, u) = if gone < by {
            (own3, main, gone / by)
        } else {
            (main, edge, (gone - by) / (1.0 - by))
        };
        let mix = |i: usize| a[i] + (b[i] - a[i]) * u;
        [mix(0), mix(1), mix(2), own[3]]
    }

    /// How broad its band is where so much of its life is left, as a share of `half`.
    fn broad(&self, left: f32) -> f32 {
        match self.pointed > 0.0 {
            true => left * ((1.0 - left) / self.pointed).min(1.0),
            false => left,
        }
    }

    /// How much of its breadth it has come to, so far along the head's way from where it begins.
    fn swelled(&self, along: f32) -> f32 {
        match self.swells > 0.0 {
            true => (along / self.swells).min(1.0),
            false => 1.0,
        }
    }

    /// In how many pieces a stretch is rounded in which the weapon went from lying along `was`
    /// to lying along `now`: one that cools is a blow's, on the screen from several bodies at
    /// once, and takes no more of them than its turn needs.
    fn pieces(&self, was: Vec3, now: Vec3) -> u8 {
        match self.cools {
            None => PIECES,
            Some(_) => ((was.angle_between(now) / PIECE_TURN).ceil() as u8).clamp(1, PIECES),
        }
    }

    /// The places it goes through: a blow's only those its head came to some way from the one
    /// before, and the newest, so that a weapon at rest after its swing costs nothing.
    fn places(&self, swung: &[Swung]) -> Vec<Swung> {
        if self.cools.is_none() {
            return swung.to_vec();
        }
        let mut kept: Vec<Swung> = Vec::new();
        for (i, s) in swung.iter().enumerate() {
            let far = |k: &Swung| k.tip.distance_squared(s.tip) > STOOD * STOOD;
            if i + 1 == swung.len() || kept.last().is_none_or(far) {
                kept.push(*s);
            }
        }
        kept
    }
}

/// The pieces a stretch between two frames is rounded in, at most.
const PIECES: u8 = 4;
/// How far a weapon turns in one piece of a cooling swath, and under how far its head went
/// between two places it stood, in units.
const PIECE_TURN: f32 = 11.0 * std::f32::consts::PI / 180.0;
const STOOD: f32 = 2.5;
/// How much of the head's strength over the inner side's is left where a `keen` swath's light
/// ends and its thin sheet begins.
const KEEN_LEFT: f32 = 0.22;

/// Which part of what is remembered a swath draws, `age` into its beat: where the weapon has
/// been since the beat began, and of its `lead` before that as much as it went the same way (not
/// the drawing back before it); without a lead, nothing remembered for another's.
pub fn drawn(swung: &[Swung], age: f32, lead: f32) -> &[Swung] {
    if lead <= 0.0 {
        let quiet = swung.iter().rposition(|s| s.quiet);
        return &swung[quiet.map_or(0, |i| i + 1)..];
    }
    let Some(mut from) = swung.iter().position(|s| s.age <= age) else {
        return &[];
    };
    let step = |i: usize| swung[i + 1].tip - swung[i].tip;
    while from > 0 && from + 1 < swung.len() && swung[from - 1].age <= age + lead {
        let (before, after) = (step(from - 1), step(from));
        if before.dot(after) < before.length() * after.length() * SAME_WAY {
            break;
        }
        from -= 1;
    }
    &swung[from..]
}

/// The cosine of the most a weapon's way turns from one frame to the next within one swing.
const SAME_WAY: f32 = 0.35;

/// How long before now the fastest of a weapon's way is looked for, and under how fast, in
/// units a second, it was not swung at all.
pub const STRUCK_SECS: f32 = 0.22;
const STRUCK_LEAST: f32 = 120.0;

/// The least time a weapon's way is measured over: a thirtieth of a second. (At eighty frames
/// a second the pose jumps in one frame where a strike's clip begins, faster than its sweep
/// goes, and a backhand's cut stood upright on the struck: the join's films of `sword_2`.)
const STRUCK_OVER: f32 = 1.0 / 30.0;

/// The way the weapon's head was moving as it struck: where it went fastest in the last
/// `within` seconds (`STRUCK_SECS`, and for a blow the zone names the length of two frames more:
/// at a few frames a second its word comes a frame or two after the swing, and the cut of a
/// chop was a level line) across the way `to` the eye, for that is the way a player saw it go
/// (most of a cut seen from behind its striker goes straight away from the eye). Each pace is
/// taken from one place it was drawn to the one drawn at least `STRUCK_OVER` before it (the one
/// before it where frames are further apart than that). None for one that hardly moved.
pub fn way_of_the_blade(swung: &[Swung], to: Vec3, within: f32) -> Option<Vec3> {
    let pace = |to: usize| {
        let (now, far) = (&swung[to], |s: &Swung| s.age - swung[to].age >= STRUCK_OVER);
        let from = &swung[swung[..to].iter().rposition(far).unwrap_or(0)];
        (now.tip - from.tip) / (from.age - now.age).max(1e-3)
    };
    let seen = |v: &Vec3| (*v - to * v.dot(to)).length_squared();
    (1..swung.len())
        .filter(|i| swung[*i].age < within)
        .map(pace)
        .max_by(|a, b| seen(a).total_cmp(&seen(b)))
        .filter(|v| v.length() > STRUCK_LEAST)
        .map(Vec3::normalize)
}

impl FxMesh {
    /// The ribbon through `swung` (oldest first), facing `eye`: the plane the weapon swept in
    /// the first colour at its inner side and the second at the head, and round the head's way
    /// a soft band in the second.
    pub fn swath(&mut self, swung: &[Swung], how: &Swath, eye: Vec3, inks: [Rgba; 2]) {
        let swung = how.places(swung);
        let point = |i: usize| -> (f32, Vec3, Vec3) {
            let s = &swung[i];
            (s.age, s.palm + (s.tip - s.palm) * how.from, s.tip)
        };
        let mut before: Option<Rib> = None;
        // (Where the tail is, and how far from it the head has come across the line of sight:
        // not by what it wandered about there as the wind-up ran out.)
        let (mut tail, mut gone) = (None, 0.0_f32);
        // How far the head has come from where the ribbon begins.
        let mut along = 0.0;
        for i in 0..swung.len().saturating_sub(1) {
            let around = [i.saturating_sub(1), i, i + 1, (i + 2).min(swung.len() - 1)];
            let [a, b, c, d] = around.map(point);
            let last = i + 2 == swung.len();
            let pieces = how.pieces(b.2 - b.1, c.2 - c.1);
            let far = b.2.distance(c.2);
            for k in 0..pieces + u8::from(last) {
                let u = k as f32 / pieces as f32;
                let left = 1.0 - (b.0 + (c.0 - b.0) * u) / how.life;
                if left <= 0.0 {
                    (before, tail, gone) = (None, None, 0.0);
                    continue;
                }
                let head = round([a.2, b.2, c.2, d.2], u);
                let inner = round([a.1, b.1, c.1, d.1], u);
                // (As the eye sees it: a head that came straight at the eye has come no way on the
                // screen, and a ribbon that tapered along that way began there with a square end.)
                let from_tail = head - *tail.get_or_insert(head);
                let to = (eye - head).normalize_or_zero();
                gone = gone.max((from_tail - to * from_tail.dot(to)).length());
                let whole = how.swelled(along + far * u);
                let narrowed = how.narrows * (1.0 - left);
                let drawn_up = narrowed + (1.0 - narrowed) * (1.0 - whole);
                let inner = inner + (head - inner) * drawn_up;
                let side = way([a.2, b.2, c.2, d.2], u)
                    .cross(eye - head)
                    .normalize_or_zero();
                let half = how.half * how.broad(left) * whole;
                let share = how.slimmed(gone, 2.0 * half + (inner - head).dot(side).abs());
                let rib = Rib {
                    // (Nor deeper than that share of the way, whichever way its depth lies.)
                    inner: head + ((inner - head) * share).clamp_length_max(how.most(gone)),
                    head,
                    ink: how.head_ink(inks[1], left),
                    side: side * (half * share),
                    left,
                };
                if let Some(was) = before {
                    self.stretch(&was, &rib, inks[0], how.keen);
                }
                before = Some(rib);
            }
            along += far;
        }
    }

    fn stretch(&mut self, was: &Rib, now: &Rib, inner: Rgba, keen: f32) {
        let faded = |c: Rgba, left: f32| [c[0], c[1], c[2], c[3] * left];
        let (was_ink, now_ink) = (faded(was.ink, was.left), faded(now.ink, now.left));
        let foot = |r: &Rib| (r.inner, faded(inner, r.left));
        // (Where the light beside the head ends: the inner ink, little stronger than at its foot.)
        let waist = |r: &Rib| {
            let ink = [
                inner[0],
                inner[1],
                inner[2],
                inner[3] + (r.ink[3] - inner[3]) * KEEN_LEFT,
            ];
            (r.head.lerp(r.inner, keen), faded(ink, r.left))
        };
        let (mut from, mut to) = (foot(was), foot(now));
        if keen > 0.0 {
            let (mid, then) = (waist(was), waist(now));
            self.quad(from, mid, then, to);
            (from, to) = (mid, then);
        }
        self.quad(from, (was.head, was_ink), (now.head, now_ink), to);
        for to in [1.0, -1.0] {
            self.quad(
                (was.head, was_ink),
                (was.head + was.side * to, faded(was.ink, 0.0)),
                (now.head + now.side * to, faded(now.ink, 0.0)),
                (now.head, now_ink),
            );
        }
    }
}

/// The ribbon across at one moment: the weapon there, and how much of its life is left.
#[derive(Clone, Copy)]
struct Rib {
    inner: Vec3,
    head: Vec3,
    /// From the head to the clear edge: across the way of the arc there and not across the
    /// piece, so that two pieces share one edge and leave no slit between them.
    side: Vec3,
    left: f32,
    /// The head's colour there.
    ink: Rgba,
}

/// A point between `b` and `c` on the smooth way through the four (Catmull and Rom's).
fn round([a, b, c, d]: [Vec3; 4], u: f32) -> Vec3 {
    let (u2, u3) = (u * u, u * u * u);
    (b * 2.0
        + (c - a) * u
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * u2
        + (b * 3.0 - a - c * 3.0 + d) * u3)
        * 0.5
}

/// Which way that smooth way goes at `u`.
fn way([a, b, c, d]: [Vec3; 4], u: f32) -> Vec3 {
    (c - a)
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * (2.0 * u)
        + (b * 3.0 - a - c * 3.0 + d) * (3.0 * u * u)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LOOK.md 13.14: a swath goes through every place the head was drawn in, bright at the
    /// newest and gone where it is older than its life.
    #[test]
    fn a_swath_lies_behind_the_head() {
        let eye = Vec3::new(0.0, -200.0, 40.0);
        let swung: Vec<Swung> = (0..=10)
            .map(|i| {
                let a = (i as f32 * 18.0).to_radians();
                Swung {
                    age: (10 - i) as f32 * 0.02,
                    palm: Vec3::Z * 40.0,
                    tip: Vec3::new(-a.cos(), 0.0, a.sin()) * 40.0 + Vec3::Z * 40.0,
                    quiet: i < 4,
                }
            })
            .collect();
        let how = Swath {
            life: 0.1,
            half: 6.0,
            from: 0.5,
            ..Swath::default()
        };
        let mut mesh = FxMesh::default();
        mesh.swath(&swung, &how, eye, [[1.0; 4]; 2]);
        let near = |p: Vec3| {
            let far = |v: &super::super::FxVertex| (Vec3::from(v.pos) - p).length();
            mesh.verts
                .iter()
                .filter(|v| far(v) < 0.1)
                .collect::<Vec<_>>()
        };
        for s in &swung {
            let here = near(s.tip);
            assert_eq!(here.is_empty(), s.age >= 0.1, "{}", s.age);
            for v in here {
                assert!((v.color[3] - (1.0 - s.age / 0.1)).abs() < 1e-3);
            }
        }
        let half = |s: &Swung| s.palm + (s.tip - s.palm) * how.from;
        assert!(
            !near(half(&swung[10])).is_empty(),
            "from half way up the haft"
        );
        // One place is no way, and none is none.
        let mut none = FxMesh::default();
        none.swath(&swung[..1], &how, eye, [[1.0; 4]; 2]);
        none.swath(&[], &how, eye, [[1.0; 4]; 2]);
        assert!(none.verts.is_empty());

        // One without a lead draws nothing of what was remembered for another's; one with it
        // what is no older than its beat and its lead.
        assert_eq!(drawn(&swung, 0.05, 0.0).len(), 7);
        assert_eq!(drawn(&swung, 0.05, 0.061).len(), 6);
        // (Drawn back before it: that way is not the blow's.)
        let mut back = swung.clone();
        back[6].tip.x = 50.0;
        assert_eq!(drawn(&back, 0.05, 0.061).len(), 4);
        assert!(drawn(&[], 0.05, 0.1).is_empty());
        // The head's way as it struck: where it was fastest lately. (This arc goes as fast
        // everywhere, and any of its ways goes to the right; a blow quickens to its end, and
        // the way of one that does is down to the right, where it ends.)
        let way = way_of_the_blade(&swung, Vec3::NEG_Y, STRUCK_SECS).expect("it was swung");
        assert!(way.x > 0.0 && (way.length() - 1.0).abs() < 1e-3);
        let quick: Vec<Swung> = swung
            .iter()
            .map(|s| Swung {
                age: s.age * s.age / 0.2,
                ..*s
            })
            .collect();
        let way = way_of_the_blade(&quick, Vec3::NEG_Y, STRUCK_SECS).expect("it was swung");
        assert!(way.x > 0.0 && way.z < 0.0 && (way.length() - 1.0).abs() < 1e-3);
        let still = [
            swung[9],
            Swung {
                age: 0.0,
                ..swung[9]
            },
        ];
        assert_eq!(way_of_the_blade(&still, Vec3::NEG_Y, STRUCK_SECS), None);
        // At eight frames a second a chop is two places, and the word of its hit comes two
        // frames after the second: nothing of it is within `STRUCK_SECS`; it is within that and
        // the two frames.
        let chop = [(0.375, 80.0), (0.25, 20.0), (0.0, 20.0)].map(|(age, up)| Swung {
            age,
            tip: Vec3::new(30.0, 0.0, up),
            ..swung[9]
        });
        assert_eq!(way_of_the_blade(&chop, Vec3::NEG_Y, STRUCK_SECS), None);
        let way = way_of_the_blade(&chop, Vec3::NEG_Y, STRUCK_SECS + 0.25);
        assert!(way.expect("the chop").z < -0.99);
        // At eighty frames a second the pose jumps in one frame as a backhand's clip begins
        // (forty units up, faster than the sweep that follows): the way is the sweep's, level.
        let at = |i: usize| match i {
            0..=3 => Vec3::new(0.0, 0.0, 10.0),
            _ => Vec3::new(30.0 * (i - 4) as f32, 0.0, 50.0),
        };
        let back: Vec<Swung> = (0..12)
            .map(|i| Swung {
                age: 0.0125 * (11 - i) as f32,
                tip: at(i),
                ..swung[9]
            })
            .collect();
        let way = way_of_the_blade(&back, Vec3::NEG_Y, STRUCK_SECS).expect("the backhand");
        assert!(
            way.x > 0.99,
            "a jump of one frame was taken for its way: {way:?}"
        );

        // It cools from its own tone by the ink's main one to the edge, and draws to a point.
        let how = Swath {
            narrows: 1.0,
            cools: Some((0.4, [[0.5; 3], [0.1; 3]])),
            ..how
        };
        let mut mesh = FxMesh::default();
        mesh.swath(&swung, &how, eye, [[1.0; 4]; 2]);
        let reds = |lit: f32| {
            let most = |v: &&super::super::FxVertex| v.pos[2] >= 40.0;
            mesh.verts
                .iter()
                .filter(most)
                .map(|v| v.color[0])
                .fold(lit, f32::min)
        };
        assert!(reds(1.0) < 0.2, "the tail is the edge's");
        assert!(
            mesh.verts.iter().any(|v| v.color[0] == 1.0),
            "the head is its own"
        );
        assert!(mesh.verts.len() <= 5 * 4 * 18);

        // Slim, a sweep just begun is a sliver no broader, its depth with its band, than its
        // share of the way so far; grown, it is as deep as the weapon made it.
        let how = Swath {
            slim: 0.5,
            life: 0.3,
            narrows: 0.0,
            cools: None,
            ..how
        };
        let spans = |swung: &[Swung], how: &Swath| {
            let mut mesh = FxMesh::default();
            mesh.swath(swung, how, eye, [[1.0; 4]; 2]);
            let head = swung[swung.len() - 1].tip;
            let centre = Vec3::Z * 40.0;
            let out = |v: &super::super::FxVertex| (Vec3::from(v.pos) - centre).length();
            let inmost = mesh.verts.iter().map(out).fold(f32::MAX, f32::min);
            let outmost = mesh.verts.iter().map(out).fold(0.0, f32::max);
            ((head - centre).length() - inmost, outmost - inmost)
        };
        let deepest = |swung: &[Swung], how: &Swath| spans(swung, how).0;
        let sheet = Swath { slim: 0.0, ..how };
        let begun = &swung[..2];
        assert!((deepest(begun, &sheet) - 20.0).abs() < 1.0, "a sheet");
        let way = begun[0].tip.distance(begun[1].tip);
        let (sliver, broad) = spans(begun, &how);
        assert!(sliver > 1.0 && broad <= way * 0.5 + 0.1, "{sliver} {broad}");
        assert!(
            spans(begun, &sheet).1 > 20.0 + 1.0,
            "a sheet, and its band beyond it"
        );
        // (Seen from where the head goes straight away, it has come no way at all: a hair.)
        let along = begun[1].tip + (begun[1].tip - begun[0].tip) * 40.0;
        let mut seen = FxMesh::default();
        seen.swath(begun, &how, along, [[1.0; 4]; 2]);
        let head = begun[1].tip;
        let off = |v: &super::super::FxVertex| (Vec3::from(v.pos) - head).length();
        let newest = seen.verts.iter().map(off).fold(f32::MAX, f32::min);
        assert!(newest < 0.5, "{newest}");
        let hair = |v: &&super::super::FxVertex| off(v) < way * 0.05;
        assert!(
            seen.verts.iter().filter(hair).count() >= 2,
            "a hair at the head"
        );
        assert!((deepest(&swung, &how) - 20.0).abs() < 1.0, "grown");
        // (A weapon that wandered about where it began has come no farther for it; between two
        // places its head is half a unit inside the arc.)
        let there = |age: f32, at: usize| Swung { age, ..swung[at] };
        let wandered = [
            there(0.2, 0),
            there(0.18, 1),
            there(0.16, 0),
            there(0.14, 1),
        ];
        assert!(deepest(&wandered, &how) <= way * 0.5 + 0.6);

        // Keen, its light is beside the head: a third of the way in it is nearly the inner
        // side's own, and no place of it moved.
        let keen = Swath { keen: 0.3, ..how };
        let [mut even, mut edged] = [FxMesh::default(), FxMesh::default()];
        let inks = [[1.0, 1.0, 1.0, 0.1], [1.0; 4]];
        even.swath(&swung, &how, eye, inks);
        edged.swath(&swung, &keen, eye, inks);
        assert_eq!(edged.verts.len() * 3, even.verts.len() * 4);
        let waist = swung[10].tip.lerp(half(&swung[10]), 0.3);
        let lit = |v: &&super::super::FxVertex| (Vec3::from(v.pos) - waist).length() < 0.1;
        let lit = edged.verts.iter().find(lit).expect("its waist").color[3];
        assert!(lit > 0.1 && lit < 0.35, "{lit}");

        // A thrust's: no breadth at the point, the most of it a share of its life behind.
        let how = Swath {
            pointed: 0.5,
            slim: 0.0,
            ..how
        };
        assert_eq!(
            (how.broad(1.0), how.broad(0.5), how.broad(0.25)),
            (0.0, 0.5, 0.25)
        );

        // One that swells begins as a point and is whole so far on along the head's way: no
        // square end, and nothing of it changes past there.
        let how = Swath {
            life: 1.0,
            half: 6.0,
            from: 0.5,
            ..Swath::default()
        };
        let ends = |how: &Swath| {
            let mut mesh = FxMesh::default();
            mesh.swath(&swung, how, eye, [[1.0; 4]; 2]);
            let at = |i: usize| Vec3::from(mesh.verts[i].pos);
            (at(0).distance(at(1)), mesh.verts.len(), at(18 * 30))
        };
        let (square, swelling) = (
            ends(&how),
            ends(&Swath {
                swells: 40.0,
                ..how
            }),
        );
        assert!((square.0 - 20.0).abs() < 0.01 && swelling.0 < 0.01);
        assert_eq!((square.1, square.2), (swelling.1, swelling.2));
    }
}
