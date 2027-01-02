//! The hand-over (docs/EDITOR.md 7): his changes written to a folder for the land teams to
//! prove and merge, in three forms: the journal's lines in plain words (`CHANGES.md`), the
//! patch (`land.patch`, git's diff of the zone's folder), and the journal itself
//! (`journal.json`), which `gm-editor replay` applies by content on a newer tree whose tables
//! the land teams changed meanwhile: a changed line is found by its old text and written
//! anew, an added row is appended, a deleted row is found and taken out. A line not found any
//! more is said by the thing's name, and then nothing is written: never a half-applied table.
//! "Bring in the newest main" uses the same replay.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, anyhow, bail};

use crate::journal::{self, Entry, Journal};
use crate::params::Params;
use crate::tables::{Csv, Entities};
use crate::things::Zone;

/// The hand-over folder written: its path.
pub fn write(root: &Path, inputs: &Path, journal: &Journal, out: &Path) -> Result<PathBuf> {
    let zone = inputs
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "zone".into());
    // `YYYY-MM-DD-HHMM-zone`.
    let now = journal::now();
    let stamp = format!("{}-{}", &now[..10], now[11..16].replace(':', ""));
    let dir = out.join(format!("{stamp}-{zone}"));
    std::fs::create_dir_all(&dir).with_context(|| format!("making {}", dir.display()))?;
    let rel = journal::relative(root, inputs)?;
    let (patch, stat) = journal::patch(root, &rel)?;
    std::fs::write(dir.join("land.patch"), &patch)?;
    // The same form as the editor's own journal file, so that `replay` reads both.
    std::fs::write(
        dir.join("journal.json"),
        serde_json::to_string_pretty(&serde_json::json!({"entries": journal.to_json()}))?,
    )?;
    let head = journal::head(root).unwrap_or_default();
    let mut md = String::new();
    md.push_str(&format!(
        "# Changes to {zone} from the land editor\n\nMade on the commit {head} ({}), {} change{} in the editor's journal, in the order they were made.\nThe tables' changes: `land.patch` (git's diff of `{rel}`); the same changes as the editor wrote them: `journal.json`, which `gm-editor replay {} --root CHECKOUT` applies by content on a newer tree (a changed line found by its old text, an added row appended, a deleted row taken out; it writes nothing when a line is not found any more, and says which).\n\n",
        journal::now(),
        journal.entries.len(),
        if journal.entries.len() == 1 { "" } else { "s" },
        dir.join("journal.json").display()
    ));
    md.push_str("## What changed\n\n");
    for e in &journal.entries {
        md.push_str(&format!("- {} ({}): {}\n", e.when, e.file, e.words));
    }
    if journal.entries.iter().any(|e| e.file == "entities.map.txt") {
        md.push_str("\nPeople changed: `params.toml [people]` and `people.csv` are copies the editor does not update; bring them up with the posts above.\n");
    }
    if journal
        .entries
        .iter()
        .any(|e| e.action == "add" || e.action == "delete")
    {
        md.push_str("\nThings were added or taken away: the pinned counts in `crates/gm-tools/src/land/check.rs` and the land's pin move; the land teams set them again when they take the change.\n");
    }
    md.push_str(&format!("\n## git diff --stat\n\n```\n{stat}```\n"));
    std::fs::write(dir.join("CHANGES.md"), md)?;
    Ok(dir)
}

/// The journal read from a hand-over's `journal.json` (or a `journal.json` of the editor).
pub fn read_journal(path: &Path) -> Result<Vec<Entry>> {
    let j = Journal::load(path);
    if j.entries.is_empty() {
        bail!("no changes in {} (or not a journal)", path.display());
    }
    Ok(j.entries)
}

/// One change planned on a file's lines: what to find and what to write.
enum Step<'a> {
    Replace {
        at: usize,
        count: usize,
        with: &'a [String],
    },
    Remove {
        at: usize,
        count: usize,
    },
    Append {
        lines: &'a [String],
        place: &'a str,
    },
}

/// Where `lines` stand in `text`'s lines (the first match), or none.
fn find(text: &[String], lines: &[String]) -> Option<usize> {
    if lines.is_empty() || text.len() < lines.len() {
        return None;
    }
    (0..=text.len() - lines.len()).find(|&k| text[k..k + lines.len()] == *lines)
}

