//! What a desktop client's script has beyond the screens' own commands, for whoever
//! stages the game and takes its picture (CLIENT.md 9, `scripts/dev/stage.sh`): frames
//! counted, the pointer put somewhere, the view turned, a key of the game held, the
//! parts of a script named, and `shot`. Not in the browser builds: their budget is for
//! what a player uses (WEB.md 9), and a page's pictures are its driver's to take.

use std::fmt;

use web_time::{Duration, Instant};
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::{Event, PATIENCE, UiScript, UiState, argument};

/// What a script holds down in the game itself (`hold W 1.5`): a key or a button of
/// the mouse, as the game reads them (CLIENT.md 6, rule 3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Held {
    Key(KeyCode),
    Mouse(MouseButton),
}

impl Held {
    fn parse(name: &str) -> Option<Held> {
        use KeyCode as K;
        const DIGITS: [KeyCode; 10] = [
            K::Digit0,
            K::Digit1,
            K::Digit2,
            K::Digit3,
            K::Digit4,
            K::Digit5,
            K::Digit6,
            K::Digit7,
            K::Digit8,
            K::Digit9,
        ];
        Some(Held::Key(match name {
            "W" => K::KeyW,
            "A" => K::KeyA,
            "S" => K::KeyS,
            "D" => K::KeyD,
            "X" => K::KeyX,
            "R" => K::KeyR,
            "Z" => K::KeyZ,
            "Space" => K::Space,
            "Shift" => K::ShiftLeft,
            "Ctrl" => K::ControlLeft,
            "Mouse1" => return Some(Held::Mouse(MouseButton::Left)),
            "Mouse2" => return Some(Held::Mouse(MouseButton::Right)),
            _ => match name.as_bytes() {
                [d @ b'0'..=b'9'] => DIGITS[(d - b'0') as usize],
                _ => return None,
            },
        }))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Cmd {
    /// So many drawn frames let pass.
    WaitFrames(u32),
    /// Until nothing on the screen says this.
    WaitGone(String),
    /// The pointer to a place, in pixels.
    Pointer(f32, f32),
    /// The view turned to a yaw and a pitch, in degrees.
    Look(f32, f32),
    /// A key or a button of the game held for so many seconds.
    Hold(Held, f32),
    /// A name for the lines that follow: a failure says where the script was.
    Step(String),
    /// A picture of the next frame presented, by this name.
    Shot(String),
    /// So many frames presented in a row, the first the one in which the line before took
    /// effect: pictures `NAME-01` and on, and a table beside them (`shot::Burst`).
    Burst(u32, String),
}

/// A line's number as a failure says it: with the step the script was in.
pub(super) struct Line(pub usize, pub Option<String>);

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.1 {
            Some(step) => write!(f, "{} (step {step:?})", self.0),
            None => write!(f, "{}", self.0),
        }
    }
}

/// The numbers of a line's argument, when it is nothing but numbers.
fn numbers(rest: &str) -> Option<Vec<f32>> {
    rest.split_whitespace()
        .map(|n| n.parse::<f32>().ok().filter(|n| n.is_finite()))
        .collect()
}

/// The most frames a burst keeps (`shots N NAME`); the bytes they may hold on the GPU
/// until they are written are capped too (`shot::BURST_MOST_BYTES`).
pub const MOST_FRAMES: u32 = 120;

/// A picture's name: a file of the shots' directory and nowhere else.
fn plain_name(name: &str) -> bool {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    !name.is_empty() && !name.starts_with('.') && name.len() <= 80 && name.chars().all(plain)
}

/// What the game showed in the frame before, for the lines that read it and for the table
/// beside a burst (CLIENT.md 9.1): the app fills it in each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    /// The tick the other bodies were drawn at (PROTOCOL.md 7.3), and the own body's
    /// predicted tick: `None` without a zone.
    pub render_tick: Option<f32>,
    pub predicted_tick: Option<u32>,
}

impl Game {
    /// A frame begins: what the last one showed is no more.
    pub fn new_frame(&mut self) {
        self.render_tick = None;
        self.predicted_tick = None;
    }
}

