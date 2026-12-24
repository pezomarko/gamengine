//! What a desktop client's script has beyond the screens' own commands, for whoever
//! stages the game and takes its picture (CLIENT.md 9, `scripts/dev/stage.sh`): frames
//! counted, the pointer put somewhere, the view turned, a key of the game held, the
//! parts of a script named, and `shot`. Not in the browser builds: their budget is for
//! what a player uses (WEB.md 9), and a page's pictures are its driver's to take.

use std::fmt;

use web_time::Duration;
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
        ("step", _) => Ok(Cmd::Step(text.to_string())),
        // A file of the shots' directory and nowhere else.
        ("shot", _) => {
            let plain = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
            if text.starts_with('.') || text.len() > 80 || !text.chars().all(plain) {
                Err("a shot's name is of letters, digits, - _ and .")
            } else {
                Ok(Cmd::Shot(text.to_string()))
            }
        }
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
        };
        Ok(events)
    }
}
