//! A land in a browser (WORLD.md 8, "The land in a browser"): its files fetched from the
//! page's origin, where a native client reads them from a directory. The manifest comes
//! once; each tile is its own file, asked for at an address that carries the manifest's
//! hash of it (`tiles/c3_r-2.gmlt?h=...`), so the browser's cache keeps it for good and can
//! never hand an old tile to a new manifest (review RW1); what comes is checked by
//! `Manifest::tile_from`, the one checker of a tile's bytes, before it is read. A piece's
//! map and light come when the stream asks for them, checked by `Manifest::piece_from`.
//! What failed once (an HTTP error, bytes that are not the manifest's) is asked of the
//! site again, not of the cache (`reload`): the cache keeps an error as it keeps a file,
//! and `force-cache` handed it back at every ask, on every visit (review RV7).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Mutex;

use gm_land::file;
use gm_land::land::{LandError, MANIFEST, Manifest, fnv1a64, piece_files, tile_file};

/// Tiles asked for at once: a browser opens six connections to one origin.
pub const IN_FLIGHT: usize = 6;
/// A tile that failed to come is asked for again after this many seconds; until then it
/// is a wall where it lies. One that fails again waits twice as long, up to
/// `RETRY_MOST_SECS` (review RV7, finding 6: every 4 s for ever), well inside a placed body's
/// 30 s wait (review RV11, finding 10: at 60 s a site back after 61 s was asked at 120 s,
/// as the zone's kick came).
pub const RETRY_SECS: f64 = 4.0;
pub const RETRY_MOST_SECS: f64 = 16.0;

/// Where the page keeps a land's files: `<assets>/lands/<name>`.
pub fn base(assets: &str, name: &str) -> String {
    format!("{assets}/lands/{name}")
}

/// A land's manifest and the tiles' bytes that have come and wait to be read, in place of
/// a native client's directory (`gm_land::LandDir`): the stream asks it the same things.
pub struct Files {
    pub manifest: Manifest,
    /// The FNV-1a 64 of the manifest's bytes: the land's hash (WORLD.md 14).
    pub hash: u64,
    base: String,
    /// The bytes of tiles that have come and are not read yet.
    came: Mutex<HashMap<[i32; 2], Vec<u8>>>,
    /// The tiles that failed to come, with why and when they may be asked again (seconds
    /// of the page's clock), and the wait the next failure of each would have.
    failed: Mutex<HashMap<[i32; 2], (String, f64)>>,
    /// (Whole seconds: a map of the kind the drawing has already, no new code for it.)
    waits: Mutex<HashMap<[i32; 2], u32>>,
    /// The tiles that failed once, in any way: asked of the site the next time.
    reload: Mutex<HashSet<[i32; 2]>>,
}

/// Seconds of the page's clock.
pub fn now() -> f64 {
    js_sys::Date::now() / 1000.0
}

impl Files {
    /// The land `name` from the page's origin: its manifest fetched and read. `wanted` is
    /// the hash a zone told: a manifest of another hash is refused with a sentence.
    pub async fn open(assets: &str, name: &str, wanted: Option<u64>) -> Result<Files, String> {
        let base = base(assets, name);
        // The manifest's own address carries the hash a zone told (its file is that hash's
        // for good); offline the cache is asked to check it with the site (one entry, not
        // one a visit as an address with the time made: review RV7, finding 9).
        let url = match wanted {
            Some(h) => format!("{base}/{MANIFEST}?h={h:016x}"),
            None => format!("{base}/{MANIFEST}"),
        };
        // Not for ever (review RV7, finding 5): a map's fetch waits 45 s, the manifest so.
        let fetching = async {
            if wanted.is_some() {
                crate::web::fetch_bytes(&url).await
            } else {
                crate::web::fetch_checked(&url).await
            }
        };
        let bytes = crate::web::timeout_ms(45_000, fetching)
            .await
            .unwrap_or_else(|| Err(format!("{url}: no answer in 45 s")))?
            .ok_or_else(|| format!("{url}: no such land on this site"))?;
        let hash = fnv1a64(&bytes);
        if let Some(h) = wanted.filter(|&h| h != hash) {
            return Err(format!(
                "the zone's land has the hash {h:016x} and the site's land {name} has {hash:016x}: another build of the land"
            ));
        }
        let (manifest, _) = Manifest::from_bytes(&bytes).map_err(|e| format!("{url}: {e}"))?;
        Ok(Files {
            manifest,
            hash,
            base,
            came: Mutex::default(),
            failed: Mutex::default(),
            waits: Mutex::default(),
            reload: Mutex::default(),
        })
    }

