//! Writing Quake `.map` text from code: brushes, ramps, roofs, stairs and the entities of the
//! map vocabulary (docs/BUILDING.md, "Maps"). The game's maps are generated: a layout is
//! reproducible and reviewable as code, `gm-tools map gen-* --check` proves the committed
//! `.map` is its generator's output, and `gm-tools map check` proves the compiled map.
//!
//! A [`Map`] keeps the worldspawn's brushes apart from the entities, so a helper may write a
//! brush entity (a prop's collider) or a world brush (a clip) at any time; [`Map::finish`]
//! puts the text together.

use std::fmt::Write as _;

/// A map being written. Brushes go to the worldspawn, or to the brush entity that is open
/// ([`Map::brush_entity`]); entities go after the worldspawn in the order they were made.
#[derive(Default)]
pub struct Map {
    comment: String,
    keys: Vec<(String, String)>,
    world: String,
    ents: String,
    open: Option<String>,
}

/// Three points on a plane (clockwise seen from outside) and its texture.
type Plane<'a> = ([f32; 3], [f32; 3], [f32; 3], &'a str);

/// The six planes of a ramp rising along x; see `Map::ramp_x`.
fn ramp_planes(
    x_low: f32,
    x_high: f32,
    y0: f32,
    y1: f32,
    z0: f32,
    z1: f32,
    tex: &str,
) -> Vec<Plane<'_>> {
    let (xa, xb) = if x_low < x_high {
        (x_low, x_high)
    } else {
        (x_high, x_low)
    };
    // Heights at xa and xb.
    let (za, zb) = if x_low < x_high { (z0, z1) } else { (z1, z0) };
    let ztop = za.max(zb);
    let trim = "trim_dark";
    vec![
        // bottom
        (
            [xa, y1, z0 - 16.0],
            [xa, y0, z0 - 16.0],
            [xb, y0, z0 - 16.0],
            trim,
        ),
        // +y side
        (
            [xa, y1, ztop],
            [xa, y1, z0 - 16.0],
            [xb, y1, z0 - 16.0],
            trim,
        ),
        // -y side
        (
            [xb, y0, z0 - 16.0],
            [xa, y0, z0 - 16.0],
            [xa, y0, ztop],
            trim,
        ),
        // the cap at xb
        (
            [xb, y1, z0 - 16.0],
            [xb, y0, z0 - 16.0],
            [xb, y0, ztop],
            trim,
        ),
        // the cap at xa
        (
            [xa, y0, ztop],
            [xa, y0, z0 - 16.0],
            [xa, y1, z0 - 16.0],
            trim,
        ),
        // the slope: three points on it, counter-clockwise seen from above
        ([xb, y0, zb], [xa, y0, za], [xa, y1, za], tex),
    ]
}

impl Map {
    pub fn new() -> Map {
        Map::default()
    }

    /// The lines at the top of the file, each written after `// `.
    pub fn comment(&mut self, lines: &[&str]) {
        for l in lines {
            let _ = writeln!(self.comment, "// {l}");
        }
    }

    /// The worldspawn's keys: the map's name, the texture collection, what `light` bakes
    /// ([`Bake`]) and what the client draws around the map ([`Air`]).
    pub fn worldspawn(&mut self, name: &str, bake: &Bake, air: &Air) {
        self.keys = vec![
            ("classname".into(), "worldspawn".into()),
            ("message".into(), name.into()),
            ("wad".into(), "base.wad".into()),
        ];
        self.keys.extend(bake.keys());
        self.keys.extend(air.keys());
    }

    /// One more key of the worldspawn: the music of the place (`gm_music`, `gm_danger`:
    /// MUSIC.md 11).
    pub fn world_key(&mut self, key: &str, value: &str) {
        self.keys.push((key.into(), value.into()));
    }

    /// The map's text: the comment, the worldspawn with its brushes, then every entity.
    pub fn finish(self) -> String {
        debug_assert!(self.open.is_none(), "a brush entity was left open");
        let mut out = self.comment;
        out.push_str("{\n");
        for (k, v) in &self.keys {
            let _ = writeln!(out, "\"{k}\" \"{v}\"");
        }
        out.push_str(&self.world);
        out.push_str("}\n");
        out.push_str(&self.ents);
        out
    }

    /// Where a brush is written now.
    fn sink(&mut self) -> &mut String {
        self.open.as_mut().unwrap_or(&mut self.world)
    }

