//! What stands on the six zones (W8 4 to 9, 12; its corrected table `boxes.csv`): the
//! landmarks as plain volumes at true scale (the Standing Stones, the Dead Oak, the Ferry
//! House and its mast, the Salt Works and its chimney, the Lighthouse, the Beacon), the road
//! bridges, the harbour's buildings and its quay wall, the crags of the gorge and the four
//! ways out closed by what they are (the East Tunnel's rockfall, the Broken Bridge, the Sea
//! Bridge, the Old Causeway), read box for box as the valley's table is: a house's walls and
//! its gable one solid of two paints. Each row belongs to the zone that holds its middle (a
//! row outside every zone, to the nearest); a build stands the rows of the zones it opens.
//! The places (`entities.map.txt`: posts, signs, areas, goals, spawns, the Beacon's flame and
//! light) likewise.

use anyhow::{Result, anyhow};
use gm_bsp::Entity;

use super::super::geom::{P, in_poly};
use super::super::inputs::Inputs;
use super::super::things::table_in;
use super::super::valley::things::{Footprint, Made, solids_of};
use super::Six;

/// The longest box the land stands as one solid (units): a longer row is cut.
const MAX_LEN_U: f64 = 4096.0;

/// What a row of the table is, for the counts.
fn kind_of(thing: &str, _part: &str) -> &'static str {
    match thing {
        "Standing Stones" => "standing stone",
        "Dead Oak" => "dead oak",
        "Ferry House" => "ferry house",
        "Salt Works" => "salt works",
        "Lighthouse" => "lighthouse",
        "Beacon" => "beacon",
        "Harbour" => "harbour",
        "East Tunnel" => "tunnel",
        "Broken Bridge" | "Sea Bridge" | "Old Causeway" => "way out",
        "crags" => "crag",
        t if t.starts_with("bridge") => "bridge",
        _ => "six zones",
    }
}

/// The six zones' table closes no zone by the barrier's rule: their edges are falls into deep
/// water and the mountains' slope (W8 11), their ways out are closed by what they are (12).
fn closing(_thing: &str, _part: &str) -> bool {
    false
}

/// The six zone a point (metres) belongs to: the one that holds it, else the nearest.
pub fn zone_of(inp: &Inputs, p: P) -> Result<&'static str> {
    let mut best = ("", f64::INFINITY);
    for (id, _) in super::ZONES {
        let z = inp.zone(id)?;
        if in_poly(z, p[0], p[1]) {
            return Ok(id);
        }
        let n = z.len();
        for k in 0..n {
            let (a, b) = (z[k], z[(k + 1) % n]);
            let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = vx * vx + vy * vy;
            let t = if l2 == 0.0 {
                0.0
            } else {
                (((p[0] - a[0]) * vx + (p[1] - a[1]) * vy) / l2).clamp(0.0, 1.0)
            };
            let d = (p[0] - a[0] - t * vx).hypot(p[1] - a[1] - t * vy);
            if d < best.1 {
                best = (id, d);
            }
        }
    }
    Ok(best.0)
}

/// The table's solids of the zones the build opens, in the table's order.
pub fn solids(inp: &Inputs, six: &Six) -> Result<Vec<(Made, Footprint)>> {
    let rows = table_in(&six.dir, "boxes.csv")?;
    let mut keep = Vec::new();
    for r in rows {
        let p = [r.num("cx")? / 32.0, r.num("cy")? / 32.0];
        if !six.opens(zone_of(inp, p)?) {
            continue;
        }
        // A box longer than a solid holds (its corners within 8,192 units of its origin: the
        // Broken Bridge's and the Sea Bridge's parapets, 428 and 738 m) is cut into equal
        // lengths of at most 4,096 units along its yaw, end to end.
        let len = r.num("len")?;
        let n = (len / MAX_LEN_U).ceil().max(1.0);
        if n <= 1.0 || r.get("solid")? != "box" {
            keep.push(r);
            continue;
        }
        let (c, yaw) = ([r.num("cx")?, r.num("cy")?], r.num("yaw")?.to_radians());
        let piece = len / n;
        for k in 0..n as usize {
            let off = -len / 2.0 + piece * (k as f64 + 0.5);
            keep.push(
                r.with("cx", format!("{}", (c[0] + off * yaw.cos()).round()))
                    .with("cy", format!("{}", (c[1] + off * yaw.sin()).round()))
                    .with("len", format!("{}", piece.round())),
            );
        }
    }
    solids_of(&keep, &kind_of, &closing, &|_, _, z0, z1| Ok((z0, z1)))
}

