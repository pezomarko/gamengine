//! The content bundle as the client has it (CONTENT.md 6): the manifest and the atlas read
//! at start from `<assets>/built/content/`, props loaded by key when first needed, from the
//! bundle and never from the hub. Everything is looked up by key; what the bundle lacks is
//! drawn as nothing (principle 4: never wait for art), and a bundle that is missing or
//! broken leaves the client drawing exactly as it did before Phase 14.

use std::collections::HashMap;

use gm_model::atlas::Atlas;
use gm_model::clips::ClipSet;
use gm_model::format::TextureFormat;
use gm_model::manifest::{Manifest, Variant};
use gm_model::{Model, Patch};

use crate::avatars::Avatars;
use crate::characters::Characters;
use crate::render::Gpu;

/// Where the bundle's files are, under the assets: `<assets>/built/content`.
pub const DIR: &str = "built/content";
/// What an official avatar's fetch is filed under in the browser's inbox, before
/// `<frame>`.
#[cfg(target_arch = "wasm32")]
const AVATAR_PREFIX: &str = "avatar:";
#[cfg(target_arch = "wasm32")]
const ATLAS_PREFIX: &str = "atlas:";
/// And an armour overlay's, before `<frame>:<key>`.
#[cfg(target_arch = "wasm32")]
const OVERLAY_PREFIX: &str = "overlay:";
/// And a cloth patch's, before `<body>:<key>`.
#[cfg(target_arch = "wasm32")]
const PATCH_PREFIX: &str = "patch:";
/// Where the browser's fetches land, by key: the file's bytes, or `None` for a 404.
#[cfg(target_arch = "wasm32")]
type Inbox<K> = std::rc::Rc<std::cell::RefCell<Vec<(K, Option<Vec<u8>>)>>>;

/// One of the bundle's two textures of a density, the skin's atlas or the icon sheet.
#[derive(Default)]
struct Sheet {
    /// One that arrived, until the HUD takes it.
    ready: Option<Atlas>,
    /// The density last asked for: 0 before any.
    asked: u8,
    /// What the browser fetched, by density, until the next frame reads it: every one
    /// that landed since the last frame (two may, when the scale changed twice while the
    /// page was hidden, and the one asked for last must not be lost to the other).
    #[cfg(target_arch = "wasm32")]
    inbox: Inbox<u8>,
}

/// A prop as the client has it.
#[derive(Debug)]
pub enum PropState {
    /// Asked for and not yet here (a fetch in flight in the browser).
    #[allow(dead_code)]
    Loading,
    /// On the GPU, in this slot of the character renderer.
    Loaded(usize),
    /// The bundle has no such file, or the file is not a prop: said once, never asked again.
    Missing,
}

pub struct Content {
    pub manifest: Option<Manifest>,
    /// The skin's atlas (`want_atlas`, `take_atlas`) and the icon sheet (`want_icons`,
    /// `take_icons`: CONTENT.md 8), each fetched on its own.
    atlas: Sheet,
    icons: Sheet,
    /// The clips of the shared animation set (MODELS.md 9.1) that arrived, until the
    /// avatars take them (`take_clips`); whether the file was asked for; and, in the
    /// browser, where its fetch lands.
    clips: Option<ClipSet>,
    clips_asked: bool,
    #[cfg(target_arch = "wasm32")]
    clips_inbox: Inbox<()>,
    pub props: HashMap<String, PropState>,
    /// The official avatars by model key (CONTENT.md 3.2: a frame's look, or a body's,
    /// BODIES.md 3.1), as props.
    pub avatars: HashMap<String, PropState>,
    /// The armour overlays (CONTENT.md 3.3) by model key, frame and the key of the body
    /// asking (the cut for its look when the bundle has one, else the frame's), as props.
    pub overlays: HashMap<(String, u8, Option<String>), PropState>,
    /// The cloth patches (CONTENT.md 3.3, LOOK.md 6.6) by model key and the official
    /// avatar's key they were baked for, the same way; the slot is the avatars' registry's.
    pub patches: HashMap<(String, String), PropState>,
    /// Where props are read from: a directory natively, a URL prefix in the browser.
    base: String,
    /// Files that arrived (the browser's fetches land here; natively a read is immediate).
    #[cfg(target_arch = "wasm32")]
    inbox: Inbox<String>,
    /// What was said about the bundle, for the report.
    pub note: String,
    /// The atlas encoding this client fetches (MODELS.md 5.2): the manifest names a
    /// variant beside a model, and `prefer` says which is read.
    wanted: TextureFormat,
}

