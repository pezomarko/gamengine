//! The tables as the bench holds them: the grips' (how everything is held, and the movements),
//! `anims.toml` (who plays which, and the holds) and what was set of the skills, changed in
//! memory, and saved ([`super::write`], [`super::plays`], [`super::skills`] make the texts). What is saved is read back before it
//! takes the old file's place, and nothing that somebody else wrote is written over.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use gm_content::grips::{
    BackRow, BlowRow, Grips, HoldRow, KeyRow, KickRow, Laid, PropRow, Reach, SecondRow, StanceRow,
};

use gm_content::plays::{Names, PlayRow, Resolved};

use super::pair::{FILES, Failed, Pair, begun, end_of_links, forget, put};
use super::plays::{self, Player};
use super::posed::{Folder, Posed, folder_of};
use super::skills::{self, Change};
use super::toml::{self, Item, Section};
use super::write::written;

/// What the bench changes: the holds' rows, the weapons' own, the blows' paths, who plays what
/// (`anims.toml`'s rows, in the bench's order), and what of the skills is not the game's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rows {
    pub holds: BTreeMap<String, HoldRow>,
    pub props: BTreeMap<String, PropRow>,
    pub blows: BTreeMap<String, BlowRow>,
    pub plays: Vec<PlayRow>,
    pub skills: BTreeMap<String, Change>,
    /// The weapons' own poses, by weapon and action: no table's, each a file (`my-moves/`).
    pub poses: BTreeMap<String, Posed>,
}

/// The names of the rows of `now` that are not the same in `was`, and of those it lost.
fn apart<R: PartialEq>(
    kind: &str,
    was: &BTreeMap<String, R>,
    now: &BTreeMap<String, R>,
) -> Vec<String> {
    let gone = was.keys().filter(|k| !now.contains_key(*k));
    let other = (now.iter())
        .filter(|(k, row)| was.get(*k) != Some(row))
        .map(|(k, _)| k);
    other.chain(gone).map(|k| format!("{kind} {k}")).collect()
}

impl Rows {
    fn of(grips: &Grips, plays: Vec<PlayRow>, skills: BTreeMap<String, Change>) -> Rows {
        Rows {
            holds: grips.holds.clone(),
            props: grips.props.clone(),
            blows: grips.blows.clone(),
            plays,
            skills,
            poses: BTreeMap::new(),
        }
    }

    /// The names of the grips' rows that differ from those of `was`.
    fn held_apart(&self, was: &Rows) -> Vec<String> {
        let mut out = apart("hold", &was.holds, &self.holds);
        out.extend(apart("weapon", &was.props, &self.props));
        out.extend(apart("movement", &was.blows, &self.blows));
        out
    }

    /// The names of all the rows that differ from those of `was`.
    pub fn apart(&self, was: &Rows) -> Vec<String> {
        let mut out = self.held_apart(was);
        out.extend(apart("skill", &was.skills, &self.skills));
        out.extend(apart("own", &was.poses, &self.poses));
        let gone = was.plays.iter().filter(|r| !self.plays.contains(r));
        let new = self.plays.iter().filter(|r| !was.plays.contains(r));
        for name in gone.chain(new).map(Player::key) {
            if !out.contains(&name) {
                out.push(name);
            }
        }
        // (The same rows in another order among themselves.)
        if out.is_empty() && self.plays != was.plays {
            out.push("who plays what".into());
        }
        out
    }
}

/// A file as it is written, and as the bench last read or wrote it.
#[derive(Clone, Debug, Default)]
struct Text {
    path: PathBuf,
    /// None: it is not there yet (and is written once something of it is changed).
    file: Option<String>,
    /// What the changes are written into: the file's, and what it lacked.
    base: String,
}

/// What stands where a file is to be written.
#[derive(Clone, Copy, PartialEq)]
enum There {
    AsItWas,
    Gone,
    Another,
}

