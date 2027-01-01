//! Who is sent whom under an open sky (docs/WORLD.md 6). On a map the PVS says; on land
//! nothing hides anything from anything (the PVS of a town holds 99.6% of its open volume),
//! so a client is sent its own body, its companions and whatever is within `TOUCH_DIST`, as
//! on a map; projectiles and areas within the far radius; and of the other bodies within it,
//! at most `k`: its party, its target and whoever it fought first, then the nearest. The
//! distance bands and the datagram's cap stay as they are (`session.rs`).
//!
//! What answers seeing through a hill or a city's wall (a table the land's build makes) is
//! not here: within the far radius a wall hides nobody yet.

use glam::Vec3;
use gm_core::vocab::EntityId;

use crate::session::{FULL_RATE_DIST, HALF_RATE_DIST, TOUCH_DIST, TableEntry};

/// The open sky's numbers (WORLD.md 6), which a zone may be given other values of
/// (`gm-server --sky-k N --sky-far UNITS`) to measure what each costs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OpenSky {
    /// At most this many other bodies a client is sent, besides its own, its companions and
    /// those within `TOUCH_DIST`.
    pub k: usize,
    /// Nothing farther than this from the eye is sent, in units (192 m; the client's far
    /// plane is 8,192).
    pub far: f32,
    /// Of the bodies sent within the full-rate band (`FULL_RATE_DIST`), only the nearest this
    /// many are listed every tick, the others at the half band's interval: the densest
    /// place's bytes (WORLD.md 6, 11). 0: by distance alone, as on a map. A measurement's
    /// switch (`gm-server --sky-full N`): a client reads a record carried forward by the
    /// distance bands (gm-net's client), and would take a body listed by rank for one that
    /// stands still.
    pub full: usize,
}

impl Default for OpenSky {
    fn default() -> OpenSky {
        OpenSky {
            k: 96,
            far: 6144.0,
            full: 0,
        }
    }
}

/// How near a sent body must be to be listed every tick when only the nearest `full` of the
/// full-rate band are (`OpenSky::full`): the `full`th nearest of `dists` within
/// `FULL_RATE_DIST`, or the band's own edge when it holds no more than `full` (and when `full`
/// is 0: by distance alone).
pub fn full_within(dists: impl Iterator<Item = f32>, full: usize) -> f32 {
    if full == 0 {
        return FULL_RATE_DIST;
    }
    let mut near: Vec<f32> = dists.filter(|d| *d <= FULL_RATE_DIST).collect();
    if near.len() <= full {
        return FULL_RATE_DIST;
    }
    *near.select_nth_unstable_by(full - 1, f32::total_cmp).1
}

/// The distance a body's band is reckoned at: its own, but past `full_within` the full-rate
/// band's bodies are the half band's.
pub fn band_distance(dist: f32, full_within: f32) -> f32 {
    if dist > full_within && dist <= FULL_RATE_DIST {
        HALF_RATE_DIST
    } else {
        dist
    }
}

/// The client, as the rule sees it.
#[derive(Clone, Copy, Debug)]
pub struct Viewer<'a> {
    pub id: EntityId,
    pub eye: Vec3,
    /// Its party's number (0: none; a body's own id when it is in none).
    pub party: u32,
    /// The body it targets (0: none).
    pub target: EntityId,
    /// Whoever it struck or was struck by within the fight lock (ten seconds).
    pub fought: &'a [EntityId],
    /// The snapshot it was sent last (none: its first).
    pub last: Option<&'a gm_net::snapshot::Snapshot>,
}

