//! The lanes drawn (mockups 05, 06, 07): one function a lane, each at its anchor.

use gm_words::{W, say, w};

use super::{Banner, Card, HudLayout, Lane, Notices, Payload, Prompt, Toast, Tone};
use crate::id;
use crate::keys::{self, Platform};
use crate::ui::{self, Canvas, Id, Ink, Rect, Seen, SeenKind, Style, Ui, palette};

/// What the lanes need to know of a frame.
pub(crate) struct Frame<'f> {
    /// Seconds since the client started: the lanes' clocks run on the frames' own time.
    pub time: f32,
    /// Whose keys the caps are: the style played, on what the hands are on.
    pub keys: keys::Style,
    pub platform: Platform,
    /// The body is in the world (the first snapshot is in, no map is on its way). Until
    /// then nothing is drawn and no clock runs.
    pub playing: bool,
    /// A window is over the game: only a card is drawn, the rest waits its turn.
    pub covered: bool,
    /// The chat line is open: the keys are text, so no prompt and no corner plate.
    pub typing: bool,
    /// Nobody has touched anything for a while: a lesson waits for whom it is for.
    pub idle: bool,
    /// The zone played, for the corner plate (empty: not named).
    pub here: &'f str,
    /// What the own hand dealt and healed in the fight and in the stay, for who has the
    /// count switched on (`Settings::meter`): drawn at the foot of the toasts' lane.
    pub tally: Option<[Sum; 2]>,
}

/// Damage dealt and health given back by the own hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sum {
    pub dealt: u64,
    pub healed: u64,
}

/// A sentence in pieces: its words, and the key caps that stood in it as `{k.action}`.
pub(crate) enum Piece {
    Words(String),
    Cap(String),
}