/// A line of these commands read: `None` when its word is not one of them, an error
/// in words when it is and makes no sense.
pub(super) fn parse(word: &str, rest: &str) -> Option<Result<Cmd, &'static str>> {
    let text = argument(rest);
    let (first, more) = rest
        .trim()
        .split_once(char::is_whitespace)
        .unwrap_or((rest.trim(), ""));
    Some(match (word, first) {
        ("wait", "frames") => more
            .trim()
            .parse()
            .map(Cmd::WaitFrames)
            .map_err(|_| "not a number of frames"),
        ("wait", "gone") if argument(more).is_empty() => Err("says nothing"),
        ("wait", "gone") => Ok(Cmd::WaitGone(argument(more).to_string())),
        ("pointer", _) => match numbers(rest).as_deref() {
            Some(&[x, y]) => Ok(Cmd::Pointer(x, y)),
            _ => Err("pointer needs X and Y, in pixels"),
        },
        ("look", _) => match numbers(rest).as_deref() {
            Some(&[yaw]) => Ok(Cmd::Look(yaw, 0.0)),
            Some(&[yaw, pitch]) => Ok(Cmd::Look(yaw, pitch)),
            _ => Err("look needs a yaw, and may have a pitch, in degrees"),
        },
        ("hold", _) => match (Held::parse(first), numbers(more).as_deref()) {
            (None, _) => Err("no such key of the game"),
            (Some(held), Some(&[secs])) if secs >= 0.0 => Ok(Cmd::Hold(held, secs)),
            _ => Err("hold needs a key and a number of seconds"),
        },
        ("step" | "shot", _) if text.is_empty() => Err("says nothing"),
        ("shots", _) => match first.parse::<u32>() {
            Ok(n) if !(1..=MOST_FRAMES).contains(&n) => Err("a burst is of 1 to 120 frames"),
            Ok(n) if plain_name(argument(more)) => Ok(Cmd::Burst(n, argument(more).to_string())),
            Ok(_) => Err("a burst's name is of letters, digits, - _ and ."),
            Err(_) => Err("shots needs a number of frames and a name"),
        },
        ("step", _) => Ok(Cmd::Step(text.to_string())),
        // A file of the shots' directory and nowhere else.
        ("shot", _) if plain_name(text) => Ok(Cmd::Shot(text.to_string())),
        ("shot", _) => Err("a shot's name is of letters, digits, - _ and ."),
        _ => return None,
    })
}

impl UiScript {
    /// What one of these lines does this frame; an error is what it waited for in
    /// vain (`step` says the line and what the screen showed).
    pub(super) fn stage(
        &mut self,
        cmd: Cmd,
        waited: Duration,
        ui: &UiState,
    ) -> Result<Vec<Event>, String> {
        let events = match cmd {
            Cmd::WaitFrames(n) => {
                // This call is a drawn frame of its own.
                let left = self.frames.unwrap_or(n).saturating_sub(1);
                self.frames = Some(left);
                if left == 0 {
                    self.frames = None;
                    self.next();
                }
                Vec::new()
            }
            Cmd::WaitGone(text) => {
                if !ui.shows(&text) {
                    self.next();
                } else if waited > PATIENCE {
                    return Err(format!("something still said {text:?}"));
                }
                Vec::new()
            }
            Cmd::Pointer(x, y) => {
                self.next();
                vec![Event::Move((x, y))]
            }
            Cmd::Look(yaw, pitch) => {
                self.next();
                vec![Event::Look(yaw, pitch)]
            }
            // Down on the first frame, up when the time is over (counted from the press).
            Cmd::Hold(held, _) if self.phase == 0 => {
                self.phase = 1;
                vec![Event::Hold(held, true)]
            }
            Cmd::Hold(_, secs) if waited.as_secs_f32() < secs => Vec::new(),
            Cmd::Hold(held, _) => {
                self.next();
                vec![Event::Hold(held, false)]
            }
            // No frames are let pass for a name.
            Cmd::Step(name) => {
                self.at += 1;
                self.since = None;
                let said = format!("step {name}");
                self.step = Some(name);
                vec![Event::Say(said)]
            }
            Cmd::Shot(name) => {
                self.next();
                vec![Event::Shot(name)]
            }
            Cmd::Burst(n, name) => {
                self.next();
                vec![Event::Burst(n, name)]
            }
        };
        Ok(events)
    }

