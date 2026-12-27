//! The count of `content grips`: in how many frames a held thing goes through the head or the
//! trunk of its holder, and in how many a hand that should be on it is not.

use glam::Vec3;
use gm_model::hand::{HAFT, Side};
use gm_model::raster::ModelSoup;
use gm_model::rig::{BONES, bone};

use super::{Body, Frame, Prop, Stance, Weapon, World, each};

/// Centimetres in a unit (32 to the metre).
pub const CM: f32 = 100.0 / 32.0;
/// This deep under the skin a thing is in the body, not against it.
const DEEP: f32 = 1.0;
/// The pivot in the middle of the palm no further than this from the haft's middle: 6 cm.
const NEAR: f32 = 6.0 / CM;
/// The side of a slice of a body, and of a haft.
const SLICE: f32 = 0.5;
/// What is thicker than this is a head, a stock or a pair of limbs, no haft.
const HAFT_MOST: f32 = 5.0;

/// Points of a soup's surface, no further than `apart` from each other.
fn surface(soup: &ModelSoup, apart: f32, mut each: impl FnMut(Vec3)) {
    for t in soup.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| soup.positions[t[k] as usize]);
        let longest = (b - a).length().max((c - a).length()).max((c - b).length());
        let n = (longest / apart).ceil().max(1.0) as usize;
        for i in 0..=n {
            for j in 0..=n - i {
                let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                each(a + (b - a) * u + (c - a) * v);
            }
        }
    }
}

/// A prop's surface as points a unit apart.
pub fn points(soup: &ModelSoup) -> Vec<Vec3> {
    let mut seen = std::collections::BTreeMap::new();
    surface(soup, 0.7, |p| {
        let cell = p.round().as_ivec3();
        seen.entry((cell.x, cell.y, cell.z)).or_insert(p);
    });
    seen.into_values().collect()
}

/// What of a prop a hand can be on.
#[derive(Default)]
pub struct Haft {
    /// The middle line of what a hand closes round, end to end: the middle of each slice
    /// across the prop's long axis that is no thicker than `HAFT_MOST`.
    line: Vec<Vec3>,
    /// The skin of the slices that are thicker: a stock, a bow and its string at the grip.
    thick: Vec<Vec3>,
}

impl Haft {
    pub fn new(points: &[Vec3]) -> Haft {
        let middle = points.iter().sum::<Vec3>() / points.len().max(1) as f32;
        // The long axis: the direction the points spread along most.
        let mut axis = Vec3::new(0.6, 0.5, 0.4).normalize();
        for _ in 0..64 {
            let sum: Vec3 = (points.iter())
                .map(|p| (*p - middle) * (*p - middle).dot(axis))
                .sum();
            axis = sum.normalize_or(axis);
        }
        let (u, v) = axis.any_orthonormal_pair();
        let mut slices = std::collections::BTreeMap::<i32, Vec<Vec3>>::new();
        for p in points {
            let at = (*p - middle).dot(axis).round() as i32;
            slices.entry(at).or_default().push(*p);
        }
        let mut haft = Haft::default();
        for (at, slice) in slices {
            let span = |way: Vec3| {
                let along = slice.iter().map(|p| (*p - middle).dot(way));
                along.fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)))
            };
            let (a, b) = (span(u), span(v));
            if (a.1 - a.0).max(b.1 - b.0) <= HAFT_MOST {
                let across = u * (a.0 + a.1) * 0.5 + v * (b.0 + b.1) * 0.5;
                haft.line.push(middle + axis * at as f32 + across);
            } else {
                haft.thick.extend(slice);
            }
        }
        haft
    }

    /// How far a point is from the haft's middle line, or from the skin where it is thick.
    fn off(&self, p: Vec3) -> f32 {
        // (Where the line is broken by a thick part it does not run through it.)
        let line = (self.line.windows(2)).filter(|w| w[0].distance(w[1]) < 3.0);
        let line = line.map(|w| {
            let along = w[1] - w[0];
            let t = ((p - w[0]).dot(along) / along.length_squared().max(1e-6)).clamp(0.0, 1.0);
            (w[0] + along * t).distance(p)
        });
        let thick = self.thick.iter().map(|q| q.distance(p));
        line.chain(thick).fold(f32::MAX, f32::min)
    }
}

