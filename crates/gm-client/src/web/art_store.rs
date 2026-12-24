//! The browser's store of the world's tiles (WEB.md 4.1): the Cache API's `gm-art-v1`, a
//! second cache beside the models' (`store.rs`), so that a second visit fetches no tile.
//! A file is kept under its name and the SHA-256 the pack's index gives it, so a tile that
//! changed is a key nobody asks for, and [`prune`] removes it. There is no cap to keep:
//! the whole pack in both formats is under 12 MB (`[art] max_store_bytes_*` are 24 and
//! 64 MiB), and a browser that refuses a write only costs the next visit a fetch.

use js_sys::{Array, Uint8Array};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;

pub const CACHE_NAME: &str = "gm-art-v1";
/// Keys are URLs the cache never fetches: `<base><file>/<sha256 hex>`.
const KEY_BASE: &str = "https://gm-cache.invalid/art/";

pub fn key(file: &str, sha256: &[u8; 32]) -> String {
    format!("{KEY_BASE}{file}/{}", gm_model::id_hex(sha256))
}

async fn open() -> Option<web_sys::Cache> {
    let storage = web_sys::window()?.caches().ok()?;
    let cache = JsFuture::from(storage.open(CACHE_NAME)).await.ok()?;
    Some(cache.unchecked_into())
}

/// A file as it was stored, or nothing.
pub async fn read(key: &str) -> Option<Vec<u8>> {
    let cache = open().await?;
    let found = JsFuture::from(cache.match_with_str(key)).await.ok()?;
    let response = found.dyn_into::<web_sys::Response>().ok()?;
    let body = JsFuture::from(response.array_buffer().ok()?).await.ok()?;
    Some(Uint8Array::new(&body).to_vec())
}

/// Keep a file. A browser that will not (private windows, a full disk) is not asked twice
/// in vain: the file is fetched again next visit.
pub async fn write(key: &str, data: &[u8]) {
    let Some(cache) = open().await else { return };
    let body = Uint8Array::from(data);
    if let Ok(response) = web_sys::Response::new_with_opt_buffer_source(Some(&body)) {
        let _ = JsFuture::from(cache.put_with_str(key, &response)).await;
    }
}

/// Remove every entry whose key is not one of `valid`: tiles that changed or went.
pub async fn prune(valid: &std::collections::HashSet<String>) {
    let Some(cache) = open().await else { return };
    let Ok(keys) = JsFuture::from(cache.keys()).await else {
        return;
    };
    let keys: Array = keys.unchecked_into();
    for k in keys.iter() {
        let url = k.unchecked_into::<web_sys::Request>().url();
        if !valid.contains(&url) {
            let _ = JsFuture::from(cache.delete_with_str(&url)).await;
        }
    }
}