/// `text` cut at its key caps, each filled from the action map for this style and
/// platform. A token nobody knows stays in the words, for the lint to find.
/// Under fingers it is words alone (`words::caps`).
pub(crate) fn pieces(text: &str, style: keys::Style, platform: Platform) -> Vec<Piece> {
    if platform == Platform::Touch {
        let said = crate::words::caps(text, style, platform);
        return vec![Piece::Words(said)]
            .into_iter()
            .filter(|_| !text.is_empty())
            .collect();
    }
    let mut out = Vec::new();
    let mut words = String::new();
    let mut rest = text;
    while let Some(open) = rest.find("{k.") {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        words.push_str(&rest[..open]);
        let token = &rest[open + 3..open + close];
        match crate::words::cap(token, style, platform) {
            Some(cap) => {
                if !words.trim().is_empty() {
                    out.push(Piece::Words(words.trim().to_string()));
                }
                words.clear();
                // The four keys of walking are four caps (a pad's stick one).
                let several = token == "move";
                for one in crate::words::walk_caps(style, platform)
                    .into_iter()
                    .filter(|c| several && !c.is_empty())
                {
                    out.push(Piece::Cap(one.to_string()));
                }
                if !several {
                    out.push(Piece::Cap(cap));
                }
            }
            None => words.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    words.push_str(rest);
    if !words.trim().is_empty() {
        out.push(Piece::Words(words.trim().to_string()));
    }
    out
}

/// The height of a key cap, in dots (the kit's).
const CAP_DOTS: f32 = 16.0;

impl Notices {
    /// Draw every lane that this frame shows and let their clocks run. Hands back the
    /// card that has the slot and the slot: its owner draws the card there, over the
    /// dimmed world.
    pub(crate) fn frame<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        at: &HudLayout,
        f: &Frame<'_>,
    ) -> Option<(Card, Rect)> {
        // (A frame that took over a second is a hitch, not a second somebody read in.)
        let dt = (f.time - self.last.replace(f.time).unwrap_or(f.time)).clamp(0.0, 1.0);
        if !f.playing {
            return None;
        }
        // Where the body is, on the record whether or not a plate says it: a script waits
        // for it to know which zone it stands in (`expect #game.zone says "Town"`).
        if !f.here.is_empty() {
            let place = crate::words::place(f.here).0;
            saw(ui, id!("game.zone"), place, Rect::default(), Style::Small);
        }
        // A card has the keys and the pointer: it waits for the chat line to be sent.
        let card = self.card_up().filter(|_| !f.typing);
        // A window covers the lanes, and a card stands alone: what is not drawn waits.
        let open = !f.covered && card.is_none();
        let answers = self.answer.is_some();
        self.tick(dt, |lane| {
            lane == Lane::Card || (open && !((f.idle || answers) && lane == Lane::Teaching))
        });
        if open && let Some((_, left)) = &mut self.answer {
            *left -= dt;
        }
        self.answer = self.answer.take().filter(|(_, left)| *left > 0.0);
        if open {
            if !f.typing {
                corner(ui, at, f, &self.area);
            }
            // The count stands on the foot of the toasts' lane, and the lane ends over it.
            let mut lanes = *at;
            if let Some(room) = &mut lanes.toasts {
                room.h -= meter(ui, *room, f);
            }
            let at = &lanes;
            // The news hangs first in the toasts' lane, where a frame has one (CLIENT.md
            // 4.7): the toasts under it.
            let news = self.draw_banners(ui, at, f);
            self.draw_toasts(ui, at, news);
            match self.answered() {
                Some(text) => answer(ui, at, text),
                None => self.draw_teaching(ui, at, f),
            }
            if !f.typing {
                self.draw_prompts(ui, at, f);
            }
        }
        card.map(|card| {
            ui.dim();
            (card, at.card)
        })
    }

    /// The toasts, `under` so much of their lane as the news took of its top.
    fn draw_toasts<C: Canvas>(&self, ui: &mut Ui<'_, C>, at: &HudLayout, under: f32) {
        let Some(room) = at.toasts else { return };
        let mut y = room.y + under;
        for (n, (notice, count)) in self.shown(Lane::Toast).enumerate() {
            if let Payload::Toast(t) = &notice.payload {
                // One that would pass the lane's foot is not drawn (a low frame has
                // the prompt and the lesson there): the chat plate has its line.
                let (rows, w, h) = toast_rows(ui, room, t, count);
                if y + h > room.y + room.h {
                    break;
                }
                let r = Rect::new((room.x + room.w - w).round(), y.round(), w, h);
                toast(ui, r, n, &rows);
                y += h + 2.0 * ui.scale;
            }
        }
    }

    fn draw_teaching<C: Canvas>(&self, ui: &mut Ui<'_, C>, at: &HudLayout, f: &Frame<'_>) {
        if let Some((notice, _)) = self.shown(Lane::Teaching).next()
            && let Payload::Teach(text) = &notice.payload
        {
            lesson(ui, at, &pieces(text, f.keys, f.platform));
        }
    }

    fn draw_prompts<C: Canvas>(&self, ui: &mut Ui<'_, C>, at: &HudLayout, f: &Frame<'_>) {
        if let Some((notice, _)) = self.shown(Lane::Prompt).next()
            && let Payload::Prompt(p) = &notice.payload
        {
            prompt(ui, at, p, f);
        }
    }

    /// The banner that is up. In a frame with a lane of toasts it is the first of them (the
    /// owner, 2026-12-26: "should be a toast in right upper corner"), and how much of the
    /// lane it took is returned; under fingers, who have no such lane, it hangs in the
    /// upper middle as it did.
    fn draw_banners<C: Canvas>(&self, ui: &mut Ui<'_, C>, at: &HudLayout, f: &Frame<'_>) -> f32 {
        let Some((notice, _)) = self.shown(Lane::Banner).next() else {
            return 0.0;
        };
        let Payload::Banner(b) = &notice.payload else {
            return 0.0;
        };
        let Some(room) = at.toasts else {
            banner(ui, at, b, f);
            return 0.0;
        };
        // What the toasts that are up leave of the lane is the news's: it says as much as
        // fits there.
        let mut taken = 0.0;
        for (notice, count) in self.shown(Lane::Toast) {
            if let Payload::Toast(t) = &notice.payload {
                taken += toast_rows(ui, room, t, count).2 + 2.0 * ui.scale;
            }
        }
        news(ui, room, b, f, room.h - taken)
    }
}

/// What an offline walk is and the way back from it (CLIENT.md 2), where a lesson stands in
/// the game. It stays: there is nothing else here to be told.
pub(crate) fn walk<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, f: &Frame<'_>) {
    lesson(ui, at, &pieces(w(W::UiOfflineWalk), f.keys, f.platform));
}

