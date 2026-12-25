use super::*;

impl<'a, C: Canvas> Ui<'a, C> {
    pub fn text_width(&self, text: &str) -> f32 {
        self.canvas.width_in(self.face, self.scale, text)
    }

    /// Characters that fit in `w` pixels: a count by the face's average advance, for
    /// wrapping and for what a cell has room for; `fit_text` is exact for one text.
    pub fn fit(&self, w: f32) -> usize {
        let avg = self.canvas.width_in(self.face, self.scale, "nenonenonen") / 11.0;
        ((w + self.scale) / avg.max(1.0)).floor().max(0.0) as usize
    }

    /// The longest prefix of `text` that fits in `w` pixels.
    pub fn fit_text(&self, w: f32, text: &str) -> String {
        let mut out = String::new();
        for c in text.chars() {
            out.push(c);
            if self.text_width(&out) > w {
                out.pop();
                break;
            }
        }
        out
    }

    /// Text in the screen's face with the top of its line at `(x, y)`.
    pub fn ink(&mut self, x: f32, y: f32, color: [f32; 4], text: &str) {
        self.canvas
            .text_in(self.face, x, y, self.scale, color, text);
    }

    /// The height of a line in the title face at this scale.
    pub fn title_line(&self) -> f32 {
        let (line, _) = self.canvas.metrics(self.title_face);
        line * self.scale
    }

    /// A name over a body (CLIENT.md 4.2), in the middle of `r`'s width and cut to it: in
    /// the head face, because a name is data and the title face is for the game's own
    /// fixed strings (LOOK.md 2.3). It takes a title line's height, which it returns.
    pub fn heading(&mut self, r: Rect, color: [f32; 4], text: &str) -> f32 {
        let (face, s) = self.face_of(Style::Head);
        let mut shown = String::new();
        for c in text.chars() {
            shown.push(c);
            if self.canvas.width_in(face, s, &shown) > r.w {
                shown.pop();
                break;
            }
        }
        if shown.len() < text.len() {
            self.clipped.push(text.to_string());
        }
        let tw = self.canvas.width_in(face, s, &shown);
        let x = (r.x + (r.w - tw) * 0.5).round();
        let h = self.title_line();
        let (line, _) = self.canvas.metrics(face);
        let y = (r.y + (h - line * s).max(0.0) * 0.5).round();
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(face, x, y, s, color, &shown);
        self.note_in(SeenKind::Label, text, Rect::new(x, r.y, tw, h), Style::Head);
        h
    }

    /// A line of text, cut to what fits in `w` pixels when `w` is positive.
    pub fn label(&mut self, x: f32, y: f32, w: f32, color: [f32; 4], text: &str) {
        let shown: String = if w > 0.0 {
            self.fit_text(w, text)
        } else {
            text.to_string()
        };
        if shown.len() < text.len() {
            self.clipped.push(text.to_string());
        }
        self.canvas
            .text_in(self.face, x, y, self.scale, color, &shown);
        let rect = Rect::new(x, y, self.text_width(&shown), self.ascent());
        self.note(SeenKind::Label, text, rect);
    }

    /// One line in several colours, its parts a space apart (an amount of coin: a colour
    /// for each unit). A script sees it as one text. Returns its width.
    pub fn spans(&mut self, x: f32, y: f32, parts: &[(String, [f32; 4])]) -> f32 {
        let mut whole = String::new();
        let mut at = x;
        let space = self.text_width(" ");
        for (text, color) in parts {
            if !whole.is_empty() {
                whole.push(' ');
                at += space;
            }
            self.canvas
                .text_in(self.face, at, y, self.scale, *color, text);
            at += self.text_width(text);
            whole.push_str(text);
        }
        let w = self.text_width(&whole);
        self.note(SeenKind::Label, &whole, Rect::new(x, y, w, self.ascent()));
        w
    }

