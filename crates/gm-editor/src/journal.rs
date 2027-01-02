//! The editor's journal (docs/EDITOR.md 5): every change it wrote to a table, in words and as
//! the lines before and after, kept under `target/editor/journal.json` across starts, so
//! that a thing's changes can be taken back one thing at a time, and the hand-over can say
//! what changed. The way back for everything is git's: the patch written to a dated file
//! first, then `git checkout -- ZONE`. Never `git stash` (its stack is shared by every
//! worktree of a clone).

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

/// One change written to one file.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub when: String,
    pub file: String,
    /// `set`, `add` or `delete`.
    pub action: String,
    /// The line the change was at (from 0; an entity's: its `{`), as it was then.
    pub line: usize,
    /// The lines before the change (none for `add`) and after it (none for `delete`).
    pub before: Vec<String>,
    pub after: Vec<String>,
    /// What changed, in words: "moved barrel (dressing.csv) from 2954.0, 3431.0 m to ...".
    pub words: String,
    /// Where an added item of `params.toml` belongs (`section/array`), for a replay on
    /// another tree; empty otherwise.
    pub place: String,
}

impl Entry {
    fn to_json(&self) -> Value {
        json!({
            "when": self.when, "file": self.file, "action": self.action, "line": self.line,
            "before": self.before, "after": self.after, "words": self.words, "place": self.place,
        })
    }

    fn from_json(v: &Value) -> Option<Entry> {
        let s = |k: &str| v.get(k)?.as_str().map(str::to_string);
        let lines = |k: &str| -> Option<Vec<String>> {
            v.get(k)?
                .as_array()?
                .iter()
                .map(|l| l.as_str().map(str::to_string))
                .collect()
        };
        Some(Entry {
            when: s("when")?,
            file: s("file")?,
            action: s("action")?,
            line: v.get("line")?.as_u64()? as usize,
            before: lines("before")?,
            after: lines("after")?,
            words: s("words")?,
            place: s("place").unwrap_or_default(),
        })
    }
}

pub struct Journal {
    path: PathBuf,
    pub entries: Vec<Entry>,
}

/// The clock as "YYYY-MM-DD HH:MM:SS" in this machine's local time (no dependency: from the
/// epoch by hand, the zone's offset asked of `date` once).
pub fn now() -> String {
    stamp(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    )
}

/// The machine's offset from UTC in seconds (`date +%z`), read once; 0 when it cannot be read.
fn local_offset() -> i64 {
    static OFFSET: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *OFFSET.get_or_init(|| {
        let out = Command::new("date").arg("+%z").output().ok();
        let text = out
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let b = text.as_bytes();
        if b.len() == 5 && (b[0] == b'+' || b[0] == b'-') {
            let h: i64 = text[1..3].parse().unwrap_or(0);
            let m: i64 = text[3..5].parse().unwrap_or(0);
            let v = h * 3600 + m * 60;
            if b[0] == b'-' { -v } else { v }
        } else {
            0
        }
    })
}

/// Seconds since the epoch as "YYYY-MM-DD HH:MM:SS" in local time.
pub fn stamp(secs: u64) -> String {
    let secs = (secs as i64 + local_offset()).max(0) as u64;
    let days = secs / 86400;
    let (h, m, s) = ((secs / 3600) % 24, (secs / 60) % 60, secs % 60);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{m:02}:{s:02}")
}