    /// A tile's address: its file's, with the manifest's hash of it.
    pub fn tile_url(&self, at: [i32; 2]) -> Option<String> {
        let entry = self.manifest.tiles.iter().find(|t| t.at == at)?;
        Some(format!(
            "{}/{}?h={:016x}",
            self.base,
            tile_file(at),
            entry.file.hash
        ))
    }

    /// The tile at `at` from the bytes that came, checked as every tile is
    /// (`Manifest::tile_from`); a tile that failed to come is refused with why, and one
    /// that has not come yet with a sentence that says so (the stream reads only what has
    /// come or failed: `ready`).
    pub fn tile(&self, at: [i32; 2]) -> Result<file::Read, LandError> {
        let path = tile_file(at);
        if let Some((why, _)) = self.failed.lock().expect("the failed tiles").get(&at) {
            return Err(LandError::Read {
                path,
                error: why.clone(),
            });
        }
        let bytes = self.came.lock().expect("the tiles that came").remove(&at);
        match bytes {
            // Bytes that are not the manifest's are a tile that failed to come: a wall
            // where it lies, asked for again after the pause, of the site (review RV7).
            Some(bytes) => match self.manifest.tile_from(at, &bytes) {
                Ok(read) => {
                    self.waits.lock().expect("the waits").remove(&at);
                    Ok(read)
                }
                Err(e) => {
                    self.failed_now(at, e.to_string());
                    Err(e)
                }
            },
            None => Err(LandError::Read {
                path,
                error: "it has not come yet".into(),
            }),
        }
    }

    /// The bytes that came and are not read let go, but for the tiles `keep` names (a plan
    /// that dropped a job leaves its tiles' bytes in the module's memory for nothing:
    /// review RV7, finding 9; the browser's cache keeps them).
    pub fn keep_came(&self, keep: impl Fn([i32; 2]) -> bool) {
        self.came
            .lock()
            .expect("the tiles that came")
            .retain(|at, _| keep(*at));
    }

    /// Whether the bytes of the tile at `at` have come and are not read yet.
    pub fn came(&self, at: [i32; 2]) -> bool {
        self.came
            .lock()
            .expect("the tiles that came")
            .contains_key(&at)
    }

    /// Whether the tile at `at` has come (and is not read yet) or failed to come.
    pub fn ready(&self, at: [i32; 2]) -> bool {
        self.came
            .lock()
            .expect("the tiles that came")
            .contains_key(&at)
            || self
                .failed
                .lock()
                .expect("the failed tiles")
                .contains_key(&at)
    }

    /// What came for `at`: its bytes, or why it did not.
    pub fn arrived(&self, at: [i32; 2], got: Result<Vec<u8>, String>) {
        match got {
            Ok(bytes) => {
                self.failed.lock().expect("the failed tiles").remove(&at);
                self.came
                    .lock()
                    .expect("the tiles that came")
                    .insert(at, bytes);
            }
            Err(why) => self.failed_now(at, why),
        }
    }

    /// The tile at `at` failed (it did not come, or its bytes are not the manifest's): a
    /// wall where it lies, asked for again of the site after its wait, each failure
    /// waiting twice as long as the last, `RETRY_MOST_SECS` at the most.
    fn failed_now(&self, at: [i32; 2], why: String) {
        let wait = {
            let mut waits = self.waits.lock().expect("the waits");
            let wait = waits
                .get(&at)
                .map_or(RETRY_SECS, |&w| (w as f64 * 2.0).min(RETRY_MOST_SECS));
            waits.insert(at, wait as u32);
            wait
        };
        log::warn!(
            "the land's tile {at:?}: {why}; a wall where it lies, asked for again in {wait:.0} s"
        );
        self.reload.lock().expect("the tiles to reload").insert(at);
        self.failed
            .lock()
            .expect("the failed tiles")
            .insert(at, (why, now() + wait));
    }