    /// An axis-aligned box brush `mins..maxs` with a side texture, a top texture and a
    /// bottom texture.
    pub fn boxb(&mut self, mins: [f32; 3], maxs: [f32; 3], side: &str, top: &str, bottom: &str) {
        let [x0, y0, z0] = mins;
        let [x1, y1, z1] = maxs;
        let p = |a: [f32; 3], b: [f32; 3], c: [f32; 3], tex: &str| {
            format!(
                "( {} {} {} ) ( {} {} {} ) ( {} {} {} ) {tex} 0 0 0 1 1\n",
                a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]
            )
        };
        let mut text = String::from("{\n");
        // +x face (the outward normal is (c - a) x (b - a), as qbsp expects).
        text.push_str(&p([x1, y1, z0], [x1, y0, z0], [x1, y0, z1], side));
        // -x
        text.push_str(&p([x0, y0, z1], [x0, y0, z0], [x0, y1, z0], side));
        // +y
        text.push_str(&p([x0, y1, z1], [x0, y1, z0], [x1, y1, z0], side));
        // -y
        text.push_str(&p([x1, y0, z0], [x0, y0, z0], [x0, y0, z1], side));
        // +z
        text.push_str(&p([x1, y0, z1], [x0, y0, z1], [x0, y1, z1], top));
        // -z
        text.push_str(&p([x0, y1, z0], [x0, y0, z0], [x1, y0, z0], bottom));
        text.push_str("}\n");
        self.sink().push_str(&text);
    }

    /// A box as [`Map::boxb`]'s of one texture drawn `scale` times as large: its faces are
    /// cut into fewer pieces and its light is `scale` times as coarse, so a wide ground far
    /// off costs a fraction of its bytes.
    pub fn box_scaled(&mut self, mins: [f32; 3], maxs: [f32; 3], tex: &str, scale: f32) {
        let mut plain = Map::new();
        plain.boxb(mins, maxs, tex, tex, tex);
        let text = plain
            .world
            .replace(" 0 0 0 1 1\n", &format!(" 0 0 0 {scale} {scale}\n"));
        self.sink().push_str(&text);
    }

    /// A box turned about the vertical: its centre on the ground plane of the box is
    /// `centre` (x, y, and the z of its bottom), `half` its half extents along its own x
    /// and y, `height` its height, `yaw` in degrees counter-clockwise from +X. A yaw that
    /// is a multiple of 90 gives the same text as [`Map::boxb`] would; any other has its
    /// corners rounded to a sixteenth of a unit, so the text does not depend on the
    /// machine's sine.
    #[allow(clippy::too_many_arguments)]
    pub fn obb(
        &mut self,
        centre: [f32; 3],
        half: [f32; 2],
        height: f32,
        yaw: f32,
        side: &str,
        top: &str,
        bottom: &str,
    ) {
        let (sin, cos) = sin_cos_deg(yaw);
        let square = sin == 0.0 || cos == 0.0;
        let [cx, cy, z0] = centre;
        if square {
            let (hx, hy) = if cos == 0.0 {
                (half[1], half[0])
            } else {
                (half[0], half[1])
            };
            return self.boxb(
                [cx - hx, cy - hy, z0],
                [cx + hx, cy + hy, z0 + height],
                side,
                top,
                bottom,
            );
        }
        let snap = |v: f32| (v * 16.0).round() / 16.0;
        let corner = |sx: f32, sy: f32, z: f32| {
            let (lx, ly) = (sx * half[0], sy * half[1]);
            [
                snap(cx + lx * cos - ly * sin),
                snap(cy + lx * sin + ly * cos),
                z,
            ]
        };
        let (z1, mid) = (z0 + height, [cx, cy, z0 + height * 0.5]);
        let faces = [
            // +x, -x, +y, -y of the box's own axes, then the top and the bottom.
            (
                corner(1.0, 1.0, z0),
                corner(1.0, -1.0, z0),
                corner(1.0, -1.0, z1),
                side,
            ),
            (
                corner(-1.0, -1.0, z1),
                corner(-1.0, -1.0, z0),
                corner(-1.0, 1.0, z0),
                side,
            ),
            (
                corner(-1.0, 1.0, z1),
                corner(-1.0, 1.0, z0),
                corner(1.0, 1.0, z0),
                side,
            ),
            (
                corner(1.0, -1.0, z0),
                corner(-1.0, -1.0, z0),
                corner(-1.0, -1.0, z1),
                side,
            ),
            (
                corner(1.0, -1.0, z1),
                corner(-1.0, -1.0, z1),
                corner(-1.0, 1.0, z1),
                top,
            ),
            (
                corner(-1.0, 1.0, z0),
                corner(-1.0, -1.0, z0),
                corner(1.0, -1.0, z0),
                bottom,
            ),
        ];
        self.convex(&faces, mid);
    }

    /// A convex brush from three points on each of its faces, in any winding: each face
    /// is turned to look away from `inside`, a point within the brush.
    pub fn convex(&mut self, faces: &[Plane<'_>], inside: [f32; 3]) {
        let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let planes: Vec<Plane<'_>> = faces
            .iter()
            .map(|&(a, b, c, t)| {
                let (u, v) = (sub(c, a), sub(b, a));
                let n = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let w = sub(inside, a);
                if n[0] * w[0] + n[1] * w[1] + n[2] * w[2] > 0.0 {
                    (a, c, b, t)
                } else {
                    (a, b, c, t)
                }
            })
            .collect();
        self.brush(&planes);
    }

    /// A gable roof with its ridge along x: a prism over `x0..x1` and `y0..y1`, its eaves
    /// at `z0` and its ridge at `z1` over the middle of y. `slope` textures the two
    /// slopes, `end` the two gables and the underside.
    #[allow(clippy::too_many_arguments)]
    pub fn gable_x(
        &mut self,
        x0: f32,
        x1: f32,
        y0: f32,
        y1: f32,
        z0: f32,
        z1: f32,
        slope: &str,
        end: &str,
    ) {
        let ym = (y0 + y1) * 0.5;
        let faces = [
            ([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], end),
            ([x0, y0, z0], [x0, y1, z0], [x0, ym, z1], end),
            ([x1, y0, z0], [x1, y1, z0], [x1, ym, z1], end),
            ([x0, y0, z0], [x1, y0, z0], [x1, ym, z1], slope),
            ([x0, y1, z0], [x1, y1, z0], [x1, ym, z1], slope),
        ];
        self.convex(&faces, [(x0 + x1) * 0.5, ym, z0 + (z1 - z0) * 0.25]);
    }

    /// The same roof with its ridge along y, over the middle of x.
    #[allow(clippy::too_many_arguments)]
    pub fn gable_y(
        &mut self,
        x0: f32,
        x1: f32,
        y0: f32,
        y1: f32,
        z0: f32,
        z1: f32,
        slope: &str,
        end: &str,
    ) {
        let xm = (x0 + x1) * 0.5;
        let faces = [
            ([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], end),
            ([x0, y0, z0], [x1, y0, z0], [xm, y0, z1], end),
            ([x0, y1, z0], [x1, y1, z0], [xm, y1, z1], end),
            ([x0, y0, z0], [x0, y1, z0], [xm, y1, z1], slope),
            ([x1, y0, z0], [x1, y1, z0], [xm, y1, z1], slope),
        ];
        self.convex(&faces, [xm, (y0 + y1) * 0.5, z0 + (z1 - z0) * 0.25]);
    }

    /// A flight of steps rising along x from `z0` at `x_low` to `z1` at `x_high`
    /// (`x_low > x_high` rises towards -x), spanning `y0..y1`: solid boxes down to `z0`,
    /// each no higher than `STAIR_RISE`, which a body walks up without a jump. The flight
    /// must run at least `STAIR_RUN` times its rise, or this panics.
    #[allow(clippy::too_many_arguments)]
    pub fn stairs_x(
        &mut self,
        x_low: f32,
        x_high: f32,
        y0: f32,
        y1: f32,
        z0: f32,
        z1: f32,
        side: &str,
        top: &str,
    ) {
        for (a, b, z) in steps(x_low, x_high, z0, z1) {
            self.boxb([a.min(b), y0, z0], [a.max(b), y1, z], side, top, side);
        }
    }

    /// The same flight rising along y, spanning `x0..x1`.
    #[allow(clippy::too_many_arguments)]
    pub fn stairs_y(
        &mut self,
        y_low: f32,
        y_high: f32,
        x0: f32,
        x1: f32,
        z0: f32,
        z1: f32,
        side: &str,
        top: &str,
    ) {
        for (a, b, z) in steps(y_low, y_high, z0, z1) {
            self.boxb([x0, a.min(b), z0], [x1, a.max(b), z], side, top, side);
        }
    }

    /// A ramp rising along +x (`rise_x > 0`) or -x from `z0` at the low end to `z1` at the
    /// high end, spanning `y0..y1`. The low end is at `x_low`, the high end at `x_high`.
    #[allow(clippy::too_many_arguments)]
    pub fn ramp_x(
        &mut self,
        x_low: f32,
        x_high: f32,
        y0: f32,
        y1: f32,
        z0: f32,
        z1: f32,
        tex: &str,
    ) {
        let planes = ramp_planes(x_low, x_high, y0, y1, z0, z1, tex);
        self.brush(&planes);
    }

    /// The same ramp rising along y (`y_low` to `y_high`), spanning `x0..x1`: the x ramp
    /// mirrored in the diagonal, with every plane's winding turned back.
    #[allow(clippy::too_many_arguments)]
    pub fn ramp_y(
        &mut self,
        y_low: f32,
        y_high: f32,
        x0: f32,
        x1: f32,
        z0: f32,
        z1: f32,
        tex: &str,
    ) {
        let swap = |p: [f32; 3]| [p[1], p[0], p[2]];
        let planes: Vec<Plane<'_>> = ramp_planes(y_low, y_high, x0, x1, z0, z1, tex)
            .into_iter()
            .map(|(a, b, c, t)| (swap(c), swap(b), swap(a), t))
            .collect();
        self.brush(&planes);
    }

    /// The brushes `brushes` writes, as a `func_detail_wall`: solid and seen like the
    /// world's own, and no cut in the visibility nor in the floor and the walls they touch
    /// (a `func_detail` cuts those into many more faces). For what stands in front of a
    /// wall and hides nothing: a door, a kerb, a signpost.
    pub fn detail(&mut self, brushes: impl FnOnce(&mut Map)) {
        self.brush_entity(&[("classname", "func_detail_wall".into())], brushes);
    }

    /// The brushes `brushes` writes, as cloth: seen and shadowing, and nothing to walk
    /// into or shoot at (a `func_detail_illusionary`): a banner, an awning.
    pub fn cloth(&mut self, brushes: impl FnOnce(&mut Map)) {
        self.brush_entity(
            &[
                ("classname", "func_detail_illusionary".into()),
                ("_shadow", "1".into()),
            ],
            brushes,
        );
    }

    /// An upright prism of `sides` sides over `z0..z1` about `centre`, its corners `r` from
    /// it (rounded to a sixteenth, as [`Map::obb`]'s are) and a flat side towards +X.
    pub fn disc(
        &mut self,
        centre: [f32; 2],
        r: f32,
        sides: u32,
        z: [f32; 2],
        side: &str,
        top: &str,
    ) {
        let snap = |v: f32| (v * 16.0).round() / 16.0;
        let corner = |i: u32, z: f32| {
            let (sin, cos) = sin_cos_deg((i as f32 - 0.5) * 360.0 / sides as f32);
            [snap(centre[0] + r * cos), snap(centre[1] + r * sin), z]
        };
        let mut faces: Vec<Plane<'_>> = (0..sides)
            .map(|i| (corner(i, z[0]), corner(i + 1, z[0]), corner(i, z[1]), side))
            .collect();
        for (h, tex) in [(z[1], top), (z[0], side)] {
            faces.push((
                [centre[0], centre[1], h],
                [centre[0] + 16.0, centre[1], h],
                [centre[0], centre[1] + 16.0, h],
                tex,
            ));
        }
        self.convex(&faces, [centre[0], centre[1], (z[0] + z[1]) * 0.5]);
    }

    /// A four-sided pointed roof over `mins..maxs`, its eaves at `z0` and its point at `z1`.
    pub fn pyramid(
        &mut self,
        mins: [f32; 2],
        maxs: [f32; 2],
        z0: f32,
        z1: f32,
        slope: &str,
        under: &str,
    ) {
        let ([x0, y0], [x1, y1]) = (mins, maxs);
        let tip = [(x0 + x1) * 0.5, (y0 + y1) * 0.5, z1];
        let faces = [
            ([x0, y0, z0], [x1, y0, z0], [x1, y1, z0], under),
            ([x0, y0, z0], [x1, y0, z0], tip, slope),
            ([x1, y0, z0], [x1, y1, z0], tip, slope),
            ([x1, y1, z0], [x0, y1, z0], tip, slope),
            ([x0, y1, z0], [x0, y0, z0], tip, slope),
        ];
        self.convex(&faces, [tip[0], tip[1], z0 + (z1 - z0) * 0.25]);
    }

    fn brush(&mut self, planes: &[Plane<'_>]) {
        let mut text = String::from("{\n");
        for (a, b, c, t) in planes {
            let _ = writeln!(
                text,
                "( {} {} {} ) ( {} {} {} ) ( {} {} {} ) {t} 0 0 0 1 1",
                a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]
            );
        }
        text.push_str("}\n");
        self.sink().push_str(&text);
    }

    /// A thin slab whose top shows one copy of `top` across its whole `size` (a square of
    /// 64-texel texture stretched and offset to fit): the marking of a stall tile.
    pub fn tile(&mut self, min: [f32; 2], size: f32, z0: f32, z1: f32, side: &str, top: &str) {
        let [x0, y0] = min;
        let (x1, y1) = (x0 + size, y0 + size);
        let scale = size / 64.0;
        // Standard projection on a floor: s = x / scale + xoff, t = -y / scale + yoff.
        let xoff = (-x0 / scale).rem_euclid(64.0);
        let yoff = (y1 / scale).rem_euclid(64.0);
        let p = |a: [f32; 3], b: [f32; 3], c: [f32; 3], tex: &str, align: &str| {
            format!(
                "( {} {} {} ) ( {} {} {} ) ( {} {} {} ) {tex} {align}\n",
                a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]
            )
        };
        let plain = "0 0 0 1 1";
        let mut text = String::from("{\n");
        text.push_str(&p([x1, y1, z0], [x1, y0, z0], [x1, y0, z1], side, plain));
        text.push_str(&p([x0, y0, z1], [x0, y0, z0], [x0, y1, z0], side, plain));
        text.push_str(&p([x0, y1, z1], [x0, y1, z0], [x1, y1, z0], side, plain));
        text.push_str(&p([x1, y0, z0], [x0, y0, z0], [x0, y0, z1], side, plain));
        text.push_str(&p(
            [x1, y0, z1],
            [x0, y0, z1],
            [x0, y1, z1],
            top,
            &format!("{xoff} {yoff} 0 {scale} {scale}"),
        ));
        text.push_str(&p([x0, y1, z0], [x0, y0, z0], [x1, y0, z0], side, plain));
        text.push_str("}\n");
        self.sink().push_str(&text);
    }

    /// A point entity.
    pub fn entity(&mut self, props: &[(&str, String)]) {
        self.ents.push_str("{\n");
        for (k, v) in props {
            let _ = writeln!(self.ents, "\"{k}\" \"{v}\"");
        }
        self.ents.push_str("}\n");
    }

    /// A brush entity: `props`, and the brushes `brushes` writes while it is open.
    pub fn brush_entity(&mut self, props: &[(&str, String)], brushes: impl FnOnce(&mut Map)) {
        debug_assert!(self.open.is_none(), "brush entities do not nest");
        self.open = Some(String::new());
        brushes(self);
        let body = self.open.take().unwrap_or_default();
        self.ents.push_str("{\n");
        for (k, v) in props {
            let _ = writeln!(self.ents, "\"{k}\" \"{v}\"");
        }
        self.ents.push_str(&body);
        self.ents.push_str("}\n");
    }

    pub fn light(&mut self, x: f32, y: f32, z: f32, light: u32, color: [u8; 3]) {
        self.entity(&[
            ("classname", "light".into()),
            ("origin", format!("{x} {y} {z}")),
            ("light", light.to_string()),
            ("_color", format!("{} {} {}", color[0], color[1], color[2])),
        ]);
    }

    pub fn spawn(&mut self, x: f32, y: f32, z: f32, angle: i32, team: u8) {
        self.entity(&[
            ("classname", "gm_spawn".into()),
            ("origin", format!("{x} {y} {z}")),
            ("angle", angle.to_string()),
            ("team", team.to_string()),
        ]);
    }

    /// A point entity of `class` at `at` with `more` keys.
    fn point(&mut self, class: &str, at: [f32; 3], more: &[(&str, String)]) {
        let mut props = vec![
            ("classname", class.to_string()),
            ("origin", format!("{} {} {}", at[0], at[1], at[2])),
        ];
        props.extend(more.iter().cloned());
        self.entity(&props);
    }

    /// A `gm_spawn` that is a new character's first (`first "1"`): where one that has
    /// never been anywhere arrives.
    pub fn spawn_first(&mut self, at: [f32; 3], angle: i32) {
        self.point(
            "gm_spawn",
            at,
            &[
                ("angle", angle.to_string()),
                ("team", "0".into()),
                ("first", "1".into()),
            ],
        );
    }

    /// A `gm_area`: the box `mins..maxs` named `key` (the corner's label is the words'
    /// `place.<key>.name`). `practice` marks the ground where the zone lets a body try
    /// what it has not earned.
    pub fn area(&mut self, key: &str, mins: [f32; 3], maxs: [f32; 3], practice: bool) {
        let mid = [0, 1, 2].map(|i| (mins[i] + maxs[i]) * 0.5);
        let size = [0, 1, 2].map(|i| maxs[i] - mins[i]);
        let mut more = vec![
            ("key", key.to_string()),
            ("size", format!("{} {} {}", size[0], size[1], size[2])),
        ];
        if practice {
            more.push(("practice", "1".into()));
        }
        self.point("gm_area", mid, &more);
    }

    /// A `gm_goal`: where a marker stands. `key` is a journey stage's key (`arrival`,
    /// `yard`, `gate`, `hall`, `antechamber`, `warden`, `rite`), the way to another zone
    /// (`to:dungeon`), or a place of interest (`rack`, `well`, `smith`).
    pub fn goal(&mut self, key: &str, at: [f32; 3]) {
        self.point("gm_goal", at, &[("key", key.into())]);
    }

    /// A `gm_sign`: the words of key `text` shown at a signpost that faces `angle`.
    pub fn sign(&mut self, text: &str, at: [f32; 3], angle: i32) {
        self.point(
            "gm_sign",
            at,
            &[("text", text.into()), ("angle", angle.to_string())],
        );
    }

    /// A `gm_travel`: within `radius` of it the client offers the way to zone `to`.
    pub fn travel(&mut self, to: &str, at: [f32; 3], radius: f32) {
        self.point(
            "gm_travel",
            at,
            &[("to", to.into()), ("radius", radius.to_string())],
        );
    }

    /// A `gm_altar`: where the rite is performed.
    pub fn altar(&mut self, at: [f32; 3]) {
        self.point("gm_altar", at, &[]);
    }

    /// A `gm_rack`: where a practising body takes a weapon; `family` narrows it to one
    /// weapon family.
    pub fn rack(&mut self, at: [f32; 3], family: Option<&str>) {
        let more: Vec<(&str, String)> = family
            .map(|f| ("family", f.to_string()))
            .into_iter()
            .collect();
        self.point("gm_rack", at, &more);
    }

    /// A `gm_camera` the front screens look through: `name` (`title`, `creation`), the
    /// way it looks (`angle` is the yaw, `pitch` positive looks down), its lens (the game's
    /// field of view divided by `zoom`; 1 leaves the key out), and, with `drift`,
    /// the point it eases to and back from in that many seconds.
    pub fn camera(
        &mut self,
        name: &str,
        at: [f32; 3],
        angle: f32,
        pitch: f32,
        zoom: f32,
        drift: Option<([f32; 3], f32)>,
    ) {
        let mut more = vec![
            ("name", name.to_string()),
            ("angle", angle.to_string()),
            ("pitch", pitch.to_string()),
        ];
        if zoom != 1.0 {
            more.push(("zoom", zoom.to_string()));
        }
        if let Some((to, secs)) = drift {
            more.push(("to", format!("{} {} {}", to[0], to[1], to[2])));
            more.push(("secs", secs.to_string()));
        }
        self.point("gm_camera", at, &more);
    }

    /// A `gm_stage`: where the client stands a body it shows (`creation`), facing `angle`.
    pub fn stage(&mut self, name: &str, at: [f32; 3], angle: i32) {
        self.point(
            "gm_stage",
            at,
            &[("name", name.into()), ("angle", angle.to_string())],
        );
    }

    /// A fire: the `light` that bakes its glow and the `gm_flame` the client draws. No
    /// light without the thing that makes it: stand a torch or a brazier ([`Map::prop`])
    /// where this burns.
    pub fn fire(&mut self, fire: &Fire) {
        let [x, y, z] = fire.at;
        self.light(x, y, z, fire.light, fire.color);
        self.point("gm_flame", fire.at, &[("size", fire.size.to_string())]);
    }

    /// A `gm_prop` and the brushes that make it solid and shadow the ground
    /// (docs/BUILDING.md, "Props"): each collider is a box in the model's own space (x
    /// forward, z up from its foot), scaled, turned by the prop's yaw and stood at it.
    pub fn prop(&mut self, prop: &Prop<'_>, colliders: &[Collider]) {
        let mut more = vec![
            ("model", prop.model.to_string()),
            ("angle", prop.yaw.to_string()),
        ];
        if prop.scale != 1.0 {
            more.push(("scale", prop.scale.to_string()));
        }
        if prop.detail {
            more.push(("tier", "detail".into()));
        }
        if let Some(when) = prop.when {
            more.push(("when", when.to_string()));
        }
        self.point("gm_prop", prop.at, &more);
        for solid in [
            Solid::Shadowed,
            Solid::Plain,
            Solid::Clip,
            Solid::ShadowOnly,
        ] {
            let boxes: Vec<&Collider> = colliders.iter().filter(|c| c.solid == solid).collect();
            if boxes.is_empty() {
                continue;
            }
            let place = |m: &mut Map| {
                for c in &boxes {
                    m.collider(prop, c, solid.texture());
                }
            };
            match solid.class() {
                // A clip is the world's own: it blocks bodies and nothing else.
                None => {
                    let open = self.open.take();
                    place(self);
                    self.open = open;
                }
                Some(class) => {
                    let mut props = vec![("classname", class.to_string())];
                    if solid == Solid::ShadowOnly {
                        props.push(("_shadow", "1".into()));
                    }
                    self.brush_entity(&props, place);
                }
            }
        }
    }

    /// One box of a prop, in the model's own space, scaled, turned and stood as the prop
    /// is, faced with `texture`: a collider, or a plain core a client without scenery sees.
    pub fn collider(&mut self, prop: &Prop<'_>, c: &Collider, texture: &str) {
        let k = prop.scale;
        let (sin, cos) = sin_cos_deg(prop.yaw);
        let mid = [
            (c.mins[0] + c.maxs[0]) * 0.5 * k,
            (c.mins[1] + c.maxs[1]) * 0.5 * k,
        ];
        let half = [
            (c.maxs[0] - c.mins[0]) * 0.5 * k,
            (c.maxs[1] - c.mins[1]) * 0.5 * k,
        ];
        let centre = [
            prop.at[0] + mid[0] * cos - mid[1] * sin,
            prop.at[1] + mid[0] * sin + mid[1] * cos,
            prop.at[2] + c.mins[2] * k,
        ];
        let height = (c.maxs[2] - c.mins[2]) * k;
        self.obb(centre, half, height, prop.yaw, texture, texture, texture);
    }
}

