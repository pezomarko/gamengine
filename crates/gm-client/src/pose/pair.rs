//! Two files that are one save. Who plays what names the movements of the grips' table, so one
//! of them new and the other old is a table the game cannot read. Before either is touched both
//! new texts are on the disk: in one file (`NAME.saving`), with what they take the place of, and
//! each beside its table, read back. Then both take their places. Where the second cannot, the
//! first goes back; where the bench ends between the two (a crash, a lost current), the next
//! start finds the file and finishes the save.

use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

const HEAD: &str = "a save of the pose bench that was begun; its next start finishes it\n";
const END: &str = "end\n";

/// The file a path leads to, through whatever links: that one is written, and the link stays
/// a link.
pub fn end_of_links(path: &Path) -> PathBuf {
    let mut at = path.to_path_buf();
    for _ in 0..16 {
        let Ok(to) = std::fs::read_link(&at) else {
            break;
        };
        at = at.parent().unwrap_or(Path::new("")).join(to);
    }
    at
}

/// A new text beside its place, on the disk, read back.
struct Part {
    to: PathBuf,
    part: PathBuf,
}

impl Part {
    fn write(to: &Path, text: &str) -> Result<Part, String> {
        let part = Part {
            to: to.to_path_buf(),
            part: to.with_extension("toml.part"),
        };
        let done = (to.parent().map_or(Ok(()), std::fs::create_dir_all))
            .and_then(|()| std::fs::File::create(&part.part))
            .and_then(|mut file| {
                file.write_all(text.as_bytes())?;
                file.sync_all()
            })
            .and_then(|()| std::fs::read(&part.part))
            .map_err(|e| format!("{}: {e}", to.display()))?;
        match done == text.as_bytes() {
            true => Ok(part),
            false => Err(format!(
                "{}: it does not read back as written",
                to.display()
            )),
        }
    }

    fn take_its_place(&self) -> Result<(), String> {
        std::fs::rename(&self.part, &self.to).map_err(|e| format!("{}: {e}", self.to.display()))
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        // (Nothing is there once it has its place.)
        let _ = std::fs::remove_file(&self.part);
    }
}

/// A file written whole: beside its place, onto the disk, then renamed. (A full disk or a
/// lost current leaves the old one.)
pub fn put(to: &Path, text: &str) -> Result<(), String> {
    Part::write(to, text)?.take_its_place()
}

/// Both tables: what they were (none: not there) and what they are to be.
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub was: [Option<String>; 2],
    pub now: [String; 2],
}

/// How a save of both ended when it did not end well.
pub enum Failed {
    /// Both tables are as they were, and stay so.
    AsTheyWere(String),
    /// Both are as they were, and what was to be written lies there and cannot be taken away:
    /// the next start writes it.
    Waits(String),
    /// The one of this place is new and could not be put back; the next start finishes it.
    Half(usize, String),
}

/// Where a save that is under way lies: beside the grips' table.
pub fn begun(grips: &Path) -> PathBuf {
    let name = grips.file_name().unwrap_or_default().to_string_lossy();
    grips.with_file_name(format!("{name}.saving"))
}

/// A save that is under way taken away: whether no start finishes it any more. (Where a folder
/// lets nothing go, the file is emptied: one that is not whole is none.)
pub fn forget(under_way: &Path) -> bool {
    match std::fs::remove_file(under_way) {
        Ok(()) => true,
        Err(e) if e.kind() == ErrorKind::NotFound => true,
        Err(_) => std::fs::File::create(under_way).is_ok(),
    }
}

impl Pair {
    fn text(&self) -> String {
        let of = |text: Option<&str>| match text {
            Some(text) => format!("{}\n{text}\n", text.len()),
            None => "-\n\n".into(),
        };
        let was = self.was.iter().map(|t| of(t.as_deref()));
        let now = self.now.iter().map(|t| of(Some(t)));
        let all: String = was.chain(now).collect();
        format!("{HEAD}{all}{END}")
    }

    /// One that is whole; none: it was not written to its end.
    fn read(text: &str) -> Option<Pair> {
        let mut rest = text.strip_prefix(HEAD)?;
        let mut next = || -> Option<Option<String>> {
            let (long, after) = rest.split_once('\n')?;
            let long = match long {
                "-" => None,
                long => Some(long.parse::<usize>().ok()?),
            };
            let of = after.get(..long.unwrap_or(0))?.to_string();
            rest = after.get(long.unwrap_or(0)..)?.strip_prefix('\n')?;
            Some(long.map(|_| of))
        };
        let was = [next()?, next()?];
        let now = [next()??, next()??];
        (rest == END).then_some(Pair { was, now })
    }