/// How far the top of a line of `style` lies under the top of a row `h` high for its
/// letters to stand in the row's middle.
pub(crate) fn drop_in<C: Canvas>(ui: &Ui<'_, C>, style: Style, h: f32) -> f32 {
    let style = if ui.touch && style == Style::Small {
        Style::Text
    } else {
        style
    };
    let (face, part) = ui::face_of(
        style,
        ui.canvas.has_face(ui::FaceId::Text),
        ui.canvas.has_face(ui::FaceId::Title),
    );
    let (_, ascent) = ui.canvas.metrics(face);
    ((h - ascent * (ui.scale * part).max(1.0)) * 0.5).round()
}

/// How wide the cap of a key is drawn (`Ui::keycap`).
pub(crate) fn cap_width<C: Canvas>(ui: &Ui<'_, C>, cap: &str) -> f32 {
    ui.cap_width(cap)
}

/// The width of a run of words and caps in `style`, `gap` between its pieces.
fn run_width<C: Canvas>(ui: &Ui<'_, C>, style: Style, run: &[Piece], gap: f32) -> f32 {
    let widths: f32 = run
        .iter()
        .map(|p| match p {
            Piece::Words(words) => ui.measure(style, words),
            Piece::Cap(cap) => cap_width(ui, cap),
        })
        .sum();
    widths + gap * run.len().saturating_sub(1) as f32
}

/// A run of words and caps from `x`, in the middle of the row from `top`, `h` high.
#[allow(clippy::too_many_arguments)]
fn run<C: Canvas>(
    ui: &mut Ui<'_, C>,
    style: Style,
    ink: Ink,
    run: &[Piece],
    mut x: f32,
    top: f32,
    h: f32,
    gap: f32,
) -> f32 {
    let s = ui.scale;
    for piece in run {
        x += match piece {
            Piece::Words(words) => {
                let y = top + drop_in(ui, style, h);
                ui.text(style, ink, x, y, words)
            }
            Piece::Cap(cap) => ui.keycap_in_game(x, top + ((h - CAP_DOTS * s) * 0.5).round(), cap),
        } + gap;
    }
    x - gap
}

/// A rect `w` by `h` with its middle at `cx`, slid to stay between `left` and `right`.
fn held(cx: f32, y: f32, w: f32, h: f32, left: f32, right: f32) -> Rect {
    let x = (cx - w * 0.5).min(right - w).max(left).round();
    Rect::new(x, y.round(), w.round(), h.round())
}

/// What a lane showed, on the record under the lane's id: a script and a test ask it what
/// it says.
fn saw<C: Canvas>(ui: &mut Ui<'_, C>, id: Id, text: &str, rect: Rect, style: Style) {
    ui.saw(Seen {
        kind: SeenKind::Label,
        id: Some(id),
        text: text.to_string(),
        rect,
        style,
        ..Seen::default()
    });
}

/// How much of a refused prompt's key is drawn (STORYBOARDS: at 45%, the reason whole).
const REFUSED: f32 = 0.45;