impl Journal {
    pub fn load(path: &Path) -> Journal {
        let entries = std::fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| {
                v.get("entries")?
                    .as_array()?
                    .iter()
                    .map(Entry::from_json)
                    .collect::<Option<Vec<_>>>()
            })
            .unwrap_or_default();
        Journal {
            path: path.to_path_buf(),
            entries,
        }
    }

    pub fn save(&self) -> Result<()> {
        if let Some(p) = self.path.parent() {
            std::fs::create_dir_all(p)?;
        }
        let v = json!({"entries": self.entries.iter().map(Entry::to_json).collect::<Vec<_>>()});
        std::fs::write(&self.path, serde_json::to_string_pretty(&v)?)
            .with_context(|| format!("writing {}", self.path.display()))
    }

    pub fn push(&mut self, e: Entry) -> Result<()> {
        self.entries.push(e);
        self.save()
    }

    pub fn clear(&mut self) -> Result<()> {
        self.entries.clear();
        self.save()
    }

    pub fn to_json(&self) -> Value {
        json!(self.entries.iter().map(Entry::to_json).collect::<Vec<_>>())
    }

    /// The lines a thing had before the editor first touched it, found from the lines it has
    /// now by walking the file's changes back: `Some(lines)` for a thing that was set, `None`
    /// for one the editor added (nothing to go back to: it goes), and an error when the
    /// editor never touched these lines. The entries walked are returned too, so that the
    /// caller can drop them.
    pub fn origin_of(
        &self,
        file: &str,
        now: &[String],
    ) -> Result<(Option<Vec<String>>, Vec<usize>)> {
        let mut current: Vec<String> = now.to_vec();
        let mut walked = Vec::new();
        loop {
            let found = self
                .entries
                .iter()
                .enumerate()
                .rev()
                .find(|(k, e)| e.file == file && e.after == current && !walked.contains(k));
            match found {
                Some((k, e)) => {
                    walked.push(k);
                    if e.action == "add" {
                        return Ok((None, walked));
                    }
                    current = e.before.clone();
                }
                None => {
                    if walked.is_empty() {
                        bail!("the editor did not change this thing");
                    }
                    return Ok((Some(current), walked));
                }
            }
        }
    }

    /// Entries dropped by their indices (after a discard).
    pub fn drop(&mut self, indices: &[usize]) -> Result<()> {
        let mut keep = Vec::new();
        for (k, e) in self.entries.drain(..).enumerate() {
            if !indices.contains(&k) {
                keep.push(e);
            }
        }
        self.entries = keep;
        self.save()
    }

    /// The deletions not taken back (the page reads them from the journal's entries).
    #[cfg(test)]
    pub fn deleted(&self) -> Vec<(usize, &Entry)> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.action == "delete")
            .collect()
    }
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let o = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .context("running git")?;
    if !o.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&o.stderr)
        );
    }
    Ok(String::from_utf8_lossy(&o.stdout).into_owned())
}

/// The zone's changes as git sees them: the patch and its stat.
pub fn patch(root: &Path, zone_rel: &str) -> Result<(String, String)> {
    Ok((
        git(root, &["diff", "--", zone_rel])?,
        git(root, &["diff", "--stat", "--", zone_rel])?,
    ))
}

/// Every change of the zone's folder taken back: the patch written to `out` first (nothing
/// of his is lost), then the folder put back as the commit has it. Untracked files are left
/// alone (the editor makes none).
pub fn discard_all(root: &Path, zone_rel: &str, out: &Path) -> Result<PathBuf> {
    let (p, _) = patch(root, zone_rel)?;
    if let Some(d) = out.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(out, &p).with_context(|| format!("writing {}", out.display()))?;
    git(root, &["checkout", "--", zone_rel])?;
    Ok(out.to_path_buf())
}

/// The commit the checkout stands on.
pub fn head(root: &Path) -> Result<String> {
    Ok(git(root, &["rev-parse", "HEAD"])?.trim().to_string())
}

/// A path under the root, relative, for git.
pub fn relative(root: &Path, path: &Path) -> Result<String> {
    path.strip_prefix(root)
        .map(|p| p.display().to_string())
        .map_err(|_| anyhow!("{} is not under {}", path.display(), root.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_s_origin_is_found_by_walking_its_changes_back() {
        let dir = std::env::temp_dir().join(format!("gm-editor-journal-{}", std::process::id()));
        let mut j = Journal::load(&dir.join("journal.json"));
        let e = |action: &str, before: &[&str], after: &[&str]| Entry {
            when: now(),
            file: "dressing.csv".into(),
            action: action.into(),
            line: 5,
            before: before.iter().map(|s| s.to_string()).collect(),
            after: after.iter().map(|s| s.to_string()).collect(),
            words: String::new(),
            place: String::new(),
        };
        j.push(e("set", &["a,1"], &["a,2"])).unwrap();
        j.push(e("set", &["a,2"], &["a,3"])).unwrap();
        j.push(e("add", &[], &["b,1"])).unwrap();
        j.push(e("delete", &["c,1"], &[])).unwrap();
        let (orig, walked) = j.origin_of("dressing.csv", &["a,3".into()]).unwrap();
        assert_eq!(orig, Some(vec!["a,1".to_string()]));
        assert_eq!(walked, vec![1, 0]);
        let (orig, walked) = j.origin_of("dressing.csv", &["b,1".into()]).unwrap();
        assert_eq!(orig, None);
        assert_eq!(walked, vec![2]);
        assert!(j.origin_of("dressing.csv", &["z,9".into()]).is_err());
        assert_eq!(j.deleted().len(), 1);
        // Kept across a load, and dropped by index.
        let mut k = Journal::load(&dir.join("journal.json"));
        assert_eq!(k.entries, j.entries);
        k.drop(&[1, 0]).unwrap();
        assert_eq!(k.entries.len(), 2);
        assert_eq!(k.entries[0].action, "add");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(now().len(), 19);
    }
}
