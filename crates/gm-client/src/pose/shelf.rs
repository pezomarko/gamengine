//! His filmed takes on the lines of what they are of (LOOK.md 6.9, "A filmed take on its line"):
//! by the weapon and the skill that a take's own words name, or by what he gave it to. What he gave
//! is a file of the bench's own beside `my-moves/`; nothing of a take is written, renamed or moved.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::actions::{Action, Pick};
use super::desk::Desk;
use super::pair;
use super::panel::words_of;
use super::plays::Kind;
use super::posed::key_of;
use super::take::{Either, Found, either};
use super::toml::{self, Item};

/// What the folder of a whole body has at its end; the weapon's path of the same film has not.
const BODY: &str = "-body";
/// What of him a take of the weapon's path has.
pub const ONLY: &str = "weapon only";
/// The way the file of what was given is written.
const FORMAT: f32 = 1.0;
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The film a folder is of: his whole body and the weapon's path alone can be of one.
pub fn film_of(folder: &str) -> &str {
    folder.strip_suffix(BODY).unwrap_or(folder)
}

/// When it was filmed, by the name of its folder: to be put in order, and `28 Dec 21:04`.
pub fn day_of(folder: &str) -> Option<(String, String)> {
    let at = folder.find("-20")? + 1;
    let day = folder.get(at..at + 15)?;
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (date, time) = day.split_once('-')?;
    if date.len() != 8 || !digits(date) || !digits(time) {
        return None;
    }
    let month = date[4..6].parse::<usize>().ok()?.checked_sub(1)?;
    let words = format!(
        "{} {} {}:{}",
        date[6..].trim_start_matches('0'),
        MONTHS.get(month)?,
        &time[..2],
        &time[2..4]
    );
    Some((folder[at..].to_string(), words))
}

/// Which take he gave to which action of which weapon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Given {
    path: PathBuf,
    /// By the film's name: the weapon and the action.
    pub of: BTreeMap<String, (String, String)>,
    /// Why the file that is there is not read; nothing is written over it then.
    pub wrong: Option<String>,
}

impl Given {
    /// `my-takes.toml` beside `my-grips.toml`.
    pub fn open(grips: &Path) -> Given {
        let name = grips.file_stem().unwrap_or_default().to_string_lossy();
        let name = match name.contains("grips") {
            true => name.replace("grips", "takes"),
            false => format!("takes-{name}"),
        };
        let name = if name == "takes" { "my-takes" } else { &name };
        let mut given = Given {
            path: grips.with_file_name(format!("{name}.toml")),
            ..Given::default()
        };
        match std::fs::read_to_string(&given.path) {
            Ok(text) => match Given::read(&text) {
                Ok(of) => given.of = of,
                Err(why) => given.wrong = Some(why),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => given.wrong = Some(e.to_string()),
        }
        given
    }

    fn read(text: &str) -> Result<BTreeMap<String, (String, String)>, String> {
        let sections = toml::read(text)?;
        if sections[0].get("format").and_then(Item::num) != Some(FORMAT) {
            return Err("it is written in another format, and this bench reads 1".into());
        }
        let mut out = BTreeMap::new();
        for s in &sections[1..] {
            let words = |key: &str| {
                let text = s.get(key).and_then(Item::text).filter(|t| !t.is_empty());
                text.map(str::to_string)
                    .ok_or(format!("a take in it has no {key}"))
            };
            if s.path != ["take"] {
                return Err(format!("[{}] is not known here", s.path.join(".")));
            }
            out.insert(words("film")?, (words("weapon")?, words("action")?));
        }
        Ok(out)
    }

    fn written(&self) -> String {
        let mut out = format!(
            "# Which of the takes in takes/ was given to which action, in the pose bench. The takes \
             themselves are as they were filmed.\nformat = {FORMAT}\n"
        );
        for (film, (weapon, action)) in &self.of {
            out += &format!(
                "\n[[take]]\nfilm = \"{film}\"\nweapon = \"{weapon}\"\naction = \"{action}\"\n"
            );
        }
        out
    }

    /// A film given to an action, or to none: into the file at once.
    fn give(&mut self, film: &str, to: Option<(String, String)>) -> Result<(), String> {
        let path = self.path.display();
        if let Some(why) = &self.wrong {
            return Err(format!(
                "{path} cannot be read ({why}) and is left as it is: put it aside, and give the take \
                 again"
            ));
        }
        let mut now = self.clone();
        match to {
            Some(to) => now.of.insert(film.to_string(), to),
            None => now.of.remove(film),
        };
        let text = now.written();
        if Given::read(&text).as_ref() != Ok(&now.of) {
            return Err(format!("{path} would not read back as it is here"));
        }
        pair::put(&self.path, &text)?;
        *self = now;
        Ok(())
    }

    pub fn file(&self) -> String {
        let name = self.path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }
}

/// A film on a line: the best there is of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shelved {
    /// Its folder: his whole body where that was read, else the weapon's path.
    pub folder: String,
    pub film: String,
    /// `28 Dec 21:04`, and to be put in order.
    pub when: String,
    order: String,
    /// What of him it has: `whole body`, `weapon only`; or that it cannot be opened.
    pub has: &'static str,
    /// What it calls itself.
    pub name: String,
}