/// The prompt at a thing: its key as a key, its name, what the key does there; dim, with the
/// reason under it, where the key would be refused.
fn prompt<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, p: &Prompt, f: &Frame<'_>) {
    let s = ui.scale;
    let (gap, pad, h) = (6.0 * s, 9.0 * s, 24.0 * s);
    // A finger has its own button for it (the HUD's): no cap is drawn for one.
    let cap =
        Some(keys::cap(p.action, f.keys, f.platform)).filter(|cap| !cap.is_empty() && !ui.touch);
    let words: Vec<(Ink, &str)> = [(Ink::Bone, p.name.as_str()), (Ink::Dim, p.does.as_str())]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .collect();
    let mut wide = 2.0 * pad + cap.map_or(0.0, |cap| cap_width(ui, cap) + gap);
    for (_, text) in &words {
        wide += ui.measure(Style::Text, text) + gap;
    }
    let refused = p.why_not.as_deref();
    let under = refused.map_or(0.0, |_| ui.line_of(Style::Small) + 4.0 * s);
    let why = refused.map_or(0.0, |why| ui.measure(Style::Small, why) + 2.0 * pad);
    let (cx, top) = at.prompt;
    let room = at.prompt_room;
    let r = held(cx, top, (wide - gap).max(why), h + under, room.0, room.1);
    ui.plate(r);
    let mut x = r.x + pad;
    if let Some(cap) = cap {
        let y = r.y + ((h - CAP_DOTS * s) * 0.5).round();
        x += gap
            + match refused {
                Some(_) => ui.keycap_refused(x, y, cap, REFUSED),
                None => ui.keycap_in_game(x, y, cap),
            };
    }
    let y = r.y + drop_in(ui, Style::Text, h);
    // With no name the sentence is the prompt's own words, in the plain ink.
    let alone = words.len() == 1;
    for (ink, text) in &words {
        let ink = match (refused, alone) {
            (Some(_), _) => Ink::Off,
            (None, true) => Ink::Bone,
            (None, false) => *ink,
        };
        x += ui.text(Style::Text, ink, x, y, text) + gap;
    }
    if let Some(why) = refused {
        ui.text(Style::Small, Ink::Bone, r.x + pad, r.y + h - 2.0 * s, why);
        let line = Rect::new(r.x, r.y + h - 2.0 * s, r.w, under);
        saw(ui, id!("notice.prompt.why"), why, line, Style::Small);
    }
    let said = [p.name.as_str(), p.does.as_str()]
        .into_iter()
        .filter(|t| !t.is_empty())
        .collect::<Vec<_>>()
        .join(w(W::RulesJoin));
    saw(ui, id!("notice.prompt"), &said, r, Style::Text);
}

/// The strip over the bar, for `w` pixels of words: the lesson's place.
fn strip(at: &HudLayout, s: f32, w: f32) -> Rect {
    let room = at.teach;
    let h = STRIP.1 * s;
    held(
        room.x + room.w * 0.5,
        room.y + room.h - h,
        w + 2.0 * STRIP.0 * s,
        h,
        10.0 * s,
        at.size.0 - 10.0 * s,
    )
}

/// What the strip keeps clear at its ends, and its height, in dots.
const STRIP: (f32, f32) = (11.0, 26.0);

/// Why a press did nothing: a plate in the lesson's place (dark, as the HUD's own word is;
/// paper teaches).
fn answer<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, text: &str) {
    let s = ui.scale;
    let r = strip(at, s, ui.measure(Style::Text, text));
    ui.plate(r);
    let y = r.y + drop_in(ui, Style::Text, r.h);
    ui.text(Style::Text, Ink::Bone, r.x + STRIP.0 * s, y, text);
    saw(ui, id!("notice.answer"), text, r, Style::Text);
}

/// A lesson: a strip of paper over the hotbar, the sentence with its keys as keys.
fn lesson<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, sentence: &[Piece]) {
    let s = ui.scale;
    let (gap, pad, h) = (7.0 * s, STRIP.0 * s, STRIP.1 * s);
    let r = strip(at, s, run_width(ui, Style::Text, sentence, gap));
    ui.paper(r);
    run(ui, Style::Text, Ink::Bone, sentence, r.x + pad, r.y, h, gap);
    let said: Vec<&str> = sentence
        .iter()
        .map(|p| match p {
            Piece::Words(text) | Piece::Cap(text) => text.as_str(),
        })
        .collect();
    saw(ui, id!("notice.teach"), &said.join(" "), r, Style::Text);
    ui.set_ground(ui::Ground::Wood);
}

/// A toast's sizes in dots: between its words, inside its edge, a row.
const TOAST: (f32, f32, f32) = (5.0, 6.0, 13.0);

