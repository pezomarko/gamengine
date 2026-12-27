use super::*;

/// How long a chat line stays on the screen, how many are shown, and how many while the
/// line is open (CLIENT.md 5).
pub(super) const CHAT_SECS: f32 = 12.0;
pub(super) const CHAT_SHOWN: usize = 8;
pub(super) const CHAT_SHOWN_OPEN: usize = 30;
pub(super) const CHAT_KEPT: usize = 60;
/// Rows one message may take on the screen.
pub(super) const CHAT_ROWS: usize = 4;

/// Where a line of the log came from (PARTY.md 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Voice {
    /// The zone itself: a refusal, a notice.
    Zone,
    /// The game on this side of the wire: what its lanes showed (CLIENT.md 4.7).
    Game,
    /// Somebody, to everybody in the zone.
    Say,
    /// A member of the party, to the party.
    Party,
    /// Somebody, to this player alone.
    Whisper,
    /// This player's own whisper, as it went out (the name is whom it went to).
    Whispered,
}

/// A colour for the party's lines and one for whispers.
pub(super) const PARTY_INK: [f32; 4] = [0.55, 0.85, 0.60, 1.0];
pub(super) const WHISPER_INK: [f32; 4] = [0.80, 0.65, 0.95, 1.0];

/// What the line that was typed asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
    /// To everybody in the zone.
    Say(String),
    Party(String),
    Whisper {
        to: String,
        text: String,
    },
    Invite(String),
    Leave,
}

/// The chat: what was said, and the line being typed.
#[derive(Default)]
pub struct Chat {
    pub open: bool,
    pub(super) line: String,
    /// When, whose voice, who (for the zone's own lines nobody), what.
    pub(super) log: VecDeque<(Instant, Voice, String, String)>,
    /// Who whispered last: whom `/r` answers.
    reply_to: Option<String>,
    /// Whom this player's last whisper went to: the line opens with `/w NAME ` on it, to
    /// go on with the talk, until `/s` says the next words are for everybody again.
    talks_to: Option<String>,
    asked: Option<(String, Option<String>)>,
    /// The line was written by a page or a rewrite, not typed: the caret goes to its end.
    written: bool,
    /// The log's plate as the last frame drew it: the names over the heads keep clear of it.
    pub(crate) plate: Option<Rect>,
}

pub(super) fn ignores(ignored: &[String], who: &str) -> bool {
    use gm_hub_proto::names::skeleton;
    ignored.iter().any(|i| skeleton(i) == skeleton(who))
}

fn first_words(text: &str, n: usize) -> Option<(&str, &str)> {
    let ends = text.match_indices(' ').map(|(at, _)| at);
    let (words, rest) = text.split_at(ends.chain([text.len()]).nth(n.checked_sub(1)?)?);
    Some((words, rest.trim_start()))
}

fn with_the_next_word(to: &str, text: &str) -> Option<String> {
    let capital = |name: &str| name.chars().next().is_some_and(char::is_uppercase);
    let next = text.split(' ').next()?;
    let name = gm_hub_proto::names::check_name(&format!("{to} {next}")).ok()?;
    (capital(next) || !capital(to)).then(|| name.replace(' ', ""))
}

impl Chat {
    pub(super) fn keep(&mut self, voice: Voice, who: String, text: String) {
        self.log.push_back((Instant::now(), voice, who, text));
        while self.log.len() > CHAT_KEPT {
            self.log.pop_front();
        }
    }

    /// A line arrived. Lines of players on the `ignored` list are not kept. Whether the
    /// line was kept (what is not shown is not heard either, SOUND.md 3).
    pub fn heard(&mut self, who: Option<String>, text: String, ignored: &[String]) -> bool {
        match who {
            Some(who) if ignores(ignored, &who) => false,
            Some(who) => {
                self.keep(Voice::Say, who, text);
                true
            }
            None => {
                let nobody = self.reached_nobody(&text);
                self.keep(Voice::Zone, String::new(), text);
                if let Some(name) = nobody {
                    let how = say(W::UiChatWhisperSpace, &[("name", (&name).into())]);
                    self.keep(Voice::Zone, String::new(), how);
                }
                true
            }
        }
    }

    fn reached_nobody(&mut self, answer: &str) -> Option<String> {
        let (to, whole) = self.asked.take_if(|(to, _)| {
            answer == say(W::SaidPartyNotInGameText, &[("who", (&*to).into())])
                || answer == w(W::SaidWhisperSelfText)
        })?;
        self.talks_to.take_if(|with| *with == to);
        whole
    }

