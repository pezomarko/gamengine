//! `gm-tools samples` (SOUND.md 2.3): the bank of recorded sounds built from its table
//! (`assets/content/samples.toml`) and the finished recordings, and checked against the two.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use gm_content::samples::{SampleRow, Samples};
use gm_model::sound::bank::{Sound, Table, Written, write};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The takes' rate: the device's own, so that a take at its own pitch is played sample for
/// sample.
const RATE: u32 = 48_000;
/// The encoder's quality (libvorbis, -1 to 10): about 82 kbit/s of one channel.
const QUALITY: &str = "5";
/// A take is loud where it first comes this near its loudest 20 ms, in dB.
const LOUD_DB: f64 = 10.0;

#[derive(Subcommand)]
pub enum SamplesCmd {
    /// Cut and pack the takes the table names out of the finished recordings (WAV, one
    /// channel, 48,000 Hz, 16 bits). Needs ffmpeg with libvorbis.
    Bank {
        /// Where the recordings are, `KEY-tN.wav`; several are searched in this order.
        #[arg(long, required = true)]
        masters: Vec<PathBuf>,
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
        #[arg(long, default_value = "assets/samples")]
        out: PathBuf,
    },
    /// The bank is its table's: its sounds, their takes, and the pin written with it.
    Check {
        #[arg(long, default_value = "assets/content")]
        content: PathBuf,
        #[arg(long, default_value = "assets/samples")]
        bank: PathBuf,
    },
}

pub fn run(cmd: SamplesCmd) -> Result<()> {
    match cmd {
        SamplesCmd::Bank {
            masters,
            content,
            out,
        } => bank(&masters, &content, &out),
        SamplesCmd::Check { content, bank } => {
            println!("samples check: OK ({})", check(&content, &bank)?);
            Ok(())
        }
    }
}

/// What `bank` writes beside the bank: what it is, and which recording each take was.
#[derive(Serialize, Deserialize)]
struct Pin {
    form: String,
    encoder: String,
    bytes: usize,
    sha256: String,
    /// Samples of all the takes: what a native client holds, two bytes each.
    samples: usize,
    #[serde(rename = "take")]
    takes: Vec<PinnedTake>,
}

#[derive(Serialize, Deserialize)]
struct PinnedTake {
    name: String,
    samples: u32,
    /// The finished recording it was cut from.
    master_sha256: String,
}

