//! The pose bench (LOOK.md 6.9): `gm-client --pose`. Three bodies side by side with the same
//! weapon in the same moment, and the numbers of `assets/content/grips.toml` that hold it
//! there as sliders: the grip in the fist, the carry, the guard, the path of a blow. What is
//! changed is solved and drawn in the same frame by the game's own solver (`gm_model::anim`,
//! `grip`, `blow`); Save writes the changed rows back into the table and touches nothing
//! else of it. Offline, and the native client's alone.

mod angles;
mod bodies;
mod desk;
mod keys;
mod moves;
mod panel;
mod table;
#[cfg(test)]
mod tests;
mod toml;
mod view;
mod window;
mod write;

use std::path::PathBuf;

use crate::{Error, Options};

/// The window's title.
const NAME: &str = "Pose bench";
const NO_CLIPS: &str = "no clips in the content bundle: build the content first";

/// What `--pose` and `--grips PATH` ask for.
#[derive(Clone, Debug, Default)]
pub struct Ask {
    pub open: bool,
    /// `--pose-check`: no window; whether this client's bench and the content beside it fit
    /// (what `play.sh pose` asks before it ships them).
    pub check: bool,
    /// The table that is read and saved; the repo's (or the bundle's) own without.
    pub grips: Option<PathBuf>,
}

pub fn run(opts: Options) -> Result<(), Error> {
    if opts.pose.check {
        return check(&opts);
    }
    let own = || {
        let assets = crate::install_root().join(&opts.assets);
        assets.join("content").join(gm_content::grips::FILE)
    };
    let grips = opts.pose.grips.clone().unwrap_or_else(own);
    window::run(opts, grips)
}

/// The table, the weapons' clips and the abilities read as the window reads them, and held to
/// each other.
fn check(opts: &Options) -> Result<(), Error> {
    let assets = crate::install_root().join(&opts.assets);
    let content = assets.join("content");
    let own = content.join(gm_content::grips::FILE);
    let set = crate::content::Content::load(&assets).take_clips();
    let set = set.ok_or(NO_CLIPS)?;
    let table = table::Table::open(opts.pose.grips.as_deref().unwrap_or(&own), &content)?;
    desk::fits(&table, &set)?;
    moves::read(&content)?;
    let (holds, blows) = (table.rows.holds.len(), table.rows.blows.len());
    println!("pose bench: ready, {holds} holds and {blows} blows");
    Ok(())
}