impl Text {
    fn there(&self) -> There {
        let bytes = std::fs::read(end_of_links(&self.path));
        match (bytes, &self.file) {
            (Ok(bytes), Some(file)) if bytes == file.as_bytes() => There::AsItWas,
            (Ok(_), _) => There::Another,
            (Err(e), file) if e.kind() == ErrorKind::NotFound => match file {
                Some(_) => There::Gone,
                None => There::AsItWas,
            },
            (Err(_), _) => There::Another,
        }
    }

    fn put(&mut self, text: String) -> Result<(), String> {
        let to = end_of_links(&self.path);
        put(&to, &text)?;
        self.is(text);
        Ok(())
    }

    /// It has this text now.
    fn is(&mut self, text: String) {
        self.file = Some(text.clone());
        self.base = text;
    }
}

pub struct Table {
    /// The grips' table, and that of who plays what.
    grips: Text,
    anims: Text,
    /// What was set of the skills: a file that is there only once something was.
    skills: Text,
    /// The weapons' own poses.
    folder: Folder,
    /// The rows as the files have them.
    pub saved: Rows,
    /// The rows as they are now.
    pub rows: Rows,
    /// The rows of who plays what as the game has them (the content's own), and its movements.
    pub game: Vec<PlayRow>,
    pub theirs: Vec<String>,
    /// Those movements as the game has them, whatever this table made of them.
    pub game_blows: BTreeMap<String, BlowRow>,
    /// Which prop is of which hold.
    of: BTreeMap<String, Vec<String>>,
    /// What of the files could not be read as it stands, and what was done about it, a
    /// sentence each.
    pub mended: Vec<String>,
}

/// Where a save went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// Nothing was to be written.
    Nothing,
    /// Into the file that was opened.
    There,
    /// The file was gone: written there anew.
    Anew,
    /// Somebody else had changed the file: beside it, and the bench goes on with that one.
    Beside,
}

/// As a number is kept and written: four decimals (a direction's angle to a hundredth of a
/// degree).
pub fn tidy(v: f32) -> f32 {
    let v = (f64::from(v) * 1e4).round() / 1e4;
    // (No -0.)
    v as f32 + 0.0
}

/// A blow that names its edge at some of its moments and not at the others.
fn half_edged(row: &BlowRow) -> bool {
    let edged = row.keys.iter().filter(|k| k.edge.is_some()).count();
    edged != 0 && edged != row.keys.len()
}

/// The table of who plays what that goes with a table of grips: the one beside it, by its
/// name (`my-grips.toml`, `my-anims.toml`).
pub fn anims_of(grips: &Path) -> PathBuf {
    named_like(grips, "anims")
}

/// And that of the skills (`my-skills.toml`). Beside the game's own tables it is called so too:
/// it is none of them.
pub fn skills_of(grips: &Path) -> PathBuf {
    let path = named_like(grips, "skills");
    match path.file_name().is_some_and(|name| name == "skills.toml") {
        true => path.with_file_name("my-skills.toml"),
        false => path,
    }
}

fn named_like(grips: &Path, what: &str) -> PathBuf {
    let name = grips.file_name().unwrap_or_default().to_string_lossy();
    match name.contains("grips") {
        true => grips.with_file_name(name.replace("grips", what)),
        false => grips.with_file_name(format!("{what}-{name}")),
    }
}

