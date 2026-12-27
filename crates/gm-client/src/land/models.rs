//! The land's trees' models in a browser (WORLD.md 8, "The land in a browser"): fetched
//! from the pack's scenery on the page's origin behind the first frame, two at a time,
//! each with its crown where the pack has one; the trees of a model are drawn from the
//! frame after it came (`trees::Trees::came`). The site lists the scenery's files
//! (`files.txt`, written by `scripts/build-web.sh`), so a model without a crown, or one
//! the pack lacks, is never asked for. The list and the models are fetched as a land's
//! files are (`fetch::immutable`: a time limit, of the site after a failure, the site's
//! pause), and what fails is asked again after a wait that doubles to a minute, for as long
//! as it fails (review RV7, finding 4, and RV9, finding 2: the list was asked once, a model
//! three times in 9 s).

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// Models fetched at once: the tiles' fetches keep the rest of the browser's six.
const AT_ONCE: usize = 2;

/// A model that came: its key, its file's bytes, its crown's.
pub type Came = (String, Vec<u8>, Option<Vec<u8>>);

/// A model to fetch: its key, its file, its crown's file, its wait after its last failure
/// (seconds, 0 before one), and when it may be asked again.
type Wanted = (String, String, Option<String>, f64, f64);

/// The wait after a failure that followed one of `wait` seconds.
fn longer(wait: f64) -> f64 {
    use super::fetch::{RETRY_MOST_SECS, RETRY_SECS};
    if wait == 0.0 {
        RETRY_SECS
    } else {
        (wait * 2.0).min(RETRY_MOST_SECS)
    }
}

/// A file of the scenery's, as a land's file is fetched (`fetch::immutable`).
async fn scenery_file(url: &str, reload: bool) -> Option<Vec<u8>> {
    super::fetch::immutable(url, reload)
        .await
        .ok()
        .map(|(b, _)| b)
}

#[derive(Default)]
pub struct Models {
    inbox: Rc<RefCell<Vec<Came>>>,
}

impl Models {
    /// The models `keys` fetched from `base` (the scenery's address), in the format the GPU
    /// samples (`etc`: the ETC2 file where the pack has one).
    pub fn fetch(base: &str, keys: Vec<String>, etc: bool) -> Models {
        let inbox: Rc<RefCell<Vec<Came>>> = Rc::default();
        let (to, base) = (inbox.clone(), base.to_string());
        wasm_bindgen_futures::spawn_local(async move {
            // The list, asked again as a tile is until it comes.
            let list = crate::web::stamped(&format!("{base}/files.txt"));
            let mut wait = 0.0;
            let text = loop {
                if super::fetch::site_ready(0)
                    && let Some(text) = scenery_file(&list, wait > 0.0).await
                {
                    break text;
                }
                wait = longer(wait);
                log::warn!(
                    "{list}: no list of the scenery's files yet; asked again in {wait:.0} s"
                );
                crate::web::sleep_ms((wait * 1000.0) as u32).await;
            };
            let listed: HashSet<String> = String::from_utf8_lossy(&text)
                .lines()
                .map(|l| l.trim().to_string())
                .collect();
            let file = |key: &str| {
                let etc_file = format!("{key}.etc.gmm");
                if etc && listed.contains(&etc_file) {
                    return Some(etc_file);
                }
                let file = format!("{key}.gmm");
                listed.contains(&file).then_some(file)
            };
            // Each model with its crown, how many times it was asked for, and when it may
            // be asked again (seconds of the page's clock).
            let wanted: Vec<Wanted> = keys
                .iter()
                .filter_map(|key| {
                    let tree = file(key)?;
                    Some((key.clone(), tree, file(&format!("{key}_crown")), 0.0, 0.0))
                })
                .collect();
            let left = Rc::new(RefCell::new(std::collections::VecDeque::from(wanted)));
            for _ in 0..AT_ONCE {
                let (left, to, base) = (left.clone(), to.clone(), base.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    loop {
                        // The first whose time has come; while none has, a short wait (a
                        // model asked again waits in the queue, not in its worker).
                        let next = {
                            let mut left = left.borrow_mut();
                            if left.is_empty() {
                                return;
                            }
                            let now = super::fetch::now();
                            // (Not while the site rests.)
                            if super::fetch::site_ready(0) {
                                left.iter()
                                    .position(|w| w.4 <= now)
                                    .and_then(|k| left.remove(k))
                            } else {
                                None
                            }
                        };
                        let Some((key, tree, crown, wait, _)) = next else {
                            crate::web::sleep_ms(250).await;
                            continue;
                        };
                        let get = |name: &str| crate::web::stamped(&format!("{base}/{name}"));
                        let again = wait > 0.0;
                        let bytes = scenery_file(&get(&tree), again).await;
                        // A crown the site lists that did not come is asked again with its
                        // model.
                        let crowned = match &crown {
                            Some(c) => scenery_file(&get(c), again).await.map(Some),
                            None => Some(None),
                        };
                        match (bytes, crowned) {
                            (Some(bytes), Some(crown)) => to.borrow_mut().push((key, bytes, crown)),
                            // A crown failed three times: its trees are drawn bare (RV11, 10).
                            (Some(bytes), None) if wait >= super::fetch::RETRY_MOST_SECS => {
                                to.borrow_mut().push((key, bytes, None))
                            }
                            _ => {
                                let wait = longer(wait);
                                log::warn!(
                                    "land tree `{key}`: its model or crown did not come; asked again in {wait:.0} s"
                                );
                                let at = super::fetch::now() + wait;
                                left.borrow_mut().push_back((key, tree, crown, wait, at));
                            }
                        }
                    }
                });
            }
        });
        Models { inbox }
    }

    /// The models that came since the last frame.
    pub fn take(&mut self) -> Vec<Came> {
        std::mem::take(&mut *self.inbox.borrow_mut())
    }
}
