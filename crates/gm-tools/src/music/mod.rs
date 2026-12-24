//! `gm-tools music` (MUSIC.md 13): the streams built from their scores and checked, the bank
//! checked against its pin, and a piece rendered to a WAV by the game's own code.

mod score;

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use clap::Subcommand;
use gm_model::music::bank::Bank;
use gm_model::music::render::{self, Options};
use gm_model::music::stream::{Event, Stream};
use gm_model::music::{FAMILIES, INSTRUMENTS, Kind, StreamKind};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Subcommand)]
pub enum MusicCmd {
    /// Write every score of `--scores` to its stream in `--built`.
    Build {
        #[arg(long, default_value = "assets/music/scores")]
        scores: PathBuf,
        #[arg(long, default_value = "assets/built/music")]
        built: PathBuf,
    },
    /// The fast lane's check: every stream is its score's output and reads back; the test
    /// vector is the page's; the bank is its pin, reads, is its table, and its loops join.
    Check {
        #[arg(long, default_value = "assets/music/scores")]
        scores: PathBuf,
        #[arg(long, default_value = "assets/built/music")]
        built: PathBuf,
        #[arg(long, default_value = "assets/music")]
        bank: PathBuf,
    },
    /// Render one sitting of a piece (a sting once, a round alone) to a WAV: the code of
    /// MUSIC.md 3 to 6 and a plain sum of its voices.
    Render {
        /// A stream's name in `--built` (`valley`, `danger-6`, `sting-trial`) or a `.gms` path.
        piece: String,
        #[arg(long)]
        out: PathBuf,
        /// Passes of the loop before the close (the stream's `plays` by default).
        #[arg(long)]
        passes: Option<u32>,
        /// A layer in throughout: `holy`, or `danger` (the round of the piece's metre).
        #[arg(long = "with")]
        with: Vec<String>,
        #[arg(long, default_value_t = 44_100)]
        rate: u32,
        /// 32-bit float samples instead of 16-bit.
        #[arg(long)]
        float: bool,
        #[arg(long, default_value_t = gm_model::music::pool::VOICES)]
        voices: usize,
        /// Seconds of silence before the piece's first tick.
        #[arg(long, default_value_t = 0.25)]
        pre: f64,
        /// Every voice started, as CSV.
        #[arg(long)]
        trace: Option<PathBuf>,
        #[arg(long, default_value = "assets/built/music")]
        built: PathBuf,
        #[arg(long, default_value = "assets/music/music.gmb")]
        bank: PathBuf,
    },
}

pub fn run(cmd: MusicCmd) -> Result<()> {
    match cmd {
        MusicCmd::Build { scores, built } => build(&scores, &built),
        MusicCmd::Check {
            scores,
            built,
            bank,
        } => check(&scores, &built, &bank),
        MusicCmd::Render {
            piece,
            out,
            passes,
            with,
            rate,
            float,
            voices,
            pre,
            trace,
            built,
            bank,
        } => {
            let o = Options {
                rate,
                passes,
                holy: with.iter().any(|w| w == "holy"),
                danger: with.iter().any(|w| w == "danger"),
                pre_secs: pre,
                voices,
                trace: trace.is_some(),
            };
            if let Some(w) = with.iter().find(|w| *w != "holy" && *w != "danger") {
                bail!("--with takes holy or danger, not {w:?}");
            }
            render_cli(&piece, &out, &o, float, trace.as_deref(), &built, &bank)
        }
    }
}

/// The scores of a directory, by name, in order.
fn scores_in(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    for e in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let p = e?.path();
        if p.extension().is_some_and(|x| x == "score") {
            let name = p
                .file_stem()
                .and_then(|s| s.to_str())
                .context("a score's name")?;
            out.push((name.to_string(), p.clone()));
        }
    }
    out.sort();
    Ok(out)
}