/// The sections of the game's own table that `text` lacks of what its holds name and of the
/// movements that `plays` name, as they are written there; and their names.
fn lacking(
    text: &str,
    own: &str,
    of: &BTreeMap<String, Vec<String>>,
    plays: &[PlayRow],
) -> Result<(String, Vec<String>), String> {
    let has = toml::read(text)?;
    let Ok(theirs) = toml::read(own) else {
        return Ok((String::new(), Vec::new()));
    };
    let (mut out, mut names) = (String::new(), Vec::new());
    for s in theirs
        .iter()
        .filter(|s| !has.iter().any(|h| h.path == s.path))
    {
        let [kind, name] = s.path.as_slice() else {
            continue;
        };
        let wanted = match kind.as_str() {
            "hold" => of.contains_key(name),
            "prop" => of.values().flatten().any(|p| p == name),
            "blow" => plays.iter().any(|r| r.path.as_ref() == Some(name)),
            _ => false,
        };
        if wanted {
            out += &format!("\n{}", &own[s.head..s.end(own)]);
            names.push(format!("{kind} {name}").replace("prop ", "weapon "));
        }
    }
    Ok((out, names))
}

impl Table {
    /// The table at `path` with the one of who plays what: the one named, or the one beside
    /// it, or the game's own where there is none yet. `content`: the game's own tables.
    pub fn open(path: &Path, anims: Option<&Path>, content: &Path) -> Result<Table, String> {
        // (Whole: it is found again when the directory the bench was started in is gone.)
        let whole = |p: &Path| std::path::absolute(p).unwrap_or(p.to_path_buf());
        let path = whole(path);
        let anims = anims.map_or_else(|| anims_of(&path), whole);
        let skills = skills_of(&path);
        let cut_off = Pair::finish([&path, &anims, &skills])?;
        let text = read_file(&path)?;
        let own = read_file(&content.join(gm_content::plays::FILE))?;
        let file = match anims.is_file() {
            true => Some(read_file(&anims)?),
            false => None,
        };
        let set = match skills.is_file() {
            true => Some(read_file(&skills)?),
            false => None,
        };
        let read = skills::read(set.as_deref().unwrap_or_default());
        let (numbers, odd) = read.map_err(|e| format!("{}: {e}", skills.display()))?;
        let who = file.clone().unwrap_or_else(|| own.clone());
        let bad = |e: String| format!("{}: {e}", path.display());
        let bad_who = |e: String| format!("{}: {e}", anims.display());
        let sections = toml::read(&who).map_err(bad_who)?;
        let of = holds_of(&sections);
        let plays = plays::rows(&sections).map_err(bad_who)?;
        let game = plays::rows(&toml::read(&own)?)?;
        let theirs = read_file(&content.join(gm_content::grips::FILE)).unwrap_or_default();
        let (more, added) = lacking(&text, &theirs, &of, &plays).map_err(bad)?;
        let (folder, poses, unread) = Folder::open(folder_of(&path));
        let line = if more.is_empty() || text.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let base = format!("{text}{line}{more}");
        let game_blows = rows_of(&theirs).map_or(BTreeMap::new(), |r| r.blows);
        let mut grips = grips(&base, of).map_err(bad)?;
        let mut table = Table {
            saved: Rows::of(&grips, plays.clone(), numbers.clone()),
            rows: Rows::default(),
            game,
            theirs: game_blows.keys().cloned().collect(),
            game_blows,
            of: BTreeMap::new(),
            mended: (cut_off.into_iter())
                .chain(put_beside(&path))
                .chain(odd)
                .chain(unread)
                .collect(),
            grips: Text {
                path: path.clone(),
                file: Some(text),
                base,
            },
            anims: Text {
                path: anims,
                file,
                base: who,
            },
            folder,
            skills: Text {
                path: skills,
                base: set.clone().unwrap_or_default(),
                file: set,
            },
        };
        let plays = table.mend(&mut grips, plays, &added);
        let problems = grips.problems();
        if !problems.is_empty() {
            return Err(bad(problems.join("; ")));
        }
        table.rows = Rows::of(&grips, plays, numbers);
        table.saved.poses.clone_from(&poses);
        table.rows.poses = poses;
        table.of = grips.of;
        Ok(table)
    }