    /// Coin with its two pieces before the numbers (LOOK.md 7): a gold coin and a silver
    /// one from the skin, or the coloured words alone. Returns its width.
    pub fn coins(&mut self, x: f32, y: f32, parts: &[(String, [f32; 4])]) -> f32 {
        let s = self.scale;
        let side = self.ascent();
        let mut whole = String::new();
        let mut at = x;
        let space = self.text_width(" ");
        for (text, color) in parts {
            if !whole.is_empty() {
                whole.push(' ');
                at += space;
            }
            let piece = if *color == palette::GOLD {
                "coin_gold"
            } else {
                "coin_silver"
            };
            if self.canvas.image(at, y, side, side, piece, [1.0; 4]) {
                at += side + 2.0 * s;
            }
            self.canvas.text_in(self.face, at, y, s, *color, text);
            at += self.text_width(text);
            whole.push_str(text);
        }
        self.note(
            SeenKind::Label,
            &whole,
            Rect::new(x, y, at - x, self.ascent()),
        );
        at - x
    }

    /// Small print, ending at `right`: a word in a corner, in the small face (the least
    /// there is: 18 px at 1080p).
    pub fn small(&mut self, right: f32, y: f32, color: [f32; 4], text: &str) {
        let (face, s) = self.face_of(Style::Small);
        let (tw, h) = self.small_size(text);
        self.canvas.text_in(face, right - tw, y, s, color, text);
        self.note_in(
            SeenKind::Label,
            text,
            Rect::new(right - tw, y, tw, h),
            Style::Small,
        );
    }

    /// The width and the height of small print.
    pub fn small_size(&self, text: &str) -> (f32, f32) {
        let (face, s) = self.face_of(Style::Small);
        let (_, ascent) = self.canvas.metrics(face);
        (self.canvas.width_in(face, s, text), ascent * s)
    }

    /// Text wrapped at words into `r`; returns the height used.
    pub fn paragraph(&mut self, r: Rect, color: [f32; 4], text: &str) -> f32 {
        let lines = wrap_measured(text, r.w, |t| self.text_width(t));
        let line = self.line();
        for (i, l) in lines.iter().enumerate() {
            let y = r.y + line * i as f32;
            if y + self.ascent() > r.y + r.h && r.h > 0.0 {
                self.clipped.push(text.to_string());
                break;
            }
            self.canvas.text_in(self.face, r.x, y, self.scale, color, l);
        }
        self.note(SeenKind::Label, text, r);
        line * lines.len() as f32
    }
}

/// Text broken at spaces into lines no wider than `w` pixels as `measure` says; a word
/// wider than a line is cut where it stops fitting.
pub fn wrap_measured(text: &str, w: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word = word.to_string();
            loop {
                let with = if line.is_empty() {
                    word.clone()
                } else {
                    format!("{line} {word}")
                };
                if measure(&with) <= w {
                    line = with;
                    break;
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    continue;
                }
                // A word wider than a line: what fits, and the rest goes on.
                let mut head = String::new();
                for c in word.chars() {
                    head.push(c);
                    if measure(&head) > w && head.chars().count() > 1 {
                        head.pop();
                        break;
                    }
                }
                let rest: String = word.chars().skip(head.chars().count()).collect();
                lines.push(head);
                if rest.is_empty() {
                    break;
                }
                word = rest;
            }
        }
        lines.push(line);
    }
    lines
}

/// Text broken at spaces into lines of at most `width` characters; a word longer than a
/// line is cut.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut len = 0;
        for word in paragraph.split_whitespace() {
            let mut word: Vec<char> = word.chars().collect();
            loop {
                let need = word.len() + usize::from(len > 0);
                if len + need <= width {
                    if len > 0 {
                        line.push(' ');
                    }
                    line.extend(word.iter());
                    len += need;
                    break;
                }
                if len > 0 {
                    lines.push(std::mem::take(&mut line));
                    len = 0;
                    continue;
                }
                // A word longer than a line: what fits, and the rest goes on.
                lines.push(word.drain(..width).collect());
            }
        }
        lines.push(line);
    }
    lines
}