/// The tallest step a flight is cut into: a body steps up 18 units without a jump
/// (`gm-core`'s mover, `gm-nav`'s `STEP`).
pub const STAIR_RISE: f32 = 16.0;

/// The least a flight runs along for each unit it rises. The nav grid walks from the
/// middle of one 32 unit cell to the next and steps up 18 at most, so a steeper flight is
/// one a player climbs and no companion or creature follows (`gm-tools map check` finds
/// what stands at its top unreachable).
pub const STAIR_RUN: f32 = 2.0;

/// The steps of a flight from `low` to `high` rising `z0..z1`: each as the two ends of its
/// tread and the height of its top, the first step one rise above `z0`.
fn steps(low: f32, high: f32, z0: f32, z1: f32) -> Vec<(f32, f32, f32)> {
    assert!(
        (high - low).abs() >= (z1 - z0) * STAIR_RUN,
        "a flight of {} up needs {} along, not {}: the nav grid walks cells of 32 and steps up 18",
        z1 - z0,
        (z1 - z0) * STAIR_RUN,
        (high - low).abs()
    );
    let n = ((z1 - z0) / STAIR_RISE).ceil().max(1.0) as usize;
    (0..n)
        .map(|i| {
            let a = low + (high - low) * i as f32 / n as f32;
            (a, high, z0 + (z1 - z0) * (i + 1) as f32 / n as f32)
        })
        .collect()
}

