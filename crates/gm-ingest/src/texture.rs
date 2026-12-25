//! The atlas (MODELS.md 3, 5): resample the uploaded image to a power-of-two size of at most
//! 1024, build the mip chain in linear light with the cutout's coverage carried along, and
//! encode every level as BC1, and as ETC2 for the derived variant (MODELS.md 5.2). Every
//! block of every level of a cutout model keeps the picture's own share of opaque texels
//! there (MODELS.md 3): a leaf picture is a quarter leaf, and a texel opaque only where at
//! least half of it is leaf would empty a tree's cards with distance. A cloth patch keeps
//! that half rule (`build_patch`).

use gm_model::format::{bc1_level_bytes, limits, mip_count};
use image::RgbaImage;

pub struct Atlas {
    pub w: u16,
    pub h: u16,
    /// BC1 blocks, largest mip first.
    pub bc1: Vec<u8>,
    /// The same levels as ETC2 RGB8 blocks (MODELS.md 5.2), for the derived variant: `None`
    /// for a cutout, whose one-bit alpha ETC2 RGB8 cannot carry.
    pub etc2: Option<Vec<u8>>,
    /// Mean opaque texel, sRGB.
    pub average: [u8; 4],
}

/// The side an uploaded side of `src` texels is stored at: the largest power of two that is
/// neither larger than the source nor larger than the budget, and at least 64.
pub fn target_side(src: u32) -> u16 {
    target_side_capped(src, limits::MAX_TEXTURE)
}

/// The same under another ceiling (a prop's is 256, CONTENT.md 4).
pub fn target_side_capped(src: u32, cap: u16) -> u16 {
    let capped = src.clamp(limits::MIN_TEXTURE as u32, cap as u32);
    1 << capped.ilog2()
}

// The curves use `gm_model::det::pow`, not the platform's `powf` (CONTENT.md 5.3): the same
// `.gmm` bytes come out of the same upload on every machine, which the committed bundle's
// CI check relies on.
fn srgb_to_linear_table() -> [f32; 256] {
    let mut t = [0f32; 256];
    for (i, v) in t.iter_mut().enumerate() {
        let c = i as f32 / 255.0;
        *v = if c <= 0.04045 {
            c / 12.92
        } else {
            gm_model::det::pow((c + 0.055) / 1.055, 2.4)
        };
    }
    t
}

fn linear_to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * gm_model::det::pow(c, 1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5) as u8
}

/// A level in linear light: premultiplied RGB and coverage per texel.
struct Level {
    w: usize,
    h: usize,
    /// `[r·a, g·a, b·a, a]` with `a` the fraction of the texel that is opaque.
    px: Vec<[f32; 4]>,
}

/// Overlap of `[a0, a1)` with the unit cell `[i, i + 1)`.
fn overlap(a0: f32, a1: f32, i: usize) -> f32 {
    (a1.min(i as f32 + 1.0) - a0.max(i as f32)).max(0.0)
}

