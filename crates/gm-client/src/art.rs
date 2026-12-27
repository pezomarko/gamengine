//! The world's tiles on the client (CONTENT.md 15): the pack's index and the files of it
//! that this client reads.
//!
//! A map's faces name their textures; a name the pack knows is a tile, drawn from its
//! files (`world::Surface::Tile`), and its faces wear its average colour until a file is
//! there. On a native client a file is read from the installation when a map first wears
//! it. In a browser (WEB.md 4.1) only the index is fetched before a map is built; the
//! renderer then asks for the map's files ([`stream`]) and they come in behind the frames:
//! from the browser's store or from the site, each held to the SHA-256 the index gives it,
//! the base chains first and then, where the device draws it, the level above. The
//! renderer takes each as it arrives ([`take_arrived`]), puts it on the GPU and keeps
//! nothing. [`progress`] is the number an interface shows.

use std::cell::RefCell;
use std::rc::Rc;

use gm_model::format::TextureFormat;
use gm_model::worldpack::{self, Pack, Tile};

/// Where the pack lies under the assets' root.
pub const DIR: &str = "built/content/world";

/// How much of a tile a client draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// The base chain: 256 a side.
    Base,
    /// The level above it as well: 512 a side.
    Hi,
}

impl Tier {
    pub fn side(self) -> u32 {
        match self {
            Tier::Base => worldpack::BASE_SIDE as u32,
            Tier::Hi => worldpack::HI_SIDE as u32,
        }
    }

    pub fn parse(s: &str) -> Option<Tier> {
        match s {
            "base" => Some(Tier::Base),
            "hi" => Some(Tier::Hi),
            _ => None,
        }
    }
}

/// The player's word on the world's detail (the settings' "the world's detail").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    /// By the device.
    #[default]
    Auto,
    Low,
    High,
}

impl Quality {
    pub fn of(setting: u8) -> Quality {
        match setting {
            1 => Quality::Low,
            2 => Quality::High,
            _ => Quality::Auto,
        }
    }
}

/// How much of what the map in front of the player wears is here: what an interface shows
/// while a world is still its flat colours. Bytes are the files' own, as the index has them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Files asked for, and those of them that are here.
    pub wanted: usize,
    pub arrived: usize,
    pub wanted_bytes: u64,
    pub arrived_bytes: u64,
    /// Of what is here this session, the bytes that came over the network and not from
    /// the browser's store (always nothing on a native client).
    pub fetched_bytes: u64,
    /// Files of the level above the base chain that are here.
    pub arrived_hi: usize,
}

impl Progress {
    /// From 0 to 1; 1 when nothing is asked for.
    pub fn fraction(&self) -> f32 {
        if self.wanted_bytes == 0 {
            1.0
        } else {
            (self.arrived_bytes as f32 / self.wanted_bytes as f32).min(1.0)
        }
    }

    pub fn done(&self) -> bool {
        self.arrived >= self.wanted
    }
}

#[derive(Default)]
struct Art {
    /// `None` until it was looked for; `Some(None)` when there is none.
    pack: Option<Option<Rc<Pack>>>,
    tier: Option<Tier>,
    quality: Quality,
    /// A phone or a tablet (the page's coarse pointer): never the level above the base
    /// chain, whatever is asked, because that is what its art budget is counted on.
    phone: bool,
    /// By file name: `None` for a file that was looked for and is not there.
    #[cfg(not(target_arch = "wasm32"))]
    files: std::collections::HashMap<String, Option<Rc<Tile>>>,
    #[cfg(not(target_arch = "wasm32"))]
    root: Option<std::path::PathBuf>,
    #[cfg(target_arch = "wasm32")]
    assets: String,
    #[cfg(target_arch = "wasm32")]
    stream: Stream,
}

thread_local! {
    static ART: RefCell<Art> = RefCell::new(Art::default());
}

/// `--texture-tier` (the page's `texture-tier`): the tier whatever the device is.
pub fn force_tier(tier: Option<Tier>) {
    ART.with(|a| a.borrow_mut().tier = tier);
}

/// The settings' word. It holds from the next map that is built.
pub fn set_quality(quality: Quality) {
    ART.with(|a| a.borrow_mut().quality = quality);
}

/// Whether this is a phone or a tablet.
pub fn set_phone(phone: bool) {
    ART.with(|a| a.borrow_mut().phone = phone);
}

/// The tier this client draws: the base chain on a phone (always), where the player asked
/// for less, and on a CPU adapter (its frame is the texels it touches); the whole tile
/// otherwise.
pub fn tier(cpu_adapter: bool) -> Tier {
    let (forced, quality, phone) = ART.with(|a| {
        let a = a.borrow();
        (a.tier, a.quality, a.phone)
    });
    if let Some(t) = forced {
        return t;
    }
    if phone || quality == Quality::Low || (cpu_adapter && quality != Quality::High) {
        Tier::Base
    } else {
        Tier::Hi
    }
}