    /// What of the files nothing can read, put right in the rows and said; what they lacked is
    /// said too.
    fn mend(&mut self, grips: &mut Grips, plays: Vec<PlayRow>, added: &[String]) -> Vec<PlayRow> {
        if !added.is_empty() {
            self.mended.push(format!(
                "This table had no row yet for {}: the game's own is taken",
                added.join(", ")
            ));
        }
        // (The bench wrote such a table until 2026-12-28; whoever has one is not shut out.)
        for (name, row) in grips.blows.iter_mut().filter(|(_, row)| half_edged(row)) {
            row.keys.iter_mut().for_each(|k| k.edge = None);
            self.mended.push(format!(
                "{name}: the edge was set at some moments only, which the game cannot read. \
                 It is left to the wrist again"
            ));
        }
        let mut plays = plays;
        self.tie(grips, &mut plays);
        for row in &mut plays {
            if let Some(path) = row.path.take_if(|p| !grips.blows.contains_key(p)) {
                self.mended.push(format!(
                    "{}: its movement {path} is not in the grips' table; it plays the recorded \
                     one",
                    Player::key(row)
                ));
            }
        }
        plays
    }

    /// A rename that was cut off by a bench that did not finish its saves (until 2026-12-28):
    /// one movement is named that is not there, and one of his own is there that nobody plays.
    fn tie(&mut self, grips: &Grips, plays: &mut [PlayRow]) {
        let named = |k: &String| plays.iter().any(|r| r.path.as_ref() == Some(k));
        let own = |k: &&String| !self.theirs.contains(k) && !named(k);
        let loose: Vec<&String> = grips.blows.keys().filter(own).collect();
        let mut gone: Vec<String> = plays.iter().filter_map(|r| r.path.clone()).collect();
        gone.retain(|p| !grips.blows.contains_key(p));
        gone.dedup();
        let ([one], [lost]) = (loose.as_slice(), gone.as_slice()) else {
            return;
        };
        for row in plays.iter_mut().filter(|r| r.path.as_ref() == Some(lost)) {
            row.path = Some(one.to_string());
        }
        self.mended.push(format!(
            "The movement {lost} is not in the grips' table: who played it plays {one}, which \
             nobody did (a rename that was cut off)"
        ));
    }

    /// Where it is saved.
    pub fn path(&self) -> &Path {
        &self.grips.path
    }

    pub fn anims_path(&self) -> &Path {
        &self.anims.path
    }

    pub fn skills_path(&self) -> &Path {
        &self.skills.path
    }

    /// The file of a weapon's own pose.
    pub fn pose_path(&self, key: &str) -> PathBuf {
        self.folder.path(key)
    }

    /// Whether the table that is set is the game's own of this machine.
    pub fn is_the_game_s(&self, content: &Path) -> bool {
        let there = |p: &Path| std::fs::canonicalize(p).ok();
        let own = there(&content.join(gm_content::grips::FILE));
        own.is_some() && there(&self.grips.path) == own
    }

    /// The whole table with these rows in it.
    pub fn with(&self, rows: &Rows) -> Grips {
        Grips {
            holds: rows.holds.clone(),
            props: rows.props.clone(),
            blows: rows.blows.clone(),
            of: self.of.clone(),
        }
    }

    /// The props of each hold.
    pub fn of(&self) -> &BTreeMap<String, Vec<String>> {
        &self.of
    }

    pub fn changed(&self) -> bool {
        self.rows != self.saved
    }

    /// The names of the rows that differ from the file's.
    pub fn changes(&self) -> Vec<String> {
        self.rows.apart(&self.saved)
    }