/// The journal's entries applied by content to the zone in `inputs`: every entry is found
/// first, and only when all are found are the files written. What was done, in words, or
/// the entries that could not be found (and nothing written).
pub fn replay(inputs: &Path, entries: &[Entry]) -> Result<Vec<String>> {
    // The files' lines, read once each.
    let mut files: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for e in entries {
        if !files.contains_key(&e.file) {
            let path = inputs.join(&e.file);
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            files.insert(e.file.clone(), text.lines().map(str::to_string).collect());
        }
    }
    let mut not_found = Vec::new();
    let mut words = Vec::new();
    // A dry run on copies, so that nothing is written when one entry fails.
    let mut work = files.clone();
    for e in entries {
        let text = work.get_mut(&e.file).unwrap();
        let step = match e.action.as_str() {
            "set" => match find(text, &e.before) {
                Some(at) => Step::Replace {
                    at,
                    count: e.before.len(),
                    with: &e.after,
                },
                None => {
                    not_found.push(format!("{}: {}", e.file, e.words));
                    continue;
                }
            },
            "delete" => match find(text, &e.before) {
                Some(at) => Step::Remove {
                    at,
                    count: e.before.len(),
                },
                None => {
                    not_found.push(format!("{}: {}", e.file, e.words));
                    continue;
                }
            },
            "add" => Step::Append {
                lines: &e.after,
                place: &e.place,
            },
            other => bail!("a change of the kind {other} is not known"),
        };
        apply(text, &e.file, step)?;
        words.push(e.words.clone());
    }
    if !not_found.is_empty() {
        bail!(
            "nothing was written: {} change{} could not be placed (the line is not in the file any more; somebody changed it meanwhile):\n{}",
            not_found.len(),
            if not_found.len() == 1 { "" } else { "s" },
            not_found.join("\n")
        );
    }
    // Every entry placed: written for real, each file read through its own reader, so that
    // what is written is what the editor would have written.
    for (file, lines) in &work {
        let path = inputs.join(file);
        let original = std::fs::read_to_string(&path)?;
        let end = if original.ends_with('\n') || original.is_empty() {
            "\n"
        } else {
            ""
        };
        let text = lines.join("\n") + end;
        // The result must read as a table (a broken file is never left behind).
        if file == "entities.map.txt" {
            Entities::parse(&path, &text)?;
        } else if file == "params.toml" {
            Params::parse(&path, &text)?;
        } else if file.ends_with(".csv") {
            Csv::parse(&path, file, &text)?;
        }
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(words)
}

fn apply(text: &mut Vec<String>, file: &str, step: Step) -> Result<()> {
    match step {
        Step::Replace { at, count, with } => {
            // The before and the after may differ in length (a block that gained a key's line).
            text.splice(at..at + count, with.iter().cloned());
        }
        Step::Remove { at, count } => {
            text.drain(at..at + count);
        }
        Step::Append { lines, place } => {
            if file == "params.toml" {
                // An item appended to its array: `section/array` of the entry's place.
                let (section, array) = place
                    .split_once('/')
                    .ok_or_else(|| anyhow!("an added item of params.toml says no array"))?;
                let mut in_section = false;
                let mut open = false;
                let mut close = None;
                for (k, l) in text.iter().enumerate() {
                    let c = l.split('#').next().unwrap_or("").trim();
                    if let Some(s) = c.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                        in_section = s.trim() == section;
                        continue;
                    }
                    if !in_section {
                        continue;
                    }
                    if !open {
                        if let Some((key, value)) = c.split_once('=')
                            && value.trim() == "["
                            && key.trim().trim_matches('"') == array
                        {
                            open = true;
                        }
                    } else if c.starts_with(']') {
                        close = Some(k);
                        break;
                    }
                }
                let at = close
                    .ok_or_else(|| anyhow!("no array {array} in [{section}] of params.toml"))?;
                for (k, l) in lines.iter().enumerate() {
                    text.insert(at + k, l.clone());
                }
            } else {
                text.extend(lines.iter().cloned());
            }
        }
    }
    Ok(())
}