// The spine's API (CLIENT.md 3): the screens' packages are its users.
#[allow(dead_code)]
impl<'a, C: Canvas> Ui<'a, C> {
    /// The face a style is drawn in and the scale it is drawn at, with the atlas in use.
    pub(super) fn face_of(&self, style: Style) -> (FaceId, f32) {
        // On a touch device small print is the text face (the plan's rule, 3.1).
        let style = if self.touch && style == Style::Small {
            Style::Text
        } else {
            style
        };
        let has_text = self.canvas.has_face(FaceId::Text);
        let has_title = self.canvas.has_face(FaceId::Title);
        let (face, part) = theme::face_of(style, has_text, has_title);
        (face, (self.scale * part).max(1.0))
    }

    /// A line of text in a style and an ink, the top of its line at `(x, y)`: what a new
    /// screen writes with, instead of a face and a colour. Returns its width.
    pub fn text(&mut self, style: Style, ink: Ink, x: f32, y: f32, text: &str) -> f32 {
        self.text_by(1.0, (style, ink), (x, y), text)
    }

    /// The same, `by` times the style's own size: for a word that is a picture (the name in
    /// the rite, `crate::act`). The faces are made for one size, and a larger one is softer.
    pub fn text_by(
        &mut self,
        by: f32,
        (style, ink): (Style, Ink),
        (x, y): (f32, f32),
        text: &str,
    ) -> f32 {
        let (face, scale) = self.face_of(style);
        let scale = scale * by;
        let color = theme::ink_of(ink, self.ground);
        self.canvas.layer(LAYER_INK);
        self.canvas.text_in(face, x, y, scale, color, text);
        let w = self.canvas.width_in(face, scale, text);
        let (_, ascent) = self.canvas.metrics(face);
        self.note_in(
            SeenKind::Label,
            text,
            Rect::new(x, y, w, ascent * scale),
            style,
        );
        w
    }

    /// The width of `text` in a style.
    pub fn measure(&self, style: Style, text: &str) -> f32 {
        let (face, scale) = self.face_of(style);
        self.canvas.width_in(face, scale, text)
    }

    /// The height of a line of a style (the face's line and the gap under it).
    pub fn line_of(&self, style: Style) -> f32 {
        let (face, scale) = self.face_of(style);
        let (line, _) = self.canvas.metrics(face);
        (line + 3.0) * scale
    }

    /// Paper: where the game speaks (a card, a banner, the tracker). Drawn with the
    /// skin's `paper` piece; without a skin, flat. What is written after it
    /// stands on paper until `set_ground` or the next panel. Returns the room inside.
    pub fn paper(&mut self, r: Rect) -> Rect {
        self.ground_plate(r, "paper", "window", Ground::Paper)
    }

    /// A plate over the world: the HUD's own ground (wood). Drawn with the skin's `plate`
    /// piece; without a skin, flat.
    pub fn plate(&mut self, r: Rect) -> Rect {
        self.ground_plate(r, "plate", "tooltip", Ground::Wood)
    }

    fn ground_plate(&mut self, r: Rect, piece: &str, else_piece: &str, ground: Ground) -> Rect {
        let s = self.scale;
        self.canvas.layer(LAYER_PLATES);
        if !self.canvas.frame(r.x, r.y, r.w, r.h, piece, s, [1.0; 4])
            && !self
                .canvas
                .frame(r.x, r.y, r.w, r.h, else_piece, s, [1.0; 4])
        {
            self.canvas.rect(r.x, r.y, r.w, r.h, PLATE);
            self.outline(r, EDGE);
        }
        self.canvas.layer(LAYER_INK);
        self.ground = ground;
        r.inset(8.0 * s)
    }
}