    /// The rows of who plays what as a set has them, by gm-content's own rules; and what is
    /// wrong with those it has not.
    pub fn resolved(
        &self,
        rows: &Rows,
        clips: &[&str],
        abilities: &[&str],
    ) -> (Resolved, Vec<String>) {
        let holds: Vec<String> = self.of.keys().cloned().collect();
        let paths: Vec<String> = rows.blows.keys().cloned().collect();
        // (A look is only its key here: the bodies of the bench wear none.)
        let models: Vec<&str> = rows
            .plays
            .iter()
            .filter_map(|r| r.model.as_deref())
            .collect();
        let names = Names {
            clips,
            holds: &holds,
            paths: &paths,
            abilities,
            models: &models,
        };
        let (mut out, mut wrong) = (Resolved::default(), Vec::new());
        for row in &rows.plays {
            if let Err(why) = out.add(row, &names) {
                wrong.push(format!("{}: {why}", Player::key(row)));
            }
        }
        (out, wrong)
    }

    /// A text of the grips that is about to take the file's place, read back: refused where its
    /// rows are not the bench's, or are none that gm-content takes. Whatever the writer does
    /// wrong, the old file stays and the bench says so.
    pub fn check(&self, text: &str) -> Result<(), String> {
        let mut back = rows_of(text).map_err(|e| {
            let rows = self.changes().join(", ");
            format!("{rows} cannot be written into this file ({e}); the file is as it was")
        })?;
        back.plays.clone_from(&self.rows.plays);
        refused(&back.held_apart(&self.rows))?;
        match self.with(&back).problems().into_iter().next() {
            Some(first) => Err(first),
            None => Ok(()),
        }
    }

    /// The same of a text of who plays what: its rows are the bench's, everything else of it is
    /// what it was, and every movement it names is there.
    pub fn check_who(&self, text: &str) -> Result<(), String> {
        let read = |text: &str| -> Result<(Vec<PlayRow>, Vec<String>), String> {
            let sections = toml::read(text)?;
            let others = plays::others(text, &sections);
            let others = others.into_iter().map(str::to_string).collect();
            Ok((plays::rows(&sections)?, others))
        };
        let (rows, others) = read(text)
            .map_err(|e| format!("who plays what cannot be written into this file ({e})"))?;
        let back = Rows {
            plays: rows,
            ..self.rows.clone()
        };
        refused(&back.apart(&self.rows))?;
        if others != read(&self.anims.base)?.1 {
            return Err(
                "more of the file than who plays what would change; it is as it was".into(),
            );
        }
        let lost = |r: &&PlayRow| {
            let path = r.path.as_ref();
            path.is_some_and(|p| !self.rows.blows.contains_key(p))
        };
        match back.plays.iter().find(lost) {
            Some(row) => Err(format!("{}: its movement is gone", Player::key(row))),
            None => Ok(()),
        }
    }

    /// A text of the skills that is about to take the file's place, read back.
    fn check_skills(&self, text: &str) -> Result<(), String> {
        let (skills, _) = skills::read(text)?;
        let back = Rows {
            skills,
            ..self.rows.clone()
        };
        refused(&back.apart(&self.rows))
    }

    /// The weapons' own poses that changed, each into its file; which. They are no table's: a
    /// table that cannot be written does not hold them up.
    pub fn save_poses(&mut self) -> Result<Vec<String>, String> {
        let (now, was) = (&self.rows.poses, &self.saved.poses);
        let mut keys: Vec<String> = now.keys().chain(was.keys()).cloned().collect();
        keys.retain(|k| now.get(k) != was.get(k));
        keys.sort();
        keys.dedup();
        for key in &keys {
            let posed = self.rows.poses.get(key);
            self.folder.save(key, posed)?;
            match posed {
                Some(posed) => self.saved.poses.insert(key.clone(), posed.clone()),
                None => self.saved.poses.remove(key),
            };
        }
        Ok(keys)
    }