/// The sine and cosine of an angle in degrees, exact at the multiples of 90.
fn sin_cos_deg(deg: f32) -> (f32, f32) {
    let d = deg.rem_euclid(360.0);
    if d == 0.0 {
        (0.0, 1.0)
    } else if d == 90.0 {
        (1.0, 0.0)
    } else if d == 180.0 {
        (0.0, -1.0)
    } else if d == 270.0 {
        (-1.0, 0.0)
    } else {
        d.to_radians().sin_cos()
    }
}

/// The sun of a map, for `light`: how bright, where it shines (`mangle`: yaw, pitch, roll;
/// the pitch is negative for a sun above), its colour, the blue dome that fills its shadows
/// (`_sunlight2`), and how soft a shadow's edge is (`penumbra` in degrees, 0 for hard).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sun {
    pub light: u32,
    pub mangle: [f32; 3],
    pub color: [u8; 3],
    pub dome: u32,
    pub dome_color: [u8; 3],
    pub penumbra: u32,
}

/// What `light` bakes into a map beyond its `light` entities: the least light anywhere,
/// the sun, and how far light bounces and corners darken.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bake {
    pub minlight: u32,
    pub minlight_color: [u8; 3],
    pub sun: Option<Sun>,
    /// `_bouncescale`: the strength of the one bounce every map has; 1 leaves the key out.
    pub bounce_scale: f32,
    /// `_dirtdepth`: how far a corner's darkening reaches; 0 leaves the compiler's own.
    pub dirt_depth: u32,
}

