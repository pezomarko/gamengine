//! The pose bench (LOOK.md 6.9): `gm-client --pose`. Three bodies side by side with the same
//! weapon in the same moment, and the numbers of `assets/content/grips.toml` that hold it
//! there as sliders: the grip in the fist, the carry, the guard, a movement of the weapon's
//! own; and who plays which movement, on whose legs (`anims.toml`). What is
//! changed is solved and drawn in the same frame by the game's own solver (`gm_model::anim`,
//! `grip`, `blow`); Save writes the changed rows back into the tables and touches nothing
//! else of them. Offline, and a program of its own (`gm-pose`, `--features pose`): the
//! players' client is not a byte larger for it.

mod acted;
#[cfg(test)]
mod acted_tests;
mod actions;
#[cfg(test)]
mod actions_tests;
mod angles;
mod answer;
mod beside;
mod bodies;
mod chooser;
mod clear;
mod copy;
mod desk;
mod every;
#[cfg(test)]
mod every_tests;
mod extremes;
mod film;
mod filmed;
mod filming;
#[cfg(test)]
mod filming_tests;
#[cfg(test)]
mod fixes_tests;
mod hands;
#[cfg(test)]
mod hands_tests;
mod joints;
mod keying;
#[cfg(test)]
mod keying_tests;
mod keys;
mod list;
mod moves;
mod own;
mod pair;
mod panel;
mod plays;
mod points;
mod posed;
mod posing;
#[cfg(test)]
mod posing_tests;
mod scroll;
mod sheet;
mod shelf;
mod skills;
#[cfg(test)]
mod skills_tests;
mod speed;
mod stage;
mod strip;
mod table;
mod take;
#[cfg(test)]
mod takes_tests;
#[cfg(test)]
mod tests;
mod timeline;
mod toml;
#[cfg(test)]
mod truth;
mod verdict;
mod view;
mod watched;
mod whole;
mod whose;
mod window;
mod witness;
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
    /// The one of who plays what; without, the one beside the grips' (`table::anims_of`).
    pub anims: Option<PathBuf>,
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
    let grips = opts.pose.grips.as_deref().unwrap_or(&own);
    let table = table::Table::open(grips, opts.pose.anims.as_deref(), &content)?;
    let abilities = moves::read(&content)?;
    // (What the content beside it lacks is named, and shown by nobody: the bench opens.)
    let mut set = set;
    for wrong in desk::lay(&mut set, &table, &table.rows, &abilities) {
        println!("pose bench: not shown: {wrong}");
    }
    // (And what the build counts by: without it the bench cannot say what the build says.)
    let built = assets.join(crate::content::DIR);
    verdict::world_of(&content, &built).map_err(|e| format!("the build's count: {e}"))?;
    let (holds, blows) = (table.rows.holds.len(), table.rows.blows.len());
    println!("pose bench: ready, {holds} holds and {blows} movements");
    Ok(())
}