fn resample(img: &RgbaImage, w: usize, h: usize, factor: [f32; 4], cutout: Option<f32>) -> Level {
    let lut = srgb_to_linear_table();
    let (sw, sh) = (img.width() as usize, img.height() as usize);
    let (sx, sy) = (sw as f32 / w as f32, sh as f32 / h as f32);
    let src = img.as_raw();
    let mut px = vec![[0f32; 4]; w * h];
    for y in 0..h {
        let (y0, y1) = (y as f32 * sy, (y as f32 + 1.0) * sy);
        let rows =
            (y0.floor() as usize)..((y1.ceil() as usize).min(sh).max(y0.floor() as usize + 1));
        for x in 0..w {
            let (x0, x1) = (x as f32 * sx, (x as f32 + 1.0) * sx);
            let cols =
                (x0.floor() as usize)..((x1.ceil() as usize).min(sw).max(x0.floor() as usize + 1));
            let mut acc = [0f32; 4];
            let mut plain = [0f32; 3];
            let mut total = 0f32;
            for yy in rows.clone() {
                let wy = overlap(y0, y1, yy).max(1e-6);
                for xx in cols.clone() {
                    let wgt = wy * overlap(x0, x1, xx).max(1e-6);
                    let o = (yy.min(sh - 1) * sw + xx.min(sw - 1)) * 4;
                    let c = [
                        lut[src[o] as usize] * factor[0],
                        lut[src[o + 1] as usize] * factor[1],
                        lut[src[o + 2] as usize] * factor[2],
                    ];
                    let alpha = src[o + 3] as f32 / 255.0 * factor[3];
                    let a = match cutout {
                        None => 1.0,
                        Some(cut) => (alpha >= cut) as u8 as f32,
                    };
                    for k in 0..3 {
                        acc[k] += wgt * a * c[k];
                        plain[k] += wgt * c[k];
                    }
                    acc[3] += wgt * a;
                    total += wgt;
                }
            }
            let out = &mut px[y * w + x];
            if acc[3] > 0.0 {
                // Colour of the opaque part only: a cut edge does not darken.
                let cover = acc[3] / total;
                for k in 0..3 {
                    out[k] = acc[k] / acc[3] * cover;
                }
                out[3] = cover;
            } else {
                // Fully cut: keep a trace of the colour underneath (`to_rgba` divides it back
                // out) so the block's endpoints stay sane; it weighs nothing in the mips.
                let k = 1e-6 / total;
                *out = [plain[0] * k, plain[1] * k, plain[2] * k, 0.0];
            }
        }
    }
    Level { w, h, px }
}

fn halve(l: &Level) -> Level {
    let (w, h) = (l.w / 2, l.h / 2);
    let mut px = vec![[0f32; 4]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0f32; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let s = l.px[(y * 2 + dy) * l.w + x * 2 + dx];
                for k in 0..4 {
                    acc[k] += s[k] * 0.25;
                }
            }
            px[y * w + x] = acc;
        }
    }
    Level { w, h, px }
}

/// How a cutout's coverage becomes its one-bit alpha, level by level.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Keep {
    /// A model's leaves and fringes: every block of every level keeps its share of opaque
    /// texels.
    Share,
    /// A cloth patch over a body: a texel is cloth where at least half of it is (where it is
    /// not, the body's own texel shows, so nothing behind it thins).
    Half,
}

/// The opaque texels of a cutout's level. Under `Keep::Share` each block of 4 x 4 texels
/// (a BC1 block) has as many as its cover adds up to, rounded to a texel and the remainder
/// carried to the next block, so that every level is as opaque as the picture, here and
/// there and in all: a leaf picture beside opaque bark in one atlas keeps its quarter at
/// every level, which one threshold for the whole level would not. In a block the most
/// covered go first; of equal cover, those whose eight neighbours are more covered (a leaf
/// grows from its middle, not into stray dots); then the first. A texel with no cover is
/// never opaque.
fn opaque_texels(l: &Level, keep: Keep) -> Vec<bool> {
    if keep == Keep::Half {
        return l.px.iter().map(|p| p[3] >= 0.5).collect();
    }
    let n = l.w * l.h;
    let around: Vec<f32> = (0..n)
        .map(|i| {
            let (x, y) = (i % l.w, i / l.w);
            let mut sum = 0f32;
            for yy in y.saturating_sub(1)..(y + 2).min(l.h) {
                for xx in x.saturating_sub(1)..(x + 2).min(l.w) {
                    if (xx, yy) != (x, y) {
                        sum += l.px[yy * l.w + xx][3];
                    }
                }
            }
            sum
        })
        .collect();
    let mut opaque = vec![false; n];
    let mut carry = 0f64;
    for by in (0..l.h).step_by(4) {
        for bx in (0..l.w).step_by(4) {
            let mut block: Vec<usize> = (by..(by + 4).min(l.h))
                .flat_map(|y| (bx..(bx + 4).min(l.w)).map(move |x| y * l.w + x))
                .collect();
            let cover = block.iter().map(|&i| f64::from(l.px[i][3])).sum::<f64>() + carry;
            let covered = block.iter().filter(|&&i| l.px[i][3] > 0.0).count();
            let want = (cover.round().max(0.0) as usize).min(covered);
            carry = cover - want as f64;
            block.sort_unstable_by(|&a, &b| {
                l.px[b][3]
                    .total_cmp(&l.px[a][3])
                    .then(around[b].total_cmp(&around[a]))
                    .then(a.cmp(&b))
            });
            for &i in &block[..want] {
                opaque[i] = true;
            }
        }
    }
    opaque
}