    /// The changed rows written into the files; which, and where. Never over what somebody
    /// else wrote there meanwhile, and never a text that does not read back as it is here. The
    /// files are one table: where one was changed by somebody else, all go beside.
    pub fn save(&mut self) -> Result<(Vec<String>, Saved), String> {
        let mut changes = self.changes();
        // (The poses are files of their own: `save_poses`.)
        changes.retain(|c| !c.starts_with("own "));
        let there = [&self.grips, &self.anims, &self.skills].map(Text::there);
        let gone = there.contains(&There::Gone);
        // (Rows the file had none of are written with whatever is.)
        let lacked = self.grips.file.as_ref() != Some(&self.grips.base);
        if changes.is_empty() && !gone {
            return Ok((changes, Saved::Nothing));
        }
        let text = written(&self.grips.base, &self.saved, &self.rows)?;
        self.check(&text)?;
        let who = plays::written(&self.anims.base, &self.rows.plays)?;
        self.check_who(&who)?;
        let numbers = skills::written(&self.rows.skills);
        self.check_skills(&numbers)?;
        let beside = there.contains(&There::Another);
        let paths = [&self.grips, &self.anims, &self.skills].map(|t| t.path.clone());
        if beside {
            self.grips.path = free_name(&self.grips.path);
            self.anims.path = anims_of(&self.grips.path);
            self.skills.path = skills_of(&self.grips.path);
        }
        let held = !self.rows.held_apart(&self.saved).is_empty();
        let grips = beside || held || lacked || there[0] == There::Gone;
        let anims = beside || self.rows.plays != self.saved.plays || there[1] == There::Gone;
        let set = self.rows.skills != self.saved.skills;
        let skills = set || there[2] == There::Gone || beside && !self.rows.skills.is_empty();
        let done = match (grips, anims, skills) {
            (true, false, false) => self.grips.put(text),
            (false, true, false) => self.anims.put(who),
            (false, false, _) => self.skills.put(numbers),
            _ => {
                let now = [
                    grips.then_some(text),
                    anims.then_some(who),
                    skills.then_some(numbers),
                ];
                self.put_all(now, beside)
            }
        };
        if done.is_ok() {
            // (A save of all that failed before this one is not to come after it.)
            forget(&begun(&paths[0]));
        }
        if let Err(e) = done {
            // (What was to go beside goes there with the next save, under a free name again.)
            [self.grips.path, self.anims.path, self.skills.path] = paths;
            return Err(e);
        }
        if beside && !skills {
            // (Nothing of it lies beside the new tables: theirs stays with theirs.)
            self.skills.file = None;
        }
        let poses = std::mem::take(&mut self.saved.poses);
        self.saved.clone_from(&self.rows);
        self.saved.poses = poses;
        if beside {
            // (The bench goes on with the new tables, and the poses go with them.)
            self.folder = Folder::open(folder_of(&self.grips.path)).0;
            self.saved.poses.clear();
            self.save_poses()?;
        }
        let saved = match (beside, gone) {
            (true, _) => Saved::Beside,
            (_, true) => Saved::Anew,
            _ => Saved::There,
        };
        Ok((changes, saved))
    }

    /// More texts than one, as one save ([`super::pair`]). Where a movement goes, who plays what
    /// is first: it never names one that is not there. Else the movements are.
    fn put_all(&mut self, now: [Option<String>; FILES], beside: bool) -> Result<(), String> {
        let was = [&self.grips, &self.anims, &self.skills].map(|t| match beside {
            true => None,
            false => std::fs::read_to_string(end_of_links(&t.path)).ok(),
        });
        let apart = |a: &Rows, b: &Rows| a.blows.keys().any(|k| !b.blows.contains_key(k));
        let goes = apart(&self.saved, &self.rows) && !apart(&self.rows, &self.saved);
        let pair = Pair { was, now };
        let at = [&self.grips, &self.anims, &self.skills].map(|t| t.path.as_path());
        let order = if goes { [1, 0, 2] } else { [0, 1, 2] };
        match pair.save(at, order) {
            Ok(()) => {
                let texts = [&mut self.grips, &mut self.anims, &mut self.skills];
                for (to, text) in texts.into_iter().zip(pair.now) {
                    if let Some(text) = text {
                        to.is(text);
                    }
                }
                Ok(())
            }
            Err(Failed::AsTheyWere(e)) => Err(format!("{e}. The tables are as they were")),
            Err(Failed::Waits(e)) => Err(format!(
                "{e}. Nothing of it is in the tables yet, but it could not be taken back: the \
                 next start of the bench writes it, unless you save again"
            )),
            Err(Failed::Half(new, e)) => {
                let texts = [&mut self.grips, &mut self.anims, &mut self.skills];
                for (i, (to, text)) in texts.into_iter().zip(pair.now).enumerate() {
                    if new.contains(&i) {
                        to.file = text;
                    }
                }
                Err(format!(
                    "{e}. Some of the tables are new and some old: save again, or the next start \
                     finishes it"
                ))
            }
        }
    }
}