/// The head and the trunk of a body as it was made, in level slices: in each the least and the
/// greatest its skin reaches across, by how far ahead, and ahead, by how far across.
pub struct Solid {
    low: f32,
    across: Vec<[f32; 2]>,
    ahead: Vec<[f32; 2]>,
    /// The parts a point is looked for in: the bone, its least and greatest height.
    parts: Vec<(usize, f32, f32)>,
    /// Half the breadth between the shoulders' joints.
    broad: f32,
}

/// Slices are this many cells wide, `SLICE` each, about the body's middle.
const CELLS: usize = 320;

fn cell(x: f32) -> usize {
    ((x / SLICE) + CELLS as f32 / 2.0).clamp(0.0, CELLS as f32 - 1.0) as usize
}

impl Solid {
    pub fn new(soup: &ModelSoup, pivots: &[Vec3; BONES]) -> Solid {
        let z = |b: usize| pivots[b].z;
        let low = z(bone::THIGH_R).min(z(bone::THIGH_L));
        let high = soup.positions.iter().fold(low, |h, p| h.max(p.z));
        let rows = ((high - low) / SLICE) as usize + 1;
        let mut s = Solid {
            low,
            across: vec![[f32::MAX, f32::MIN]; rows * CELLS],
            ahead: vec![[f32::MAX, f32::MIN]; rows * CELLS],
            parts: vec![
                (bone::HIPS, low, z(bone::SPINE)),
                (bone::SPINE, z(bone::SPINE), z(bone::CHEST)),
                (bone::CHEST, z(bone::CHEST), z(bone::NECK)),
                (bone::HEAD, z(bone::HEAD), high),
            ],
            broad: pivots[bone::UPPER_ARM_L].y.abs(),
        };
        surface(soup, SLICE * 0.6, |p| {
            if p.z < low || p.z > high {
                return;
            }
            let row = ((p.z - low) / SLICE) as usize * CELLS;
            let a = &mut s.across[row + cell(p.x)];
            *a = [a[0].min(p.y), a[1].max(p.y)];
            let a = &mut s.ahead[row + cell(p.y)];
            *a = [a[0].min(p.x), a[1].max(p.x)];
        });
        s
    }

    /// How deep under the skin the deepest of some points is between two heights, once `to` has
    /// brought them to the made body; below 0 outside.
    fn deepest(&self, points: &[Vec3], to: glam::Mat4, lo: f32, hi: f32) -> f32 {
        let (x, y, z, w) = (to.x_axis, to.y_axis, to.z_axis, to.w_axis);
        let mut most = f32::MIN;
        for p in points {
            // (By hand: this is the count's whole cost, and the tools are built unoptimised.)
            let at = x.z * p.x + y.z * p.y + z.z * p.z + w.z;
            if at < lo || at >= hi {
                continue;
            }
            let across = x.y * p.x + y.y * p.y + z.y * p.z + w.y;
            if across > self.broad || across < -self.broad {
                continue;
            }
            let ahead = x.x * p.x + y.x * p.y + z.x * p.z + w.x;
            let row = ((at - self.low) / SLICE) as usize * CELLS;
            let (a, b) = (
                self.across[row + cell(ahead)],
                self.ahead[row + cell(across)],
            );
            let deep = (across - a[0]).min(a[1] - across);
            most = most.max(deep.min(ahead - b[0]).min(b[1] - ahead));
        }
        most
    }
}