impl Shelved {
    fn of(found: &Found) -> Shelved {
        let film = film_of(&found.folder).to_string();
        let (order, when) = day_of(&film).unwrap_or_default();
        Shelved {
            when,
            order,
            has: match &found.take {
                Ok(Either::Whole(_)) => "whole body",
                Ok(Either::Path(_)) => ONLY,
                Err(_) => "cannot be opened: press to read why",
            },
            name: match &found.take {
                Ok(Either::Whole(take)) => take.name.clone(),
                Ok(Either::Path(take)) => take.name.clone(),
                Err(_) => found.folder.clone(),
            },
            folder: found.folder.clone(),
            film,
        }
    }

    /// Of two folders of one film the one with more of him in it.
    fn rank(&self) -> u8 {
        match self.has {
            "whole body" => 2,
            ONLY => 1,
            _ => 0,
        }
    }
}

/// The films by the names of the lines they are on, the newest first; and those on none.
#[derive(Clone, Debug, Default)]
pub struct Shelves {
    on: BTreeMap<String, Vec<Shelved>>,
    pub loose: Vec<Shelved>,
}

/// Which line, and what is there.
impl Desk {
    /// The takes looked for now and then, and put on their lines when there are others.
    pub(super) fn look_for_takes(&mut self, now: f32) {
        let path = self.table.path().to_path_buf();
        if self.takes.look(&path, now) {
            self.takes.read(&path, &self.table.rows.blows);
            self.shelve();
        }
    }

    /// Every film on its line, by what he gave it to, else by its own words.
    pub(super) fn shelve(&mut self) {
        let mut films: BTreeMap<String, (Shelved, Option<String>)> = BTreeMap::new();
        for found in &self.takes.list {
            let s = Shelved::of(found);
            let line = self.line_of(found);
            let better = films.get(&s.film).is_none_or(|(o, _)| s.rank() > o.rank());
            if better {
                films.insert(s.film.clone(), (s, line));
            }
        }
        let mut out = Shelves::default();
        for (_, (s, line)) in films {
            match line {
                Some(line) => out.on.entry(line).or_default().push(s),
                None => out.loose.push(s),
            }
        }
        let all = out.on.values_mut().chain([&mut out.loose]);
        all.for_each(|of| of.sort_by(|a, b| b.order.cmp(&a.order)));
        self.shelves = out;
    }

    fn line_of(&self, found: &Found) -> Option<String> {
        let given = self.given.of.get(film_of(&found.folder));
        let (weapon, action) = given.or(found.of.as_ref())?;
        let name = key_of(weapon, action);
        self.action_named(weapon, &name).map(|a| a.name)
    }

    /// A line of a weapon, by its name.
    pub(super) fn action_named(&self, weapon: &str, name: &str) -> Option<Action> {
        let all = self.every_action();
        let of = all.iter().find(|w| w.key == weapon)?;
        of.actions.iter().find(|a| a.name == name).cloned()
    }

    /// The films of a line, the newest first.
    pub fn films_of(&self, name: &str) -> &[Shelved] {
        self.shelves.on.get(name).map_or(&[], Vec::as_slice)
    }

    /// How many there are of a line, and when the last was filmed: `3 takes, last 28 Dec 21:04`.
    pub fn words_of_films(&self, name: &str) -> Option<String> {
        let all = self.films_of(name);
        let first = all.first()?;
        let when = if first.when.is_empty() {
            &first.film
        } else {
            &first.when
        };
        Some(match all.len() {
            1 => format!("1 take, {when}: {}", first.has),
            n => format!("{n} takes, last {when}: {}", first.has),
        })
    }

