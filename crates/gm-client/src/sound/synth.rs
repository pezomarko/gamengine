//! Patches: every sound the game makes, rendered once at start from a few parts each
//! (SOUND.md 2). The table, the rendering and the fingerprint are `gm_model::sound`'s since
//! 2026-12-24 (FEEL.md 4, package AP5: the content check reads the patches' names there);
//! the client renders them at start (`Sound::new`), and the tests here pin each by a hash of
//! what it renders to, as before, so that the browser's report of the hash of all of them is
//! the native build's.

pub use gm_model::sound::*;

#[cfg(test)]
mod tests {
    use super::super::mixer::{hold, unheld};
    use super::*;
    use gm_model::det;

    /// What holding a patch in 16 bits changes of it (SOUND.md 2): the change's RMS in dB
    /// under the patch's own RMS and under its peak, and the largest change of one sample.
    fn distance(render: &[f32]) -> (f64, f64, f64) {
        let held = hold(render);
        let (mut err, mut sig, mut peak, mut most) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for (s, h) in render.iter().zip(&held) {
            let e = (unheld(*h) - s) as f64;
            err += e * e;
            sig += (*s as f64) * (*s as f64);
            peak = peak.max(s.abs() as f64);
            most = most.max(e.abs());
        }
        let n = render.len().max(1) as f64;
        let (err, sig) = ((err / n).sqrt(), (sig / n).sqrt());
        (
            20.0 * (sig / err).log10(),
            20.0 * (peak / err).log10(),
            most,
        )
    }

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
            let secs = s.len() as f32 / p.rate();
            // A loop is its own length; a one-shot at most 0.6 s, the air's 3 (the bell's
            // strokes ring 2.6 s: SOUND.md 2.2).
            let most = if p.name == "bell" { 3.0 } else { 0.6 };
            if p.looped {
                assert_eq!(s.len(), p.loop_len as usize, "{}", p.name);
                assert!((1.9..=4.0).contains(&secs), "{}: {secs} s", p.name);
            } else {
                assert!(secs <= most + 1e-3, "{}: {secs} s", p.name);
            }
            assert!([1, 2, 4].contains(&p.div), "{}", p.name);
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
        let loops: Vec<Cue> = Cue::ALL.into_iter().filter(|c| c.is_loop()).collect();
        assert_eq!(loops.len(), 6, "the air's six loops");
        for cue in loops {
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
            // The air's (SOUND.md 2.2): the composer's tables' hashes of the floats
            // (`audio/air/patches/NAME.txt`, the same render made by his model of this code).
            (Cue::Wind, 0x57d593cc6c834af2),
            (Cue::Murmur, 0xecb47cf2e1250417),
            (Cue::Drone, 0xfacad692bf8b1288),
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
            (Cue::Leaves, 0xafdcb72fea12245b),
            (Cue::Water, 0x7d497d0ce378d21a),
            (Cue::Howl, 0xffeabf6bb41dba40),
            (Cue::Bell, 0xf1f2e70b1566709f),
            (Cue::Anvil, 0xfc9050ea307ee340),
            (Cue::Slosh, 0x0a31e7572c73c305),
            (Cue::Creak, 0x3b7e6e918d0380cc),
            (Cue::Chirp, 0x76c7b8ee90aa8087),
            (Cue::Pipe, 0xe59e74368781565e),
            (Cue::Ember, 0x8c6b8bb4c8b0bf54),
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

    /// SOUND.md 2.2: the air's thirteen patches held in 16 bits are, sample for sample, what
    /// the composer's tables say (the hash of the 16-bit samples, little-endian, as he took
    /// it), and as long and as many bytes as AIR.md 7 says: 951,896 bytes as floats, 475,948
    /// held.
    #[test]
    fn the_air_s_patches_are_the_composer_s_in_16_bits_too() {
        let held16 = |q: &[i16]| {
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for s in q {
                for b in s.to_le_bytes() {
                    h ^= u64::from(b);
                    h = h.wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
            h
        };
        let air: [(Cue, u64, usize); 13] = [
            (Cue::Wind, 0x1e09f97e5d990009, 16_923),
            (Cue::Leaves, 0x7dd1da29a0fc0efd, 59_756),
            (Cue::Water, 0x9543fd892487f415, 63_900),
            (Cue::Murmur, 0x18bbac74b9ebe00a, 35_611),
            (Cue::Drone, 0xd99476e260788690, 11_025),
            (Cue::Howl, 0xafeb49bca2754eb5, 14_277),
            (Cue::Bell, 0x09c7df2ae3981efa, 14_321),
            (Cue::Anvil, 0x3d2188bced678179, 8_236),
            (Cue::Slosh, 0xfc077cdea3e84dec, 3_087),
            (Cue::Creak, 0x0442430912eb60ad, 4_190),
            (Cue::Chirp, 0xb08b99dde576725b, 1_720),
            (Cue::Pipe, 0x90a6d42d6215f59f, 4_410),
            (Cue::Ember, 0x1ad38087ba485cb7, 518),
        ];
        let (mut floats, mut held) = (0, 0);
        let mut wrong = Vec::new();
        for (cue, want, len) in air {
            let r = render(&cue.patch());
            assert_eq!(r.len(), len, "{}", cue.name());
            let q = hold(&r);
            if held16(&q) != want {
                wrong.push(format!("{}: 0x{:016x}", cue.name(), held16(&q)));
            }
            floats += 4 * r.len();
            held += 2 * q.len();
        }
        assert!(wrong.is_empty(), "16-bit hashes differ: {wrong:?}");
        assert_eq!((floats, held), (951_896, 475_948));
    }

    /// SOUND.md 8: the 2 MiB line counts what a native client holds, 16 bits a sample (the
    /// mixer's store); a browser holds the floats, twice it, beside the line.
    #[test]
    fn memory_of_the_rendered_patches_is_within_its_budget() {
        let began = web_time::Instant::now();
        let all = render_all();
        let ms = began.elapsed().as_secs_f64() * 1000.0;
        let held: usize = all
            .iter()
            .map(|s| std::mem::size_of_val(hold(s).as_slice()))
            .sum();
        let floats: usize = all
            .iter()
            .map(|s| std::mem::size_of_val(s.as_slice()))
            .sum();
        assert_eq!(2 * held, floats);
        assert!(held <= 2 * 1024 * 1024, "{held} bytes held natively");
        println!(
            "patches: {held} bytes held natively in 16 bits ({floats} as floats, as a browser \
             holds them), rendered in {ms:.1} ms (this build)"
        );
    }

    /// SOUND.md 2 (AP7a): every patch the native mixer holds, rounded to the nearest of the
    /// 65,535 steps of its 16 bits, is the float render to within half a step a sample, and
    /// the change is at least 70 dB under the patch's own RMS level (each patch's distance
    /// is in SOUND.md 2's table: 72.4 to 89.1 dB, the quietest patch the nearest). A patch
    /// quieter than that would bring its 16 bits nearer than the line was decided at.
    #[test]
    fn every_patch_held_in_16_bits_is_its_render_rounded() {
        let half_step = 0.5 / 32_767.0 * (1.0 + 1e-3);
        for cue in Cue::ALL {
            let render = render(&cue.patch());
            let (under_rms, under_peak, most) = distance(&render);
            assert!(most <= half_step, "{}: {most}", cue.name());
            assert!(under_rms >= 70.0, "{}: {under_rms:.1} dB", cue.name());
            assert!(under_peak >= under_rms, "{}", cue.name());
        }
        // Clipped at the ends, never wrapped.
        assert_eq!(
            hold(&[1.5, -1.5, 1.0, -1.0]),
            [32_767, -32_767, 32_767, -32_767]
        );
        assert_eq!(unheld(32_767), 1.0);
    }

    /// By hand, for the ear and for the check (`GM_PATCHES_OUT=DIR cargo test -p gm-client --
    /// --ignored every_patch_is_written`): every patch as the game renders it, into
    /// `DIR/float/NAME.wav` (32-bit floats: the render the pins hash, what a browser holds),
    /// `DIR/16bit/NAME.wav` (the 16-bit samples the native mixer holds), `DIR/patches.toml` (the
    /// parts as the code has them, in the designers' tables' terms) and `DIR/patches.tsv` (each
    /// patch's rate, length, bytes, peak, RMS and 16-bit distance). Every WAV says 22,050 Hz
    /// in its header, the patch's own rate or not (5,512.5 Hz is no WAV's). Plays nothing.
    #[test]
    #[ignore = "files for the ear, by hand"]
    fn every_patch_is_written() {
        let Ok(dir) = std::env::var("GM_PATCHES_OUT") else {
            return;
        };
        let dir = std::path::Path::new(&dir);
        for sub in ["float", "16bit"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        // A mono WAV at the patches' rate: PCM (1) or IEEE floats (3).
        let wav = |format: u16, bits: u16, data: &[u8]| {
            let mut w = Vec::with_capacity(44 + data.len());
            let bytes = bits as u32 / 8;
            w.extend_from_slice(b"RIFF");
            w.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
            w.extend_from_slice(b"WAVEfmt ");
            w.extend_from_slice(&16u32.to_le_bytes());
            w.extend_from_slice(&format.to_le_bytes());
            w.extend_from_slice(&1u16.to_le_bytes());
            w.extend_from_slice(&RATE.to_le_bytes());
            w.extend_from_slice(&(RATE * bytes).to_le_bytes());
            w.extend_from_slice(&(bytes as u16).to_le_bytes());
            w.extend_from_slice(&bits.to_le_bytes());
            w.extend_from_slice(b"data");
            w.extend_from_slice(&(data.len() as u32).to_le_bytes());
            w.extend_from_slice(data);
            w
        };
        let mut toml = String::from("# The patches as gm_model::sound has them (AP7a).\n");
        let mut tsv = String::from(
            "patch\trate\tsamples\tms\tbytes_16bit\tbytes_float\tpeak\trms_dbfs\tunder_rms_db\t\
             under_peak_db\tmost_change\tfingerprint\n",
        );
        for cue in Cue::ALL {
            let p = cue.patch();
            let render = render(&p);
            let held = hold(&render);
            let floats: Vec<u8> = render.iter().flat_map(|s| s.to_le_bytes()).collect();
            let shorts: Vec<u8> = held.iter().flat_map(|s| s.to_le_bytes()).collect();
            let name = format!("{}.wav", p.name);
            std::fs::write(dir.join("float").join(&name), wav(3, 32, &floats)).unwrap();
            std::fs::write(dir.join("16bit").join(&name), wav(1, 16, &shorts)).unwrap();
            let peak = render.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
            let rms = (render.iter().map(|v| (*v as f64).powi(2)).sum::<f64>()
                / render.len() as f64)
                .sqrt();
            let (under_rms, under_peak, most) = distance(&render);
            tsv.push_str(&format!(
                "{}\t{}\t{}\t{:.3}\t{}\t{}\t{peak}\t{:.2}\t{under_rms:.2}\t{under_peak:.2}\t{most:e}\t\
                 0x{:016x}\n",
                p.name,
                p.rate(),
                render.len(),
                render.len() as f64 * 1000.0 / f64::from(p.rate()),
                shorts.len(),
                floats.len(),
                20.0 * rms.log10(),
                fingerprint(&render),
            ));
            toml.push_str(&format!(
                "\n[[patch]]\nname = \"{}\"\nlevel = {}\nlooped = {}\nparts = [\n",
                p.name, p.level, p.looped
            ));
            for part in p.parts {
                let source = match part.source {
                    Source::Sine => "sine",
                    Source::Triangle => "triangle",
                    Source::Saw => "saw",
                    Source::Noise => "noise",
                };
                let mut line = format!(
                    "  {{ source = \"{source}\", freq = {}, start = {}, attack = {}, hold = {}, \
                     decay = {}, gain = {}",
                    part.freq,
                    part.start_ms,
                    part.attack_ms,
                    part.hold_ms,
                    part.decay_ms,
                    part.gain
                );
                if let Some(to) = part.sweep_to {
                    line.push_str(&format!(", sweep_to = {to}"));
                }
                if let Some((hz, depth)) = part.vibrato {
                    line.push_str(&format!(", vibrato = [{hz}, {depth}]"));
                }
                if let Some(f) = part.filter {
                    let mode = match f.mode {
                        Mode::Low => "low",
                        Mode::Band => "band",
                        Mode::High => "high",
                    };
                    line.push_str(&format!(
                        ", filter = [\"{mode}\", {}, {}, {}]",
                        f.from, f.to, f.q
                    ));
                }
                toml.push_str(&line);
                toml.push_str(" },\n");
            }
            toml.push_str("]\n");
        }
        std::fs::write(dir.join("patches.toml"), toml).unwrap();
        std::fs::write(dir.join("patches.tsv"), &tsv).unwrap();
        print!("{tsv}");
    }
}