/// sRGB bytes of a level: straight colour, alpha 255 or 0 (a cutout's `opaque` texels).
fn to_rgba(l: &Level, opaque: Option<&[bool]>) -> Vec<u8> {
    let mut out = vec![0u8; l.w * l.h * 4];
    for (i, p) in l.px.iter().enumerate() {
        let a = p[3].max(1e-6);
        let o = i * 4;
        out[o] = linear_to_srgb(p[0] / a);
        out[o + 1] = linear_to_srgb(p[1] / a);
        out[o + 2] = linear_to_srgb(p[2] / a);
        out[o + 3] = if opaque.is_none_or(|t| t[i]) { 255 } else { 0 };
    }
    out
}

/// Build the atlas from the uploaded image.
pub fn build(img: &RgbaImage, factor: [f32; 4], cutout: Option<f32>) -> Atlas {
    build_capped(img, factor, cutout, limits::MAX_TEXTURE)
}

/// The atlas under a ceiling of `cap` texels a side.
pub fn build_capped(img: &RgbaImage, factor: [f32; 4], cutout: Option<f32>, cap: u16) -> Atlas {
    atlas(img, factor, cutout.map(|c| (c, Keep::Share)), cap)
}

/// A cloth patch's chain (`ingest_patch`): its alpha the coverage, cut at a half, and a texel
/// of a coarser level cloth where at least half of it is.
pub fn build_patch(img: &RgbaImage) -> Atlas {
    atlas(img, [1.0; 4], Some((0.5, Keep::Half)), limits::MAX_TEXTURE)
}