/// Which of `entries` the viewer is sent, one flag an entry, in their order; and how many
/// bodies within the far radius the count cut. `out` is cleared and filled; `pick` is room
/// for the candidates, kept between calls.
pub fn chosen(
    viewer: &Viewer,
    entries: &[TableEntry],
    sky: &OpenSky,
    pick: &mut Vec<(u8, f32, EntityId, usize)>,
    out: &mut Vec<bool>,
) -> usize {
    out.clear();
    out.resize(entries.len(), false);
    pick.clear();
    for (i, e) in entries.iter().enumerate() {
        let dist = (e.origin - viewer.eye).length();
        if e.id == viewer.id {
            out[i] = true;
            continue;
        }
        if !e.is_player {
            // A bolt or an area: everything that can strike or warn within sight.
            out[i] = dist <= sky.far;
            continue;
        }
        // Always, as on a map: its own companions, and whoever can block it.
        if e.owner == viewer.id || dist <= TOUCH_DIST {
            out[i] = true;
            continue;
        }
        if dist > sky.far || !crate::session::shown(e, dist, viewer.last) {
            continue;
        }
        let first = (viewer.party != 0 && e.party == viewer.party)
            || e.id == viewer.target
            || viewer.fought.contains(&e.id);
        pick.push((u8::from(!first), dist, e.id, i));
    }
    // The first k by (first or not, distance, id): a total order, so the same crowd is
    // always the same choice.
    let order = |a: &(u8, f32, EntityId, usize), b: &(u8, f32, EntityId, usize)| {
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2))
    };
    let cut = pick.len().saturating_sub(sky.k);
    if pick.len() > sky.k {
        if sky.k == 0 {
            pick.clear();
        } else {
            pick.select_nth_unstable_by(sky.k - 1, order);
            pick.truncate(sky.k);
        }
    }
    for &(_, _, _, i) in pick.iter() {
        out[i] = true;
    }
    cut
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_net::snapshot::{EntityState, SpawnInfo};

    /// A body of the table at `(x, y)`, of `party`, commanded by `owner`.
    fn body(id: EntityId, x: f32, y: f32, party: u32, owner: EntityId) -> TableEntry {
        TableEntry {
            id,
            origin: Vec3::new(x, y, 0.0),
            leaf: 0,
            leaf_top: 0,
            state: EntityState {
                id,
                spawn: SpawnInfo::Player {
                    frame: 0,
                    team: 1,
                    aspects: 0,
                },
                pos: [0; 3],
                yaw: 0,
                pitch: 0,
                vel: None,
                anim: 0,
                acting: 0,
                health: None,
                flags: 0,
                status: 0,
            },
            stealth: f32::INFINITY,
            is_player: true,
            health: 100,
            party,
            creature: false,
            owner,
        }
    }

    fn sent(viewer: &Viewer, entries: &[TableEntry], sky: &OpenSky) -> Vec<EntityId> {
        let (mut pick, mut out) = (Vec::new(), Vec::new());
        chosen(viewer, entries, sky, &mut pick, &mut out);
        entries
            .iter()
            .zip(&out)
            .filter(|(_, s)| **s)
            .map(|(e, _)| e.id)
            .collect()
    }

    /// The viewer, body 1 at the origin, in a party of its own.
    fn me<'a>(fought: &'a [EntityId], target: EntityId) -> Viewer<'a> {
        Viewer {
            id: 1,
            eye: Vec3::new(0.0, 0.0, 46.0),
            party: 1,
            target,
            fought,
            last: None,
        }
    }

    /// A crowd of `n` (ids 2 on) in a line east of the viewer, 50 units apart from 200 on:
    /// none within touch, the farthest 200 + 50 (n - 1) away.
    fn crowd(n: u32) -> Vec<TableEntry> {
        let mut v = vec![body(1, 0.0, 0.0, 1, 0)];
        v.extend((0..n).map(|k| body(2 + k, 200.0 + 50.0 * k as f32, 0.0, 2 + k, 0)));
        v
    }

    #[test]
    fn of_a_crowd_the_nearest_k_are_sent_and_the_farthest_dropped_first() {
        let sky = OpenSky::default();
        let entries = crowd(110);
        let got = sent(&me(&[], 0), &entries, &sky);
        // Itself, and the 96 nearest: ids 2 to 97; 98 to 111 (the farthest) are dropped.
        let want: Vec<EntityId> = std::iter::once(1).chain(2..98).collect();
        assert_eq!(got, want);
        // Fewer than k within the far radius: all of them, and nobody beyond it.
        let small = OpenSky {
            k: 96,
            far: 1000.0,
            ..OpenSky::default()
        };
        let got = sent(&me(&[], 0), &crowd(30), &small);
        // (From the eye, 46 units up: 200 + 50 k under 999 is k up to 15.)
        let within: Vec<EntityId> = std::iter::once(1).chain(2..18).collect();
        assert_eq!(got, within);
    }

    #[test]
    fn its_party_its_target_and_whom_it_fought_come_before_the_nearest() {
        let sky = OpenSky::default();
        let mut entries = crowd(200);
        // A party member, its target and a body it fought, all at the far edge (5,000 to
        // 6,100 units), behind 200 nearer bodies.
        entries.push(body(500, 5000.0, 0.0, 1, 0));
        entries.push(body(501, 0.0, 6100.0, 501, 0));
        entries.push(body(502, -5500.0, 0.0, 502, 0));
        let fought = [502];
        let got = sent(&me(&fought, 501), &entries, &sky);
        assert_eq!(got.len(), 1 + 96);
        for id in [500, 501, 502] {
            assert!(got.contains(&id), "{id} kept: {got:?}");
        }
        // The rest of the 96 are the 93 nearest of the crowd.
        let crowd_sent: Vec<EntityId> = got.iter().copied().filter(|&id| id < 500).collect();
        let want: Vec<EntityId> = std::iter::once(1).chain(2..95).collect();
        assert_eq!(crowd_sent, want);
        // But not beyond the far radius, whoever they are.
        entries.push(body(503, 7000.0, 0.0, 1, 0));
        let got = sent(&me(&fought, 503), &entries, &sky);
        assert!(!got.contains(&503));
    }

    #[test]
    fn its_companions_and_whoever_can_block_it_are_sent_besides_the_k() {
        let sky = OpenSky {
            k: 4,
            far: 6144.0,
            ..OpenSky::default()
        };
        let mut entries = crowd(20);
        // Two within touch (128 u from the eye, 46 units up), and a companion of its own
        // 9,000 units away.
        entries.push(body(600, 100.0, 0.0, 600, 0));
        entries.push(body(601, 0.0, -110.0, 601, 0));
        entries.push(body(602, 9000.0, 0.0, 602, 1));
        let got = sent(&me(&[], 0), &entries, &sky);
        assert_eq!(got, [1, 2, 3, 4, 5, 600, 601, 602]);
    }

    #[test]
    fn a_stealthed_body_beyond_its_radius_is_not_sent_and_bolts_are_by_distance() {
        let sky = OpenSky::default();
        let mut entries = crowd(3);
        entries[1].stealth = 150.0; // body 2, at 200: hidden
        entries[2].stealth = 300.0; // body 3, at 250: seen
        let mut bolt = body(700, 6000.0, 0.0, 0, 0);
        bolt.is_player = false;
        let mut far_bolt = body(701, 6200.0, 0.0, 0, 0);
        far_bolt.is_player = false;
        entries.extend([bolt, far_bolt]);
        let got = sent(&me(&[], 0), &entries, &sky);
        assert_eq!(got, [1, 3, 4, 700]);

        // In the cast in which it hides it is sent once more to a client that had it, so that
        // the smoke is drawn where it stood; not to one that never had it, and not after.
        let mut had = gm_net::snapshot::Snapshot::new(1);
        had.entities.push(entries[1].state);
        let knew = Viewer {
            last: Some(&had),
            ..me(&[], 0)
        };
        assert_eq!(sent(&knew, &entries, &sky), [1, 3, 4, 700], "no cast");
        entries[1].state.anim = gm_core::sim::anim::CAST;
        assert_eq!(sent(&knew, &entries, &sky), [1, 2, 3, 4, 700], "its cast");
        assert_eq!(sent(&me(&[], 0), &entries, &sky), [1, 3, 4, 700]);
    }

    #[test]
    fn the_same_crowd_is_the_same_choice_whatever_the_ties() {
        // Twelve bodies on a ring, all at one distance, k = 5: the lowest ids, every time.
        let sky = OpenSky {
            k: 5,
            far: 6144.0,
            ..OpenSky::default()
        };
        let mut entries = vec![body(1, 0.0, 0.0, 1, 0)];
        for k in 0..12u32 {
            let a = k as f32 * std::f32::consts::TAU / 12.0;
            entries.push(body(2 + k, 1000.0 * a.cos(), 1000.0 * a.sin(), 2 + k, 0));
        }
        // (Every one exactly 1,000 units from the eye's foot is not a tie of f32 lengths;
        // put them all at one place instead.)
        for e in entries.iter_mut().skip(1) {
            e.origin = Vec3::new(1000.0, 0.0, 0.0);
        }
        let got = sent(&me(&[], 0), &entries, &sky);
        assert_eq!(got, [1, 2, 3, 4, 5, 6]);
        let none = OpenSky {
            k: 0,
            far: 6144.0,
            ..OpenSky::default()
        };
        assert_eq!(sent(&me(&[], 0), &entries, &none), [1]);
    }

    #[test]
    fn the_full_band_by_rank_keeps_the_nearest_full_and_halves_the_rest() {
        // Forty bodies within the full-rate band (10 to 400 units) and two beyond it.
        let dists: Vec<f32> = (1..=40)
            .map(|i| i as f32 * 10.0)
            .chain([700.0, 2000.0])
            .collect();
        let within = full_within(dists.iter().copied(), 32);
        assert_eq!(within, 320.0, "the 32nd nearest");
        let full = dists
            .iter()
            .filter(|d| band_distance(**d, within) <= FULL_RATE_DIST)
            .count();
        assert_eq!(full, 32);
        // The ones past it are the half band's; beyond the band nothing changes.
        assert_eq!(band_distance(330.0, within), HALF_RATE_DIST);
        assert_eq!(band_distance(700.0, within), 700.0);
        assert_eq!(band_distance(2000.0, within), 2000.0);
        // No more than `full` in the band, or `full` 0: by distance alone, as on a map.
        assert_eq!(full_within(dists[..20].iter().copied(), 32), FULL_RATE_DIST);
        assert_eq!(full_within(dists.iter().copied(), 0), FULL_RATE_DIST);
        assert_eq!(band_distance(330.0, FULL_RATE_DIST), 330.0);
    }
}
