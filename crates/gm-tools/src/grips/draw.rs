//! The sheets of `content grips`: four bodies to a sheet, a row each, a column to a moment.

use glam::{Mat4, Vec3};
use gm_model::Model;
use gm_model::raster::{self, Soup, Window};
use gm_model::smallfont::GLYPHS;

use super::{Body, DT, Frame, Weapon, World, count};

pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
/// The heading's height, and the moments' names under it.
const HEAD: usize = 40;
const COLUMNS: usize = 10;
const ROWS: usize = 4;
const GROUND: [u8; 3] = [104, 112, 124];
const INK: [u8; 3] = [255, 255, 255];
const WRONG: [u8; 3] = [255, 70, 50];

/// Where a sheet is looked at from: a name, the turn about the upright, and how far above.
const VIEWS: [(&str, f32, f32); 3] = [
    ("front", 20.0, 0.0),
    ("side", -90.0, 0.0),
    ("behind", 180.0, 18.0),
];

/// One sheet: a weapon, its rows (a body and a view each), its name.
pub struct Sheet {
    weapon: usize,
    rows: Vec<(usize, usize)>,
    name: String,
    title: String,
    close: bool,
    back: bool,
}

/// A sheet a view for every four bodies; of a single body one sheet, a row a view.
pub fn sheets(world: &World, close: bool, back: bool) -> Vec<Sheet> {
    let mut out = Vec::new();
    let near = match (close, back) {
        (_, true) => "_back",
        (true, _) => "_close",
        _ => "",
    };
    for (weapon, w) in world.weapons.iter().enumerate() {
        if back && !(world.stances(&world.bodies[0], w).iter()).any(|s| s.sheathed) {
            continue;
        }
        let mut add = |rows: Vec<(usize, usize)>, what: String| {
            out.push(Sheet {
                weapon,
                rows,
                name: format!("{}_{what}{near}.png", w.key),
                title: format!("{}: {what}", w.key).replace('_', " "),
                close,
                back,
            })
        };
        if let [only] = world.bodies.as_slice() {
            add((0..VIEWS.len()).map(|v| (0, v)).collect(), only.key.clone());
            continue;
        }
        let bodies: Vec<usize> = (0..world.bodies.len()).collect();
        for (v, view) in VIEWS.iter().enumerate() {
            for (n, some) in bodies.chunks(ROWS).enumerate() {
                let rows = some.iter().map(|b| (*b, v)).collect();
                add(rows, format!("{}_{}", view.0, n + 1));
            }
        }
    }
    out
}

struct Picture(Vec<u8>);

impl Picture {
    fn dot(&mut self, x: usize, y: usize, c: [u8; 3]) {
        if x < WIDTH && y < HEIGHT {
            let at = (y * WIDTH + x) * 4;
            self.0[at..at + 3].copy_from_slice(&c);
        }
    }

    /// A line of text with a dark edge, its dots two pixels wide.
    fn text(&mut self, x: usize, y: usize, text: &str, ink: [u8; 3]) {
        const DOT: usize = 2;
        for (pass, c) in [(1, [20, 22, 26]), (0, ink)] {
            for (n, ch) in text.chars().enumerate() {
                let Some((_, rows)) = GLYPHS.iter().find(|g| g.0 == ch) else {
                    continue;
                };
                for (r, bits) in rows.iter().enumerate() {
                    for k in (0..5).filter(|k| bits & (0b10000 >> k) != 0) {
                        let (px, py) = (x + (n * 6 + k) * DOT, y + r * DOT);
                        for i in 0..DOT * DOT {
                            self.dot(px + i % DOT + pass, py + i / DOT + pass, c);
                        }
                    }
                }
            }
        }
    }
}

/// The axes of a view: right, up and towards the eye.
fn axes(view: usize) -> [Vec3; 3] {
    let (_, turn, above) = VIEWS[view];
    let (s, c) = turn.to_radians().sin_cos();
    let (sa, ca) = above.to_radians().sin_cos();
    let level = Vec3::new(c, s, 0.0);
    let toward = level * ca + Vec3::Z * sa;
    let right = Vec3::new(-s, c, 0.0);
    [right, toward.cross(right), toward]
}