    /// Whether a tile failed to come long enough ago to be asked for again; if so it is
    /// forgotten (asked for as one never asked).
    pub fn retry(&self, at: [i32; 2]) -> bool {
        let mut failed = self.failed.lock().expect("the failed tiles");
        match failed.get(&at) {
            Some(&(_, again)) if now() >= again => {
                failed.remove(&at);
                true
            }
            Some(_) => false,
            None => true,
        }
    }

    /// Whether the tile at `at` failed to come and waits to be asked for again.
    pub fn failing(&self, at: [i32; 2]) -> bool {
        self.failed
            .lock()
            .expect("the failed tiles")
            .contains_key(&at)
    }

    /// Whether the tile at `at` failed once and is to be asked of the site (and forgotten).
    fn take_reload(&self, at: [i32; 2]) -> bool {
        self.reload.lock().expect("the tiles to reload").remove(&at)
    }

    /// A piece's map and light fetched and checked (`Manifest::piece_from`); of the site,
    /// not of the cache, with `reload` (a piece that failed once).
    pub async fn piece(&self, name: &str, reload: bool) -> Result<gm_land::Piece, String> {
        let entry = self
            .manifest
            .pieces
            .iter()
            .find(|p| p.name == name)
            .ok_or_else(|| format!("the land lists no piece {name}"))?;
        let [bsp_path, lit_path] = piece_files(name);
        let bsp_url = format!("{}/{bsp_path}?h={:016x}", self.base, entry.bsp.hash);
        let (bsp, _) = immutable(&bsp_url, reload).await?;
        let lit = match entry.lit {
            Some(lit) => {
                let url = format!("{}/{lit_path}?h={:016x}", self.base, lit.hash);
                Some(immutable(&url, reload).await?.0)
            }
            None => None,
        };
        self.manifest
            .piece_from(name, &bsp, lit.as_deref())
            .map_err(|e| e.to_string())
    }
}

/// How the site has answered a land's files lately: asks in a row that brought nothing,
/// the site's own wait and until when nothing is asked of it, when it last answered
/// (seconds of the page's clock). One pause for the site, not one a tile (review RV9,
/// finding 1: a site gone down under an open page was asked 45 times a second).
#[derive(Default)]
struct Site {
    misses: u32,
    wait: f64,
    until: f64,
    answered: f64,
}

/// Asks in a row with nothing back before the site is let rest: a round of the six.
const SITE_MISSES: u32 = IN_FLIGHT as u32;

thread_local! {
    static SITE: RefCell<Site> = RefCell::default();
}

/// What an ask of the site came to: a file (it answers: everything is asked again as
/// before), or nothing (after a round of nothing it rests, twice as long each time, a
/// minute at most, and is then probed with one ask).
fn site_answered(came: bool) {
    SITE.with(|s| {
        let mut s = s.borrow_mut();
        let now = now();
        if came {
            *s = Site {
                answered: now,
                ..Site::default()
            };
            return;
        }
        s.misses += 1;
        if s.misses >= SITE_MISSES && now >= s.until {
            s.wait = if s.wait == 0.0 {
                RETRY_SECS
            } else {
                (s.wait * 2.0).min(RETRY_MOST_SECS)
            };
            s.until = now + s.wait;
            log::warn!(
                "the site answers none of the land's files: asked again in {:.0} s",
                s.wait
            );
        }
    });
}

/// Whether the site may be asked for another file with `flying` asked and not come: not
/// while it rests, and one at a time after (a probe).
pub fn site_ready(flying: usize) -> bool {
    SITE.with(|s| {
        let s = s.borrow();
        if now() < s.until {
            false
        } else {
            s.misses < SITE_MISSES || flying == 0
        }
    })
}