/// A toast laid out for a room: its rows of words, each in its ink, and its size. What
/// does not fit a row is wrapped as one sentence, in the tone's ink.
fn toast_rows<C: Canvas>(
    ui: &Ui<'_, C>,
    room: Rect,
    t: &Toast,
    count: u32,
) -> (Vec<Vec<(Ink, String)>>, f32, f32) {
    let s = ui.scale;
    let (gap, pad, row) = (TOAST.0 * s, TOAST.1 * s, TOAST.2 * s);
    let tone = match t.tone {
        Tone::Plain => Ink::Bone,
        Tone::Good => Ink::Good,
        Tone::Bad => Ink::Bad,
    };
    let times = (count > 1).then(|| say(W::UnitTimes, &[("n", count.into())]));
    let mut parts: Vec<(Ink, String)> = vec![(tone, t.lead.clone()), (Ink::Dim, t.rest.clone())];
    parts.extend(times.map(|times| (Ink::Gold, times)));
    parts.retain(|(_, text)| !text.is_empty());
    let width = |parts: &[(Ink, String)]| {
        let words: f32 = parts.iter().map(|(_, t)| ui.measure(Style::Small, t)).sum();
        words + gap * parts.len().saturating_sub(1) as f32
    };
    let most = room.w - 2.0 * pad - 2.0 * s;
    let rows: Vec<Vec<(Ink, String)>> = if width(&parts) <= most {
        vec![parts]
    } else {
        let whole: Vec<&str> = parts.iter().map(|(_, text)| text.as_str()).collect();
        ui::wrap_measured(&whole.join(" "), most, |t| ui.measure(Style::Small, t))
            .into_iter()
            .map(|line| vec![(tone, line)])
            .collect()
    };
    let widest = rows.iter().map(|r| width(r)).fold(0.0, f32::max);
    let high = rows.len() as f32 * row + 4.0 * s;
    (rows, (widest + 2.0 * pad + 2.0 * s).round(), high)
}

/// One toast in `r`: flat and opaque, a bronze line down its left (mockup 06). Opaque: a
/// refusal's red is 3.8 to 1 on the HUD's see-through plate over the brightest sky, 6 to
/// 1 on this.
fn toast<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, n: usize, rows: &[Vec<(Ink, String)>]) {
    let said = toast_plate(ui, r, rows);
    saw(ui, Id::n("notice.toast", n), &said, r, Style::Small);
}

/// A banner as the first of the toasts (CLIENT.md 4.7): what kind of news, the name and
/// the key in the first ink, the sentence and what is done and next after them, wrapped
/// where the lane ends. `spare` is the height the toasts that are up leave it: with too
/// little for all of it, it says what kind of news, the name and the key, and with too
/// little for that the name and the key (the chat's plate has the whole line). It is on
/// the record as the banner it is (`notice.banner`). Returns how much of the lane's height
/// it took, the gap under it included.
fn news<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect, b: &Banner, f: &Frame<'_>, spare: f32) -> f32 {
    let join = w(W::RulesJoin);
    let cap = b
        .cap
        .as_ref()
        .map_or("", |(action, _)| keys::cap(*action, f.keys, f.platform));
    // (A toast is plain text: a pad's pictures by their names.)
    let named = keys::spelled(cap);
    let cap = named.as_str();
    let part = |parts: &[&str]| {
        let said: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
        said.join(join)
    };
    let gap = 2.0 * ui.scale;
    let said = [
        (
            part(&[&b.over, &b.name, cap]),
            part(&[&b.line, &b.done, &b.next]),
        ),
        (part(&[&b.over, &b.name, cap]), String::new()),
        (part(&[&b.name, cap]), String::new()),
    ];
    let mut laid = None;
    for (lead, rest) in said {
        let as_toast = Toast {
            tone: Tone::Good,
            lead,
            rest,
        };
        let fits = toast_rows(ui, room, &as_toast, 1);
        let enough = fits.2 + gap <= spare;
        laid = Some(fits);
        if enough {
            break;
        }
    }
    let Some((rows, w, h)) = laid else { return 0.0 };
    let r = Rect::new((room.x + room.w - w).round(), room.y.round(), w, h);
    toast_plate(ui, r, &rows);
    saw(ui, id!("notice.banner"), &b.words(), r, Style::Small);
    h + gap
}