/// Give the pack as bytes: the browser's index once fetched, and the tests'.
pub fn set_pack(index: Option<&[u8]>) {
    let pack = index.and_then(|bytes| match Pack::decode(bytes) {
        Ok(p) => Some(Rc::new(p)),
        Err(e) => {
            log::warn!("world.gmw: {e}; the world is drawn in average colours and stand-ins");
            None
        }
    });
    ART.with(|a| a.borrow_mut().pack = Some(pack));
}

/// The pack's index, if this installation has one.
pub fn pack() -> Option<Rc<Pack>> {
    if let Some(known) = ART.with(|a| a.borrow().pack.clone()) {
        return known;
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let root = ART.with(|a| a.borrow_mut().root.get_or_insert_with(default_root).clone());
        let bytes = std::fs::read(root.join(worldpack::FILE)).ok();
        if bytes.is_none() {
            log::warn!(
                "no {} in {}: maps without their own pixels are drawn as checkerboards",
                worldpack::FILE,
                root.display()
            );
        }
        set_pack(bytes.as_deref());
    }
    #[cfg(target_arch = "wasm32")]
    set_pack(None);
    ART.with(|a| a.borrow().pack.clone()).flatten()
}

// --- a native client: the files are on the disk ------------------------------------------

/// The installation's pack directory, where a native client reads from.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_root(assets: &std::path::Path) {
    ART.with(|a| {
        let mut a = a.borrow_mut();
        let root = assets.join(DIR);
        if a.root.as_ref() != Some(&root) {
            *a = Art {
                tier: a.tier,
                quality: a.quality,
                phone: a.phone,
                root: Some(root),
                ..Default::default()
            };
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn default_root() -> std::path::PathBuf {
    crate::install_root().join("assets").join(DIR)
}

/// Give a file of the pack as bytes (the tests').
#[cfg(not(target_arch = "wasm32"))]
pub fn set_file(name: &str, bytes: Option<&[u8]>) {
    let tile = bytes.and_then(|b| match Tile::decode(b) {
        Ok(t) => Some(Rc::new(t)),
        Err(e) => {
            log::warn!("{name}: {e}");
            None
        }
    });
    ART.with(|a| a.borrow_mut().files.insert(name.to_string(), tile));
}

/// A file of a tile, if it is there: the base chain or the level above it, in a format.
/// Read from the installation the first time, and remembered.
#[cfg(not(target_arch = "wasm32"))]
pub fn file(tile: &str, hi: bool, format: TextureFormat) -> Option<Rc<Tile>> {
    let name = worldpack::file_name(tile, hi, format);
    if let Some(known) = ART.with(|a| a.borrow().files.get(&name).cloned()) {
        return known;
    }
    let root = ART.with(|a| a.borrow_mut().root.get_or_insert_with(default_root).clone());
    set_file(&name, std::fs::read(root.join(&name)).ok().as_deref());
    ART.with(|a| a.borrow().files.get(&name).cloned()).flatten()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn progress() -> Progress {
    ART.with(|a| {
        let a = a.borrow();
        let here = a.files.values().flatten();
        let bytes: u64 = here.clone().map(|t| t.data.len() as u64 + 8).sum();
        Progress {
            wanted: a.files.len(),
            arrived: here.clone().count(),
            wanted_bytes: bytes,
            arrived_bytes: bytes,
            fetched_bytes: 0,
            arrived_hi: a
                .files
                .iter()
                .filter(|(n, t)| n.contains(".hi.") && t.is_some())
                .count(),
        }
    })
}

// --- a browser: the files come in behind the frames ----------------------------------------

/// A file that has come: the renderer puts it on the GPU and drops it.
#[cfg(target_arch = "wasm32")]
pub struct Arrived {
    pub tile: String,
    pub hi: bool,
    pub file: Tile,
}

#[cfg(target_arch = "wasm32")]
struct Job {
    tile: String,
    hi: bool,
    name: String,
    sha256: [u8; 32],
    bytes: u32,
}

/// Files in flight at once.
#[cfg(target_arch = "wasm32")]
const WORKERS: usize = 4;

#[cfg(target_arch = "wasm32")]
#[derive(Default)]
struct Stream {
    /// Which map's stream this is: a file that comes for an older one is let go.
    generation: u32,
    queue: std::collections::VecDeque<Job>,
    inbox: Vec<Arrived>,
    now: Progress,
    failed: usize,
    /// This session's bytes over the network, over every map.
    fetched_bytes: u64,
    pruned: bool,
}

/// Fetch the pack's index, once, before the first map is built, and remember where the
/// site keeps the pack.
#[cfg(target_arch = "wasm32")]
pub async fn fetch_index(assets: &str) {
    if ART.with(|a| a.borrow().pack.is_some()) {
        return;
    }
    let url = format!("{assets}/{DIR}/{}", worldpack::FILE);
    let bytes = crate::web::fetch_bytes(&url).await.ok().flatten();
    set_pack(bytes.as_deref());
    ART.with(|a| a.borrow_mut().assets = assets.to_string());
}

/// Ask for the files of the tiles a map wears, in a format: every base chain first, then
/// (`hi`) every level above. What an earlier map was still waiting for is let go.
#[cfg(target_arch = "wasm32")]
pub fn stream(tiles: &[String], format: TextureFormat, hi: bool) {
    let Some(pack) = pack() else { return };
    let (generation, prune) = ART.with(|a| {
        let mut a = a.borrow_mut();
        let s = &mut a.stream;
        s.generation += 1;
        s.queue.clear();
        s.inbox.clear();
        s.now = Progress::default();
        s.failed = 0;
        for want_hi in [false, true] {
            if want_hi && !hi {
                break;
            }
            for tile in tiles {
                let Some(entry) = pack.find(tile) else {
                    continue;
                };
                if s.queue
                    .iter()
                    .any(|j| j.tile == entry.name && j.hi == want_hi)
                {
                    continue;
                }
                let file = entry.file(want_hi, format);
                s.now.wanted += 1;
                s.now.wanted_bytes += file.bytes as u64;
                s.queue.push_back(Job {
                    tile: entry.name.clone(),
                    hi: want_hi,
                    name: worldpack::file_name(&entry.name, want_hi, format),
                    sha256: file.sha256,
                    bytes: file.bytes,
                });
            }
        }
        (s.generation, !std::mem::replace(&mut s.pruned, true))
    });
    if prune {
        // Once a session: what the store holds of a pack that is no longer this one goes.
        let mut valid = std::collections::HashSet::new();
        for entry in &pack.tiles {
            for format in [TextureFormat::Bc1Srgb, TextureFormat::Etc2Srgb] {
                for hi in [false, true] {
                    let name = worldpack::file_name(&entry.name, hi, format);
                    valid.insert(crate::web::art_store::key(
                        &name,
                        &entry.file(hi, format).sha256,
                    ));
                }
            }
        }
        wasm_bindgen_futures::spawn_local(async move {
            crate::web::art_store::prune(&valid).await;
        });
    }
    for _ in 0..WORKERS {
        wasm_bindgen_futures::spawn_local(worker(generation));
    }
}

/// Ask for the files of more tiles besides what was asked (a land's own and its pieces',
/// WORLD.md 8), into the stream as it is: a file still waiting is not asked twice; one that
/// came before is asked again (from the browser's store), for the textures made since.
#[cfg(target_arch = "wasm32")]
pub fn stream_more(tiles: &[String], format: TextureFormat, hi: bool) {
    let Some(pack) = pack() else { return };
    let generation = ART.with(|a| {
        let mut a = a.borrow_mut();
        let s = &mut a.stream;
        for want_hi in [false, true] {
            if want_hi && !hi {
                break;
            }
            for tile in tiles {
                let Some(entry) = pack.find(tile) else {
                    continue;
                };
                if s.queue
                    .iter()
                    .any(|j| j.tile == entry.name && j.hi == want_hi)
                {
                    continue;
                }
                let file = entry.file(want_hi, format);
                s.now.wanted += 1;
                s.now.wanted_bytes += file.bytes as u64;
                s.queue.push_back(Job {
                    tile: entry.name.clone(),
                    hi: want_hi,
                    name: worldpack::file_name(&entry.name, want_hi, format),
                    sha256: file.sha256,
                    bytes: file.bytes,
                });
            }
        }
        s.generation
    });
    for _ in 0..WORKERS {
        wasm_bindgen_futures::spawn_local(worker(generation));
    }
}

/// One of the stream's hands: takes the next file while the stream is still the map's.
#[cfg(target_arch = "wasm32")]
async fn worker(generation: u32) {
    use crate::web::art_store;
    loop {
        let next = ART.with(|a| {
            let mut a = a.borrow_mut();
            if a.stream.generation != generation {
                return None;
            }
            let assets = a.assets.clone();
            a.stream.queue.pop_front().map(|job| (job, assets))
        });
        let Some((job, assets)) = next else { return };
        let is = |bytes: &Vec<u8>| gm_model::model_id(bytes) == job.sha256;
        let key = art_store::key(&job.name, &job.sha256);
        let mut bytes = art_store::read(&key).await.filter(is);
        let mut fetched = false;
        if bytes.is_none() {
            // The hash in the address: a browser that kept an older file under this name
            // has nothing under this one.
            let stamp = &gm_model::id_hex(&job.sha256)[..16];
            let url = format!("{assets}/{DIR}/{}?v={stamp}", job.name);
            bytes = crate::web::fetch_bytes(&url)
                .await
                .ok()
                .flatten()
                .filter(is);
            if let Some(b) = &bytes {
                fetched = true;
                art_store::write(&key, b).await;
            }
        }
        let file = bytes.as_deref().and_then(|b| Tile::decode(b).ok());
        ART.with(|a| {
            let mut a = a.borrow_mut();
            let s = &mut a.stream;
            if fetched {
                s.fetched_bytes += job.bytes as u64;
            }
            if s.generation != generation {
                return;
            }
            match file {
                Some(file) => {
                    s.now.arrived += 1;
                    s.now.arrived_bytes += job.bytes as u64;
                    s.now.arrived_hi += job.hi as usize;
                    s.inbox.push(Arrived {
                        tile: job.tile,
                        hi: job.hi,
                        file,
                    });
                }
                None => {
                    s.failed += 1;
                    log::warn!(
                        "{}: it did not come, or is not the file the index names; its faces keep their colour",
                        job.name
                    );
                }
            }
        });
    }
}

/// The files that came since this was last asked.
#[cfg(target_arch = "wasm32")]
pub fn take_arrived() -> Vec<Arrived> {
    ART.with(|a| std::mem::take(&mut a.borrow_mut().stream.inbox))
}

#[cfg(target_arch = "wasm32")]
pub fn progress() -> Progress {
    ART.with(|a| {
        let a = a.borrow();
        let s = &a.stream;
        Progress {
            // A file that will not come is not waited for.
            wanted: s.now.wanted - s.failed.min(s.now.wanted),
            fetched_bytes: s.fetched_bytes,
            ..s.now
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_model::worldpack::{Entry, FileRef};

    #[test]
    fn a_file_given_is_found_and_one_looked_for_in_vain_is_remembered() {
        // A root that is not there: nothing is read from a disk in this test.
        let dir = std::env::temp_dir().join(format!("gm-art-test-{}-absent", std::process::id()));
        set_root(&dir);
        assert!(pack().is_none());
        let pack_bytes = Pack {
            tiles: vec![Entry {
                name: "cobble".to_string(),
                span: 192,
                average: [1, 2, 3],
                files: [FileRef::default(); 4],
            }],
            aliases: vec![("old".to_string(), "cobble".to_string())],
        }
        .encode();
        set_pack(Some(&pack_bytes));
        assert_eq!(pack().unwrap().find("old").unwrap().average, [1, 2, 3]);
        assert!(file("cobble", false, TextureFormat::Bc1Srgb).is_none());
        assert_eq!((progress().wanted, progress().arrived), (1, 0));
        let tile = Tile {
            format: TextureFormat::Bc1Srgb,
            side: 4,
            levels: 1,
            data: vec![0; 8],
        };
        set_file("cobble.hi.gmt", Some(&tile.encode()));
        assert_eq!(*file("cobble", true, TextureFormat::Bc1Srgb).unwrap(), tile);
        let p = progress();
        assert_eq!(
            (p.wanted, p.arrived, p.arrived_hi, p.arrived_bytes),
            (2, 1, 1, 16)
        );
        assert!(p.fraction() == 1.0 && !p.done());
    }

    #[test]
    fn the_tier_is_the_devices_unless_the_player_or_a_flag_says() {
        // A GPU draws the whole tile; a CPU adapter the base chain.
        assert_eq!((tier(false), tier(true)), (Tier::Hi, Tier::Base));
        set_quality(Quality::Low);
        assert_eq!(tier(false), Tier::Base);
        set_quality(Quality::High);
        assert_eq!((tier(false), tier(true)), (Tier::Hi, Tier::Hi));
        // A phone never draws the level above, whatever the player asks.
        set_phone(true);
        assert_eq!(tier(false), Tier::Base);
        // The flag is the developer's and beats all of it.
        force_tier(Some(Tier::Hi));
        assert_eq!(tier(false), Tier::Hi);
        force_tier(None);
        set_phone(false);
        set_quality(Quality::Auto);
        assert_eq!(Quality::of(1), Quality::Low);
        assert_eq!(Quality::of(9), Quality::Auto);
        let half = Progress {
            wanted: 2,
            arrived: 1,
            wanted_bytes: 200,
            arrived_bytes: 50,
            ..Default::default()
        };
        assert_eq!(half.fraction(), 0.25);
        assert!(Progress::default().done() && Progress::default().fraction() == 1.0);
    }
}