/// A score's stream, and that it reads back by the game's reader with the score's notes.
fn stream_of(path: &Path) -> Result<(score::Score, Vec<u8>)> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let s = score::parse(&text).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    let bytes = score::to_stream(&s).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    let back = Stream::read(&bytes).map_err(|e| {
        anyhow::anyhow!("{}: the stream written does not read: {e}", path.display())
    })?;
    let notes: Vec<(usize, i64, i64, i64, i64)> = back
        .events
        .iter()
        .filter_map(|&(tick, e)| match e {
            Event::Note {
                track,
                pitch,
                ticks,
                level,
            } => Some((
                usize::from(track),
                i64::from(tick),
                i64::from(ticks),
                i64::from(pitch),
                i64::from(level),
            )),
            Event::Tempo(_) => None,
        })
        .collect();
    let want: Vec<_> = s
        .notes
        .iter()
        .map(|n| (n.track, n.start, n.dur, n.midi, n.vel))
        .collect();
    if notes != want {
        bail!(
            "{}: the stream does not read back as written",
            path.display()
        );
    }
    Ok((s, bytes))
}

fn build(scores: &Path, built: &Path) -> Result<()> {
    fs::create_dir_all(built)?;
    let mut total = 0;
    for (name, path) in scores_in(scores)? {
        let (s, bytes) = stream_of(&path)?;
        let out = built.join(format!("{name}.gms"));
        fs::write(&out, &bytes).with_context(|| format!("writing {}", out.display()))?;
        println!(
            "{name}.score -> {}: {} bytes, {} notes, read back the same",
            out.display(),
            bytes.len(),
            s.notes.len()
        );
        for w in &s.warnings {
            println!("  warning: {w}");
        }
        if name != "test-vector" {
            total += bytes.len();
        }
    }
    println!("music build: the streams of the set are {total} bytes");
    Ok(())
}

/// The vector of MUSIC.md 2.3, SHA-256.
const VECTOR_SHA256: &str = "ed0dc307cc16027ec59c5232f3f34cdf0e0a20fc682cb0b904e43db2b088ae78";

fn check(scores: &Path, built: &Path, bank_dir: &Path) -> Result<()> {
    let mut bad: Vec<String> = Vec::new();
    let mut names = Vec::new();
    for (name, path) in scores_in(scores)? {
        match stream_of(&path) {
            Err(e) => bad.push(format!("{e:#}")),
            Ok((s, bytes)) => {
                let file = built.join(format!("{name}.gms"));
                match fs::read(&file) {
                    Err(_) => bad.push(format!(
                        "{}: missing: run `gm-tools music build`",
                        file.display()
                    )),
                    Ok(have) if have != bytes => bad.push(format!(
                        "{}: not its score's output ({} bytes, the score gives {}): a stream is \
                         never edited by hand; run `gm-tools music build`",
                        file.display(),
                        have.len(),
                        bytes.len()
                    )),
                    Ok(_) => {}
                }
                for w in &s.warnings {
                    println!("warning: {name}: {w}");
                }
                names.push(name);
            }
        }
    }
    for e in fs::read_dir(built).with_context(|| format!("reading {}", built.display()))? {
        let p = e?.path();
        let stem = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if p.extension().is_some_and(|x| x == "gms") && !names.contains(&stem) {
            bad.push(format!("{}: a stream without a score", p.display()));
        }
    }
    let vector = built.join("test-vector.gms");
    if fs::read(&vector)
        .map(|v| hex(&Sha256::digest(&v)) != VECTOR_SHA256)
        .unwrap_or(true)
    {
        bad.push(format!(
            "{}: not the page's test vector (MUSIC.md 2.3)",
            vector.display()
        ));
    }
    let facts = check_bank(bank_dir, &mut bad)?;
    if !bad.is_empty() {
        bail!("music check: FAILED\n  {}", bad.join("\n  "));
    }
    println!(
        "music check: OK ({} streams their scores' output and read back; {facts})",
        names.len()
    );
    Ok(())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Deserialize)]
struct BankToml {
    gmb_bytes: u64,
    gmb_sha256: String,
    instrument: Vec<InstrumentRow>,
    note: Vec<NoteRow>,
}

#[derive(Deserialize)]
struct InstrumentRow {
    name: String,
    number: usize,
    family: String,
    kind: String,
    release_ms: u16,
    lead_ms: u8,
    level_db: f64,
}