impl Bake {
    /// An indoor map: no sun.
    pub const fn indoors(minlight: u32, minlight_color: [u8; 3]) -> Bake {
        Bake {
            minlight,
            minlight_color,
            sun: None,
            bounce_scale: 1.0,
            dirt_depth: 0,
        }
    }

    fn keys(&self) -> Vec<(String, String)> {
        let rgb = |c: [u8; 3]| format!("{} {} {}", c[0], c[1], c[2]);
        let mut keys = vec![
            ("light".to_string(), self.minlight.to_string()),
            ("_minlight_color".to_string(), rgb(self.minlight_color)),
        ];
        if let Some(sun) = &self.sun {
            let [yaw, pitch, roll] = sun.mangle;
            keys.push(("_sunlight".into(), sun.light.to_string()));
            keys.push(("_sunlight_mangle".into(), format!("{yaw} {pitch} {roll}")));
            keys.push(("_sunlight_color".into(), rgb(sun.color)));
            if sun.penumbra > 0 {
                keys.push(("_sunlight_penumbra".into(), sun.penumbra.to_string()));
            }
            if sun.dome > 0 {
                keys.push(("_sunlight2".into(), sun.dome.to_string()));
                keys.push(("_sunlight2_color".into(), rgb(sun.dome_color)));
            }
        }
        keys.push(("_dirt".into(), "1".into()));
        if self.dirt_depth > 0 {
            keys.push(("_dirtdepth".into(), self.dirt_depth.to_string()));
        }
        keys.push(("_bounce".into(), "1".into()));
        if self.bounce_scale != 1.0 {
            keys.push(("_bouncescale".into(), self.bounce_scale.to_string()));
        }
        keys
    }
}

