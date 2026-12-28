//! Files that are one save. Who plays what names the movements of the grips' table, so one
//! of them new and the other old is a table the game cannot read; and the skills' numbers were
//! set on those movements. Before any is touched all the new texts are on the disk: in one file
//! (`NAME.saving`), with what they take the place of, and each beside its table, read back. Then
//! they take their places one after the other. Where one cannot, those before it go back; where
//! the bench ends between them (a crash, a lost current), the next start finds the file and
//! finishes the save.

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

/// The tables: the grips', who plays what, the skills'.
pub const FILES: usize = 3;

/// What they were (none: not there) and what they are to be (none: it is not written).
#[derive(Clone, Debug, PartialEq)]
pub struct Pair {
    pub was: [Option<String>; FILES],
    pub now: [Option<String>; FILES],
}

/// How a save of them ended when it did not end well.
pub enum Failed {
    /// All tables are as they were, and stay so.
    AsTheyWere(String),
    /// All are as they were, and what was to be written lies there and cannot be taken away:
    /// the next start writes it.
    Waits(String),
    /// Those of these places are new and could not be put back; the next start finishes it.
    Half(Vec<usize>, String),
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
        let now = self.now.iter().map(|t| of(t.as_deref()));
        let all: String = was.chain(now).collect();
        format!("{HEAD}{all}{END}")
    }

    /// One that is whole; none: it was not written to its end. (Of two files, as the bench had
    /// them until its skills' table: the third is not written.)
    fn read(text: &str) -> Option<Pair> {
        fn next(rest: &mut &str) -> Option<Option<String>> {
            let (long, after) = rest.split_once('\n')?;
            let long = match long {
                "-" => None,
                long => Some(long.parse::<usize>().ok()?),
            };
            let of = after.get(..long.unwrap_or(0))?.to_string();
            *rest = after.get(long.unwrap_or(0)..)?.strip_prefix('\n')?;
            Some(long.map(|_| of))
        }
        let mut rest = text.strip_prefix(HEAD)?;
        let mut all = Vec::new();
        while rest != END {
            all.push(next(&mut rest)?);
        }
        let (was, now) = match <[Option<String>; 6]>::try_from(all) {
            Ok([a, b, c, d, e, f]) => ([a, b, c], [d, e, f]),
            Err(two) => {
                let [a, b, c, d] = <[Option<String>; 4]>::try_from(two).ok()?;
                ([a, b, None], [Some(c?), Some(d?), None])
            }
        };
        Some(Pair { was, now })
    }

    /// Those that are written into their places, in this order.
    pub fn save(&self, at: [&Path; FILES], order: [usize; FILES]) -> Result<(), Failed> {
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
        let mut parts = Vec::new();
        for i in order {
            if let Some(text) = &self.now[i] {
                parts.push((i, Part::write(&to[i], text).map_err(as_were)?));
            }
        }
        for (n, (_, part)) in parts.iter().enumerate() {
            let Err(e) = part.take_its_place() else {
                continue;
            };
            let back = |i: usize| match &self.was[i] {
                Some(text) => put(&to[i], text),
                None => std::fs::remove_file(&to[i]).map_err(|e| e.to_string()),
            };
            let new = parts[..n].iter().rev().map(|(i, _)| *i);
            let left: Vec<usize> = new.filter(|i| back(*i).is_err()).collect();
            return Err(match left.is_empty() {
                true => as_were(e),
                false => Failed::Half(left, e),
            });
        }
        forget(&under_way);
        Ok(())
    }

    /// A save that was cut off finished, before the tables are read; what is to be said of it.
    /// Where it cannot be, that is an error: half of a pair is not worked on, the other half
    /// would be lost with the next save.
    pub fn finish(at: [&Path; FILES]) -> Result<Option<String>, String> {
        let under_way = begun(at[0]);
        let Ok(text) = std::fs::read_to_string(&under_way) else {
            return Ok(None);
        };
        let Some(pair) = Pair::read(&text) else {
            // (Not whole: no table was touched yet.)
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
        // (One that was not to be written is as it is to be.)
        let of = |i: usize| pair.now[i].as_ref();
        let new = [0, 1, 2].map(|i| of(i).is_none_or(|now| is(i, Some(now))));
        let known = [0, 1, 2].map(|i| new[i] || is(i, pair.was[i].as_ref()));
        if known != [true; FILES] {
            let left = under_way.with_extension("saving.left");
            let _ = std::fs::rename(&under_way, &left);
            return Ok(Some(format!(
                "A save was cut off here and the tables were changed since: they are as they are, \
                 and what it was to write is in {}",
                left.display()
            )));
        }
        for i in 0..FILES {
            if !new[i]
                && let Some(now) = of(i)
                && let Err(e) = put(&end_of_links(at[i]), now)
            {
                return Err(format!(
                    "The last save was cut off between the tables and cannot be finished yet \
                     ({e}). Nothing of it is lost: make that file and its folder writable, or \
                     room on the disk, and start the bench again"
                ));
            }
        }
        forget(&under_way);
        let words = "The last save was cut off between the tables: it is finished now";
        Ok((new != [true; FILES]).then(|| words.into()))
    }
}

/// A save that is under way, as it lies there.
#[cfg(test)]
pub fn tests_begin(grips: &Path, was: [Option<String>; FILES], now: [Option<String>; FILES]) {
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
        let paths = ["grips.toml", "anims.toml", "skills.toml"].map(|f| dir.join(f));
        let at = [0, 1, 2].map(|i| paths[i].as_path());
        for path in at {
            std::fs::write(path, "old").expect("written");
        }
        let under_way = begun(at[0]);
        let all = |text: &str| [0, 1, 2].map(|_| Some(text.to_string()));
        tests_begin(at[0], all("old"), all("one"));
        let pair = Pair {
            was: all("old"),
            now: all("two"),
        };
        may(&under_way, 0o444);
        may(&dir, 0o555);
        let waits = pair.save(at, [0, 1, 2]);
        may(&under_way, 0o644);
        let as_were = pair.save(at, [0, 1, 2]);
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
            was: [Some("a = 1\n".into()), None, None],
            now: [Some("č = 2".into()), None, Some("\nend\n".into())],
        };
        let text = pair.text();
        assert_eq!(Pair::read(&text), Some(pair));
        // One that a bench of two tables began.
        let two = format!("{HEAD}1\na\n-\n\n1\nb\n2\ncc\n{END}");
        let read = Pair::read(&two).expect("whole");
        assert_eq!(read.was, [Some("a".into()), None, None]);
        assert_eq!(read.now, [Some("b".into()), Some("cc".into()), None]);
        for to in 0..text.len() {
            let cut = text.get(..to);
            assert_eq!(cut.and_then(Pair::read), None, "{to}");
        }
    }
}