    fn name_and_text<'a>(&self, rest: &'a str, known: &[String]) -> (&'a str, &'a str) {
        use gm_hub_proto::names::skeleton;
        let rest = rest.trim_start();
        let known = known.iter().chain(&self.reply_to).chain(&self.talks_to);
        known
            .filter_map(|name| first_words(rest, name.split(' ').count()).zip(Some(name)))
            .filter(|((to, _), name)| skeleton(to) == skeleton(name))
            .map(|(found, _)| found)
            .max_by_key(|(to, _)| to.len())
            .or_else(|| first_words(rest, 1))
            .unwrap_or((rest, ""))
    }

    /// What the game itself showed in its lanes (CLIENT.md 4.7), kept as the game's own
    /// line: marked as the zone's are, and not the zone's word (`zone_said`).
    pub fn told(&mut self, text: String) {
        self.keep(Voice::Game, String::new(), text);
    }

    /// A line that came through the hub (PARTY.md 5): the party's, a whisper, or this
    /// player's own whisper as it went out. Somebody who is not heard is not heard here.
    /// Whether the line was kept.
    pub fn heard_on(
        &mut self,
        channel: u8,
        from: String,
        text: String,
        ignored: &[String],
    ) -> bool {
        use gm_net::control::{CHANNEL_PARTY, CHANNEL_WHISPER, CHANNEL_WHISPERED};
        let voice = match channel {
            CHANNEL_PARTY => Voice::Party,
            CHANNEL_WHISPER => Voice::Whisper,
            CHANNEL_WHISPERED => Voice::Whispered,
            _ => return false,
        };
        if voice != Voice::Whispered && ignores(ignored, &from) {
            return false;
        }
        if voice == Voice::Whisper {
            self.reply_to = Some(from.clone());
        }
        if voice == Voice::Whispered {
            self.asked = None;
        }
        self.keep(voice, from, text);
        true
    }

    /// The zone's own last line, when it is not older than `within`: a page whose button
    /// the line answers shows it too (the page may lie over the log).
    pub fn zone_said(&self, within: std::time::Duration) -> Option<&str> {
        self.log
            .iter()
            .rev()
            .find(|l| l.1 == Voice::Zone)
            .filter(|l| l.0.elapsed() < within)
            .map(|l| l.3.as_str())
    }

    /// Open the line with something already on it (a whisper to somebody picked on a
    /// page).
    pub fn open_with(&mut self, line: String) {
        self.open = true;
        self.line = line;
        self.written = true;
    }

    /// Open the line as the chat's key does: empty, or, after a whisper of one's own, with
    /// `/w NAME ` on it (the owner, 2026-12-26: "So i dont need to write /w Iva or similar
    /// every time i wanna wisper"). `/s` ends that.
    pub fn open_line(&mut self) {
        self.open = true;
        if self.line.is_empty()
            && let Some(to) = &self.talks_to
        {
            self.line = format!("/w {} ", to.replace(' ', ""));
            self.written = true;
        }
    }

    /// Whether the plate may give way to a lesson (CLIENT.md 4.10): the line is closed and
    /// nobody has spoken for as long as a line stays; the game's own lines can wait.
    pub fn folds(&self) -> bool {
        let person = |voice: &Voice| !matches!(voice, Voice::Zone | Voice::Game);
        let fresh = |at: &Instant| at.elapsed().as_secs_f32() <= CHAT_SECS;
        !self.open && !self.log.iter().any(|l| person(&l.1) && fresh(&l.0))
    }

    /// Everything of this character's (a leave, another character): nothing of it is
    /// kept for the next.
    pub fn clear(&mut self) {
        self.open = false;
        self.line.clear();
        self.log.clear();
        self.reply_to = None;
        self.talks_to = None;
        self.asked = None;
    }

    /// Close the line without sending it (what Escape does).
    pub fn drop_line(&mut self) {
        self.open = false;
        self.line.clear();
    }

    /// What a line that begins with `/` asks for. `/ignore NAME` and `/unignore NAME` are
    /// the client's own (speech cannot be reported, ANTICHEAT.md 5: not hearing somebody
    /// is what there is); the rest are said to the zone (PARTY.md 5). A name after `/w`
    /// is the longest one of `known` that stands there whole, else one word: a name with a
    /// space in it is written without; and a command behind it is that command, never a
    /// whisper.
    pub(super) fn command(
        &mut self,
        rest: &str,
        ignored: &mut Vec<String>,
        known: &[String],
    ) -> Option<Said> {
        use gm_hub_proto::names::{check_name, skeleton};
        let (word, rest) = rest.split_once(' ').unwrap_or((rest, ""));
        let rest = rest.trim();
        let line = |text: &str| gm_net::control::valid_chat(text);
        let said = match (word, rest.is_empty()) {
            ("p", false) => return line(rest).map(Said::Party),
            ("w", false) => {
                let (to, text) = self.name_and_text(rest, known);
                if let Some(rest) = text.strip_prefix('/') {
                    return self.command(rest, ignored, known);
                }
                match (check_name(to), line(text)) {
                    (Ok(to), Some(text)) => {
                        self.talks_to = Some(to.clone());
                        self.asked = Some((to.clone(), with_the_next_word(&to, &text)));
                        return Some(Said::Whisper { to, text });
                    }
                    (Err(_), _) => w(W::SaidPartyNoSuchNameText).to_string(),
                    (_, None) => w(W::UiChatWhisperHow).to_string(),
                }
            }
            ("r", false) => match (&self.reply_to, line(rest)) {
                (Some(to), Some(text)) => {
                    // (Names are told apart without what is between their letters.)
                    let to = to.replace(' ', "");
                    self.talks_to = Some(to.clone());
                    self.asked = Some((to.clone(), None));
                    return Some(Said::Whisper { to, text });
                }
                (None, _) => w(W::UiChatNoReply).to_string(),
                (_, None) => return None,
            },
            // Back to everybody: the whispering is over, and what follows `/s` is said
            // aloud.
            ("s", alone) => {
                self.talks_to = None;
                match alone {
                    true => w(W::UiChatAloud).to_string(),
                    false => return line(rest).map(Said::Say),
                }
            }
            ("leave", true) => return Some(Said::Leave),
            ("invite" | "ignore" | "unignore", false) if check_name(rest).is_err() => {
                w(W::SaidPartyNoSuchNameText).to_string()
            }
            ("invite", false) => return Some(Said::Invite(rest.to_string())),
            ("ignore", false) => {
                if !ignores(ignored, rest) {
                    ignored.push(rest.to_string());
                }
                say(W::UiChatIgnoring, &[("who", rest.into())])
            }
            ("unignore", false) => {
                ignored.retain(|i| skeleton(i) != skeleton(rest));
                say(W::UiChatHearing, &[("who", rest.into())])
            }
            ("ignore", true) if ignored.is_empty() => w(W::UiChatIgnoringNone).to_string(),
            ("ignore", true) => {
                let list = ignored.join(", ");
                say(W::UiChatIgnoringList, &[("list", (&list).into())])
            }
            _ => w(W::UiChatHelp).to_string(),
        };
        self.keep(Voice::Zone, String::new(), said);
        None
    }

    /// The log's rows as they are drawn, the newest first: at most `show`, each with its
    /// ink. A message older than its time is not shown while the line is closed.
    fn rows<C: Canvas>(&self, ui: &Ui<'_, C>, width: f32, show: usize) -> Vec<(String, [f32; 4])> {
        let mut lines: Vec<(String, [f32; 4])> = Vec::new();
        for (at, voice, who, text) in self.log.iter().rev() {
            if !self.open && at.elapsed().as_secs_f32() > CHAT_SECS {
                break;
            }
            // The game's own lines, the party's and the whispers are marked with what no
            // name can begin with (a star, a bracket), and drawn in colours of their own:
            // nothing somebody says aloud can look like one of them.
            let line = |key| say(key, &[("who", who.into()), ("text", text.into())]);
            let (said, ink) = match voice {
                Voice::Zone | Voice::Game => (format!("* {text}"), ui::FAINT),
                Voice::Say => (format!("{who}: {text}"), ui::TEXT),
                Voice::Party => (line(W::UiChatParty), PARTY_INK),
                Voice::Whisper => (line(W::UiChatWhisperFrom), WHISPER_INK),
                Voice::Whispered => (line(W::UiChatWhisperTo), WHISPER_INK),
            };
            // A long line wraps (runs of spaces are one space): at most `CHAT_ROWS` rows,
            // and every row after the first is indented, so that nothing a person types
            // can begin a row the way somebody else's line would.
            let indent = ui.small_size("  ...").0;
            let mut rows = ui::wrap_measured(&said, width - indent, |t| ui.small_size(t).0);
            if rows.len() > CHAT_ROWS {
                rows.truncate(CHAT_ROWS);
                if let Some(last) = rows.last_mut() {
                    last.push_str("...");
                }
            }
            // A message is shown whole or not at all: its first row says whose it is.
            // (The newest alone, where even it has no room: as much of it as there is.)
            if lines.len() + rows.len() > show {
                if !lines.is_empty() {
                    break;
                }
                rows.truncate(show);
                if let Some(last) = rows.last_mut() {
                    last.push_str("...");
                }
            }
            // The newest at the bottom, each message's rows in order.
            for (i, part) in rows.into_iter().enumerate().rev() {
                let part = if i == 0 { part } else { format!("  {part}") };
                lines.push((part, ink));
            }
            if lines.len() >= show {
                break;
            }
        }
        lines.truncate(show);
        lines
    }

    /// `frame_in` where the lanes have the chat's plate in a frame with nothing else.
    #[cfg(test)]
    pub fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        ignored: &mut Vec<String>,
    ) -> Option<Said> {
        let at = crate::notice::HudLayout::of(ui.size(), ui.scale, ui.touch);
        self.frame_in(ui, ignored, &[], at.chat, at.chat_top)
    }

    /// One frame of the chat, on its plate bottom left (mockup 05): the log, and the line
    /// when it is open; the plate stands on the foot of `room` and is as wide as it (the
    /// HUD's layout says where: `HudLayout::chat`), with the line open as high as `top`.
    /// Returns what the line that was sent asks for.
    pub fn frame_in<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        ignored: &mut Vec<String>,
        known: &[String],
        room: Rect,
        top: f32,
    ) -> Option<Said> {
        let s = ui.scale;
        let (row, pad) = (13.0 * s, 5.0 * s);
        let field_h = if self.open {
            ui.button_height() + 4.0 * s
        } else {
            0.0
        };
        let show = if self.open {
            CHAT_SHOWN_OPEN
        } else {
            CHAT_SHOWN
        };
        // No more rows than the room holds; with the line open, than there are under the
        // own plate and the squad's (the bars stay in sight while the log is read).
        let foot = room.y + room.h;
        let high = if self.open {
            (foot - top).max(room.h)
        } else {
            room.h
        };
        let most = (((high - field_h - 2.0 * pad) / row).floor().max(1.0)) as usize;
        let lines = self.rows(ui, room.w - 2.0 * pad, show.min(most));
        self.plate = (!lines.is_empty()).then(|| {
            let high = lines.len() as f32 * row + 2.0 * pad - 3.0 * s;
            Rect::new(room.x, foot - field_h - high, room.w, high)
        });
        if let Some(plate) = self.plate {
            ui.plate(plate);
        }
        for (i, (text, ink)) in lines.iter().enumerate() {
            let y = foot - field_h - pad - row * (i as f32 + 1.0) + 3.0 * s;
            let right = room.x + pad + ui.small_size(text).0;
            ui.small(right, y, *ink, text);
        }
        if !self.open {
            return None;
        }
        // The line: a field without its label row, under the log.
        let label = ui.line();
        let field = Rect::new(room.x, foot - field_h - label, room.w, field_h + label);
        ui.canvas.rect(
            field.x,
            field.y + label,
            field.w,
            field.h - label,
            ui::PLATE,
        );
        ui.focus(&id!("chat.line"));
        if std::mem::take(&mut self.written) {
            ui.caret_to_end(&id!("chat.line"));
        }
        ui.text_field(
            id!("chat.line"),
            field,
            "",
            &mut self.line,
            Field::text(gm_net::control::MAX_CHAT_CHARS),
        );
        // Under fingers the two keys that end a line are buttons beside it.
        let mut send = false;
        if ui.touch {
            let high = ui.button_height();
            let y = field.y + label + (field.h - label - high) * 0.5;
            let mut x = field.x + field.w + 4.0 * s;
            let [sends, closes] = [
                (id!("chat.send"), w(W::UiChatSend)),
                (id!("chat.close"), w(W::UiChatClose)),
            ]
            .map(|(id, words)| {
                let wide = ui.text_width(words) + 20.0 * s;
                let at = Rect::new(x, y, wide, high);
                x += wide + 4.0 * s;
                ui.button(id, at, words)
            });
            send = sends;
            if closes {
                self.drop_line();
                return None;
            }
        }
        if let Some(rest) = self.line.strip_prefix("/w ")
            && let (_, text @ ("/s " | "/p " | "/w " | "/r ")) = self.name_and_text(rest, known)
        {
            self.line = text.to_string();
            self.written = true;
        }
        // `/r ` becomes `/w NAME ` as it is typed: whom the answer goes to is on the
        // screen before it is sent, whatever whisper arrives meanwhile.
        if self.line == "/r "
            && let Some(to) = &self.reply_to
        {
            self.line = format!("/w {} ", to.replace(' ', ""));
            self.written = true;
        }
        // `/s ` ends the whispering as it is typed: the line is everybody's again.
        if self.line == "/s " {
            self.talks_to = None;
            self.line.clear();
            self.written = true;
        }
        if ui.key(Key::Escape) {
            self.drop_line();
            return None;
        }
        if ui.key(Key::Enter) || send {
            self.open = false;
            let said = std::mem::take(&mut self.line);
            return match said.trim().strip_prefix('/') {
                Some(rest) => self.command(rest, ignored, known),
                None => gm_net::control::valid_chat(&said).map(Said::Say),
            };
        }
        None
    }
}
