//! The recorded sounds in a browser (SOUND.md 5, 2.3): the bank fetched behind a session's
//! first files, as the music's is (`music_web.rs`), and every take made the browser's own
//! buffer by `decodeAudioData`, which decodes on a thread of the browser's: the page's own
//! thread, which draws the frames, decodes nothing. The sounds are told of once all of them
//! are there; until then, and in a browser that cannot decode them, the patches play.

use std::cell::RefCell;
use std::rc::Rc;

use gm_model::sound::bank::Table;
use js_sys::Uint8Array;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioBuffer, AudioContext};

/// The bank's tables and its takes, each ready to play.
pub type Come = (Table, Vec<AudioBuffer>);

/// How many times the site is asked, the waits between doubling from two seconds.
const TRIES: u32 = 4;

#[derive(Default)]
pub struct Fetching {
    /// Where the page's assets are.
    assets: String,
    got: Rc<RefCell<Option<Result<Come, String>>>>,
    /// A fetch or its decoding is on its way.
    asking: bool,
    /// The browser's own cache was asked: the front screens' only way (WEB.md 4.2).
    cache_asked: bool,
    tries: u32,
    next_try: f64,
}

impl Fetching {
    pub fn start(&mut self, assets: &str) {
        self.assets = assets.to_string();
    }

    /// The frame, once the person's gesture has made the context: the bank asked for (the
    /// browser's cache first, the site only from the first frame in a zone, again after a
    /// failure); what has come, once.
    pub fn frame(&mut self, context: &AudioContext, in_zone: bool) -> Option<Come> {
        let now = js_sys::Date::now() / 1000.0;
        let got = self.got.borrow_mut().take();
        match got {
            Some(Ok(come)) => {
                log::info!("recorded sounds: {} takes decoded", come.1.len());
                return Some(come);
            }
            Some(Err(e)) => {
                self.asking = false;
                if self.tries > 0 {
                    log::info!("recorded sounds: none yet, the patches play ({e})");
                    self.next_try = now + f64::from(1u32 << self.tries);
                }
            }
            None => {}
        }
        if self.asking || self.tries >= TRIES {
            return None;
        }
        let cache_only = !self.cache_asked;
        if !cache_only && (!in_zone || now < self.next_try) {
            return None;
        }
        self.cache_asked = true;
        self.tries += u32::from(!cache_only);
        self.asking = true;
        let url = crate::web::stamped(&format!("{}/samples/samples.gsb", self.assets));
        let (cell, context) = (self.got.clone(), context.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let come = come(&url, cache_only, &context).await;
            *cell.borrow_mut() = Some(come);
        });
        None
    }
}

async fn come(url: &str, cache_only: bool, context: &AudioContext) -> Result<Come, String> {
    let data = if cache_only {
        crate::web::cached_bytes(url).await
    } else {
        crate::web::fetch_bytes(url).await?
    };
    let data = data.ok_or_else(|| format!("{url}: not there"))?;
    let table = Table::read(&data)?;
    let mut takes = Vec::with_capacity(table.takes.len());
    for i in 0..table.takes.len() {
        // (One after another: the browser's decoder has the rest of the machine's cores to
        // leave alone, and nothing waits for these.)
        let stream = Uint8Array::from(&table.stream(&data, i)[..]);
        let failed = |_| format!("take {i}: this browser does not decode it");
        let decoding = context
            .decode_audio_data(&stream.buffer())
            .map_err(failed)?;
        let buffer = JsFuture::from(decoding).await.map_err(failed)?;
        takes.push(buffer.unchecked_into());
    }
    Ok((table, takes))
}