fn atlas(img: &RgbaImage, factor: [f32; 4], cut: Option<(f32, Keep)>, cap: u16) -> Atlas {
    let cutout = cut.map(|(c, _)| c);
    let (w, h) = (
        target_side_capped(img.width(), cap),
        target_side_capped(img.height(), cap),
    );
    let mut level = resample(img, w as usize, h as usize, factor, cutout);
    let params = texpresso::Params {
        algorithm: texpresso::Algorithm::ClusterFit,
        ..Default::default()
    };
    let mut bc1 = Vec::with_capacity(gm_model::format::texture_bytes(w, h));
    let mut etc2 = cutout
        .is_none()
        .then(|| Vec::with_capacity(gm_model::format::texture_bytes(w, h)));
    let mut average = [0u8; 4];
    for i in 0..mip_count(w, h) {
        if i > 0 {
            level = halve(&level);
        }
        if i == 0 {
            let mut sum = [0f64; 4];
            for p in &level.px {
                for k in 0..4 {
                    sum[k] += p[k] as f64;
                }
            }
            let a = sum[3].max(1e-9);
            average = [
                linear_to_srgb((sum[0] / a) as f32),
                linear_to_srgb((sum[1] / a) as f32),
                linear_to_srgb((sum[2] / a) as f32),
                255,
            ];
        }
        let opaque = cut.map(|(_, keep)| opaque_texels(&level, keep));
        let rgba = to_rgba(&level, opaque.as_deref());
        let start = bc1.len();
        bc1.resize(start + bc1_level_bytes(level.w, level.h), 0);
        texpresso::Format::Bc1.compress(&rgba, level.w, level.h, params, &mut bc1[start..]);
        if let Some(etc2) = etc2.as_mut() {
            etc2.extend_from_slice(&gm_model::etc::encode(&rgba, level.w, level.h));
        }
    }
    Atlas {
        w,
        h,
        bc1,
        etc2,
        average,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::bc1;

    #[test]
    fn sides_are_powers_of_two_within_the_budget() {
        assert_eq!(target_side(1024), 1024);
        assert_eq!(target_side(4096), 1024);
        assert_eq!(target_side(1000), 512);
        assert_eq!(target_side(513), 512);
        assert_eq!(target_side(64), 64);
        assert_eq!(target_side(17), 64);
        assert_eq!(target_side(1), 64);
    }

    #[test]
    fn a_flat_colour_survives_resampling_mips_and_bc1() {
        let img = RgbaImage::from_pixel(300, 200, image::Rgba([200, 120, 40, 255]));
        let atlas = build(&img, [1.0; 4], None);
        assert_eq!((atlas.w, atlas.h), (256, 128));
        assert_eq!(atlas.bc1.len(), gm_model::format::texture_bytes(256, 128));
        for c in 0..3 {
            let want: i32 = [200, 120, 40][c];
            assert!(
                (atlas.average[c] as i32 - want).abs() <= 2,
                "{:?}",
                atlas.average
            );
        }
        // Every mip decodes to the same colour within BC1's 5:6:5 endpoints.
        let mut offset = 0;
        for i in 0..mip_count(256, 128) {
            let (w, h) = (256usize >> i, 128usize >> i);
            let len = bc1_level_bytes(w, h);
            let px = bc1::decode(&atlas.bc1[offset..offset + len], w, h);
            offset += len;
            for p in px.chunks_exact(4) {
                assert!((p[0] as i32 - 200).abs() <= 8 && (p[1] as i32 - 120).abs() <= 6);
                assert_eq!(p[3], 255);
            }
        }
    }

    #[test]
    fn the_cutout_keeps_its_coverage_and_does_not_darken_edges() {
        // Left half opaque red, right half transparent black.
        let mut img = RgbaImage::from_pixel(128, 128, image::Rgba([0, 0, 0, 0]));
        for y in 0..128 {
            for x in 0..64 {
                img.put_pixel(x, y, image::Rgba([255, 0, 0, 255]));
            }
        }
        let atlas = build(&img, [1.0; 4], Some(0.5));
        let top = bc1::decode(&atlas.bc1[..bc1_level_bytes(128, 128)], 128, 128);
        let opaque = top.chunks_exact(4).filter(|p| p[3] == 255).count();
        assert_eq!(opaque, 64 * 128);
        assert!(
            atlas.average[0] > 240 && atlas.average[1] < 12,
            "{:?}",
            atlas.average
        );
        // The opaque texels are still pure red at the cut edge.
        let edge = &top[(10 * 128 + 63) * 4..][..4];
        assert!(edge[0] > 240 && edge[1] < 12 && edge[3] == 255, "{edge:?}");
        // An opaque model ignores the alpha channel entirely.
        let solid = build(&img, [1.0; 4], None);
        let top = bc1::decode(&solid.bc1[..bc1_level_bytes(128, 128)], 128, 128);
        assert!(top.chunks_exact(4).all(|p| p[3] == 255));
    }

    /// Every level of a square atlas's BC1 chain, decoded: its side and its texels.
    fn levels(atlas: &Atlas) -> Vec<(usize, Vec<u8>)> {
        let mut offset = 0;
        (0..mip_count(atlas.w, atlas.h))
            .map(|i| {
                let s = atlas.w as usize >> i;
                let len = bc1_level_bytes(s, s);
                let px = bc1::decode(&atlas.bc1[offset..offset + len], s, s);
                offset += len;
                (s, px)
            })
            .collect()
    }

    /// An atlas as the scenery's are (CONTENT.md 14.6d): its left half opaque bark, its right
    /// half a leaf picture a quarter leaf (a kit's is 23 to 29 %), a leaf of 2 x 2 texels in
    /// a corner of every 4 x 4. From level 2 every texel of the leaves is a quarter leaf: a
    /// texel opaque only where at least half of it is leaf leaves them bare, and so would one
    /// threshold for the whole level, whose share the bark holds. Every block keeps its own.
    #[test]
    fn a_cutout_keeps_its_share_of_opaque_texels_in_every_block_of_every_level() {
        let (bark, leaf) = (
            image::Rgba([110, 80, 60, 255]),
            image::Rgba([60, 140, 30, 255]),
        );
        let mut img = RgbaImage::from_pixel(256, 256, image::Rgba([0, 0, 0, 0]));
        let mut strewn = img.clone();
        let mut seed = 0x2545_f491u32;
        for y in 0..256 {
            for x in 0..256 {
                if x < 128 {
                    img.put_pixel(x, y, bark);
                } else if x % 4 < 2 && y % 4 < 2 {
                    img.put_pixel(x, y, leaf);
                }
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if (seed >> 24) < 64 {
                    strewn.put_pixel(x, y, leaf);
                }
            }
        }
        let chain = levels(&build(&img, [1.0; 4], Some(0.5)));
        // 256 texels a side down to one block of 4 x 4.
        assert_eq!(chain.len(), 7);
        for (i, (s, px)) in chain.iter().enumerate() {
            let opaque = |bx: usize, by: usize| -> Vec<&[u8]> {
                (by..by + 4)
                    .flat_map(|y| (bx..bx + 4).map(move |x| (y * s + x) * 4))
                    .map(|o| &px[o..o + 4])
                    .filter(|p| p[3] == 255)
                    .collect()
            };
            if *s == 4 {
                // One block over both halves: 8 texels of bark, 8 a quarter leaf.
                assert_eq!(opaque(0, 0).len(), 8 + 2, "level {i}");
                continue;
            }
            for by in (0..*s).step_by(4) {
                for bx in (0..*s).step_by(4) {
                    let o = opaque(bx, by);
                    if bx < s / 2 {
                        assert_eq!(o.len(), 16, "level {i}, bark at {bx} {by}");
                        assert!(o.iter().all(|p| p[0] > 90 && p[1] < 100), "{o:?}");
                    } else {
                        // The leaf's colour, not darkened by the cut-away part of a texel.
                        assert_eq!(o.len(), 4, "level {i}, leaves at {bx} {by}");
                        assert!(o.iter().all(|p| p[1] > 120 && p[0] < 80), "{o:?}");
                    }
                }
            }
        }
        // Leaves strewn texel by texel: every level as opaque as the picture, to half a texel.
        let share = strewn.pixels().filter(|p| p[3] == 255).count() as f64 / 65536.0;
        for (i, (s, px)) in levels(&build(&strewn, [1.0; 4], Some(0.5)))
            .iter()
            .enumerate()
        {
            let opaque = px.chunks_exact(4).filter(|p| p[3] == 255).count() as f64;
            assert!(
                (opaque - share * (s * s) as f64).abs() <= 0.5,
                "level {i}: {opaque}"
            );
        }
        // A cloth patch keeps the half rule: from level 2 the leaves are bare.
        for (i, (s, px)) in levels(&build_patch(&img)).iter().enumerate() {
            let opaque = px.chunks_exact(4).filter(|p| p[3] == 255).count();
            let leaves = if i < 2 { s * s / 8 } else { 0 };
            assert_eq!(opaque, s * s / 2 + leaves, "level {i}");
        }
    }

    #[test]
    fn the_base_colour_factor_is_baked_in() {
        let img = RgbaImage::from_pixel(64, 64, image::Rgba([255, 255, 255, 255]));
        let atlas = build(&img, [1.0, 0.0, 0.0, 1.0], None);
        assert!(atlas.average[0] > 250 && atlas.average[1] < 5 && atlas.average[2] < 5);
    }
}
