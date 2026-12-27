//! The land's trees' models in a browser (WORLD.md 8, "The land in a browser"): fetched
//! from the pack's scenery on the page's origin behind the first frame, two at a time,
//! each with its crown where the pack has one; the trees of a model are drawn from the
//! frame after it came (`trees::Trees::came`). The site lists the scenery's files
//! (`files.txt`, written by `scripts/build-web.sh`), so a model without a crown, or one
//! the pack lacks, is never asked for. A model that fails to come is asked again after a
//! pause, of the site, three times at the most (review RV7, finding 4: never again, and
//! every tree of its kind stayed undrawn).

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// Models fetched at once: the tiles' fetches keep the rest of the browser's six.
const AT_ONCE: usize = 2;
/// How many times a model is asked for at the most.
const TRIES: u32 = 3;

/// A model that came: its key, its file's bytes, its crown's.
pub type Came = (String, Vec<u8>, Option<Vec<u8>>);

/// A model to fetch: its key, its file, its crown's file, how many times it was asked
/// for, and when it may be asked again.
type Wanted = (String, String, Option<String>, u32, f64);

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
            let listed: HashSet<String> = match crate::web::fetch_bytes(&crate::web::stamped(
                &format!("{base}/files.txt"),
            ))
            .await
            {
                Ok(Some(text)) => String::from_utf8_lossy(&text)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .collect(),
                _ => {
                    log::warn!(
                        "{base}/files.txt: no list of the scenery's files; the land's trees are not drawn"
                    );
                    return;
                }
            };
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
                    Some((key.clone(), tree, file(&format!("{key}_crown")), 0, 0.0))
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
                            left.iter()
                                .position(|w| w.4 <= now)
                                .and_then(|k| left.remove(k))
                        };
                        let Some((key, tree, crown, tries, _)) = next else {
                            crate::web::sleep_ms(250).await;
                            continue;
                        };
                        let get = |name: &str| crate::web::stamped(&format!("{base}/{name}"));
                        let bytes = crate::web::fetch_bytes(&get(&tree)).await.ok().flatten();
                        // A crown the site lists that did not come is asked again with its
                        // model; the last time the model is drawn without it.
                        let crowned = match &crown {
                            Some(c) => crate::web::fetch_bytes(&get(c))
                                .await
                                .ok()
                                .flatten()
                                .map(Some),
                            None => Some(None),
                        };
                        let last = tries + 1 >= TRIES;
                        match (bytes, crowned) {
                            (Some(bytes), Some(crown)) => to.borrow_mut().push((key, bytes, crown)),
                            (Some(bytes), None) if last => {
                                log::warn!(
                                    "land tree `{key}`: its crown did not come; drawn without it"
                                );
                                to.borrow_mut().push((key, bytes, None));
                            }
                            (None, _) if last => log::warn!(
                                "land tree `{key}`: its model did not come; its trees are not drawn"
                            ),
                            _ => {
                                log::warn!(
                                    "land tree `{key}`: its model or crown did not come; asked again"
                                );
                                let again = super::fetch::now() + super::fetch::RETRY_SECS;
                                left.borrow_mut()
                                    .push_back((key, tree, crown, tries + 1, again));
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