/// The deepest any of a prop's points is in the head and in the trunk.
fn inside(body: &Body, frame: &Frame, prop: &Prop, attach: glam::Mat4) -> (f32, f32) {
    let (mut head, mut trunk) = (0.0f32, 0.0f32);
    let (lo, hi) = prop.reach;
    let (middle, round) = ((lo + hi) * 0.5, (hi - lo).length() * 0.5);
    for (part, lo, hi) in &body.solid.parts {
        // A prop's point in the bone's own space, where the body stands as it was made.
        let to = frame.skin[*part].inverse() * attach;
        // (Most props are nowhere near most parts.)
        let far = to.transform_point3(middle);
        let past = (far.z + round < *lo) || (far.z - round > *hi);
        if past || far.y.abs() - round > body.solid.broad {
            continue;
        }
        let deepest = body.solid.deepest(&prop.points, to, *lo, *hi);
        let into = if *part == bone::HEAD {
            &mut head
        } else {
            &mut trunk
        };
        *into = into.max(deepest);
    }
    (head, trunk)
}

/// One frame judged: how deep in the head and the trunk, how far each hand is off, in units
/// (`None`: that hand is not asked to be there).
#[derive(Clone, Copy, Debug)]
pub struct Judged {
    pub head: f32,
    pub trunk: f32,
    pub right: Option<f32>,
    pub left: Option<f32>,
}

impl Judged {
    pub fn in_head(&self) -> bool {
        self.head > DEEP
    }

    pub fn in_trunk(&self) -> bool {
        self.trunk > DEEP
    }

    pub fn right_off(&self) -> bool {
        self.right.is_some_and(|d| d > NEAR)
    }

    pub fn left_off(&self) -> bool {
        self.left.is_some_and(|d| d > NEAR)
    }
}

/// Where a haft of `radius` lies on the palm (`Hands::seat`), posed.
pub fn palm(body: &Body, frame: &Frame, left: bool, radius: f32) -> Vec3 {
    let side = if left { Side::Left } else { Side::Right };
    let b = side.palm();
    frame.skin[b].transform_point3(body.pivots[b] + body.hands.seat(side, radius))
}

pub fn judge(world: &World, body: &Body, weapon: &Weapon, both: bool, frame: &Frame) -> Judged {
    let prop = &world.props[&weapon.key];
    let (attach, back) = if weapon.on_arm() {
        (frame.left, false)
    } else {
        (frame.right, frame.back)
    };
    let (head, trunk) = inside(body, frame, prop, attach);
    let to = attach.inverse();
    // (Each hand by the haft's radius where it holds: the weapon's row, LOOK.md 6.3.)
    let grip = world.set.grip_of(&weapon.key);
    let hand = |left: bool, radius: f32| {
        prop.haft
            .off(to.transform_point3(palm(body, frame, left, radius)))
    };
    let radius = grip.map_or(HAFT, |g| g.radius);
    let second = grip.and_then(|g| g.second).map_or(radius, |s| s.radius);
    // (A shield and a book have no haft: the arm goes through their straps.)
    let held = !back && !weapon.on_arm();
    // The weapon's own hand is the right, but a bow's (LOOK.md 6.3): the first number is the
    // hand that holds, the second the other.
    let own = grip.is_some_and(|g| g.left);
    Judged {
        head,
        trunk,
        right: held.then(|| hand(own, radius)),
        left: (held && both).then(|| hand(!own, second)),
    }
}

/// One line of `counts.tsv`.
#[derive(Clone, Debug)]
pub struct Row {
    pub body: String,
    pub weapon: String,
    pub stance: String,
    pub clip: String,
    pub frames: usize,
    pub head: usize,
    pub trunk: usize,
    pub right: usize,
    pub left: usize,
    /// The worst of the frames, in centimetres.
    pub deepest: f32,
    pub right_cm: Option<f32>,
    pub left_cm: Option<f32>,
}