/// The count (CLIENT.md 4.7): the fight's row and the stay's, under the place's name, on
/// the foot of the toasts' lane and against its right edge. Returns the height it took of
/// the lane, the gap over it included: nothing where it is not asked for or the lane has
/// no room for it.
fn meter<C: Canvas>(ui: &mut Ui<'_, C>, room: Rect, f: &Frame<'_>) -> f32 {
    let Some([fight, stay]) = f.tally else {
        return 0.0;
    };
    let place = if f.here.is_empty() {
        w(W::UiMeterStay)
    } else {
        crate::words::place(f.here).0
    };
    let row = |name: &str, sum: Sum| {
        vec![
            (Ink::Dim, name.to_string()),
            (
                Ink::Bone,
                say(W::UiMeterDealt, &[("n", (sum.dealt as i64).into())]),
            ),
            (
                Ink::Good,
                say(W::UiMeterHealed, &[("n", (sum.healed as i64).into())]),
            ),
        ]
    };
    let rows = [row(w(W::UiMeterFight), fight), row(place, stay)];
    let s = ui.scale;
    let (gap, pad, high) = (TOAST.0 * s, TOAST.1 * s, TOAST.2 * s);
    let width = |parts: &[(Ink, String)]| {
        let words: f32 = parts.iter().map(|(_, t)| ui.measure(Style::Small, t)).sum();
        words + gap * (parts.len() - 1) as f32
    };
    let wide = rows.iter().map(|r| width(r)).fold(0.0, f32::max);
    let (w, h) = ((wide + 2.0 * pad + 2.0 * s).round(), 2.0 * high + 4.0 * s);
    if w > room.w || h + 2.0 * s > room.h {
        return 0.0;
    }
    let r = Rect::new(
        (room.x + room.w - w).round(),
        (room.y + room.h - h).round(),
        w,
        h,
    );
    let said = toast_plate(ui, r, &rows);
    saw(ui, id!("notice.meter"), &said, r, Style::Small);
    h + 2.0 * s
}

/// A toast's plate and its rows in `r`. What it says, as one line.
fn toast_plate<C: Canvas>(ui: &mut Ui<'_, C>, r: Rect, rows: &[Vec<(Ink, String)>]) -> String {
    let s = ui.scale;
    let (gap, pad, row) = (TOAST.0 * s, TOAST.1 * s, TOAST.2 * s);
    ui.canvas.layer(ui::LAYER_PLATES);
    ui.canvas.rect(r.x, r.y, r.w, r.h, palette::TOOLTIP);
    ui.canvas.rect(r.x, r.y, 2.0 * s, r.h, palette::BRONZE);
    ui.canvas.layer(ui::LAYER_INK);
    ui.set_ground(ui::Ground::Wood);
    let mut said = Vec::new();
    for (i, parts) in rows.iter().enumerate() {
        let mut x = r.x + 2.0 * s + pad;
        let top = r.y + 2.0 * s + i as f32 * row;
        for (ink, text) in parts {
            let y = top + drop_in(ui, Style::Small, row);
            x += ui.text(Style::Small, *ink, x, y, text) + gap;
            said.push(text.as_str());
        }
    }
    said.join(" ")
}

/// The corner plate: where this is, and the two keys nothing else tells of.
fn corner<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, f: &Frame<'_>, area: &str) {
    let Some((right, foot)) = at.corner else {
        return;
    };
    let s = ui.scale;
    let (gap, pad, h) = (4.0 * s, 6.0 * s, 22.0 * s);
    // The zone, and the named place of it the body stands in beside it.
    let mut place = crate::words::place(f.here).0.to_string();
    if !area.is_empty() {
        place = format!("{place}{}{}", w(W::RulesJoin), crate::words::place(area).0);
    }
    let here = if f.here.is_empty() {
        String::new()
    } else {
        say(W::CornerHere, &[("place", place.as_str().into())])
    };
    let keys = [w(W::CornerMenu), w(W::CornerChat)].map(|k| pieces(k, f.keys, f.platform));
    // The parts stand three gaps apart, the words of one a gap from its key.
    let apart = 3.0 * gap;
    let mut width = 2.0 * pad - apart;
    if !here.is_empty() {
        width += ui.measure(Style::Small, &here) + apart;
    }
    for run in &keys {
        width += run_width(ui, Style::Small, run, gap) + apart;
    }
    let r = Rect::new((right - width).round(), foot - h, width.round(), h);
    ui.plate(r);
    let mut x = r.x + pad;
    if !here.is_empty() {
        let y = r.y + drop_in(ui, Style::Small, h);
        x += ui.text(Style::Small, Ink::Bone, x, y, &here) + apart;
    }
    for sentence in &keys {
        x = run(ui, Style::Small, Ink::Dim, sentence, x, r.y, h, gap) + apart;
    }
    let said = crate::words::corner(
        if f.here.is_empty() { "" } else { &place },
        f.keys,
        f.platform,
    );
    saw(ui, id!("notice.corner"), &said, r, Style::Small);
}