/// What the client draws around a map (`gm_bsp::Atmosphere` reads it back): the sky's
/// colours where the map has one, the sun's colour, and the fog. Colours are sRGB bytes;
/// the fog's density is per world unit (`1 - exp(-density * distance)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    /// The sky straight up and at the horizon.
    pub sky: Option<([u8; 3], [u8; 3])>,
    pub sun_color: Option<[u8; 3]>,
    pub fog: Option<(f32, [u8; 3])>,
}

impl Air {
    fn keys(&self) -> Vec<(String, String)> {
        let rgb = |c: [u8; 3]| format!("{} {} {}", c[0], c[1], c[2]);
        let mut keys = Vec::new();
        if let Some((zenith, horizon)) = self.sky {
            keys.push(("gm_sky_zenith".to_string(), rgb(zenith)));
            keys.push(("gm_sky_horizon".to_string(), rgb(horizon)));
        }
        if let Some(c) = self.sun_color {
            keys.push(("gm_sun_color".to_string(), rgb(c)));
        }
        if let Some((density, color)) = self.fog {
            keys.push(("gm_fog_density".to_string(), density.to_string()));
            keys.push(("gm_fog_color".to_string(), rgb(color)));
        }
        keys
    }
}

/// A fire ([`Map::fire`]): where it burns, the brightness and colour of its baked light,
/// and the size of the flame the client draws (1 is a torch's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fire {
    pub at: [f32; 3],
    pub light: u32,
    pub color: [u8; 3],
    pub size: f32,
}

/// A static model stood in a map ([`Map::prop`]): `model` is a key of
/// `assets/scenery/scenery.toml`, `at` its foot on the ground, `yaw` in degrees. `detail`
/// lets a lighter client leave it out; `when` (`open:<zone>`, `locked:<zone>`) draws it
/// only while the character may, or may not, travel to that zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop<'a> {
    pub model: &'a str,
    pub at: [f32; 3],
    pub yaw: f32,
    pub scale: f32,
    pub detail: bool,
    pub when: Option<&'a str>,
}

impl<'a> Prop<'a> {
    pub const fn new(model: &'a str, at: [f32; 3], yaw: f32) -> Prop<'a> {
        Prop {
            model,
            at,
            yaw,
            scale: 1.0,
            detail: false,
            when: None,
        }
    }
}

/// What a collider is to the world (measured with the pinned compiler, docs/BUILDING.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Solid {
    /// Stops bodies, crouched bodies and projectiles, and shadows the ground: a
    /// `func_detail_wall` textured `trigger`.
    Shadowed,
    /// As solid, without a shadow: a `func_detail_wall` textured `skip`.
    Plain,
    /// Stops bodies and lets projectiles through: a world brush textured `clip`.
    Clip,
    /// A shadow and nothing to walk into: a `func_detail_illusionary` with `_shadow`,
    /// textured `trigger`.
    ShadowOnly,
}