impl Content {
    /// A client without a bundle.
    pub fn none(why: &str) -> Content {
        Content {
            manifest: None,
            atlas: Default::default(),
            icons: Default::default(),
            clips: None,
            clips_asked: false,
            #[cfg(target_arch = "wasm32")]
            clips_inbox: Default::default(),
            props: HashMap::new(),
            avatars: Default::default(),
            overlays: HashMap::new(),
            patches: HashMap::new(),
            base: String::new(),
            #[cfg(target_arch = "wasm32")]
            inbox: Default::default(),
            note: why.to_string(),
            wanted: TextureFormat::Bc1Srgb,
        }
    }

    /// Where the bundle is: a directory natively, a URL prefix in a browser (the world's
    /// pack is under it: scenery.rs).
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Fetch the ETC2 variants (or the BC1 files) from here on: what the GPU samples.
    pub fn prefer(&mut self, wanted: TextureFormat) {
        self.wanted = wanted;
    }

    /// The file to read for a model and the hash it must have: the variant in the wanted
    /// format when the manifest names one, the original otherwise.
    fn pick(&self, file: &str, sha: [u8; 32], etc2: Option<Variant>) -> (String, [u8; 32]) {
        match (self.wanted, etc2) {
            (TextureFormat::Etc2Srgb, Some(v)) => (self.wanted.file_of(file), v.sha256),
            _ => (file.to_string(), sha),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn pick_sha(&self, sha: [u8; 32], etc2: Option<Variant>) -> [u8; 32] {
        match (self.wanted, etc2) {
            (TextureFormat::Etc2Srgb, Some(v)) => v.sha256,
            _ => sha,
        }
    }

    /// From the bundle's two files (read by whoever has them) and where its props are.
    pub fn from_bytes(base: String, manifest: Option<Vec<u8>>, atlas: Option<Vec<u8>>) -> Content {
        let mut c = Content::none("");
        c.base = base;
        let mut notes = Vec::new();
        match manifest.as_deref().map(Manifest::decode) {
            Some(Ok(m)) => {
                notes.push(format!(
                    "content version {} ({} templates, {} props, {} abilities)",
                    m.content_version,
                    m.templates.len(),
                    m.props.len(),
                    m.abilities.len()
                ));
                c.manifest = Some(m);
            }
            Some(Err(e)) => {
                log::error!("the content manifest: {e}");
                notes.push(format!("manifest refused: {e}"));
            }
            None => notes.push("no content bundle".into()),
        }
        match atlas.as_deref().map(Atlas::decode) {
            Some(Ok(a)) => {
                if let Some(m) = &c.manifest
                    && m.atlases
                        .iter()
                        .all(|e| e.sha256 != gm_model::model_id(atlas.as_deref().unwrap_or(&[])))
                {
                    log::warn!("the atlas is not one the manifest names");
                }
                notes.push(format!(
                    "atlas {}x{} ({} pieces, {} faces, {} icons)",
                    a.w,
                    a.h,
                    a.pieces.len(),
                    a.faces.len(),
                    a.icons.len()
                ));
                c.atlas.asked = a.density;
                c.atlas.ready = Some(a);
            }
            Some(Err(e)) => {
                log::error!("the content atlas: {e}");
                notes.push(format!("atlas refused: {e}"));
            }
            None => {}
        }
        c.note = notes.join("; ");
        c
    }

    /// Read the bundle from `<assets>/built/content` on the desktop.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load(assets: &std::path::Path) -> Content {
        let dir = assets.join(DIR);
        let read = |name: &str| std::fs::read(dir.join(name)).ok();
        let c = Content::from_bytes(
            dir.to_string_lossy().into_owned(),
            read("manifest.gmc"),
            read("ui.gma"),
        );
        log::info!("content: {}", c.note);
        c
    }

    /// Fetch the bundle from `<assets>/built/content` on the page; a site without one
    /// (404) is a client without a bundle, not an error.
    #[cfg(target_arch = "wasm32")]
    pub async fn fetch(assets: &str) -> Content {
        let base = format!("{assets}/{DIR}");
        let get = |name: &str| {
            // (Under the build's stamp: a cached manifest of another build is another format.)
            let url = crate::web::stamped(&format!("{base}/{name}"));
            async move {
                match crate::web::fetch_bytes(&url).await {
                    Ok(bytes) => bytes,
                    Err(e) => {
                        log::warn!("{e}");
                        None
                    }
                }
            }
        };
        let manifest = get("manifest.gmc").await;
        let atlas = get("ui.gma").await;
        let c = Content::from_bytes(base, manifest, atlas);
        log::info!("content: {}", c.note);
        c
    }

    /// An atlas that arrived, once: the HUD uploads it.
    pub fn take_atlas(&mut self) -> Option<Atlas> {
        self.atlas.ready.take()
    }

    /// An icon sheet that arrived, once: the HUD uploads it beside the atlas.
    pub fn take_icons(&mut self) -> Option<Atlas> {
        self.icons.ready.take()
    }

    /// Ask for the atlas to draw with at `scale` pixels a dot (LOOK.md 2.2): the bundle's
    /// atlas of that density, or the nearest thinner one it has. Called every frame; a
    /// change of scale reads (in the browser: fetches) the other file once, and until it
    /// is here the HUD goes on drawing with the atlas it has. A file that is missing or
    /// refused is said once and what is in use stays.
    pub fn want_atlas(&mut self, scale: u8) {
        self.want(false, scale);
    }

    /// Ask for the icon sheet of `density` texels a dot (CONTENT.md 8), the same way: the
    /// pictures of abilities and statuses, which are art and no part of the atlas. Until
    /// one is here the HUD draws the kinds' glyphs and words. A phone asks for the second
    /// whatever its scale.
    pub fn want_icons(&mut self, density: u8) {
        self.want(true, density);
    }

    /// `want_atlas` (`icons` false) or `want_icons`.
    fn want(&mut self, icons: bool, scale: u8) {
        #[cfg(target_arch = "wasm32")]
        {
            let inbox = if icons {
                &self.icons.inbox
            } else {
                &self.atlas.inbox
            };
            let arrived = std::mem::take(&mut *inbox.borrow_mut());
            for (density, bytes) in arrived {
                match bytes {
                    Some(bytes) => self.arrived(icons, density, &bytes),
                    None => log::warn!("the atlas at {density} texels a dot: not on the site"),
                }
            }
        }
        let entry = self.manifest.as_ref().and_then(|m| {
            if icons {
                m.icon_sheet(scale)
            } else {
                m.atlas(scale)
            }
        });
        let Some(entry) = entry else {
            return;
        };
        let (density, file) = (entry.density, entry.file.clone());
        let slot = if icons {
            &mut self.icons
        } else {
            &mut self.atlas
        };
        if density == slot.asked {
            return;
        }
        slot.asked = density;
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            match std::fs::read(&path) {
                Ok(bytes) => self.arrived(icons, density, &bytes),
                Err(e) => log::warn!("the atlas {}: {e}", path.display()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let url = format!("{}/{file}", self.base);
            let inbox = slot.inbox.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let bytes = match crate::web::fetch_bytes(&url).await {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("{e}");
                        None
                    }
                };
                inbox.borrow_mut().push((density, bytes));
            });
        }
    }

    /// An atlas's or a sheet's bytes are here: checked against the manifest, decoded, kept
    /// for the HUD unless another density has been asked for since.
    fn arrived(&mut self, icons: bool, density: u8, bytes: &[u8]) {
        let named = self
            .manifest
            .as_ref()
            .map(|m| if icons { &m.icons } else { &m.atlases })
            .and_then(|entries| entries.iter().find(|e| e.density == density))
            .is_some_and(|e| e.sha256 == gm_model::model_id(bytes));
        if !named {
            log::warn!("the atlas at {density} texels a dot is not the one the manifest names");
            return;
        }
        let slot = if icons {
            &mut self.icons
        } else {
            &mut self.atlas
        };
        match Atlas::decode(bytes) {
            Ok(a) if a.density == density => {
                log::info!(
                    "atlas {}x{} at {density} texels a dot ({} icons)",
                    a.w,
                    a.h,
                    a.icons.len()
                );
                if density == slot.asked {
                    slot.ready = Some(a);
                }
            }
            Ok(a) => log::warn!(
                "the atlas file of density {density} says it is of density {}",
                a.density
            ),
            Err(e) => log::error!("the atlas at {density} texels a dot: {e}"),
        }
    }

    /// The clips of the shared animation set (MODELS.md 9.1), once: called every frame, the
    /// first call reads the file the manifest names (in the browser: fetches it), and the
    /// set is handed over when it is here. A bundle without one, a file that is not the
    /// one named, or a set of another version leaves the procedural poses, said once.
    pub fn take_clips(&mut self) -> Option<ClipSet> {
        #[cfg(target_arch = "wasm32")]
        {
            let arrived = std::mem::take(&mut *self.clips_inbox.borrow_mut());
            for (_, bytes) in arrived {
                match bytes {
                    Some(bytes) => self.clips_arrived(&bytes),
                    None => log::warn!("clips.gmk: not on the site"),
                }
            }
        }
        if !self.clips_asked {
            self.clips_asked = true;
            if let Some(file) = self
                .manifest
                .as_ref()
                .and_then(|m| m.clips.as_ref())
                .map(|e| e.file.clone())
            {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    let path = std::path::Path::new(&self.base).join(&file);
                    match std::fs::read(&path) {
                        Ok(bytes) => self.clips_arrived(&bytes),
                        Err(e) => log::warn!("the clips {}: {e}", path.display()),
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let url = format!("{}/{file}", self.base);
                    let inbox = self.clips_inbox.clone();
                    wasm_bindgen_futures::spawn_local(async move {
                        let bytes = match crate::web::fetch_bytes(&url).await {
                            Ok(b) => b,
                            Err(e) => {
                                log::warn!("{e}");
                                None
                            }
                        };
                        inbox.borrow_mut().push(((), bytes));
                    });
                }
            }
        }
        self.clips.take()
    }

    /// The clips' bytes are here: checked against the manifest's hash, then read.
    fn clips_arrived(&mut self, bytes: &[u8]) {
        let named = self
            .manifest
            .as_ref()
            .and_then(|m| m.clips.as_ref())
            .is_some_and(|e| e.sha256 == gm_model::model_id(bytes));
        if !named {
            log::warn!("clips.gmk is not the file the manifest names");
            return;
        }
        match ClipSet::decode(bytes) {
            Ok(set) => {
                log::info!(
                    "clips: {} clips, {} plays ({} bytes)",
                    set.clips.len(),
                    set.plays.len(),
                    bytes.len()
                );
                self.clips = Some(set);
            }
            Err(e) => log::error!("clips.gmk: {e}"),
        }
    }

    /// Ask for a prop by key: `Some(slot)` when it is on the GPU. The first ask starts the
    /// load; a prop the bundle has not is `None` for good. `load` puts a decoded model on
    /// the GPU and returns its slot.
    pub fn prop(
        &mut self,
        key: &str,
        mut load: impl FnMut(&Model) -> Option<usize>,
    ) -> Option<usize> {
        if let Some(state) = self.props.get(key) {
            return match state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
        }
        let Some(entry) = self.manifest.as_ref().and_then(|m| m.prop(key)) else {
            self.props.insert(key.to_string(), PropState::Missing);
            return None;
        };
        let (file, sha) = self.pick(&entry.file, entry.sha256, entry.etc2);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            let state = match std::fs::read(&path) {
                Ok(bytes) => Self::decoded(key, &bytes, sha, &mut load),
                Err(e) => {
                    log::warn!("prop `{key}`: {}: {e}", path.display());
                    PropState::Missing
                }
            };
            let out = match &state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
            self.props.insert(key.to_string(), state);
            out
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sha, &mut load);
            let url = format!("{}/{file}", self.base);
            let inbox = self.inbox.clone();
            let key_owned = key.to_string();
            wasm_bindgen_futures::spawn_local(async move {
                let bytes = match crate::web::fetch_bytes(&url).await {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("{e}");
                        None
                    }
                };
                inbox.borrow_mut().push((key_owned, bytes));
            });
            self.props.insert(key.to_string(), PropState::Loading);
            None
        }
    }

    /// Every official avatar the bundle names (CONTENT.md 3.2): its frame, its model key
    /// and, for a body's look, the body's key; and whether it is what stands in for its
    /// frame (`Manifest::stand_in`).
    pub fn avatar_entries(&self) -> Vec<(u8, String, Option<String>, bool)> {
        self.manifest.as_ref().map_or(Vec::new(), |m| {
            m.avatars
                .iter()
                .map(|a| {
                    let stands_in = m.stand_in(a.frame).is_some_and(|s| s.key == a.key);
                    (a.frame, a.key.clone(), a.body.clone(), stands_in)
                })
                .collect()
        })
    }

    /// Whether the look a body wears (`Manifest::avatar_of`) is still to come: drawn before
    /// it is here, the body would wear what stands in for its frame, which is somebody else.
    pub fn look_to_come(&self, body: Option<&str>, frame: u8) -> bool {
        let look = self
            .manifest
            .as_ref()
            .and_then(|m| m.avatar_of(body, frame));
        look.is_some_and(|a| {
            let state = self.avatars.get(&a.key);
            matches!(state, None | Some(PropState::Loading))
        })
    }

    /// Whether an official look by its key (`avatar_by_key`) is still to come, the same way.
    /// One the bundle has not never comes.
    pub fn avatar_to_come(&self, key: &str) -> bool {
        let named = self
            .manifest
            .as_ref()
            .is_some_and(|m| m.avatar_by_key(key).is_some());
        named && matches!(self.avatars.get(key), None | Some(PropState::Loading))
    }

    /// Whether an official look is on the GPU.
    pub fn avatar_here(&self, key: &str) -> bool {
        matches!(self.avatars.get(key), Some(PropState::Loaded(_)))
    }

    /// For a test without a GPU: what became of a look's load (`None`: it is on its way).
    #[cfg(test)]
    pub(crate) fn avatar_came(&mut self, key: &str, slot: Option<Option<usize>>) {
        let state = match slot {
            None => PropState::Loading,
            Some(None) => PropState::Missing,
            Some(Some(slot)) => PropState::Loaded(slot),
        };
        self.avatars.insert(key.to_string(), state);
    }

    fn is_thing(&self, key: &str) -> bool {
        self.manifest.as_ref().is_some_and(|m| {
            m.creatures
                .iter()
                .any(|c| c.rigid && c.model.as_deref() == Some(key))
        })
    }

    fn avatar_file(&self, key: &str) -> Option<(String, [u8; 32], u8)> {
        let entry = self.manifest.as_ref()?.avatar_by_key(key)?;
        let (file, sha) = self.pick(&entry.file, entry.sha256, entry.etc2);
        Some((file, sha, entry.frame))
    }

    #[cfg(target_arch = "wasm32")]
    fn send_for(&self, file: &str, filed: String) {
        let url = format!("{}/{file}", self.base);
        let inbox = self.inbox.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let bytes = match crate::web::fetch_bytes(&url).await {
                Ok(b) => b,
                Err(e) => {
                    log::warn!("{e}");
                    None
                }
            };
            inbox.borrow_mut().push((filed, bytes));
        });
    }

    pub fn atlas(&mut self, key: &str, avatars: &mut Avatars) {
        let Some((file, sha, frame)) = self.avatar_file(key) else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            match std::fs::read(&path) {
                Ok(bytes) => Self::decoded_atlas(key, frame, &bytes, sha, avatars),
                Err(e) => log::warn!("avatar {key}: {}: {e}", path.display()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sha, frame, avatars);
            self.send_for(&file, format!("{ATLAS_PREFIX}{key}"));
        }
    }

    fn decoded_atlas(key: &str, frame: u8, bytes: &[u8], sha: [u8; 32], avatars: &mut Avatars) {
        let start = web_time::Instant::now();
        Self::decoded_body(key, frame, bytes, sha, &mut |model| {
            avatars.keep_atlas(key, model);
            Some(0)
        });
        let ms = start.elapsed().as_secs_f32() * 1000.0;
        log::info!("avatar {key}: its atlas read for an outfit: {ms:.1} ms");
    }

    /// An official avatar by its model key (`AvatarEntry.key`), the same way.
    pub fn avatar_by_key(
        &mut self,
        key: &str,
        gpu: &Gpu,
        characters: &mut Characters,
        avatars: &mut Avatars,
    ) -> Option<usize> {
        if let Some(state) = self.avatars.get(key) {
            return match state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
        }
        let Some((file, sha, frame)) = self.avatar_file(key) else {
            self.avatars.insert(key.to_string(), PropState::Missing);
            return None;
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            let named = (key, self.is_thing(key));
            let mut load = |m: &Model| Some(avatars.add_body(gpu, characters, named, m));
            let state = match std::fs::read(&path) {
                Ok(bytes) => Self::decoded_body(key, frame, &bytes, sha, &mut load),
                Err(e) => {
                    log::warn!("avatar {key}: {}: {e}", path.display());
                    PropState::Missing
                }
            };
            let out = match &state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
            self.avatars.insert(key.to_string(), state);
            out
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sha, frame, gpu, characters, avatars);
            self.send_for(&file, format!("{AVATAR_PREFIX}{key}"));
            self.avatars.insert(key.to_string(), PropState::Loading);
            None
        }
    }

    /// The overlay of an armour's model on a body (CONTENT.md 3.3): the cut for the body's
    /// official look (by the body's key, BODIES.md 3.1) when the bundle has one, else the
    /// frame's; by the same road as a prop: `Some(slot)` when it is on the GPU, the first
    /// ask starts the load, and `None` for good when the bundle has none for that body.
    pub fn overlay(
        &mut self,
        key: &str,
        body: Option<&str>,
        frame: u8,
        mut load: impl FnMut(&Model) -> Option<usize>,
    ) -> Option<usize> {
        let at = (key.to_string(), frame, body.map(str::to_string));
        if let Some(state) = self.overlays.get(&at) {
            return match state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
        }
        let look = self
            .manifest
            .as_ref()
            .and_then(|m| m.avatar_of(body, frame))
            .map(|a| a.key.clone());
        let Some(entry) = self
            .manifest
            .as_ref()
            .and_then(|m| m.overlay_of(key, look.as_deref(), frame))
        else {
            self.overlays.insert(at, PropState::Missing);
            return None;
        };
        let (file, sha) = self.pick(&entry.file, entry.sha256, entry.etc2);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            let state = match std::fs::read(&path) {
                Ok(bytes) => Self::decoded_overlay(key, frame, &bytes, sha, &mut load),
                Err(e) => {
                    log::warn!("overlay `{key}` for frame {frame}: {}: {e}", path.display());
                    PropState::Missing
                }
            };
            let out = match &state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
            self.overlays.insert(at, state);
            out
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sha, &mut load);
            let url = format!("{}/{file}", self.base);
            let inbox = self.inbox.clone();
            let filed = format!("{OVERLAY_PREFIX}{frame}:{}:{key}", body.unwrap_or(""));
            wasm_bindgen_futures::spawn_local(async move {
                let bytes = match crate::web::fetch_bytes(&url).await {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("{e}");
                        None
                    }
                };
                inbox.borrow_mut().push((filed, bytes));
            });
            self.overlays.insert(at, PropState::Loading);
            None
        }
    }

    /// Whether an armour of this model key is seen as a patch on the body's atlas
    /// (CONTENT.md 3.3), by the manifest's template of that model.
    pub fn is_patch(&self, key: &str) -> bool {
        self.manifest.as_ref().is_some_and(|m| {
            m.templates
                .iter()
                .any(|t| t.model.as_deref() == Some(key) && t.patch)
        })
    }

    /// The official avatar's key a body wears (CONTENT.md 3.2: its body's look by the
    /// body's key, else its frame's), when the bundle has one: the body a patch must have
    /// been baked for.
    pub fn official_key(&self, body: Option<&str>, frame: u8) -> Option<String> {
        self.manifest
            .as_ref()?
            .avatar_of(body, frame)
            .map(|a| a.key.clone())
    }

    /// The patch of an armour's model for the official avatar a body wears (LOOK.md 6.6),
    /// by the same road as an overlay: `Some(id)` when the avatars' registry has it
    /// (`load` puts a decoded patch there and returns its id), the first ask starts the
    /// load, and `None` for good when the bundle has none for that body.
    pub fn patch(
        &mut self,
        key: &str,
        body: Option<&str>,
        frame: u8,
        mut load: impl FnMut(&Patch) -> Option<usize>,
    ) -> Option<usize> {
        let body = self.official_key(body, frame)?;
        let at = (key.to_string(), body.clone());
        if let Some(state) = self.patches.get(&at) {
            return match state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
        }
        let Some(entry) = self.manifest.as_ref().and_then(|m| m.patch(key, &body)) else {
            self.patches.insert(at, PropState::Missing);
            return None;
        };
        let (file, sha) = (entry.file.clone(), entry.sha256);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::path::Path::new(&self.base).join(&file);
            let state = match std::fs::read(&path) {
                Ok(bytes) => Self::decoded_patch(key, &body, &bytes, sha, &mut load),
                Err(e) => {
                    log::warn!("patch `{key}` for {body}: {}: {e}", path.display());
                    PropState::Missing
                }
            };
            let out = match &state {
                PropState::Loaded(slot) => Some(*slot),
                _ => None,
            };
            self.patches.insert(at, state);
            out
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (sha, &mut load);
            let url = format!("{}/{file}", self.base);
            let inbox = self.inbox.clone();
            let filed = format!("{PATCH_PREFIX}{body}:{key}");
            wasm_bindgen_futures::spawn_local(async move {
                let bytes = match crate::web::fetch_bytes(&url).await {
                    Ok(b) => b,
                    Err(e) => {
                        log::warn!("{e}");
                        None
                    }
                };
                inbox.borrow_mut().push((filed, bytes));
            });
            self.patches.insert(at, PropState::Loading);
            None
        }
    }

    /// A patch's bytes: the file the manifest names, a patch baked for that body.
    fn decoded_patch(
        key: &str,
        body: &str,
        bytes: &[u8],
        sha: [u8; 32],
        load: &mut impl FnMut(&Patch) -> Option<usize>,
    ) -> PropState {
        if gm_model::model_id(bytes) != sha {
            log::warn!("patch `{key}`: the file is not the one the manifest names");
            return PropState::Missing;
        }
        match Patch::decode(bytes) {
            Ok(p) if p.body == body => match load(&p) {
                Some(slot) => {
                    log::info!(
                        "patch `{key}` for {body}: {} blocks, {:.1}% of the atlas",
                        p.blocks(),
                        p.coverage() * 100.0
                    );
                    PropState::Loaded(slot)
                }
                None => PropState::Missing,
            },
            Ok(_) => {
                log::warn!("patch `{key}`: the file was baked for another body than {body}");
                PropState::Missing
            }
            Err(e) => {
                log::warn!("patch `{key}`: {e}");
                PropState::Missing
            }
        }
    }

    /// What an armour's overlay covers (CONTENT.md 3.3): the standard bones whose part of
    /// the body is hidden under it, from the template whose model it is; nothing for a
    /// key no template names.
    /// Whether the prop of this key is a shield's (LOOK.md 6.7: sheathed, it hangs flat
    /// on the back), by the manifest's template of that model.
    pub fn is_shield(&self, key: &str) -> bool {
        self.manifest.as_ref().is_some_and(|m| {
            m.templates
                .iter()
                .any(|t| t.model.as_deref() == Some(key) && t.kind == "shield")
        })
    }

    pub fn covers(&self, key: &str) -> u32 {
        self.manifest
            .as_ref()
            .and_then(|m| m.templates.iter().find(|t| t.model.as_deref() == Some(key)))
            .map_or(0, |t| t.covers)
    }

    /// Fetches that landed since the last frame, decoded and put on the GPU (one a frame,
    /// like avatars, WEB.md 4).
    #[cfg(target_arch = "wasm32")]
    pub fn poll(&mut self, gpu: &Gpu, characters: &mut Characters, avatars: &mut Avatars) {
        let arrived = {
            let mut inbox = self.inbox.borrow_mut();
            if inbox.is_empty() {
                return;
            }
            inbox.remove(0)
        };
        let (key, bytes) = arrived;
        if let Some(rest) = key.strip_prefix(PATCH_PREFIX) {
            let Some((body, key)) = rest.split_once(':') else {
                return;
            };
            let (body, key) = (body.to_string(), key.to_string());
            let sha = self
                .manifest
                .as_ref()
                .and_then(|m| m.patch(&key, &body))
                .map(|e| e.sha256)
                .unwrap_or([0; 32]);
            let state = match bytes {
                Some(bytes) => {
                    let mut load = |patch: &Patch| Some(avatars.add_patch(patch.clone()));
                    Self::decoded_patch(&key, &body, &bytes, sha, &mut load)
                }
                None => {
                    log::warn!("patch `{key}` for {body}: not on the site");
                    PropState::Missing
                }
            };
            self.patches.insert((key, body), state);
            return;
        }
        if let Some(key) = key.strip_prefix(ATLAS_PREFIX) {
            let (Some((_, sha, frame)), Some(bytes)) = (self.avatar_file(key), bytes) else {
                log::warn!("avatar {key}: not on the site");
                return;
            };
            Self::decoded_atlas(key, frame, &bytes, sha, avatars);
            return;
        }
        if let Some(key) = key.strip_prefix(AVATAR_PREFIX) {
            let state = match (self.avatar_file(key), bytes) {
                (Some((_, sha, frame)), Some(bytes)) => {
                    let named = (key, self.is_thing(key));
                    let mut load = |m: &Model| Some(avatars.add_body(gpu, characters, named, m));
                    Self::decoded_body(key, frame, &bytes, sha, &mut load)
                }
                _ => {
                    log::warn!("avatar {key}: not on the site");
                    PropState::Missing
                }
            };
            self.avatars.insert(key.to_string(), state);
            return;
        }
        let mut load = |model: &Model| Some(characters.add_model(gpu, model));
        if let Some(rest) = key.strip_prefix(OVERLAY_PREFIX) {
            let mut parts = rest.splitn(3, ':');
            let (Some(frame), Some(body), Some(key)) = (parts.next(), parts.next(), parts.next())
            else {
                return;
            };
            let frame = frame.parse::<u8>().unwrap_or(255);
            let body = (!body.is_empty()).then(|| body.to_string());
            let key = key.to_string();
            let look = self
                .manifest
                .as_ref()
                .and_then(|m| m.avatar_of(body.as_deref(), frame))
                .map(|a| a.key.clone());
            let sha = self
                .manifest
                .as_ref()
                .and_then(|m| m.overlay_of(&key, look.as_deref(), frame))
                .map(|e| self.pick_sha(e.sha256, e.etc2))
                .unwrap_or([0; 32]);
            let state = match bytes {
                Some(bytes) => Self::decoded_overlay(&key, frame, &bytes, sha, &mut load),
                None => {
                    log::warn!("overlay `{key}` for frame {frame}: not on the site");
                    PropState::Missing
                }
            };
            self.overlays.insert((key, frame, body), state);
            return;
        }
        let sha = self
            .manifest
            .as_ref()
            .and_then(|m| m.prop(&key))
            .map(|p| self.pick_sha(p.sha256, p.etc2))
            .unwrap_or([0; 32]);
        let state = match bytes {
            Some(bytes) => Self::decoded(&key, &bytes, sha, &mut load),
            None => {
                log::warn!("prop `{key}`: not on the site");
                PropState::Missing
            }
        };
        self.props.insert(key, state);
    }

    /// An overlay's bytes: the file the manifest names, an overlay made for that frame.
    fn decoded_overlay(
        key: &str,
        frame: u8,
        bytes: &[u8],
        sha: [u8; 32],
        load: &mut impl FnMut(&Model) -> Option<usize>,
    ) -> PropState {
        if gm_model::model_id(bytes) != sha {
            log::warn!("overlay `{key}`: the file is not the one the manifest names");
            return PropState::Missing;
        }
        match Model::decode(bytes) {
            Ok(m) if m.is_overlay() && m.frame == frame => match load(&m) {
                Some(slot) => {
                    log::info!(
                        "overlay `{key}` for frame {frame}: {} triangles, {}x{} atlas",
                        m.triangles(),
                        m.tex_w,
                        m.tex_h
                    );
                    PropState::Loaded(slot)
                }
                None => PropState::Missing,
            },
            Ok(_) => {
                log::warn!("overlay `{key}`: the file is not an overlay for frame {frame}");
                PropState::Missing
            }
            Err(e) => {
                log::warn!("overlay `{key}`: {e}");
                PropState::Missing
            }
        }
    }

    /// An official avatar's bytes: the file the manifest names, a body of that frame.
    fn decoded_body(
        key: &str,
        frame: u8,
        bytes: &[u8],
        sha: [u8; 32],
        load: &mut impl FnMut(&Model) -> Option<usize>,
    ) -> PropState {
        if gm_model::model_id(bytes) != sha {
            log::warn!("avatar {key}: the file is not the one the manifest names");
            return PropState::Missing;
        }
        match Model::decode(bytes) {
            Ok(m) if !m.is_prop() && m.frame == frame => match load(&m) {
                Some(slot) => {
                    log::info!(
                        "avatar {key}: {} triangles, {}x{} atlas",
                        m.triangles(),
                        m.tex_w,
                        m.tex_h
                    );
                    PropState::Loaded(slot)
                }
                None => PropState::Missing,
            },
            Ok(_) => {
                log::warn!("avatar {key}: the file is not a body of frame {frame}");
                PropState::Missing
            }
            Err(e) => {
                log::warn!("avatar {key}: {e}");
                PropState::Missing
            }
        }
    }

    fn decoded(
        key: &str,
        bytes: &[u8],
        sha: [u8; 32],
        load: &mut impl FnMut(&Model) -> Option<usize>,
    ) -> PropState {
        if gm_model::model_id(bytes) != sha {
            log::warn!("prop `{key}`: the file is not the one the manifest names");
            return PropState::Missing;
        }
        match Model::decode(bytes) {
            Ok(m) if m.is_prop() => match load(&m) {
                Some(slot) => PropState::Loaded(slot),
                None => PropState::Missing,
            },
            Ok(_) => {
                log::warn!("prop `{key}`: the file is a body, not a prop");
                PropState::Missing
            }
            Err(e) => {
                log::warn!("prop `{key}`: {e}");
                PropState::Missing
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PLAY-C C-35: a huntress in the list of characters was the Soldier with her bow
    /// until her model had come.
    #[test]
    fn a_look_is_to_come_until_it_is_here_or_known_to_be_missing() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut c = Content::load(&assets);
        let to_come = |c: &Content| c.look_to_come(Some("huntress"), 1);
        assert!(to_come(&c), "nobody has asked for it yet");
        c.avatars.insert("huntress".into(), PropState::Loading);
        assert!(to_come(&c), "it is on its way");
        c.avatars.insert("huntress".into(), PropState::Loaded(3));
        assert!(!to_come(&c));
        // A file that is not there never comes: what stands in for it is better than nobody.
        c.avatars.insert("huntress".into(), PropState::Missing);
        assert!(!to_come(&c));
        assert!(!Content::none("no bundle").look_to_come(Some("huntress"), 1));
    }
}
