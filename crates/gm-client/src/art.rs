//! The world's tiles on the client (CONTENT.md 15): the pack's index and the files of it
//! that have been read, kept for the life of the process.
//!
//! A map's faces name their textures; a name the pack knows is a tile, drawn from its
//! files (`world::Surface::Tile`), and its faces wear its average colour until a file is
//! there. On a native client a file is read from the installation when a map first wears
//! it. In a browser the files a map wears are fetched after the map and before it is
//! built ([`fetch_for`]): the base chain in BC1, decoded where the GPU does not take it.
//! That is the whole of the browser's path today; streaming them in behind the first
//! frame, the choice of tier and format, the store and [`progress`] for the loading
//! screen are the package after this one's (WLD-2b), and this module is their seam.

use std::cell::RefCell;
use std::collections::HashMap;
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

/// How many of the files this client asked for are there: what a loading screen shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub wanted: usize,
    pub arrived: usize,
}

#[derive(Default)]
struct Art {
    /// `None` until it was looked for; `Some(None)` when there is none.
    pack: Option<Option<Rc<Pack>>>,
    /// By file name: `None` for a file that was looked for and is not there.
    files: HashMap<String, Option<Rc<Tile>>>,
    tier: Option<Tier>,
    #[cfg(not(target_arch = "wasm32"))]
    root: Option<std::path::PathBuf>,
}

thread_local! {
    static ART: RefCell<Art> = RefCell::new(Art::default());
}

/// `--texture-tier`: the tier whatever the GPU is.
pub fn force_tier(tier: Option<Tier>) {
    ART.with(|a| a.borrow_mut().tier = tier);
}

/// The tier this client draws: the whole tile on a GPU, the base chain on a CPU adapter
/// (its frame is the texels it touches) and in a browser (until WLD-2b chooses there).
pub fn tier(cpu_adapter: bool) -> Tier {
    if let Some(t) = ART.with(|a| a.borrow().tier) {
        return t;
    }
    if cpu_adapter || cfg!(target_arch = "wasm32") {
        Tier::Base
    } else {
        Tier::Hi
    }
}

pub fn progress() -> Progress {
    ART.with(|a| {
        let a = a.borrow();
        Progress {
            wanted: a.files.len(),
            arrived: a.files.values().filter(|f| f.is_some()).count(),
        }
    })
}

/// The installation's pack directory, where a native client reads from.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_root(assets: &std::path::Path) {
    ART.with(|a| {
        let mut a = a.borrow_mut();
        let root = assets.join(DIR);
        if a.root.as_ref() != Some(&root) {
            *a = Art {
                tier: a.tier,
                root: Some(root),
                ..Default::default()
            };
        }
    });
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

/// Give a file of the pack as bytes.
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

#[cfg(not(target_arch = "wasm32"))]
fn default_root() -> std::path::PathBuf {
    crate::install_root().join("assets").join(DIR)
}

/// A file of a tile, if it is there: the base chain or the level above it, in a format.
pub fn file(tile: &str, hi: bool, format: TextureFormat) -> Option<Rc<Tile>> {
    let name = worldpack::file_name(tile, hi, format);
    if let Some(known) = ART.with(|a| a.borrow().files.get(&name).cloned()) {
        return known;
    }
    read_file(&name)
}

/// A file that was not asked for before: read from the installation, and remembered.
#[cfg(not(target_arch = "wasm32"))]
fn read_file(name: &str) -> Option<Rc<Tile>> {
    let root = ART.with(|a| a.borrow_mut().root.get_or_insert_with(default_root).clone());
    set_file(name, std::fs::read(root.join(name)).ok().as_deref());
    ART.with(|a| a.borrow().files.get(name).cloned()).flatten()
}

/// In a browser a file is here when [`fetch_for`] brought it, or it is not.
#[cfg(target_arch = "wasm32")]
fn read_file(_name: &str) -> Option<Rc<Tile>> {
    None
}

/// Fetch what a map wears, before it is built: the index once, then the base chain of
/// every tile it names that is not here yet. A file that does not come is left out and
/// its faces keep their average colour.
#[cfg(target_arch = "wasm32")]
pub async fn fetch_for(assets: &str, bsp: &gm_bsp::Bsp) {
    if ART.with(|a| a.borrow().pack.is_none()) {
        let url = format!("{assets}/{DIR}/{}", worldpack::FILE);
        let bytes = crate::web::fetch_bytes(&url).await.ok().flatten();
        set_pack(bytes.as_deref());
    }
    let Some(pack) = pack() else { return };
    // All at once: the first map's tiles stand between a visitor and the first frame, and
    // one after another they were a round trip each.
    let coming = js_sys::Array::new();
    for tex in &bsp.textures {
        if tex.pixels.is_some() {
            continue;
        }
        let Some(entry) = pack.find(&tex.name) else {
            continue;
        };
        let name = worldpack::file_name(&entry.name, false, TextureFormat::Bc1Srgb);
        if ART.with(|a| a.borrow().files.contains_key(&name)) {
            continue;
        }
        let url = format!("{assets}/{DIR}/{name}");
        coming.push(&wasm_bindgen_futures::future_to_promise(async move {
            let bytes = crate::web::fetch_bytes(&url).await.ok().flatten();
            set_file(&name, bytes.as_deref());
            Ok(wasm_bindgen::JsValue::UNDEFINED)
        }));
    }
    let all = js_sys::Promise::all(&coming);
    let _ = wasm_bindgen_futures::JsFuture::from(all).await;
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
        assert_eq!(
            progress(),
            Progress {
                wanted: 1,
                arrived: 0
            }
        );
        let tile = Tile {
            format: TextureFormat::Bc1Srgb,
            side: 4,
            levels: 1,
            data: vec![0; 8],
        };
        set_file("cobble.hi.gmt", Some(&tile.encode()));
        assert_eq!(*file("cobble", true, TextureFormat::Bc1Srgb).unwrap(), tile);
        assert_eq!(
            progress(),
            Progress {
                wanted: 2,
                arrived: 1
            }
        );
        assert_eq!(tier(false), Tier::Hi);
        assert_eq!(tier(true), Tier::Base);
        force_tier(Some(Tier::Base));
        assert_eq!(tier(false), Tier::Base);
        force_tier(None);
    }
}
