//! Patches: every sound the game makes, rendered once at start from a few parts each
//! (SOUND.md 2). The table, the rendering and the fingerprint are `gm_model::sound`'s since
//! 2026-12-24 (FEEL.md 4, package AP5: the content check reads the patches' names there);
//! the client renders them at start (`Sound::new`), and the tests here pin each by a hash of
//! what it renders to, as before, so that the browser's report of the hash of all of them is
//! the native build's.

pub use gm_model::sound::*;

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::det;

    #[test]
    fn the_arithmetic_is_close_to_the_library_s() {
        for i in -200..200 {
            let x = i as f32 * 0.1;
            assert!((det::sin(x) - x.sin()).abs() < 2e-4, "sin {x}");
            if x.abs() < 20.0 {
                let rel = (det::exp(x) - x.exp()).abs() / x.exp();
                assert!(rel < 1e-4, "exp {x}: {rel}");
            }
            if x > 0.0 {
                assert!((det::ln(x) - x.ln()).abs() < 1e-4, "ln {x}");
            }
        }
        assert!((det::pow(2.0, 10.0) - 1024.0).abs() < 0.2);
        assert!((det::pow(0.25, 0.5) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn every_patch_renders_within_bounds_and_is_not_silent() {
        for cue in Cue::ALL {
            let p = cue.patch();
            let s = render(&p);
            assert!(!s.is_empty(), "{}", p.name);
            let secs = s.len() as f32 / RATE as f32;
            if p.looped {
                assert!((3.5..=4.0).contains(&secs), "{}: {secs} s", p.name);
            } else {
                assert!(secs <= 0.6 + 1e-3, "{}: {secs} s", p.name);
            }
            let peak = s.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            let want = 0.8 * p.level;
            assert!(
                (peak - want).abs() < 0.01,
                "{}: peak {peak}, level {}",
                p.name,
                p.level
            );
            assert!(s.iter().all(|v| v.is_finite()), "{}", p.name);
            let energy: f32 = s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32;
            assert!(energy > 1e-5, "{}: energy {energy}", p.name);
        }
    }

    #[test]
    fn a_loop_joins_without_a_step() {
        for cue in [Cue::Wind, Cue::Murmur, Cue::Drone] {
            let s = render(&cue.patch());
            let inside = s
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0_f32, f32::max);
            let join = (s[0] - s[s.len() - 1]).abs();
            assert!(join <= inside, "{}: join {join} > {inside}", cue.name());
        }
    }

    #[test]
    fn the_same_patch_renders_to_the_same_bytes() {
        let a = render_all();
        let b = render_all();
        for (cue, (x, y)) in Cue::ALL.iter().zip(a.iter().zip(b.iter())) {
            assert_eq!(fingerprint(x), fingerprint(y), "{}", cue.name());
        }
        // Pinned: whoever changes a sound changes its number here, on purpose. (Printed
        // so that the new numbers can be read off a failing run.)
        let pinned: [(Cue, u64); CUES] = [
            (Cue::StepA, 0xff5a3f5710f4f72a),
            (Cue::StepB, 0x003f962d5728c917),
            (Cue::Land, 0xa55d2b4ee8ae803e),
            (Cue::Dash, 0x277bbaeb7a8e4fe8),
            (Cue::Swing, 0x425809ee90b0e259),
            (Cue::Hit, 0x4a7665b9279579a7),
            (Cue::Stagger, 0x8cbfc93a6687df30),
            (Cue::Parry, 0xe0167dd1c98eb951),
            (Cue::Cast, 0x682a56b5c4564c87),
            (Cue::Launch, 0xb00e6ff24543709f),
            (Cue::Impact, 0xee2201c833429acf),
            (Cue::Burst, 0xcfb7d89985c99bcf),
            (Cue::Hurt, 0x46629424de3ec7f2),
            (Cue::Death, 0xa1d0bdcb20e9aef5),
            (Cue::Click, 0xb7e468bbdc311a7b),
            (Cue::Blip, 0x09772684c57ad8ff),
            (Cue::Chime, 0x32ba7d90847eecbb),
            (Cue::Wind, 0x9067feb98da578c5),
            (Cue::Murmur, 0xb74bbd25495d6f5b),
            (Cue::Drone, 0xc3909e9fa05989be),
            // The first two kits' (AP7a), read off their first render.
            (Cue::FireCharge, 0x1cf84e10e46038ca),
            (Cue::FireRelease, 0x9601c59db4b8f1a1),
            (Cue::FireImpact, 0x9ba1ed1f509f396d),
            (Cue::FireOut, 0xf015e7b44d87a2ee),
            (Cue::BluntSwing, 0xb4f6a85facd5ae82),
            (Cue::BluntHit, 0x5dff6679bb7d792f),
            (Cue::BoonLand, 0x4772ba9cece5f030),
            (Cue::BoonEnd, 0x48898a055e3e3e75),
            (Cue::SilenceLand, 0xb4ae3f476d93c8dd),
            (Cue::SlashSwing, 0x8f130b6fabac1726),
            (Cue::SlashHit, 0x3416e06a6c0f81ff),
            (Cue::PierceHit, 0xfecc20d4a560afa5),
            (Cue::ShieldWood, 0xc390f14ebc091ee0),
            (Cue::ShieldIron, 0x1d22d6a5a0610012),
            (Cue::Gunshot, 0x95fa52051024883b),
            (Cue::Ram, 0xe47d0cf8dbf2f7f6),
            (Cue::Crack, 0xdc9c499417044f31),
        ];
        let mut wrong = Vec::new();
        for (cue, want) in pinned {
            let got = fingerprint(&a[cue as usize]);
            if got != want {
                wrong.push(format!("(Cue::{cue:?}, 0x{got:016x})"));
            }
        }
        assert!(
            wrong.is_empty(),
            "fingerprints changed:\n{}\nall: 0x{:016x}",
            wrong.join(",\n"),
            fingerprint_all(&a)
        );
    }

    #[test]
    fn memory_of_the_rendered_patches_is_within_its_budget() {
        let began = web_time::Instant::now();
        let all = render_all();
        let bytes: usize = all.iter().map(|s| s.len() * 4).sum();
        assert!(bytes <= 2 * 1024 * 1024, "{bytes} bytes");
        println!(
            "patches: {} bytes rendered in {:.1} ms (this build)",
            bytes,
            began.elapsed().as_secs_f64() * 1000.0
        );
    }
}