    /// One frame of a desktop client's script: its lines, as `step` runs them, with what
    /// the game showed in the frame before (`game`). `busy`: a picture is being taken (a
    /// `shot`, a burst): the lines wait for it. A burst runs in the frame in which the line
    /// before it ended, so that a key and the burst after it show the press's first frame:
    /// it is not rested before (`chained`).
    pub fn run(
        &mut self,
        ui: &UiState,
        game: &Game,
        now: Instant,
        busy: bool,
    ) -> Result<Vec<Event>, String> {
        self.game = game.clone();
        let mut events = Vec::new();
        if busy {
            return Ok(events);
        }
        loop {
            let ended = self.at;
            events.extend(self.step(ui, now)?);
            if self.at == ended || !self.chained(ended) {
                return Ok(events);
            }
            self.rest = 0;
        }
    }

    /// Whether the line after the one at `ended` (which ended this frame) runs in the same
    /// frame.
    fn chained(&self, ended: usize) -> bool {
        ended < self.at
            && matches!(
                self.cmds.get(self.at),
                Some((_, super::Cmd::Stage(Cmd::Burst(..))))
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::UiState;

    /// The script's frames as the app runs them, with nothing on the screen or in the game.
    fn frames(s: &mut UiScript, n: usize) -> Vec<Vec<Event>> {
        (0..n)
            .map(|_| {
                s.run(&UiState::default(), &Game::default(), Instant::now(), false)
                    .unwrap()
            })
            .collect()
    }

    fn staged(s: &UiScript) -> Vec<Cmd> {
        s.cmds
            .iter()
            .map(|(_, c)| match c {
                super::super::Cmd::Stage(c) => c.clone(),
                other => panic!("{other:?} is not one of the stage's"),
            })
            .collect()
    }

    /// CLIENT.md 9.1: `shots N NAME` reads, refuses nonsense in words, and begins in the
    /// frame in which the line before it took effect; the line after it rests as any does.
    #[test]
    fn a_burst_begins_in_the_frame_of_the_line_before_it() {
        let s = UiScript::parse("shots 40 11-firebolt\nshots 1 a.b").unwrap();
        assert_eq!(
            staged(&s),
            [
                Cmd::Burst(40, "11-firebolt".into()),
                Cmd::Burst(1, "a.b".into())
            ]
        );
        for bad in [
            "shots",
            "shots 0 x",
            "shots 121 x",
            "shots many x",
            "shots 3",
            "shots 3 a/b",
            "shots 3 two words",
            "shots 3 .hidden",
        ] {
            let e = UiScript::parse(bad)
                .err()
                .unwrap_or_else(|| panic!("{bad:?} was accepted"));
            assert!(e.starts_with("ui-script line 1"), "{e}");
        }
        let mut s =
            UiScript::parse("look 90 10\nshots 3 a\nlook 0 0\nwait frames 2\nshots 2 b").unwrap();
        let f = frames(&mut s, 1);
        assert_eq!(f[0], [Event::Look(90.0, 10.0), Event::Burst(3, "a".into())]);
        // While the burst is taken the lines wait (`busy`); then the next rests two frames.
        let busy = s.run(&UiState::default(), &Game::default(), Instant::now(), true);
        assert_eq!(busy, Ok(vec![]));
        let f = frames(&mut s, 3);
        assert_eq!(f, [vec![], vec![], vec![Event::Look(0.0, 0.0)]]);
        // A wait of frames ends in a frame, and the burst after it begins in that frame.
        let f = frames(&mut s, 4);
        assert_eq!(
            f,
            [vec![], vec![], vec![], vec![Event::Burst(2, "b".into())]]
        );
    }
}
