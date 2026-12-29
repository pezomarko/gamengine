//! What a save answers, beside its button: that it is saved, where that stands, and what has to
//! happen before the game has it. It stands there until something is changed or saved again.

use super::desk::Desk;
use super::verdict::News;

/// What was saved last, of what is not changed since.
#[derive(Clone, Debug, PartialEq)]
pub enum Answer {
    Saved(Kinds),
    /// Beside the table, in this file: somebody else had changed it.
    Beside(String),
    Not(String),
}

/// What was in it: rows of the two tables, skills' speed and damage, poses of the whole body.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Kinds {
    pub tables: bool,
    pub skills: bool,
    pub poses: bool,
}

impl Kinds {
    /// By the names of the rows that are changed (`Table::changes`).
    pub fn of(rows: &[String]) -> Kinds {
        let any = |begins: &str| rows.iter().any(|r| r.starts_with(begins));
        let (skills, poses) = (any("skill "), any("own "));
        let tables = (rows.iter()).any(|r| !r.starts_with("skill ") && !r.starts_with("own "));
        Kinds {
            tables,
            skills,
            poses,
        }
    }
}

impl Desk {
    /// The answer in two lines, each with its ink; none before anything is saved.
    pub fn answers_the_save(&self) -> Option<[(String, News); 2]> {
        let kinds = match self.answer.as_ref()? {
            Answer::Not(why) => {
                return Some([("Not saved".into(), News::Bad), (why.clone(), News::Bad)]);
            }
            Answer::Beside(file) => {
                return Some([
                    (format!("Saved beside it, in {file}"), News::Waits),
                    (
                        "Somebody else changed the table: theirs is left, yours goes on there"
                            .into(),
                        News::Waits,
                    ),
                ]);
            }
            Answer::Saved(kinds) => *kinds,
        };
        let first = match self.game_s && !kinds.skills && !kinds.poses {
            true => "Saved in the game's own table. In the game after its next build",
            false => "Saved here. Not in the game yet",
        };
        let first = (first.to_string(), News::Good);
        // (The save worked all the same: that is another thing than what the build says.)
        if self.says_the_build().1 == News::Bad {
            let words = match self.can_show() && !self.poses() {
                true => "The game would refuse it like this: press Show me, below",
                false => "The game would refuse it like this: see the red line",
            };
            return Some([first, (words.into(), News::Bad)]);
        }
        let mut next = Vec::new();
        if kinds.skills {
            next.push("Speed and damage: the game reads them from abilities.toml, put in by hand");
        }
        if kinds.poses {
            next.push("The game cannot play a pose of the whole body yet");
        }
        if kinds.tables && !self.game_s {
            next.push("To take it in, ask for it: play.sh pose-back, then a build");
        }
        Some([first, (next.join(". "), News::Waits)])
    }
}