fn row(world: &World, body: &Body, weapon: &Weapon, stance: &Stance) -> Row {
    let from = (stance.from / super::DT).ceil() as usize;
    let judged: Vec<Judged> = (world.play(body, weapon, stance).iter().skip(from))
        .map(|f| judge(world, body, weapon, f.both, f))
        .collect();
    if std::env::var_os("GM_GRIPS_FRAMES").is_some() {
        for (n, j) in judged.iter().enumerate() {
            if j.in_head() || j.in_trunk() || j.left_off() {
                eprintln!(
                    "{} {} {}: frame {n} ({:.3} s) head {:.1} trunk {:.1} left {:?}",
                    body.key, weapon.key, stance.name, n as f32 * super::DT, j.head, j.trunk, j.left
                );
            }
        }
    }
    if std::env::var_os("GM_GRIPS_FRAMES").is_some() {
        for (n, j) in judged.iter().enumerate() {
            if j.in_head() || j.in_trunk() || j.left_off() {
                eprintln!(
                    "{} {} {}: frame {n} ({:.3} s) head {:.1} trunk {:.1} left {:?}",
                    body.key, weapon.key, stance.name, n as f32 * super::DT, j.head, j.trunk, j.left
                );
            }
        }
    }
    let many = |is: fn(&Judged) -> bool| judged.iter().filter(|j| is(j)).count();
    let worst = |of: fn(&Judged) -> Option<f32>| {
        let most = judged.iter().filter_map(of).reduce(f32::max);
        most.map(|d| d * CM)
    };
    Row {
        body: body.key.clone(),
        weapon: weapon.key.clone(),
        stance: stance.name.clone(),
        clip: world.clip(weapon, stance),
        frames: judged.len(),
        head: many(Judged::in_head),
        trunk: many(Judged::in_trunk),
        right: many(Judged::right_off),
        left: many(Judged::left_off),
        deepest: worst(|j| Some(j.head.max(j.trunk))).unwrap_or(0.0),
        right_cm: worst(|j| j.right),
        left_cm: worst(|j| j.left),
    }
}

/// Every weapon in the hands of every body, in every stance.
pub fn all(world: &World) -> Vec<Row> {
    let pairs: Vec<(&Weapon, &Body)> = (world.weapons.iter())
        .flat_map(|w| world.bodies.iter().map(move |b| (w, b)))
        .collect();
    let rows = each(&pairs, |(weapon, body)| {
        let stances = world.stances(body, weapon);
        let rows = stances.iter().map(|s| row(world, body, weapon, s));
        rows.collect::<Vec<Row>>()
    });
    rows.into_iter().flatten().collect()
}

pub fn tsv(rows: &[Row]) -> String {
    let mut out = String::from(
        "body\tweapon\tstance\tclip\tframes\thead\ttrunk\tright_off\tleft_off\t\
         deepest_cm\tright_cm\tleft_cm\n",
    );
    let cm = |d: Option<f32>| d.map_or("-".into(), |d| format!("{d:.1}"));
    for r in rows {
        out += &format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{:.1}\t{}\t{}\n",
            r.body,
            r.weapon,
            r.stance,
            r.clip,
            r.frames,
            r.head,
            r.trunk,
            r.right,
            r.left,
            r.deepest,
            cm(r.right_cm),
            cm(r.left_cm)
        );
    }
    out
}

/// A weapon's frames over every body and stance: all of them, in the head, in the trunk, the
/// right hand off, the left hand off.
pub type Total = (String, [usize; 5]);

pub fn totals(rows: &[Row]) -> Vec<Total> {
    let mut out: Vec<Total> = Vec::new();
    for r in rows {
        let at = out.iter().position(|(k, _)| *k == r.weapon);
        let at = at.unwrap_or_else(|| {
            out.push((r.weapon.clone(), [0; 5]));
            out.len() - 1
        });
        let add = [r.frames, r.head, r.trunk, r.right, r.left];
        for (sum, n) in out[at].1.iter_mut().zip(add) {
            *sum += n;
        }
    }
    out
}

pub fn table(totals: &[Total]) -> String {
    let mut out = format!(
        "{:<16}{:>8}{:>8}{:>8}{:>10}{:>10}\n",
        "weapon", "frames", "head", "trunk", "right off", "left off"
    );
    for (key, n) in totals {
        out += &format!(
            "{key:<16}{:>8}{:>8}{:>8}{:>10}{:>10}\n",
            n[0], n[1], n[2], n[3], n[4]
        );
    }
    out
}
