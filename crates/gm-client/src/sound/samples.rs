//! The recorded sounds (SOUND.md 2.3): the bank's takes, decoded before any of them is
//! played, and which take of a sound comes next. Until the bank has come, and without one,
//! every line plays its patch.
//!
//! The one rule is speed (the director, 2027-01-02: "it just needs to be as fast as it was
//! there"): a take is decoded whole, off the frame's thread and off the device's, before the
//! first beat may name it; starting one is then what starting a patch is. Natively a thread
//! of its own reads and decodes the bank as the program starts; in a browser the page fetches
//! it behind a session's first files and the browser decodes it on a thread of its own
//! (`samples_web.rs`).

use gm_model::sound::bank::{Table, next_take};

/// What the frame knows of the recorded sounds.
#[derive(Default)]
pub struct Recorded {
    /// The bank's tables, once every take of it can be played.
    table: Option<Table>,
    /// The place among its takes each sound last played (`u8::MAX`: none yet).
    last: Vec<u8>,
    /// Takes started, for the report.
    pub played: u32,
    /// Somebody said where the bank is: this sound plays it when it comes.
    #[cfg(not(target_arch = "wasm32"))]
    pub wanted: bool,
    #[cfg(target_arch = "wasm32")]
    pub web: super::samples_web::Fetching,
}

impl Recorded {
    /// The bank has come, every take decoded.
    pub fn come(&mut self, table: Table) {
        self.last = vec![u8::MAX; table.sounds.len()];
        self.table = Some(table);
    }

    pub fn table(&self) -> Option<&Table> {
        self.table.as_ref()
    }

    /// The take `sound` plays now, a number of the bank's, never the one it played before
    /// (`turn`: another number at every sound started).
    pub fn take(&mut self, sound: u16, turn: u32) -> Option<u16> {
        let takes = &self.table.as_ref()?.sounds.get(usize::from(sound))?.takes;
        let last = self.last.get_mut(usize::from(sound))?;
        *last = next_take(takes.len(), *last, turn);
        self.played += 1;
        takes.get(usize::from(*last)).copied()
    }

    /// A take as the trace names it: its sound and its number in the bank (`fire_hit#12`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn name(&self, sound: u16, take: u16) -> String {
        let sound = self
            .table
            .as_ref()
            .and_then(|t| t.sounds.get(usize::from(sound)));
        format!("{}#{take}", sound.map_or("?", |s| s.name.as_str()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[cfg(test)]
pub use native::Bank;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{BankRef, bank, fetch, load};

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::sync::OnceLock;

    use super::Table;

    /// The bank decoded: kept for the program's life, so that the mixer's callback reads a
    /// take without a lock.
    pub struct Bank {
        pub table: Table,
        /// Every take's samples, in the bank's order, 16 bits each as the patches are held.
        pub takes: Vec<Vec<i16>>,
    }

    static BANK: OnceLock<Bank> = OnceLock::new();

    /// The bank, once it is decoded.
    pub fn bank() -> Option<&'static Bank> {
        BANK.get()
    }

    /// The installation's bank under `assets`, read and decoded here (some 0.4 s).
    pub fn load(assets: &Path) -> Result<&'static Bank, String> {
        if let Some(b) = BANK.get() {
            return Ok(b);
        }
        let path = assets.join("samples/samples.gsb");
        let data = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let read = read(&data).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(BANK.get_or_init(|| read))
    }

    /// The same on a thread of its own: the frame finds it in [`bank`] when it is there.
    pub fn fetch(assets: PathBuf) {
        let loading = move || {
            let began = std::time::Instant::now();
            match load(&assets) {
                Ok(b) => log::info!(
                    "recorded sounds: {} takes decoded in {} ms, {} bytes held",
                    b.takes.len(),
                    began.elapsed().as_millis(),
                    b.held()
                ),
                Err(e) => log::warn!("recorded sounds: none, the patches play ({e})"),
            }
        };
        let thread = std::thread::Builder::new().name("samples".to_string());
        if let Err(e) = thread.spawn(loading) {
            log::warn!("recorded sounds: none, the patches play ({e})");
        }
    }

    impl Bank {
        pub fn held(&self) -> usize {
            self.takes.iter().map(|t| 2 * t.len()).sum()
        }
    }

    pub fn read(data: &[u8]) -> Result<Bank, String> {
        let table = Table::read(data)?;
        let mut takes = Vec::with_capacity(table.takes.len());
        for (i, take) in table.takes.iter().enumerate() {
            let samples = decode(&table.stream(data, i), table.rate, take.samples as usize);
            takes.push(samples.map_err(|e| format!("take {i}: {e}"))?);
        }
        Ok(Bank { table, takes })
    }