#[derive(Deserialize)]
struct NoteRow {
    name: String,
    family: String,
    nominal: u8,
    root: f64,
    rate: u16,
    samples: usize,
    #[serde(rename = "loop")]
    looped: [u32; 2],
    sha256: String,
}

/// A note's samples as `bank.py` hashes them: a WAV of one channel of 16 bits.
fn wav_mono(pcm: &[i16], rate: u32) -> Vec<u8> {
    let data = (pcm.len() * 2) as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for s in pcm {
        out.extend(s.to_le_bytes());
    }
    out
}

/// The bank against its pin and its table (MUSIC.md 4.3), and its loops' joins.
fn check_bank(dir: &Path, bad: &mut Vec<String>) -> Result<String> {
    let path = dir.join("music.gmb");
    let data = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let table_path = dir.join("bank.toml");
    let table: BankToml = toml::from_str(&fs::read_to_string(&table_path)?)
        .with_context(|| format!("parsing {}", table_path.display()))?;
    let sha = hex(&Sha256::digest(&data));
    if data.len() as u64 != table.gmb_bytes || sha != table.gmb_sha256 {
        bad.push(format!(
            "{}: {} bytes, SHA-256 {sha}; its pin in bank.toml says {} bytes, {}: the bank is \
             committed as built, a new one with its new pin",
            path.display(),
            data.len(),
            table.gmb_bytes,
            table.gmb_sha256
        ));
    }
    let bank = match Bank::read(&data) {
        Ok(b) => b,
        Err(e) => {
            bad.push(format!("{}: {e}", path.display()));
            return Ok("the bank does not read".into());
        }
    };
    if table.instrument.len() != bank.instruments.len() || table.note.len() != bank.notes.len() {
        bad.push("bank.toml and music.gmb do not have the same rows".into());
        return Ok(String::new());
    }
    for (row, inst) in table.instrument.iter().zip(&bank.instruments) {
        let kind = match row.kind.as_str() {
            "rings" => Kind::Rings,
            "held" => Kind::Held,
            "stopped" => Kind::Stopped,
            "asis" => Kind::AsItIs,
            "tuned" => Kind::Tuned,
            _ => Kind::Rings,
        };
        let same = INSTRUMENTS.get(row.number) == Some(&row.name.as_str())
            && FAMILIES[usize::from(inst.family)] == row.family
            && inst.kind == kind
            && inst.release_ms == row.release_ms
            && inst.lead_ms == row.lead_ms
            && f64::from(inst.level) == row.level_db * 2.0;
        if !same {
            bad.push(format!(
                "instrument {}: music.gmb's row is not bank.toml's",
                row.name
            ));
        }
    }
    let mut joins = 0;
    for (i, (row, note)) in table.note.iter().zip(&bank.notes).enumerate() {
        let pcm = bank.of(i);
        let same = FAMILIES[usize::from(note.family)] == row.family
            && note.stands_for == row.nominal
            && f64::from(note.root) == (row.root * 100.0).round()
            && note.rate == row.rate
            && note.len == row.samples
            && note.looped.map_or([0, 0], |(a, b)| [a, b]) == row.looped
            && hex(&Sha256::digest(wav_mono(pcm, u32::from(note.rate)))) == row.sha256;
        if !same {
            bad.push(format!(
                "note {}: music.gmb's note is not bank.toml's row (or its hash)",
                row.name
            ));
        }
        if let Some((a, b)) = note.looped {
            // The game's test for a loop (SOUND.md 2): the step across the join is no larger
            // than the largest step inside it.
            let x = &pcm[a as usize..b as usize];
            let inside = x
                .windows(2)
                .map(|w| (i32::from(w[1]) - i32::from(w[0])).abs())
                .max()
                .unwrap_or(0);
            let join = (i32::from(x[0]) - i32::from(x[x.len() - 1])).abs();
            if join > inside {
                bad.push(format!(
                    "note {}: its loop's join steps {join}, the largest step inside is {inside}",
                    row.name
                ));
            }
            joins += 1;
        }
    }
    Ok(format!(
        "the bank {} bytes, SHA-256 {}..., its {} instruments and {} notes bank.toml's, {joins} loops join",
        data.len(),
        &sha[..16],
        bank.instruments.len(),
        bank.notes.len()
    ))
}

