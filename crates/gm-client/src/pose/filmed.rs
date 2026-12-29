//! A take on the bench (LOOK.md 6.9, "A film beside the bodies"): opened as a movement of his
//! own, its film at the moment the bodies are in, and the game's own movement in the place of
//! his in that same moment.

use gm_model::clips::ClipSet;

use super::bodies::{Doing, Scene};
use super::desk::{Desk, lay};
use super::film::{Film, Seen};
use super::moves::{Asked, Move};
use super::own::{Line, Row, fits};
use super::panel::words_of;
use super::plays::Who;
use super::take::{Either, Found, Take};

/// The take that is open.
pub struct Showing {
    pub take: Take,
    pub film: Film,
    /// The size of its first frame.
    size: (u32, u32),
    /// The keys its movement has had: a rename that is undone is its movement still.
    pub(super) keys: Vec<String>,
    /// What the game plays there, laid anew once something changed.
    game: Option<Game>,
    pub(super) stale: bool,
    /// That is on the bodies instead of his.
    against: bool,
    /// The bodies are to be turned as he was seen.
    turns: bool,
}

/// The bundle's clips where the player that is looked at plays the game's own movement.
struct Game {
    set: ClipSet,
    played: Move,
}

impl Desk {
    /// The takes read anew, for the list; what is wrong with any is said.
    pub fn read_takes(&mut self) {
        let path = self.table.path().to_path_buf();
        self.takes.read(&path, &self.table.rows.blows);
        self.shelve();
        let wrong = self.takes.wrong();
        if !wrong.is_empty() {
            self.say(wrong.join(". "), true);
        }
    }

    /// A take opened, of whichever sort. Whether it still has to be given to somebody.
    /// (As it is on the disk now: its marks may be others than when the list was read.)
    pub fn open_either(&mut self, take: Either) -> Result<bool, String> {
        let dir = match &take {
            Either::Path(take) => &take.dir,
            Either::Whole(take) => &take.dir,
        };
        let folder = dir.file_name().unwrap_or_default();
        let folder = folder.to_string_lossy().into_owned();
        self.open_film(&folder)
    }

    /// The takes as the list shows them: the name, what of him it has, how long.
    pub fn takes_listed(&self, narrowed: &str) -> Vec<Line<Result<Either, String>>> {
        let line = |found: &Found| {
            let cells = match &found.take {
                Ok(Either::Whole(take)) => [
                    Self::spelled(&take.name),
                    "whole body and weapon".into(),
                    format!("{:.1} s", take.marks.1 - take.marks.0),
                ],
                Ok(Either::Path(take)) => [
                    Self::spelled(&take.name),
                    format!("weapon only, of {}", self.name_of(&take.like)),
                    format!("{:.1} s", take.secs()),
                ],
                Err(_) => [
                    found.folder.clone(),
                    "cannot be opened".into(),
                    "pick it to read why".into(),
                ],
            };
            Line {
                pick: found.take.clone(),
                cells,
            }
        };
        let mut lines: Vec<_> = self.takes.list.iter().map(line).collect();
        lines.retain(|l| fits(narrowed, &l.cells));
        lines
    }

    /// A take opened: a movement of his own, made as *New from this* makes one of the game's
    /// movement it is of, with the take's moments; or the one that was made of it before, as he
    /// left it. Whether it still has to be given to somebody.
    pub fn open_take(&mut self, take: Take) -> Result<bool, String> {
        let mut film = Film::default();
        let size = film.at(&take.dir, 0)?.size;
        self.acted = None;
        let called = Self::spelled(&take.name);
        let blows = self.table.rows.blows.keys();
        let mut mine = blows.filter(|k| self.kept(k).is_none() && self.name_of(k) == called);
        let mine = mine.next().cloned();
        let lacks = take
            .show
            .as_ref()
            .and_then(|key| self.shown_with(key).err());
        let gives = match &mine {
            Some(key) => {
                self.show(&Row::Movement(key.clone()));
                self.say(
                    format!(
                        "{called} is open again, as you left it. To begin it anew: Take away, and \
                         open the take once more"
                    ),
                    false,
                );
                false
            }
            None => {
                self.show(&Row::Movement(take.like.clone()));
                if self.movement().as_ref() != Some(&take.like) {
                    let like = self.name_of(&take.like);
                    return Err(format!("{like} cannot be shown here: nobody plays it"));
                }
                let gives = self.make_with(&take.name, Some((&take.row, take.two)))?;
                let (said, bad) = self.said.clone();
                let said = said.trim_end_matches('.');
                self.say(format!("{said}. It is not saved yet"), bad);
                gives
            }
        };
        let other = take.show.as_ref().filter(|w| **w != self.weapon);
        let lacks = lacks.or(other.map(|weapon| {
            let (weapon, like) = (words_of(weapon), self.name_of(&take.like));
            let here = words_of(&self.weapon);
            format!("The {weapon} does not play {like}: it is shown with the {here}")
        }));
        if let Some(lacks) = lacks {
            let said = std::mem::take(&mut self.said.0);
            self.say(format!("{lacks}. {said}"), true);
        }
        self.showing = Some(Showing {
            film,
            size,
            keys: self.movement().into_iter().collect(),
            game: None,
            stale: true,
            against: false,
            turns: true,
            take,
        });
        Ok(gives)
    }