    /// Both into their places, `first` the one before the other.
    pub fn save(&self, at: [&Path; 2], first: usize) -> Result<(), Failed> {
        let to = at.map(end_of_links);
        let under_way = begun(at[0]);
        let as_were = |e: String| match forget(&under_way) {
            true => Failed::AsTheyWere(e),
            false => Failed::Waits(e),
        };
        put(&under_way, &self.text()).map_err(as_were)?;
        let back = std::fs::read_to_string(&under_way).ok();
        if back.and_then(|t| Pair::read(&t)).as_ref() != Some(self) {
            let words = format!("{}: it does not read back", under_way.display());
            return Err(as_were(words));
        }
        let part = |i: usize| Part::write(&to[i], &self.now[i]);
        let parts = part(0).and_then(|a| Ok([a, part(1)?]));
        let parts = parts.map_err(as_were)?;
        let second = 1 - first;
        (parts[first].take_its_place()).map_err(as_were)?;
        if let Err(e) = parts[second].take_its_place() {
            let back = match &self.was[first] {
                Some(text) => put(&to[first], text),
                None => std::fs::remove_file(&to[first]).map_err(|e| e.to_string()),
            };
            return Err(match back {
                Ok(()) => as_were(e),
                Err(_) => Failed::Half(first, e),
            });
        }
        forget(&under_way);
        Ok(())
    }

    /// A save that was cut off finished, before the tables are read; what is to be said of it.
    /// Where it cannot be, that is an error: half of a pair is not worked on, the other half
    /// would be lost with the next save.
    pub fn finish(at: [&Path; 2]) -> Result<Option<String>, String> {
        let under_way = begun(at[0]);
        let Ok(text) = std::fs::read_to_string(&under_way) else {
            return Ok(None);
        };
        let Some(pair) = Pair::read(&text) else {
            // (Not whole: neither table was touched yet.)
            forget(&under_way);
            return Ok(None);
        };
        let there = at.map(|p| match std::fs::read_to_string(end_of_links(p)) {
            Ok(text) => Ok(Some(text)),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        });
        let is =
            |i: usize, text: Option<&String>| matches!(&there[i], Ok(now) if now.as_ref() == text);
        let new = [0, 1].map(|i| is(i, Some(&pair.now[i])));
        let known = [0, 1].map(|i| new[i] || is(i, pair.was[i].as_ref()));
        if known != [true, true] {
            let left = under_way.with_extension("saving.left");
            let _ = std::fs::rename(&under_way, &left);
            return Ok(Some(format!(
                "A save was cut off here and the tables were changed since: they are as they are, \
                 and what it was to write is in {}",
                left.display()
            )));
        }
        for i in [0, 1] {
            if !new[i]
                && let Err(e) = put(&end_of_links(at[i]), &pair.now[i])
            {
                return Err(format!(
                    "The last save was cut off between the two tables and cannot be finished yet \
                     ({e}). Nothing of it is lost: make that file and its folder writable, or \
                     room on the disk, and start the bench again"
                ));
            }
        }
        forget(&under_way);
        let words = "The last save was cut off between the two tables: it is finished now";
        Ok((new != [true, true]).then(|| words.into()))
    }
}

/// A save that is under way, as it lies there.
#[cfg(test)]
pub fn tests_begin(grips: &Path, was: [Option<String>; 2], now: [String; 2]) {
    put(&begun(grips), &Pair { was, now }.text()).expect("written");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The third review's finding 5: a folder that takes nothing and lets nothing go, with an
    /// older save in it. That both tables are as they were is said only where no start writes it.
    #[cfg(unix)]
    #[test]
    fn a_save_that_cannot_be_taken_back_is_said_to_wait() {
        use std::os::unix::fs::PermissionsExt;
        let may = |path: &Path, mode: u32| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(path, mode).expect("a mode");
        };
        let dir = std::env::temp_dir().join(format!("gm-pair-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a directory");
        let paths = ["grips.toml", "anims.toml"].map(|f| dir.join(f));
        let at = [paths[0].as_path(), paths[1].as_path()];
        for path in at {
            std::fs::write(path, "old").expect("written");
        }
        let under_way = begun(at[0]);
        let was = || [0, 1].map(|_| Some("old".to_string()));
        tests_begin(at[0], was(), ["one".into(), "one".into()]);
        let pair = Pair {
            was: was(),
            now: ["two".into(), "two".into()],
        };
        may(&under_way, 0o444);
        may(&dir, 0o555);
        let waits = pair.save(at, 0);
        may(&under_way, 0o644);
        let as_were = pair.save(at, 0);
        may(&dir, 0o755);
        assert!(matches!(waits, Err(Failed::Waits(_))));
        assert!(matches!(as_were, Err(Failed::AsTheyWere(_))));
        assert_eq!(Pair::finish(at), Ok(None));
        for path in at {
            assert_eq!(std::fs::read_to_string(path).expect("there"), "old");
        }
    }

    #[test]
    fn a_save_that_is_under_way_reads_back_or_is_none() {
        let pair = Pair {
            was: [Some("a = 1\n".into()), None],
            now: ["č = 2".into(), "\nend\n".into()],
        };
        let text = pair.text();
        assert_eq!(Pair::read(&text), Some(pair));
        for to in 0..text.len() {
            let cut = text.get(..to);
            assert_eq!(cut.and_then(Pair::read), None, "{to}");
        }
    }
}