/// The table that a bench put beside this one (`NAME.mine-1.toml`), where it was saved later.
fn put_beside(path: &Path) -> Option<String> {
    let when = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    let last = (1..)
        .map(|n| beside(path, n))
        .take_while(|p| p.exists())
        .last()?;
    let later = when(&last)? > when(path)?;
    later.then(|| {
        let name = last.file_name().unwrap_or_default().to_string_lossy();
        format!("Beside this table lies {name}, saved later than it: pose --grips {name} opens it")
    })
}

/// The rows a text would have otherwise than they are here.
fn refused(wrong: &[String]) -> Result<(), String> {
    match wrong {
        [] => Ok(()),
        rows => Err(format!(
            "{} would not be in the file as it is here; the file is as it was",
            rows.join(", ")
        )),
    }
}

/// A name beside `path` that no file has: `my-grips.mine-1.toml`.
fn free_name(path: &Path) -> PathBuf {
    let names = (1..).map(|n| beside(path, n));
    let taken = |p: &PathBuf| {
        [p.clone(), anims_of(p), skills_of(p)]
            .iter()
            .any(|p| p.exists())
    };
    let mut free = names.filter(|p| !taken(p));
    free.next().unwrap_or_else(|| beside(path, 0))
}

fn beside(path: &Path, n: u32) -> PathBuf {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    path.with_file_name(format!("{stem}.mine-{n}.toml"))
}