/// The place of a cell in the picture, and its size.
struct Cell {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

struct Shown<'a> {
    soup: Soup<'a>,
    model: &'a Model,
}

fn draw(out: &mut Picture, cell: &Cell, axes: [Vec3; 3], window: Window, things: &[Shown<'_>]) {
    let [right, up, toward] = axes;
    let light = (toward * 0.6 + Vec3::Z * 0.7 - right * 0.3).normalize();
    let mut depth = vec![f32::MIN; cell.w * cell.h];
    for thing in things {
        let cut = thing.model.cutout();
        let r = raster::draw_axes(&thing.soup, right, up, toward, light, window, &|u, v| {
            !cut || raster::sample(thing.model, u, v)[3] >= 128
        });
        for (at, d) in r.depth.iter().enumerate() {
            if *d <= depth[at] {
                continue;
            }
            depth[at] = *d;
            let [u, v, shade] = r.frag[at];
            let c = raster::sample(thing.model, u, v);
            let lit = [0, 1, 2].map(|k| (c[k] as f32 * shade * 1.3 + 8.0).min(255.0) as u8);
            out.dot(cell.x + at % cell.w, cell.y + at / cell.w, lit);
        }
    }
}

/// A soup's points and normals moved by one matrix.
fn placed(prop: &super::Prop, m: Mat4) -> (Vec<Vec3>, Vec<Vec3>) {
    let at = |p: &Vec3| m.transform_point3(*p);
    let to = |n: &Vec3| m.transform_vector3(*n);
    (
        prop.soup.positions.iter().map(at).collect(),
        prop.soup.normals.iter().map(to).collect(),
    )
}

fn skinned(body: &Body, frame: &Frame) -> (Vec<Vec3>, Vec<Vec3>) {
    let mut out = (Vec::new(), Vec::new());
    for (i, v) in body.model.vertices.iter().enumerate() {
        let (mut at, mut n) = (Vec3::ZERO, Vec3::ZERO);
        for k in (0..4).filter(|k| v.weights[*k] > 0) {
            let (m, w) = (
                &frame.skin[v.joints[k] as usize],
                v.weights[k] as f32 / 255.0,
            );
            at += m.transform_point3(body.soup.positions[i]) * w;
            n += m.transform_vector3(body.soup.normals[i]) * w;
        }
        out.0.push(at);
        out.1.push(n);
    }
    out
}

fn shown<'a>(
    at: &'a (Vec<Vec3>, Vec<Vec3>),
    of: &'a raster::ModelSoup,
    model: &'a Model,
) -> Shown<'a> {
    let soup = Soup {
        positions: &at.0,
        normals: &at.1,
        uvs: &of.uvs,
        indices: &of.indices,
        two_sided: of.two_sided,
    };
    Shown { soup, model }
}

fn show(
    world: &World,
    out: &mut Picture,
    cell: &Cell,
    (weapon, body, frame): (&Weapon, &Body, &Frame),
    (view, close): (usize, bool),
) {
    let axes = axes(view);
    // The width shown, and the point in the middle of the cell.
    let (wide, middle) = if close {
        (
            24.0,
            count::palm(body, frame, weapon.on_arm(), gm_model::hand::HAFT),
        )
    } else {
        // (The whole body, whatever the cell's shape.)
        let whole = 80.0 * cell.w as f32 / cell.h as f32;
        (whole.max(60.0), Vec3::Z * 37.0)
    };
    let tall = wide * cell.h as f32 / cell.w as f32;
    let (x, z) = (middle.dot(axes[0]), middle.dot(axes[1]));
    let window = Window {
        x0: x - wide / 2.0,
        x1: x + wide / 2.0,
        z0: z - tall / 2.0,
        z1: z + tall / 2.0,
        width: cell.w,
        height: cell.h,
    };
    let me = skinned(body, frame);
    let right = &world.props[&weapon.right];
    let off = weapon.off.as_ref().map(|k| &world.props[k]);
    let in_right = placed(right, frame.right);
    let in_left = off.map(|p| placed(p, frame.left));
    let mut things = vec![
        shown(&me, &body.soup, &body.model),
        shown(&in_right, &right.soup, &right.model),
    ];
    if let (Some(p), Some(at)) = (off, &in_left) {
        things.push(shown(at, &p.soup, &p.model));
    }
    draw(out, cell, axes, window, &things);
}