/// The widest a banner with a picture, a key or a foot gets, in dots, and its picture's
/// side. (It comes while one plays: the mockup's 460 dots and 64 were a third of a 1080p
/// frame's width and a fifth of its height, and two thirds of a 720p one's; the director's
/// review of 2026-12-24.)
pub(super) const BANNER_WIDE: f32 = 300.0;
const BANNER_ICON: f32 = 40.0;

/// What a banner is laid out from: its parts' sizes in a room of a width.
struct BannerPlan {
    icon: f32,
    cap_w: f32,
    text_w: f32,
    name: Style,
    /// What the kind of news, the sentence and the foot are set in: small print beside a
    /// picture, the text of a plain banner.
    words: Style,
    lines: Vec<String>,
    /// Under the rule: what is done and what is next, in rows of (ink, words).
    foot: Vec<Vec<(Ink, String)>>,
    /// The room inside the banner's edge that all of it takes.
    inner: f32,
}

/// `room`: the most there is inside the banner's edge.
fn plan<C: Canvas>(ui: &Ui<'_, C>, b: &Banner, room: f32, f: &Frame<'_>) -> BannerPlan {
    let s = ui.scale;
    let rich = b.icon.is_some() || b.cap.is_some() || !b.done.is_empty() || !b.next.is_empty();
    let name = if b.fixed { Style::Title } else { Style::Head };
    let words = if rich { Style::Small } else { Style::Text };
    let icon = if b.icon.is_some() {
        BANNER_ICON * s
    } else {
        0.0
    };
    let cap_w = b.cap.as_ref().map_or(0.0, |(action, note)| {
        match keys::cap(*action, f.keys, f.platform) {
            // A finger has the cell itself: no cap is drawn for one.
            cap if cap.is_empty() || ui.touch => 0.0,
            cap => cap_width(ui, cap).max(ui.measure(Style::Small, note)),
        }
    });
    let gap = BANNER_GAP * s;
    let room = if rich {
        room.min((BANNER_WIDE - 2.0 * BANNER_PAD.0) * s)
    } else {
        room
    };
    let beside = [icon, cap_w]
        .into_iter()
        .filter(|w| *w > 0.0)
        .map(|w| w + gap)
        .sum::<f32>();
    let mut lines = ui::wrap_measured(&b.line, room - beside, |t| ui.measure(words, t));
    if b.line.is_empty() {
        lines.clear();
    }
    // As wide as its words ask, within its room.
    let widest = lines
        .iter()
        .map(|l| ui.measure(words, l))
        .fold(ui.measure(name, &b.name), f32::max)
        .max(ui.measure(words, &b.over));
    let foot = foot(ui, b, words, room);
    let foot_w = foot
        .iter()
        .map(|row| {
            row.iter()
                .map(|(_, t)| ui.measure(words, t) + 4.0 * s)
                .sum::<f32>()
        })
        .fold(0.0, f32::max);
    let least = if rich { 0.0 } else { 120.0 * s };
    let text_w = widest.max(least).max(foot_w - beside).min(room - beside);
    BannerPlan {
        icon,
        cap_w,
        text_w,
        name,
        words,
        lines,
        foot,
        inner: text_w + beside,
    }
}

/// A banner's foot: what is done and what is next on one row where they fit, else what
/// is next wrapped under what is done.
fn foot<C: Canvas>(ui: &Ui<'_, C>, b: &Banner, style: Style, room: f32) -> Vec<Vec<(Ink, String)>> {
    let parts: Vec<(Ink, &str)> = [(Ink::Bone, b.done.as_str()), (Ink::Dim, b.next.as_str())]
        .into_iter()
        .filter(|(_, text)| !text.is_empty())
        .collect();
    let gap = 4.0 * ui.scale;
    let wide: f32 = parts.iter().map(|(_, t)| ui.measure(style, t) + gap).sum();
    if parts.is_empty() {
        return Vec::new();
    }
    if wide <= room {
        return vec![parts.iter().map(|(ink, t)| (*ink, t.to_string())).collect()];
    }
    parts
        .iter()
        .flat_map(|(ink, text)| {
            ui::wrap_measured(text, room, |t| ui.measure(style, t))
                .into_iter()
                .map(|line| vec![(*ink, line)])
        })
        .collect()
}