impl Solid {
    fn class(self) -> Option<&'static str> {
        match self {
            Solid::Shadowed | Solid::Plain => Some("func_detail_wall"),
            Solid::Clip => None,
            Solid::ShadowOnly => Some("func_detail_illusionary"),
        }
    }

    fn texture(self) -> &'static str {
        match self {
            Solid::Shadowed | Solid::ShadowOnly => "trigger",
            Solid::Plain => "skip",
            Solid::Clip => "clip",
        }
    }
}

/// One box of a prop's collision, in the model's own space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Collider {
    pub solid: Solid,
    pub mins: [f32; 3],
    pub maxs: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare() -> Map {
        let mut m = Map::new();
        m.comment(&["a test map"]);
        m.worldspawn(
            "test",
            &Bake::indoors(10, [200, 200, 200]),
            &Air {
                sky: None,
                sun_color: None,
                fog: Some((0.001, [5, 5, 8])),
            },
        );
        m
    }

    #[test]
    fn the_worldspawn_holds_the_world_brushes_and_entities_follow_it_in_any_order() {
        let mut m = bare();
        m.goal("yard", [0.0, 0.0, 24.0]);
        m.boxb([0.0; 3], [64.0; 3], "cobble", "cobble", "cobble");
        m.brush_entity(&[("classname", "func_detail_wall".into())], |m| {
            m.boxb([0.0; 3], [8.0; 3], "skip", "skip", "skip");
        });
        m.boxb(
            [64.0, 0.0, 0.0],
            [128.0, 64.0, 64.0],
            "cobble",
            "cobble",
            "cobble",
        );
        let text = m.finish();
        assert!(text.starts_with("// a test map\n{\n\"classname\" \"worldspawn\"\n"));
        assert_eq!(text.matches("{\n").count(), text.matches("}\n").count());
        // Both world brushes are inside the worldspawn, before the first entity.
        let goal = text.find("\"gm_goal\"").unwrap();
        assert_eq!(text[..goal].matches("cobble").count(), 12);
        assert_eq!(text[goal..].matches("cobble").count(), 0);
        assert_eq!(text[goal..].matches("skip").count(), 6);
        assert!(text.contains("\"gm_fog_density\" \"0.001\"\n\"gm_fog_color\" \"5 5 8\""));
    }

    #[test]
    fn a_turned_box_at_a_right_angle_is_the_plain_box() {
        let mut a = bare();
        a.obb(
            [10.0, 20.0, 0.0],
            [24.0, 8.0],
            64.0,
            90.0,
            "skip",
            "skip",
            "skip",
        );
        let mut b = bare();
        b.boxb([2.0, -4.0, 0.0], [18.0, 44.0, 64.0], "skip", "skip", "skip");
        assert_eq!(a.finish(), b.finish());
    }

    /// The outward normal of a written plane, as qbsp reads it: (c - a) x (b - a).
    fn normals(text: &str) -> Vec<[f32; 3]> {
        text.lines()
            .filter(|l| l.starts_with('('))
            .map(|l| {
                let v: Vec<f32> = l
                    .split(|c: char| c == '(' || c == ')' || c.is_whitespace())
                    .filter_map(|t| t.parse().ok())
                    .take(9)
                    .collect();
                let (u, w) = (
                    [v[6] - v[0], v[7] - v[1], v[8] - v[2]],
                    [v[3] - v[0], v[4] - v[1], v[5] - v[2]],
                );
                [
                    u[1] * w[2] - u[2] * w[1],
                    u[2] * w[0] - u[0] * w[2],
                    u[0] * w[1] - u[1] * w[0],
                ]
            })
            .collect()
    }

    #[test]
    fn a_turned_box_and_a_roof_face_outwards() {
        let mut m = Map::new();
        m.obb([0.0, 0.0, 0.0], [32.0, 16.0], 48.0, 30.0, "a", "a", "a");
        let n = normals(&m.finish());
        assert_eq!(n.len(), 6);
        // The first face is the box's own +x, turned 30 degrees; the last two look up and down.
        assert!(n[0][0] > 0.0 && n[0][1] > 0.0 && n[0][2].abs() < 1.0);
        assert!(n[1][0] < 0.0 && n[1][1] < 0.0);
        assert!(n[4][2] > 0.0 && n[5][2] < 0.0);

        for ridge_along_x in [true, false] {
            let mut m = Map::new();
            if ridge_along_x {
                m.gable_x(0.0, 128.0, 0.0, 64.0, 100.0, 148.0, "roof", "wall");
            } else {
                m.gable_y(0.0, 64.0, 0.0, 128.0, 100.0, 148.0, "roof", "wall");
            }
            let n = normals(&m.finish());
            assert_eq!(n.len(), 5);
            assert!(n[0][2] < 0.0, "the underside looks down");
            // The two slopes look up and away from each other.
            assert!(n[3][2] > 0.0 && n[4][2] > 0.0);
            let across = if ridge_along_x { 1 } else { 0 };
            assert!(n[3][across] * n[4][across] < 0.0);
        }
    }

    #[test]
    fn stairs_never_ask_for_a_jump() {
        let mut m = Map::new();
        m.stairs_x(0.0, 192.0, 0.0, 64.0, 0.0, 96.0, "wall", "floor");
        let text = m.finish();
        assert_eq!(
            text.matches("{\n").count(),
            7,
            "six steps and the worldspawn"
        );
        let mut tops: Vec<f32> = steps(0.0, 192.0, 0.0, 96.0).iter().map(|s| s.2).collect();
        tops.insert(0, 0.0);
        assert!(tops.windows(2).all(|w| w[1] - w[0] <= STAIR_RISE));
        // Rising towards -x: the low end is the greater x, every box still has volume.
        for (a, b, _) in steps(128.0, 0.0, 0.0, 40.0) {
            assert!(a > b);
        }
    }

    #[test]
    #[should_panic(expected = "needs 192 along")]
    fn a_flight_too_steep_for_the_nav_grid_is_refused() {
        Map::new().stairs_y(0.0, 128.0, 0.0, 64.0, 0.0, 96.0, "wall", "floor");
    }

    #[test]
    fn a_prop_stands_with_its_colliders_turned_and_sorted_by_what_they_stop() {
        let mut m = bare();
        let barrel = Prop::new("barrel", [100.0, 200.0, 0.0], 90.0);
        m.prop(
            &barrel,
            &[
                Collider {
                    solid: Solid::Shadowed,
                    mins: [-8.0, -12.0, 0.0],
                    maxs: [24.0, 12.0, 30.0],
                },
                Collider {
                    solid: Solid::Clip,
                    mins: [-16.0, -16.0, 0.0],
                    maxs: [16.0, 16.0, 40.0],
                },
            ],
        );
        let gate = Prop {
            when: Some("locked:arena"),
            detail: true,
            scale: 2.0,
            ..Prop::new("portcullis", [0.0; 3], 0.0)
        };
        m.prop(&gate, &[]);
        let text = m.finish();
        // The clip is a world brush; the solid box is a func_detail_wall textured trigger.
        let first = text.find("\"gm_prop\"").unwrap();
        assert_eq!(text[..first].matches(" clip ").count(), 6);
        assert!(text.contains("\"classname\" \"func_detail_wall\"\n{\n"));
        assert_eq!(text.matches(" trigger ").count(), 6);
        // Turned 90 degrees: model x (-8..24) runs along world y, model y along world -x.
        assert!(text.contains("( 112 224 0 ) ( 112 192 0 ) ( 112 192 30 ) trigger"));
        assert!(text.contains(
            "\"model\" \"portcullis\"\n\"angle\" \"0\"\n\"scale\" \"2\"\n\"tier\" \"detail\"\n\"when\" \"locked:arena\""
        ));
    }

    #[test]
    fn the_vocabulary_writes_the_keys_the_readers_read() {
        let mut m = bare();
        m.spawn_first([0.0, -1632.0, 40.0], 90);
        m.area(
            "yard",
            [-704.0, -1728.0, 0.0],
            [704.0, -1184.0, 256.0],
            true,
        );
        m.area(
            "square",
            [-512.0, -448.0, 0.0],
            [512.0, 448.0, 256.0],
            false,
        );
        m.goal("to:dungeon", [0.0, 1152.0, 24.0]);
        m.sign("sign.dungeon", [64.0, -64.0, 0.0], 90);
        m.travel("dungeon", [0.0, 1184.0, 24.0], 96.0);
        m.altar([1152.0, -1200.0, -336.0]);
        m.rack([288.0, -1328.0, 0.0], Some("bow"));
        m.camera(
            "title",
            [40.0, -1100.0, 60.0],
            92.0,
            -4.0,
            1.5,
            Some(([0.0, -420.0, 70.0], 40.0)),
        );
        m.stage("creation", [-200.0, -140.0, 0.0], 330);
        m.fire(&Fire {
            at: [0.0, 0.0, 96.0],
            light: 200,
            color: [255, 170, 90],
            size: 1.0,
        });
        let text = m.finish();
        for expected in [
            "\"classname\" \"gm_spawn\"\n\"origin\" \"0 -1632 40\"\n\"angle\" \"90\"\n\"team\" \"0\"\n\"first\" \"1\"",
            "\"classname\" \"gm_area\"\n\"origin\" \"0 -1456 128\"\n\"key\" \"yard\"\n\"size\" \"1408 544 256\"\n\"practice\" \"1\"",
            "\"key\" \"square\"\n\"size\" \"1024 896 256\"\n}",
            "\"classname\" \"gm_goal\"\n\"origin\" \"0 1152 24\"\n\"key\" \"to:dungeon\"",
            "\"classname\" \"gm_sign\"\n\"origin\" \"64 -64 0\"\n\"text\" \"sign.dungeon\"\n\"angle\" \"90\"",
            "\"classname\" \"gm_travel\"\n\"origin\" \"0 1184 24\"\n\"to\" \"dungeon\"\n\"radius\" \"96\"",
            "\"classname\" \"gm_altar\"\n\"origin\" \"1152 -1200 -336\"\n}",
            "\"classname\" \"gm_rack\"\n\"origin\" \"288 -1328 0\"\n\"family\" \"bow\"",
            "\"name\" \"title\"\n\"angle\" \"92\"\n\"pitch\" \"-4\"\n\"zoom\" \"1.5\"\n\"to\" \"0 -420 70\"\n\"secs\" \"40\"",
            "\"classname\" \"gm_stage\"\n\"origin\" \"-200 -140 0\"\n\"name\" \"creation\"\n\"angle\" \"330\"",
            "\"classname\" \"light\"\n\"origin\" \"0 0 96\"\n\"light\" \"200\"\n\"_color\" \"255 170 90\"",
            "\"classname\" \"gm_flame\"\n\"origin\" \"0 0 96\"\n\"size\" \"1\"",
        ] {
            assert!(text.contains(expected), "missing: {expected}\n{text}");
        }
    }

    #[test]
    fn the_bake_writes_the_sun_and_leaves_the_defaults_out() {
        let sun = Sun {
            light: 230,
            mangle: [38.0, -52.0, 0.0],
            color: [255, 242, 214],
            dome: 70,
            dome_color: [170, 195, 255],
            penumbra: 0,
        };
        let town = Bake {
            sun: Some(sun),
            ..Bake::indoors(18, [170, 185, 220])
        };
        let keys: Vec<String> = town
            .keys()
            .into_iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect();
        assert_eq!(
            keys,
            [
                "light=18",
                "_minlight_color=170 185 220",
                "_sunlight=230",
                "_sunlight_mangle=38 -52 0",
                "_sunlight_color=255 242 214",
                "_sunlight2=70",
                "_sunlight2_color=170 195 255",
                "_dirt=1",
                "_bounce=1"
            ]
        );
        let soft = Bake {
            sun: Some(Sun { penumbra: 3, ..sun }),
            bounce_scale: 1.5,
            dirt_depth: 96,
            ..town
        };
        let keys = soft.keys();
        for k in ["_sunlight_penumbra", "_dirtdepth", "_bouncescale"] {
            assert!(keys.iter().any(|(key, _)| key == k), "{k}");
        }
    }
}