/// The table's places in the zones the build opens, and those left out (in another zone, or
/// in the City: the gates' areas come with their pieces).
pub fn places(inp: &Inputs, six: &Six, gates: bool) -> Result<(Vec<Entity>, Vec<String>)> {
    let path = six.dir.join("entities.map.txt");
    let text =
        std::fs::read_to_string(&path).map_err(|e| anyhow!("reading {}: {e}", path.display()))?;
    let all =
        gm_bsp::entity::parse_entities(&text).map_err(|e| anyhow!("{}: {e}", path.display()))?;
    let (mut kept, mut left) = (Vec::new(), Vec::new());
    for e in all {
        let inside = e.origin().map(|o| {
            let p = [f64::from(o.x) / 32.0, f64::from(o.y) / 32.0];
            super::ZONES
                .iter()
                .find(|(id, _)| inp.zone(id).is_ok_and(|z| in_poly(z, p[0], p[1])))
                .map(|(id, _)| *id)
        });
        // The gates' areas and goals come with the gates' pieces (W8 13).
        let gate = e.get("key").is_some_and(|k| k.ends_with("_gate"));
        match inside {
            _ if gate && gates => kept.push(e),
            Some(Some(z)) if six.opens(z) && !gate => kept.push(e),
            _ => left.push(format!(
                "{} {}",
                e.classname(),
                e.get("key").or_else(|| e.get("text")).unwrap_or("")
            )),
        }
    }
    Ok((kept, left))
}

/// A goal of the table inside a solid of it (the Salt Works' at the house's middle) moves out
/// of the box square to its nearer long side, 2 m beyond it, where a body reaches it; what
/// moved, said.
pub fn clear_goals(places: &mut [Entity], made: &[(Made, Footprint)]) -> Vec<String> {
    let mut said = Vec::new();
    for e in places.iter_mut() {
        if e.classname() != "gm_goal" {
            continue;
        }
        let Some(o) = e.origin() else { continue };
        let p = [f64::from(o.x) / 32.0, f64::from(o.y) / 32.0];
        for (_, fp) in made {
            let d = [p[0] - fp.c[0], p[1] - fp.c[1]];
            let (u, v) = (
                d[0] * fp.cos + d[1] * fp.sin,
                -d[0] * fp.sin + d[1] * fp.cos,
            );
            if u.abs() >= fp.hl || v.abs() >= fp.hw {
                continue;
            }
            let (nu, nv) = if fp.hl - u.abs() < fp.hw - v.abs() {
                ((fp.hl + 2.0).copysign(if u == 0.0 { 1.0 } else { u }), v)
            } else {
                (u, (fp.hw + 2.0).copysign(if v == 0.0 { -1.0 } else { v }))
            };
            let q = [
                fp.c[0] + nu * fp.cos - nv * fp.sin,
                fp.c[1] + nu * fp.sin + nv * fp.cos,
            ];
            let text = format!(
                "{} {} {}",
                (q[0] * 32.0).round(),
                (q[1] * 32.0).round(),
                o.z
            );
            for kv in &mut e.props {
                if kv.0 == "origin" {
                    kv.1 = text.clone();
                }
            }
            said.push(format!(
                "{} moved out of a solid to ({:.0}, {:.0} m)",
                e.get("key").unwrap_or("a goal"),
                q[0],
                q[1]
            ));
            break;
        }
    }
    said
}