    /// An Ogg Vorbis stream of one channel, no more than the `samples` its table says (the
    /// codec's last block runs on past the end).
    fn decode(stream: &[u8], rate: u32, samples: usize) -> Result<Vec<i16>, String> {
        let said = |e: lewton::VorbisError| e.to_string();
        let mut r =
            lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(stream)).map_err(said)?;
        let (channels, own) = (r.ident_hdr.audio_channels, r.ident_hdr.audio_sample_rate);
        if (channels, own) != (1, rate) {
            return Err(format!("{channels} channels at {own} Hz"));
        }
        let mut out = Vec::with_capacity(samples);
        while out.len() < samples {
            let Some(packet) = r.read_dec_packet_itl().map_err(said)? else {
                break;
            };
            out.extend_from_slice(&packet);
        }
        out.truncate(samples);
        out.shrink_to_fit();
        Ok(out)
    }

    /// The bank as a command carries it (compared by where it is).
    #[derive(Clone, Copy)]
    pub struct BankRef(pub &'static Bank);

    impl PartialEq for BankRef {
        fn eq(&self, other: &BankRef) -> bool {
            std::ptr::eq(self.0, other.0)
        }
    }

    impl std::fmt::Debug for BankRef {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("Bank")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::manifest::Manifest;

    fn assets() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    /// The level of each 5 ms of a take over 20 ms, full scale 1.
    fn levels(take: &[i16]) -> Vec<f32> {
        let level = |at: usize| {
            let w = &take[at..(at + 960).min(take.len())];
            (w.iter()
                .map(|s| (f32::from(*s) / 32_767.0).powi(2))
                .sum::<f32>()
                / 960.0)
                .sqrt()
        };
        (0..take.len()).step_by(240).map(level).collect()
    }

    /// The repository's bank decodes: every take as long as its table says, one that is heard,
    /// begins at nothing (no click), and is loud no later than its row says; and it is under
    /// its budgets (SOUND.md 8).
    #[test]
    fn every_take_of_the_bank_decodes_and_comes_at_once() {
        let began = std::time::Instant::now();
        let bank = load(&assets()).expect("the bank");
        println!(
            "{} takes, {} bytes held, decoded in {} ms",
            bank.takes.len(),
            bank.held(),
            began.elapsed().as_millis()
        );
        let budgets = std::fs::read_to_string(assets().join("../budgets.toml")).unwrap();
        let held = budgets
            .lines()
            .find_map(|l| l.strip_prefix("max_samples_held_bytes = "))
            .and_then(|l| l.split_whitespace().next()?.parse::<usize>().ok())
            .expect("the budget");
        assert!(bank.held() <= held, "{} of {held}", bank.held());
        let table = gm_content::samples::Samples::load_dir(&assets().join("content")).unwrap();
        for s in &bank.table.sounds {
            let row = table.get(&s.name).expect("a row of the table");
            for (i, take) in s.takes.iter().map(|t| (t, &bank.takes[usize::from(*t)])) {
                let said = bank.table.takes[usize::from(*i)].samples as usize;
                assert_eq!(take.len(), said, "{}#{i}", s.name);
                assert!(take[0].abs() < 330, "{}#{i} begins at {}", s.name, take[0]);
                let levels = levels(take);
                let top = levels.iter().copied().fold(0.0, f32::max);
                assert!(top > 0.01, "{}#{i} is silent", s.name);
                let loud = levels.iter().position(|l| *l >= top * 0.316).unwrap() * 5;
                let rise = row.of.iter().filter_map(|o| table.get(o));
                let rise = rise.map(|r| r.rise_ms).fold(row.rise_ms, u32::max) as usize;
                assert!(loud <= rise + 15, "{}#{i}: {loud} ms of {rise}", s.name);
            }
        }
    }

    /// Every recorded sound the content's lines name is in the bank (the two are built
    /// apart: one from the tables, one from the recordings).
    #[test]
    fn the_bank_has_every_sound_the_manifest_names() {
        let manifest = std::fs::read(assets().join("built/content/manifest.gmc")).unwrap();
        let manifest = Manifest::decode(&manifest).unwrap();
        let bank = load(&assets()).expect("the bank");
        assert!(!manifest.samples.is_empty());
        for name in &manifest.samples {
            assert!(bank.table.find(name).is_some(), "{name}");
        }
    }

    /// SOUND.md 2.3: a sound's takes turn, none twice running, and each is counted.
    #[test]
    fn a_sound_turns_between_its_takes() {
        let bank = load(&assets()).expect("the bank");
        let mut r = Recorded::default();
        assert_eq!(r.take(0, 1), None, "no bank yet");
        r.come(bank.table.clone());
        let sound = bank.table.find("fire_hit").unwrap();
        let takes = &bank.table.sounds[usize::from(sound)].takes;
        let heard: Vec<u16> = (0..60).map(|i| r.take(sound, i).unwrap()).collect();
        assert!(heard.windows(2).all(|w| w[0] != w[1]), "{heard:?}");
        assert!(takes.iter().all(|t| heard.contains(t)));
        assert_eq!(r.played, 60);
        assert!(r.name(sound, heard[0]).starts_with("fire_hit#"));
    }

    /// A file that is no bank, or a take that is no stream, is a sentence and no panic.
    #[test]
    fn a_damaged_bank_is_refused() {
        let data = std::fs::read(assets().join("samples/samples.gsb")).unwrap();
        assert!(native::read(&data[..data.len() / 2]).is_err());
        assert!(native::read(b"GSB1").is_err());
        let mut bad = data.clone();
        let middle = bad.len() - 400_000;
        bad[middle..middle + 64].fill(0xa5);
        let refused = native::read(&bad).map(|b| b.takes.len());
        assert!(refused.is_err(), "{refused:?}");
    }
}
