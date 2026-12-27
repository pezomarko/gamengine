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
            let wanted: Vec<(String, String, Option<String>, u32)> = keys
                .iter()
                .filter_map(|key| {
                    let tree = file(key)?;
                    Some((key.clone(), tree, file(&format!("{key}_crown")), 0))
                })
                .collect();
            let left = Rc::new(RefCell::new(std::collections::VecDeque::from(wanted)));
            for _ in 0..AT_ONCE {
                let (left, to, base) = (left.clone(), to.clone(), base.clone());
                wasm_bindgen_futures::spawn_local(async move {
                    loop {
                        let next = left.borrow_mut().pop_front();
                        let Some((key, tree, crown, tries)) = next else {
                            return;
                        };
                        let get = |name: &str| crate::web::stamped(&format!("{base}/{name}"));
                        let Ok(Some(bytes)) = crate::web::fetch_bytes(&get(&tree)).await else {
                            if tries + 1 < TRIES {
                                log::warn!(
                                    "land tree `{key}`: its model did not come; asked again"
                                );
                                crate::web::sleep_ms(4_000).await;
                                left.borrow_mut().push_back((key, tree, crown, tries + 1));
                            } else {
                                log::warn!(
                                    "land tree `{key}`: its model did not come; its trees are not drawn"
                                );
                            }
                            continue;
                        };
                        let crown = match crown {
                            Some(c) => crate::web::fetch_bytes(&get(&c)).await.ok().flatten(),
                            None => None,
                        };
                        to.borrow_mut().push((key, bytes, crown));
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