/// The checkout brought to `origin/main` with the edits kept (docs/EDITOR.md 7): the
/// hand-over written first (nothing of his is lost), the zone's folder put back, the
/// checkout moved, the journal replayed on the new tree; when a change cannot be placed the
/// checkout goes back to where it was and the journal is replayed there, and the words say
/// which things met the land teams' changes. What happened, in words.
pub fn update(
    root: &Path,
    inputs: &Path,
    journal: &mut Journal,
    handover: &Path,
) -> Result<Vec<String>> {
    let mut words = Vec::new();
    let rel = journal::relative(root, inputs)?;
    let was = journal::head(root)?;
    let git = |args: &[&str]| -> Result<String> {
        let o = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .output()?;
        if !o.status.success() {
            bail!(
                "git {}: {}",
                args.join(" "),
                String::from_utf8_lossy(&o.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&o.stdout).into_owned())
    };
    git(&["fetch", "origin", "main"]).context("fetching origin (is the network up?)")?;
    // The newest main must hold the editor itself (its crate, its wrapper) and the zone's
    // folder; otherwise the move would take the editor away from under him (the next start
    // would find no wrapper and no crate) and nothing is moved.
    let needed = ["crates/gm-editor", "scripts/dev/land-editor.sh", &rel];
    let mut args = vec!["ls-tree", "--name-only", "origin/main", "--"];
    args.extend(needed.iter().copied());
    let listed = git(&args).context("reading what the newest main holds")?;
    let missing: Vec<&str> = needed
        .iter()
        .copied()
        .filter(|n| !listed.lines().any(|l| l.trim() == *n))
        .collect();
    if !missing.is_empty() {
        bail!(
            "the newest main does not hold the editor yet ({} missing from origin/main): wait until it is merged, then press Newest main again. The checkout stays at {} and nothing was moved; your changes stand as they are",
            missing.join(", "),
            &was[..10]
        );
    }
    // The hand-over written first: nothing of his is lost whatever follows.
    let dir = write(root, inputs, journal, handover)?;
    words.push(format!(
        "the changes were written to {} first",
        dir.display()
    ));
    git(&["checkout", "--", &rel])?;
    git(&["checkout", "--detach", "origin/main"]).context("moving the checkout to origin/main")?;
    let now = journal::head(root)?;
    words.push(format!(
        "the checkout moved from {} to {} (origin/main)",
        &was[..10],
        &now[..10]
    ));
    let entries = journal.entries.clone();
    match replay(inputs, &entries) {
        Ok(done) => {
            words.push(format!(
                "{} change{} placed again on the new tables",
                done.len(),
                if done.len() == 1 { "" } else { "s" }
            ));
        }
        Err(e) => {
            git(&["checkout", "--detach", &was])?;
            let again = replay(inputs, &entries)?;
            words.push(format!(
                "{e:#}\nThe checkout went back to {} and the {} changes were placed there again; nothing of yours is lost. Ask the land teams about those lines, or discard the change named and try again.",
                &was[..10],
                again.len()
            ));
        }
    }
    Ok(words)
}

/// The sub-command `gm-editor replay JOURNAL --root DIR --zone NAME`.
pub fn replay_command(journal_path: &Path, inputs: &Path) -> Result<()> {
    let entries = read_journal(journal_path)?;
    let _ = Zone::read(inputs)?;
    let words = replay(inputs, &entries)?;
    for w in &words {
        println!("placed: {w}");
    }
    println!(
        "{} change{} placed in {}",
        words.len(),
        if words.len() == 1 { "" } else { "s" },
        inputs.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A journal of three changes replayed on a copy of the valley whose tables the land
    /// teams changed meanwhile (a row added at the end, a row moved): every change is placed
    /// by its content; a change whose line is gone stops the whole replay with its name and
    /// nothing is written.
    #[test]
    fn a_journal_is_replayed_by_content_on_changed_tables_or_not_at_all() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/land/valley");
        let dir = std::env::temp_dir().join(format!("gm-editor-replay-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for n in [
            "dressing.csv",
            "entities.map.txt",
            "params.toml",
            "clearings.csv",
        ] {
            std::fs::copy(src.join(n), dir.join(n)).unwrap();
        }
        // The changes, made on the original copy with the editor's own functions.
        let mut zone = Zone::read(&dir).unwrap();
        let mut journal = Journal::load(&dir.join("journal.json"));
        let lists = crate::edit::lists(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."));
        let t = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "scenery")
            .unwrap();
        crate::edit::set(
            &mut zone,
            &mut journal,
            &lists,
            &t.id,
            &[("yaw_deg".into(), "33".into())],
        )
        .unwrap();
        let p = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "person")
            .unwrap();
        crate::edit::delete(&mut zone, &mut journal, &lists, &p.id).unwrap();
        let grain = zone
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "grain")
            .unwrap();
        crate::edit::move_to(
            &mut zone,
            &mut journal,
            &lists,
            None,
            &grain.id,
            grain.at[0] + 64.0,
            grain.at[1],
            None,
        )
        .unwrap();
        let changed = std::fs::read_to_string(dir.join("dressing.csv")).unwrap();
        let entries = journal.entries.clone();
        assert_eq!(entries.len(), 3);
        // The hand-over's folder holds the journal in the form `replay` reads, and the words.
        let root = src.join("../../..").canonicalize().unwrap();
        let out = write(
            &root,
            &root.join("assets/land/valley"),
            &journal,
            &dir.join("handover"),
        )
        .unwrap();
        assert_eq!(read_journal(&out.join("journal.json")).unwrap(), entries);
        let md = std::fs::read_to_string(out.join("CHANGES.md")).unwrap();
        assert!(
            md.contains("## What changed") && md.contains(&entries[0].words),
            "{md}"
        );
        // The land teams' newer tables: the originals with a row added at the end of the
        // dressing and a block added at the end of the places.
        let fresh = dir.join("fresh");
        std::fs::create_dir_all(&fresh).unwrap();
        for n in [
            "dressing.csv",
            "entities.map.txt",
            "params.toml",
            "clearings.csv",
        ] {
            std::fs::copy(src.join(n), fresh.join(n)).unwrap();
        }
        let mut d = std::fs::read_to_string(fresh.join("dressing.csv")).unwrap();
        d.push_str(
            "the Green,a new barrel,barrel,80000,73000,6480,0,1,ground,,,\"the teams' row\"\n",
        );
        std::fs::write(fresh.join("dressing.csv"), &d).unwrap();
        let mut e = std::fs::read_to_string(fresh.join("entities.map.txt")).unwrap();
        e.push_str("{\n\"classname\" \"gm_creature\"\n\"creature\" \"pilgrim\"\n\"encounter\" \"pilgrim#9\"\n\"origin\" \"1 2 3\"\n\"angle\" \"0\"\n}\n");
        std::fs::write(fresh.join("entities.map.txt"), &e).unwrap();
        let words = replay(&fresh, &entries).unwrap();
        assert_eq!(words.len(), 3);
        let after = std::fs::read_to_string(fresh.join("dressing.csv")).unwrap();
        assert!(
            after.ends_with("\"the teams' row\"\n"),
            "the teams' row stays at the end"
        );
        assert_eq!(
            after.lines().nth(t.line).unwrap(),
            changed.lines().nth(t.line).unwrap(),
            "the set line is the editor's"
        );
        let zone2 = Zone::read(&fresh).unwrap();
        assert!(
            zone2
                .things()
                .iter()
                .all(|x| x.name != p.name || x.at != p.at),
            "the person is gone"
        );
        let g2 = zone2
            .things()
            .into_iter()
            .find(|t| t.kind == "plot" && t.name == "grain")
            .unwrap();
        assert_eq!(g2.at[0], grain.at[0] + 64.0);
        // A changed line gone: nothing written, the thing named.
        let gone = dir.join("gone");
        std::fs::create_dir_all(&gone).unwrap();
        for n in [
            "dressing.csv",
            "entities.map.txt",
            "params.toml",
            "clearings.csv",
        ] {
            std::fs::copy(src.join(n), gone.join(n)).unwrap();
        }
        let mut d = std::fs::read_to_string(gone.join("dressing.csv")).unwrap();
        let old_line = src_line(&src.join("dressing.csv"), t.line);
        d = d.replace(&old_line, &old_line.replace(",1,ground,", ",1.5,ground,"));
        std::fs::write(gone.join("dressing.csv"), &d).unwrap();
        let before = std::fs::read_to_string(gone.join("entities.map.txt")).unwrap();
        let err = replay(&gone, &entries).unwrap_err().to_string();
        assert!(
            err.contains("nothing was written") && err.contains(&t.name),
            "{err}"
        );
        assert_eq!(
            std::fs::read_to_string(gone.join("entities.map.txt")).unwrap(),
            before,
            "the person is still there"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn src_line(path: &Path, line: usize) -> String {
        std::fs::read_to_string(path)
            .unwrap()
            .lines()
            .nth(line)
            .unwrap()
            .to_string()
    }
}