    /// The line that the open take is on, whichever weapon is in the hands now.
    pub fn line_of_take(&self) -> Option<String> {
        let film = film_of(&self.acted()?.folder()).to_string();
        let mut all = self.shelves.on.iter();
        let on = all.find(|(_, of)| of.iter().any(|s| s.film == film));
        on.map(|(line, _)| line.clone())
    }

    /// He gave the film to where it is, whatever it was filmed for.
    pub fn is_given(&self, film: &str) -> bool {
        self.given.of.contains_key(film)
    }
}

/// Opened, and given.
impl Desk {
    /// The take in a folder of `takes/` opened as it is on the disk now, with the weapon and for the
    /// action it was given to. Whether it still has to be given a player (`open_take`).
    pub fn open_film(&mut self, folder: &str) -> Result<bool, String> {
        let dir = super::take::folder_in(self.table.path(), folder);
        let mut take = either(&dir, &self.table.rows.blows)?;
        if let Some((weapon, action)) = self.given.of.get(film_of(folder)).cloned() {
            match &mut take {
                Either::Whole(take) => {
                    (take.show, take.skill) = (Some(weapon), Some(action));
                }
                Either::Path(take) => take.show = Some(weapon),
            }
        }
        match take {
            Either::Whole(take) => self.open_whole(*take).map(|()| false),
            Either::Path(take) => {
                let gives = self.open_take(take)?;
                let (said, bad) = std::mem::take(&mut self.said);
                let said = said.trim_end_matches('.');
                self.say(
                    format!(
                        "This take has the weapon's way alone and no body: the body is the game's. \
                         Film it once more from the tray and yours is in it. {said}"
                    ),
                    bad,
                );
                Ok(gives)
            }
        }
    }

    /// The newest film of a line opened; what stands in the way is said.
    pub fn open_newest(&mut self, name: &str) {
        let first = self.films_of(name).first().map(|s| s.folder.clone());
        if let Some(folder) = first {
            self.open_shelved(&folder);
        }
    }

    pub fn open_shelved(&mut self, folder: &str) {
        if let Err(why) = self.open_film(folder) {
            self.say(why, true);
        }
    }

    /// Whether a film can be given to a line, or why not.
    pub fn can_be_given(a: &Action) -> Result<(), String> {
        match a.pick {
            Pick::Grip => Err(format!(
                "{} is how the fist holds it, and no movement: pick another line",
                a.name
            )),
            _ => Ok(()),
        }
    }

    /// A film given to a line of a weapon: from now on it is there.
    pub fn give_film(&mut self, film: &str, weapon: &str, a: &Action) -> Result<(), String> {
        Desk::can_be_given(a)?;
        let word = a.name.strip_prefix(weapon).unwrap_or(&a.name);
        let word = word.trim_start_matches('_');
        // (`staff_sweep` is the skill's own key: the name says it whole.)
        let action = match &a.pick {
            Pick::Plays(player) => player.ability().unwrap_or(word),
            _ => word,
        };
        let to = (weapon.to_string(), action.to_string());
        self.given.give(film, Some(to))?;
        self.shelve();
        self.say(
            format!(
                "The take is on {} now. That is kept in {}; the take itself is as you filmed it",
                a.name,
                self.given.file()
            ),
            false,
        );
        Ok(())
    }

    /// It is again of what its own words say.
    pub fn take_film_back(&mut self, film: &str) {
        match self.given.give(film, None) {
            Ok(()) => {
                self.shelve();
                self.say("The take is again where its own name puts it", false);
            }
            Err(why) => self.say(why, true),
        }
    }

    /// Whether a film can be the movement of a line, and else why not and what can be done.
    pub(super) fn takes_a_film(&self, weapon: &str, action: &str) -> Result<Action, String> {
        let name = key_of(weapon, action);
        let a = self.action_named(weapon, &name).ok_or_else(|| {
            format!(
                "The {} has no {} in the list: give the take to one of its lines, or take the \
                 weapon you filmed it for",
                words_of(weapon),
                words_of(action).to_lowercase()
            )
        })?;
        let held = match &a.pick {
            Pick::Plays(p) if p.kind != Kind::Guard => false,
            Pick::Does(does) => {
                let scene = self.scene(false);
                let body = self.shown()[1];
                let doing = super::bodies::Doing::Does(*does);
                super::bodies::Scene { doing, ..scene }
                    .round(body)
                    .is_some()
            }
            _ => true,
        };
        match held {
            true => Err(format!(
                "{name} goes round without an end, and a film has a start and an end: set it by hand \
                 on its own line, or give the take to a blow, a skill or a parry"
            )),
            false => Ok(a),
        }
    }
}