fn hex(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn table(content: &Path) -> Result<Samples> {
    Samples::load_dir(content).map_err(|p| anyhow::anyhow!("{}", p.join("\n")))
}

/// The samples of a WAV of one channel, 16 bits, at [`RATE`].
fn wav(data: &[u8]) -> Result<Vec<i16>> {
    ensure!(
        data.len() > 12 && &data[..4] == b"RIFF" && &data[8..12] == b"WAVE",
        "not a WAV"
    );
    let (mut at, mut form) = (12, None);
    while at + 8 <= data.len() {
        let n = u32::from_le_bytes(data[at + 4..at + 8].try_into()?) as usize;
        let body = &data[at + 8..(at + 8 + n).min(data.len())];
        match &data[at..at + 4] {
            b"fmt " if body.len() >= 16 => {
                let u16_at = |p: usize| u16::from_le_bytes([body[p], body[p + 1]]);
                let rate = u32::from_le_bytes(body[4..8].try_into()?);
                form = Some((u16_at(2), rate, u16_at(14)));
            }
            b"data" => {
                ensure!(
                    form == Some((1, RATE, 16)),
                    "{form:?} (channels, rate, bits): one channel, {RATE} Hz, 16 bits are wanted"
                );
                let pairs = body.chunks_exact(2);
                return Ok(pairs.map(|c| i16::from_le_bytes([c[0], c[1]])).collect());
            }
            _ => {}
        }
        at += 8 + n + n % 2;
    }
    bail!("a WAV without samples")
}

/// The sample a take is loud from: where its level over 20 ms, every 5 ms, first comes
/// within [`LOUD_DB`] of its greatest.
fn loud_from(x: &[i16]) -> usize {
    let (hop, window) = (RATE as usize / 200, RATE as usize / 50);
    let power = |at: usize| -> f64 {
        let w = &x[at..(at + window).min(x.len())];
        w.iter().map(|&s| f64::from(s) * f64::from(s)).sum()
    };
    let levels: Vec<f64> = (0..x.len()).step_by(hop).map(power).collect();
    let top = levels.iter().copied().fold(0.0, f64::max);
    let near = top * 10f64.powf(-LOUD_DB / 10.0);
    levels.iter().position(|p| *p >= near).unwrap_or(0) * hop
}

/// A recording as the bank has it: no more than the row's `rise_ms` before it is loud (what
/// is before is cut, and the cut faded in over half of that), no longer than its `secs`
/// (faded out over the last fifth).
fn cut(x: &[i16], row: &SampleRow) -> Vec<i16> {
    let per_ms = RATE as usize / 1000;
    let rise = row.rise_ms as usize * per_ms;
    let start = loud_from(x).saturating_sub(rise);
    let mut out = x[start..].to_vec();
    let half_cosine = |i: usize, n: usize| -> f64 {
        0.5 - 0.5 * (std::f64::consts::PI * (i as f64 + 0.5) / n as f64).cos()
    };
    if start > 0 {
        let fade = (rise / 2).max(1);
        for (i, s) in out.iter_mut().take(fade).enumerate() {
            *s = (f64::from(*s) * half_cosine(i, fade)).round() as i16;
        }
    }
    if let Some(secs) = row.secs {
        let most = (secs * RATE as f32) as usize;
        if out.len() > most {
            out.truncate(most);
            let fade = (most / 5).max(1);
            for (i, s) in out.iter_mut().rev().take(fade).enumerate() {
                *s = (f64::from(*s) * half_cosine(i, fade)).round() as i16;
            }
        }
    }
    out
}

/// A take encoded: Ogg Vorbis by ffmpeg's libvorbis, with nothing in it that differs from
/// one run to the next (so that the bank's common head is common, and the bank is the same
/// bytes from the same recordings and the same encoder).
fn encode(x: &[i16]) -> Result<Vec<u8>> {
    let rate = RATE.to_string();
    let mut child = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-f", "s16le", "-ar", &rate])
        .args(["-ac", "1", "-i", "pipe:0", "-map_metadata", "-1"])
        .args(["-fflags", "+bitexact", "-flags:a", "+bitexact"])
        .args(["-c:a", "libvorbis", "-q:a", QUALITY])
        .args(["-serial_offset", "1", "-page_duration", "10000000"])
        .args(["-f", "ogg", "pipe:1"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .context("running ffmpeg (with libvorbis)")?;
    let pcm: Vec<u8> = x.iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut stdin = child.stdin.take().context("ffmpeg's input")?;
    let mut out = Vec::new();
    std::thread::scope(|s| -> Result<()> {
        // (Written beside the read: either pipe full would stop both.)
        let sent = s.spawn(move || stdin.write_all(&pcm));
        child
            .stdout
            .take()
            .context("ffmpeg's output")?
            .read_to_end(&mut out)?;
        sent.join()
            .map_err(|_| anyhow::anyhow!("writing to ffmpeg"))??;
        Ok(())
    })?;
    ensure!(child.wait()?.success(), "ffmpeg failed");
    Ok(out)
}

/// The table's sounds with their takes' numbers, and every take once with the row that cuts
/// it, in the table's order.
fn plan(t: &Samples) -> Result<(Vec<Sound>, Vec<(String, &SampleRow)>)> {
    let mut takes: Vec<(String, &SampleRow)> = Vec::new();
    for row in &t.rows {
        for name in &row.takes {
            ensure!(
                !takes.iter().any(|(n, _)| n == name),
                "{name} is a take of two samples: the second is `of` the first"
            );
            takes.push((name.clone(), row));
        }
    }
    let number = |name: &String| takes.iter().position(|(n, _)| n == name);
    let sounds = t
        .rows
        .iter()
        .map(|row| Sound {
            name: row.key.clone(),
            takes: t
                .takes(row)
                .iter()
                .filter_map(number)
                .map(|n| n as u16)
                .collect(),
        })
        .collect();
    Ok((sounds, takes))
}

fn bank(masters: &[PathBuf], content: &Path, out: &Path) -> Result<()> {
    let t = table(content)?;
    let (sounds, takes) = plan(&t)?;
    let (mut streams, mut pinned) = (Vec::new(), Vec::new());
    for (name, row) in &takes {
        let file = masters
            .iter()
            .map(|d| d.join(format!("{name}.wav")))
            .find(|p| p.exists())
            .with_context(|| format!("no {name}.wav in the --masters given"))?;
        let bytes = fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
        let whole = wav(&bytes).with_context(|| file.display().to_string())?;
        let kept = cut(&whole, row);
        ensure!(!kept.is_empty(), "{name}: nothing is left of it");
        streams.push((
            encode(&kept).with_context(|| name.clone())?,
            kept.len() as u32,
        ));
        pinned.push(PinnedTake {
            name: name.clone(),
            samples: kept.len() as u32,
            master_sha256: hex(&bytes),
        });
    }
    let written: Vec<Written> = streams
        .iter()
        .map(|(s, n)| Written {
            stream: s,
            samples: *n,
        })
        .collect();
    let data = write(RATE, &written, &sounds).map_err(|e| anyhow::anyhow!(e))?;
    let pin = Pin {
        form: format!("GSB1: Ogg Vorbis, one channel, {RATE} Hz, quality {QUALITY}"),
        encoder: encoder()?,
        bytes: data.len(),
        sha256: hex(&data),
        samples: pinned.iter().map(|p| p.samples as usize).sum(),
        takes: pinned,
    };
    fs::create_dir_all(out)?;
    fs::write(out.join("samples.gsb"), &data)?;
    let head = "# The bank of recorded sounds (SOUND.md 2.3): written by `gm-tools samples bank` from\n\
                # assets/content/samples.toml and the recordings, never edited by hand.\n\n";
    fs::write(
        out.join("bank.toml"),
        format!("{head}{}", toml::to_string(&pin)?),
    )?;
    println!("samples bank: {}", check(content, out)?);
    Ok(())
}

/// The encoder, as it names itself.
fn encoder() -> Result<String> {
    let said = Command::new("ffmpeg").arg("-version").output()?;
    let said = String::from_utf8_lossy(&said.stdout).to_string();
    let first = said.lines().next().unwrap_or_default();
    let name: Vec<&str> = first.split_whitespace().take(3).collect();
    Ok(format!("{}, libvorbis", name.join(" ")))
}

/// Whether the bank is its table's, in a line; every difference in a sentence otherwise.
pub fn check(content: &Path, dir: &Path) -> Result<String> {
    let t = table(content)?;
    let (sounds, takes) = plan(&t)?;
    let file = dir.join("samples.gsb");
    let data = fs::read(&file).with_context(|| format!("reading {}", file.display()))?;
    let bank = Table::read(&data).map_err(|e| anyhow::anyhow!("{}: {e}", file.display()))?;
    let pin: Pin = toml::from_str(&fs::read_to_string(dir.join("bank.toml"))?)?;
    let again = "run `gm-tools samples bank`";
    let mut bad = Vec::new();
    if (pin.sha256.as_str(), pin.bytes) != (hex(&data).as_str(), data.len()) {
        bad.push(format!(
            "samples.gsb is not the one bank.toml pins: {again}"
        ));
    }
    let pinned: Vec<&str> = pin.takes.iter().map(|t| t.name.as_str()).collect();
    let named: Vec<&str> = takes.iter().map(|(n, _)| n.as_str()).collect();
    if pinned != named {
        let differ: Vec<&&str> = pinned
            .iter()
            .filter(|n| !named.contains(n))
            .chain(named.iter().filter(|n| !pinned.contains(n)))
            .collect();
        bad.push(format!(
            "samples.toml names other takes than the bank holds ({differ:?}): {again}"
        ));
    }
    if bank.sounds != sounds {
        let have: BTreeMap<&str, &Vec<u16>> = bank
            .sounds
            .iter()
            .map(|s| (s.name.as_str(), &s.takes))
            .collect();
        let differ: Vec<&str> = sounds
            .iter()
            .filter(|s| have.get(s.name.as_str()) != Some(&&s.takes))
            .map(|s| s.name.as_str())
            .collect();
        bad.push(format!(
            "samples.toml's sounds are not the bank's ({differ:?}): {again}"
        ));
    }
    ensure!(
        bad.is_empty(),
        "samples check: FAILED\n  {}",
        bad.join("\n  ")
    );
    Ok(format!(
        "{} sounds, {} takes, {:.1} s, {} bytes; {} bytes held decoded at 16 bits",
        bank.sounds.len(),
        bank.takes.len(),
        bank.samples() as f64 / f64::from(bank.rate),
        data.len(),
        2 * bank.samples()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    /// The bank in the repository is its table's (SOUND.md 2.3).
    #[test]
    fn the_bank_is_its_table() {
        let said = check(&assets().join("content"), &assets().join("samples"));
        println!("{}", said.expect("the bank is its table's"));
    }

    fn row(rise_ms: u32, secs: Option<f32>) -> SampleRow {
        SampleRow {
            key: "a".to_string(),
            takes: vec!["a-t1".to_string()],
            of: Vec::new(),
            rise_ms,
            secs,
        }
    }

    /// "As fast as it was": a take that swells for a second before it is loud is cut to its
    /// row's rise; one that is loud at once is kept as it is, to the sample.
    #[test]
    fn a_slow_beginning_is_cut_and_a_sharp_one_is_not() {
        let tone = |i: usize| (i as f64 * 0.2).sin();
        let slow: Vec<i16> = (0..96_000)
            .map(|i| (tone(i) * 20_000.0 * (i as f64 / 48_000.0).min(1.0)) as i16)
            .collect();
        assert!(loud_from(&slow) > 12_000, "{}", loud_from(&slow));
        let quick = cut(&slow, &row(40, None));
        assert!(loud_from(&quick) <= 48 * 50, "{}", loud_from(&quick));
        assert_eq!(quick[0], 0, "no step where it was cut");
        let sharp: Vec<i16> = (0..48_000)
            .map(|i| (tone(i + 8) * 20_000.0 * (-(i as f64) / 9_000.0).exp()) as i16)
            .collect();
        assert_eq!(cut(&sharp, &row(40, None)), sharp);
        let short = cut(&sharp, &row(40, Some(0.25)));
        assert_eq!(
            (short.len(), short.last().map(|s| s.abs() < 4)),
            (12_000, Some(true))
        );
    }

    /// A take named by no recording, and a take of two sounds, are refused by name.
    #[test]
    fn a_take_of_two_sounds_is_refused() {
        let t = Samples::load_str(
            "[[sample]]\nkey = \"a\"\ntakes = [\"x-t1\"]\n[[sample]]\nkey = \"b\"\ntakes = [\"x-t1\"]\n",
        )
        .unwrap();
        assert!(plan(&t).unwrap_err().to_string().contains("x-t1"));
    }
}