/// A stream by its name in `built`, or a path.
fn stream_named(name: &str, built: &Path) -> Result<(PathBuf, Stream)> {
    let path = if name.ends_with(".gms") {
        PathBuf::from(name)
    } else {
        built.join(format!("{name}.gms"))
    };
    let bytes = fs::read(&path).with_context(|| format!("reading {}", path.display()))?;
    let s = Stream::read(&bytes).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    Ok((path, s))
}

fn render_cli(
    piece: &str,
    out: &Path,
    o: &Options,
    float: bool,
    trace: Option<&Path>,
    built: &Path,
    bank_path: &Path,
) -> Result<()> {
    let (path, s) = stream_named(piece, built)?;
    let bank = Bank::read(
        &fs::read(bank_path).with_context(|| format!("reading {}", bank_path.display()))?,
    )
    .map_err(|e| anyhow::anyhow!("{}: {e}", bank_path.display()))?;
    let round = if o.danger {
        if s.kind != StreamKind::Piece || s.danger.is_none() {
            bail!(
                "{}: no round is laid over it (it is no piece with danger notes)",
                path.display()
            );
        }
        Some(stream_named(&format!("danger-{}", s.units_per_bar), built)?.1)
    } else {
        None
    };
    let r = render::render(&s, round.as_ref(), &bank, o).map_err(|e| anyhow::anyhow!("{e}"))?;
    fs::write(out, wav(o.rate, &r.samples, float))
        .with_context(|| format!("writing {}", out.display()))?;
    if let Some(t) = trace {
        let mut csv =
            String::from("start,note,family,stands_for,ratio,step,hold,release,left,right\n");
        for v in &r.voices {
            let n = &bank.notes[v.note];
            csv += &format!(
                "{},{},{},{},{:.9},{:.12},{},{},{:.9},{:.9}\n",
                v.start,
                v.note,
                FAMILIES[usize::from(n.family)],
                n.stands_for,
                v.ratio,
                v.step,
                v.hold.map_or(String::new(), |h| h.to_string()),
                v.release,
                v.left,
                v.right
            );
        }
        fs::write(t, csv)?;
    }
    let peak = r.samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    println!(
        "{}: {} at {} Hz, {:.3} s; peak {:.2} dBFS; passes begin at {:?}; close {:?}, end {:?} \
         (samples, {} s of silence first); {} notes, {} voices taken, {} dropped, {} at once at the \
         most; fingerprint {:016x}",
        out.display(),
        path.display(),
        o.rate,
        r.samples.len() as f64 / 2.0 / f64::from(o.rate),
        20.0 * f64::from(peak.max(1e-9)).log10(),
        r.passes,
        r.close,
        r.end,
        o.pre_secs,
        r.notes,
        r.taken.len(),
        r.dropped,
        r.most,
        render::fingerprint(&r.samples)
    );
    Ok(())
}

/// Interleaved stereo as a WAV: 16-bit (the nearest, a half to even, as libsndfile writes) or
/// 32-bit float.
fn wav(rate: u32, samples: &[f32], float: bool) -> Vec<u8> {
    let (format, bits) = if float { (3u16, 32u16) } else { (1, 16) };
    let data = (samples.len() * usize::from(bits / 8)) as u32;
    let mut out = b"RIFF".to_vec();
    out.extend((36 + data).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(format.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2 * u32::from(bits / 8)).to_le_bytes());
    out.extend((2 * bits / 8).to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend(data.to_le_bytes());
    for &s in samples {
        if float {
            out.extend(s.to_le_bytes());
        } else {
            let v = (f64::from(s) * 32_767.0)
                .round_ties_even()
                .clamp(-32_768.0, 32_767.0) as i16;
            out.extend(v.to_le_bytes());
        }
    }
    out
}