fn read_file(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The rows of a table's text, as gm-content reads them. A prop's `fit` is left out: it is
/// the built model's, and the bench draws those.
fn rows_of(text: &str) -> Result<Rows, String> {
    let mut out = Rows::default();
    for s in toml::read(text)? {
        let (kind, name) = match s.path.as_slice() {
            [] => continue,
            [kind, name] => (kind.as_str(), name.clone()),
            other => return Err(format!("[{}] is no row of this table", other.join("."))),
        };
        let bad = |e: String| format!("[{kind}.{name}]: {e}");
        let twice = match kind {
            "hold" => (out.holds.insert(name.clone(), hold(&s).map_err(bad)?)).is_some(),
            "prop" => (out.props.insert(name.clone(), prop(&s).map_err(bad)?)).is_some(),
            "blow" => (out.blows.insert(name.clone(), blow(&s).map_err(bad)?)).is_some(),
            _ => return Err(format!("[{kind}.{name}] is no row of this table")),
        };
        if twice {
            return Err(format!("[{kind}.{name}] is written twice"));
        }
    }
    Ok(out)
}

/// The holds of an `anims.toml`, and the props of each.
fn holds_of(sections: &[Section]) -> BTreeMap<String, Vec<String>> {
    let all = sections.iter().filter(|s| s.path == ["holds"]);
    let holds = all.flat_map(|s| &s.entries);
    holds
        .map(|(hold, props)| (hold.clone(), props.texts()))
        .collect()
}

/// The grips' whole table: its rows, with the holds.
fn grips(text: &str, of: BTreeMap<String, Vec<String>>) -> Result<Grips, String> {
    let rows = rows_of(text)?;
    Ok(Grips {
        holds: rows.holds,
        props: rows.props,
        blows: rows.blows,
        of,
    })
}

fn number(of: Option<&Item>) -> f32 {
    of.and_then(Item::num).unwrap_or(0.0)
}

fn word(of: Option<&Item>) -> Option<String> {
    of.and_then(Item::text).map(str::to_string)
}

fn three(of: &Item, key: &str) -> Result<[f32; 3], String> {
    let v = of.get(key).and_then(Item::nums::<3>);
    v.ok_or(format!("`{key}` is three numbers"))
}

fn edge(of: &Item) -> Result<Option<[f32; 3]>, String> {
    of.get("edge").map(|_| three(of, "edge")).transpose()
}

fn stance(of: &Item) -> Result<StanceRow, String> {
    Ok(StanceRow {
        at: three(of, "at")?,
        to: three(of, "to")?,
        edge: edge(of)?,
        two: of.get("two").is_some_and(Item::yes),
        turn: number(of.get("turn")),
        states: of.get("states").map(Item::texts),
    })
}

fn back(of: Option<&Item>) -> Option<BackRow> {
    let of = of?;
    Some(BackRow {
        way: match of.get("way").and_then(Item::text) {
            Some("up") => Laid::Up,
            Some("flat") => Laid::Flat,
            _ => Laid::Down,
        },
        lean: of.get("lean").and_then(Item::num),
        roll: number(of.get("roll")),
    })
}

fn hold(s: &Section) -> Result<HoldRow, String> {
    Ok(HoldRow {
        hand: word(s.get("hand")),
        turn: number(s.get("turn")),
        roll: number(s.get("roll")),
        shape: word(s.get("shape")),
        two: s.get("two").map(Item::texts).unwrap_or_default(),
        stance: s.get("stance").map(stance).transpose()?,
        guard: s.get("guard").map(stance).transpose()?,
        view: s.get("view").map(stance).transpose()?,
        kick: s.get("kick").map(|k| KickRow {
            back: number(k.get("back")),
            up: number(k.get("up")),
            secs: number(k.get("secs")),
        }),
        back: back(s.get("back")),
        second: s.get("second").map(|k| SecondRow {
            apart: number(k.get("apart")),
            palm: word(k.get("palm")),
            slide: k.get("slide").and_then(Item::num).unwrap_or(1.0),
        }),
    })
}

fn reach(of: Option<&Item>) -> Option<Reach> {
    let of = of?;
    let pair = of.nums::<2>().map(Reach::Off);
    of.num().map(Reach::Along).or(pair)
}

fn prop(s: &Section) -> Result<PropRow, String> {
    Ok(PropRow {
        fit: None,
        palm: reach(s.get("palm")),
        radius: s.get("radius").and_then(Item::num).ok_or("no `radius`")?,
        second: reach(s.get("second")),
        radius2: s.get("radius2").and_then(Item::num),
        back: back(s.get("back")),
        turn: number(s.get("turn")),
        roll: number(s.get("roll")),
        stance: s.get("stance").map(stance).transpose()?,
        guard: s.get("guard").map(stance).transpose()?,
    })
}

fn key(of: &Item) -> Result<KeyRow, String> {
    Ok(KeyRow {
        t: of.get("t").and_then(Item::num).ok_or("a key without `t`")?,
        at: three(of, "at")?,
        to: three(of, "to")?,
        edge: edge(of)?,
        turn: number(of.get("turn")),
        lean: number(of.get("lean")),
        slide: number(of.get("slide")),
    })
}

pub(super) fn blow(s: &Section) -> Result<BlowRow, String> {
    let keys = s.get("keys").map(Item::list).unwrap_or_default();
    Ok(BlowRow {
        name: word(s.get("name")),
        two: s.get("two").is_some_and(Item::yes),
        keys: keys.iter().map(key).collect::<Result<_, _>>()?,
    })
}