/// The sheet's file name and its picture, RGBA.
pub fn sheet(world: &World, asked: &Sheet) -> (String, Vec<u8>) {
    let ground = [GROUND[0], GROUND[1], GROUND[2], 255];
    let mut out = Picture(ground.repeat(WIDTH * HEIGHT));
    let weapon = &world.weapons[asked.weapon];
    let (w, h) = (WIDTH / COLUMNS, (HEIGHT - HEAD) / asked.rows.len());
    out.text(8, 3, &asked.title, INK);
    for (row, (body, view)) in asked.rows.iter().enumerate() {
        let body = &world.bodies[*body];
        let mut column = 0;
        for stance in world.stances(body, weapon) {
            if stance.shots.is_empty() || stance.sheathed != asked.back {
                continue;
            }
            let frames = world.play(body, weapon, &stance);
            let both = world.both(weapon, &stance);
            for (name, t) in &stance.shots {
                let frame = &frames[((t / DT) as usize).min(frames.len() - 1)];
                let cell = Cell {
                    x: column * w,
                    y: HEAD + row * h,
                    w,
                    h,
                };
                let me = (weapon, body, frame);
                show(world, &mut out, &cell, me, (*view, asked.close));
                if row == 0 {
                    out.text(cell.x + 6, 22, name, INK);
                }
                if column == 0 {
                    let who = if asked.rows.len() == VIEWS.len() {
                        VIEWS[*view].0
                    } else {
                        &body.key
                    };
                    out.text(6, cell.y + 4, who, INK);
                }
                let j = count::judge(world, body, weapon, both, frame);
                let cm = |d: Option<f32>| (d.unwrap_or(0.0) * count::CM).round();
                let mut wrong = Vec::new();
                if j.in_head() {
                    wrong.push("HEAD".to_string());
                }
                if j.in_trunk() {
                    wrong.push("TRUNK".to_string());
                }
                if j.right_off() {
                    wrong.push(format!("R{}", cm(j.right)));
                }
                if j.left_off() {
                    wrong.push(format!("L{}", cm(j.left)));
                }
                out.text(cell.x + 6, cell.y + h - 20, &wrong.join(" "), WRONG);
                column += 1;
            }
        }
        // A line between the rows.
        for x in 0..WIDTH {
            out.dot(x, HEAD + row * h, [70, 76, 86]);
        }
    }
    (asked.name.clone(), out.0)
}

/// `content look`: a prop in a body's hands, a moment a cell, seven to a row: a row from the
/// front over a row of the same from its right; RGBA of the sheets' size.
pub fn look(world: &World, body: &Body, weapon: &Weapon, moments: &[(String, Frame)]) -> Vec<u8> {
    const ACROSS: usize = 7;
    const LOOKS: [usize; 2] = [0, 1];
    let ground = [GROUND[0], GROUND[1], GROUND[2], 255];
    let mut out = Picture(ground.repeat(WIDTH * HEIGHT));
    let title = format!("{} in the hands of {}", weapon.key, body.key).replace('_', " ");
    out.text(8, 3, &title, INK);
    let rows = moments.len().div_ceil(ACROSS).max(2) * LOOKS.len();
    let (w, h) = (WIDTH / ACROSS, (HEIGHT - HEAD) / rows);
    for (n, (name, frame)) in moments.iter().enumerate() {
        for (k, view) in LOOKS.into_iter().enumerate() {
            let cell = Cell {
                x: n % ACROSS * w,
                y: HEAD + (n / ACROSS * LOOKS.len() + k) * h,
                w,
                h,
            };
            show(world, &mut out, &cell, (weapon, body, frame), (view, false));
            if k == 0 {
                out.text(cell.x + 6, cell.y + 2, name, INK);
            }
        }
    }
    out.0
}