/// What a banner keeps clear inside its edge, and between its parts, in dots.
const BANNER_PAD: (f32, f32) = (12.0, 7.0);
const BANNER_GAP: f32 = 9.0;

/// A banner on paper, hung from the top of the lane's room (mockup 07): the picture, the
/// kind of news, the name, a sentence, the key; under a rule what is done and what is next.
/// As large as what it says, no larger than `BANNER_WIDE`.
fn banner<C: Canvas>(ui: &mut Ui<'_, C>, at: &HudLayout, b: &Banner, f: &Frame<'_>) {
    let s = ui.scale;
    let (pad_x, pad_y, gap) = (BANNER_PAD.0 * s, BANNER_PAD.1 * s, BANNER_GAP * s);
    let room = at.banner;
    let p = plan(ui, b, room.w - 2.0 * pad_x, f);
    let line = ui.line_of(p.words);
    let name_line = ui.line_of(p.name);
    let over_h = if b.over.is_empty() { 0.0 } else { line };
    let text_h = over_h + name_line + p.lines.len() as f32 * line;
    let body_h = text_h.max(p.icon);
    let foot_h = if p.foot.is_empty() {
        0.0
    } else {
        6.0 * s + p.foot.len() as f32 * line
    };
    let h = 2.0 * pad_y + body_h + foot_h;
    let w = p.inner + 2.0 * pad_x;
    let middle = at.size.0 * 0.5;
    let r = held(middle, room.y, w, h, room.x, room.x + room.w);
    ui.paper(r);
    let mut x = r.x + pad_x;
    let top = r.y + pad_y;
    if let Some((key, kind)) = &b.icon {
        let side = p.icon;
        let iy = top + ((body_h - side) * 0.5).round();
        let state = ui::IconState::Ready;
        ui.icon(Rect::new(x, iy, side, side), key.as_deref(), kind, state);
        x += side + gap;
    }
    // The words: against the left beside a picture, in the middle of a banner without.
    let mid = |ui: &Ui<'_, C>, style: Style, text: &str| {
        if p.icon > 0.0 || p.cap_w > 0.0 {
            x
        } else {
            (x + (p.text_w - ui.measure(style, text)) * 0.5).round()
        }
    };
    // (A line has its air under its letters: the block of them stands in the middle, not
    // the block of lines.)
    let last = if p.lines.is_empty() { p.name } else { p.words };
    let sink = drop_in(ui, last, ui.line_of(last)).max(0.0);
    let mut y = top + ((body_h - text_h) * 0.5 + sink).round();
    if !b.over.is_empty() {
        ui.text(p.words, Ink::Gold, mid(ui, p.words, &b.over), y, &b.over);
        y += line;
    }
    ui.text(p.name, Ink::Bone, mid(ui, p.name, &b.name), y, &b.name);
    y += name_line;
    for text in &p.lines {
        ui.text(p.words, Ink::Dim, mid(ui, p.words, text), y, text);
        y += line;
    }
    if let Some((action, note)) = b.cap.as_ref().filter(|_| p.cap_w > 0.0) {
        let cap = keys::cap(*action, f.keys, f.platform);
        let cx = r.x + r.w - pad_x - p.cap_w * 0.5;
        let under = if note.is_empty() { 0.0 } else { 14.0 };
        let cy = top + ((body_h - (CAP_DOTS + under) * s) * 0.5).round();
        ui.keycap_in_game((cx - cap_width(ui, cap) * 0.5).round(), cy, cap);
        if !note.is_empty() {
            let nx = (cx - ui.measure(Style::Small, note) * 0.5).round();
            ui.text(Style::Small, Ink::Dim, nx, cy + (CAP_DOTS + 3.0) * s, note);
        }
    }
    if !p.foot.is_empty() {
        let rule = top + body_h + 3.0 * s;
        ui.rule(Rect::new(r.x + pad_x, rule, r.w - 2.0 * pad_x, s));
        for (i, row) in p.foot.iter().enumerate() {
            let mut x = r.x + pad_x;
            for (ink, words) in row {
                let y = rule + 4.0 * s + i as f32 * line;
                x += ui.text(p.words, *ink, x, y, words) + 4.0 * s;
            }
        }
    }
    saw(ui, id!("notice.banner"), &b.words(), r, Style::Text);
    ui.set_ground(ui::Ground::Wood);
}