/// What the fetches of a land's files came to: how many, their bytes as read, and the
/// bytes that came over the network (none for what the browser's cache held).
#[derive(Clone, Copy, Debug, Default)]
pub struct Fetched {
    pub files: u32,
    pub bytes: u64,
    pub net_bytes: u64,
    pub failed: u32,
}

thread_local! {
    /// Every land file's fetch of the page, counted.
    static FETCHED: RefCell<Fetched> = RefCell::default();
}

/// What every fetch of a land's files has come to so far.
pub fn fetched() -> Fetched {
    FETCHED.with(|f| *f.borrow())
}

/// The bytes at `url`, whose address names its contents (a hash in it): the browser's
/// cache answers without asking the site when it has them (`force-cache`). With the bytes
/// that came over the network for them, from the page's resource timing (0 from the cache).
pub async fn immutable(url: &str, reload: bool) -> Result<(Vec<u8>, u64), String> {
    let mut got = crate::web::fetch_cached(url, reload).await;
    // A connection that failed (no answer of the site's: no status, no time limit) is
    // asked once more at once while the site answers other files (a page server's reset
    // is not a failed file), never while it is down (review RV9, finding 1: every ask
    // was two).
    if let Err(e) = &got
        && !e.contains(": HTTP ")
        && !e.contains("no answer in")
        && SITE.with(|s| now() - s.borrow().answered < 2.0)
    {
        crate::web::sleep_ms(250).await;
        got = crate::web::fetch_cached(url, true).await;
    }
    // (A status is the site's answer; no answer at all is what lets it rest.)
    site_answered(match &got {
        Ok(_) => true,
        Err(e) => e.contains(": HTTP "),
    });
    FETCHED.with(|f| {
        let mut f = f.borrow_mut();
        match &got {
            Ok((bytes, net)) => {
                f.files += 1;
                f.bytes += bytes.len() as u64;
                f.net_bytes += net;
            }
            Err(_) => f.failed += 1,
        }
    });
    got
}

/// What came for a tile: its bytes, or why they did not come.
type Came = ([i32; 2], Result<Vec<u8>, String>);

/// The tiles asked for and not come, and what has come for the stream to take.
#[derive(Default)]
pub struct Fetch {
    flying: HashSet<[i32; 2]>,
    inbox: Rc<RefCell<Vec<Came>>>,
}

impl Fetch {
    /// Whether `at` is asked for and not come.
    pub fn flying(&self, at: [i32; 2]) -> bool {
        self.flying.contains(&at)
    }

    /// Whether another tile can be asked for now.
    pub fn room(&self) -> bool {
        self.flying.len() < IN_FLIGHT && site_ready(self.flying.len())
    }

    /// Ask for the tile at `at` of `files` (it is listed, not come, not asked).
    pub fn ask(&mut self, files: &Files, at: [i32; 2]) {
        let Some(url) = files.tile_url(at) else {
            return;
        };
        self.flying.insert(at);
        let reload = files.take_reload(at);
        let inbox = self.inbox.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let got = immutable(&url, reload).await.map(|(bytes, _)| bytes);
            inbox.borrow_mut().push((at, got));
        });
    }

    /// What has come since the last frame, handed to `files`; how many.
    pub fn take(&mut self, files: &Files) -> usize {
        let came: Vec<_> = self.inbox.borrow_mut().drain(..).collect();
        let n = came.len();
        for (at, got) in came {
            self.flying.remove(&at);
            files.arrived(at, got);
        }
        n
    }
}

/// The tiles `ask` of `files` fetched, six at a time, before the first frame (a start):
/// each comes or fails into `files`.
pub async fn all(files: &Files, ask: &[[i32; 2]]) {
    let mut fetch = Fetch::default();
    let mut next = ask.iter().copied().filter(|&at| !files.ready(at));
    let mut left = true;
    loop {
        while left && fetch.room() {
            match next.next() {
                Some(at) => fetch.ask(files, at),
                None => left = false,
            }
        }
        fetch.take(files);
        if !left && fetch.flying.is_empty() {
            return;
        }
        crate::web::sleep_ms(1).await;
    }
}