    /// The weapon a take is to be seen with put on the bodies, unless they hold it.
    pub(super) fn shown_with(&mut self, weapon: &str) -> Result<(), String> {
        if self.weapon == weapon {
            return Ok(());
        }
        let mut holds = self.holds().into_iter();
        let hold = holds.find(|h| self.weapons_of(h).iter().any(|w| w == weapon));
        let hold = hold.ok_or(format!(
            "The take is to be shown with \u{201c}{weapon}\u{201d}, and there is no weapon of \
             that name: another one is shown"
        ))?;
        self.take_hold(&hold);
        self.take_weapon(weapon);
        Ok(())
    }

    pub fn close_take(&mut self) {
        (self.showing, self.acted) = (None, None);
    }

    /// The take whose movement is on the screen.
    pub(super) fn filmed(&self) -> Option<&Showing> {
        let key = self.movement()?;
        self.showing.as_ref().filter(|s| s.keys.contains(&key))
    }

    /// How large its frames are.
    pub fn film_size(&self) -> Option<(u32, u32)> {
        if self.sheet() {
            return None;
        }
        let whole = self.acted().map(|a| a.size());
        let under = || self.film_under().map(|(_, size)| size);
        whole
            .or_else(under)
            .or_else(|| self.filmed().map(|s| s.size))
    }

    /// How many frames it has, and how many a second.
    pub fn film_has(&self) -> Option<(usize, f32)> {
        let whole = self.acted().map(|a| (a.take.frames, a.take.fps));
        let under = || self.film_under().map(|(t, _)| (t.frames, t.fps));
        whole
            .or_else(under)
            .or_else(|| self.filmed().map(|s| (s.take.frames, s.take.fps)))
    }

    /// Frames read and decoded, their milliseconds, and the longest one's.
    pub fn film_cost(&self) -> Option<(u32, f32, f32)> {
        let whole = self.acted().map(|a| a.cost());
        whole.or_else(|| self.showing.as_ref().map(|s| s.film.cost))
    }

    /// The take's frame, from 0, for the moment the bodies are in, and its picture.
    pub fn film(&mut self) -> Option<(usize, Seen)> {
        if let Some(a) = &mut self.acted {
            return Some(a.film());
        }
        if self.poses() {
            return self.picture_under();
        }
        self.filmed()?;
        if self.showing.as_ref().is_some_and(|s| s.stale) {
            self.lay_the_game_s();
        }
        let moment = self.moment();
        let s = self.showing.as_mut()?;
        let frame = s.take.frame_of(moment);
        Some((frame, s.film.at(&s.take.dir, frame)))
    }

    /// What the game plays where his is looked at: the rows of the player as the game has them,
    /// where they are of that movement; else his own rows with the game's moments in them.
    fn lay_the_game_s(&mut self) {
        let (Some(player), Some(key), Some(s)) =
            (self.player(), self.movement(), self.showing.as_ref())
        else {
            return;
        };
        let like = &s.take.like;
        let mut rows = self.table.rows.clone();
        let theirs = self.table.game_blows.get(like).or(rows.blows.get(like));
        let game = player.rows(&self.table.game);
        let plays = |r: &gm_content::plays::PlayRow| r.path.as_ref() == Some(like);
        if let Some(theirs) = theirs.cloned() {
            let own = !matches!(player.who, Who::Nobody(_)) && game.iter().any(plays);
            match own {
                true => {
                    player.put(&mut rows.plays, game);
                    rows.blows.insert(like.clone(), theirs);
                }
                false => {
                    rows.blows.insert(key, theirs);
                }
            }
        }
        let had = self.showing.as_mut().and_then(|s| s.game.take());
        let mut set = had.map_or_else(|| self.set.clone(), |g| g.set);
        lay(&mut set, &self.table, &rows, &self.abilities);
        let names: Vec<String> = rows.blows.keys().cloned().collect();
        let here = self.asked(&names);
        let played = Asked { set: &set, ..here }.played(&player);
        if let Some(s) = &mut self.showing {
            s.game = Some(Game { set, played });
            s.stale = false;
        }
    }

    /// The bodies in the game's own movement; none while no take is looked at.
    pub(super) fn game_scene(&self) -> Option<Scene<'_>> {
        let game = self.filmed()?.game.as_ref()?;
        Some(Scene {
            set: &game.set,
            arms: &self.arms,
            doing: Doing::Strikes(&game.played),
            running: self.running,
        })
    }

    /// The game's own movement is on the bodies.
    pub fn is_against(&self) -> bool {
        if let Some(a) = &self.acted {
            return a.is_against();
        }
        self.filmed().is_some_and(|s| s.against)
    }

    /// The bodies put into the game's own movement, or into his again: the moment stays.
    pub fn put_against(&mut self, on: bool) {
        if let Some(a) = &mut self.acted {
            return a.put_against(on);
        }
        if self.filmed().is_some()
            && let Some(s) = &mut self.showing
        {
            s.against = on;
        }
    }

    /// The name of the game's movement the take is of.
    pub fn film_is_of(&self) -> String {
        self.filmed()
            .map_or(String::new(), |s| self.name_of(&s.take.like))
    }

    /// How the bodies are turned to be seen as he was, once it is asked for.
    pub fn turns_as_filmed(&mut self) -> Option<f32> {
        if let Some(a) = &mut self.acted {
            return a.turns();
        }
        if std::mem::take(&mut self.posing.turns) {
            return self.film_under().map(|(take, _)| take.turn);
        }
        self.filmed()?;
        let s = self.showing.as_mut()?;
        std::mem::take(&mut s.turns).then_some(s.take.turn)
    }

    pub fn turn_as_filmed(&mut self) {
        if let Some(a) = &mut self.acted {
            return a.turn();
        }
        if self.poses() {
            self.posing.turns = true;
            return;
        }
        if let Some(s) = &mut self.showing {
            s.turns = true;
        }
    }
}
