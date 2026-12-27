//! What a pass opened: the banner of it (mockup 07), and the same as a block of a card
//! (mockup 08).

use gm_core::build::{ContentPack, Kit, opens};
use gm_core::vocab::Mode;
use gm_words::{W, find, say, w};

use crate::keys::{self, Action};
use crate::notice::{self, Banner, Frame};
use crate::ui::{Canvas, IconState, Ink, Rect, Style, Ui};

/// The side of the ability's picture on a card, in dots.
const ICON: f32 = 48.0;

/// A cell a pass opened and what sits in it now.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Facts {
    /// The cell, a bit of `opens`.
    pub cell: u8,
    /// "Second move unlocked": the kind of news, with the cell's name.
    pub over: String,
    /// The ability's name; empty where the weapon in hand brings nothing there.
    pub name: String,
    /// What it does, or what to do about the empty cell.
    pub line: String,
    /// The ability's picture and the glyph of its kind.
    pub icon: (Option<String>, &'static str),
    /// What presses it (nothing for an empty cell).
    pub action: Option<Action>,
}

/// The name of a cell, the glyph of its kind and what presses it as a rule; nothing for
/// what is no cell of the bar (the arena).
fn cell_of(cell: u8, mode: Mode) -> Option<(W, &'static str, Action)> {
    Some(match cell {
        opens::SECOND if mode == Mode::Fps => (W::CellSecondaryName, "second", Action::Weapon(2)),
        opens::SECOND => (W::CellSecondaryName, "second", Action::Second),
        opens::SPELL => (W::CellWeaponName, "spell", Action::Skill(2)),
        opens::SIGNATURE => (W::CellSignatureName, "signature", Action::Skill(3)),
        _ => return None,
    })
}

/// The key of the ability `index` of the pack in the kit as it stands: the actives are
/// packed from the first, so a body without a skill of its own has its weapon's in the
/// first one's cell.
fn pressed_by(kit: &Kit, index: u16) -> Option<Action> {
    let is = |slot: Option<u8>| {
        slot.and_then(|i| kit.abilities.get(i as usize))
            .is_some_and(|a| a.id.0 == index + 1)
    };
    let n = kit.actives.iter().position(|slot| is(*slot))?;
    Some(Action::Skill(n as u8 + 1))
}

impl Facts {
    /// `Unlocked { cell, ability }` for the kit the body has now (the `Worn` that fits it
    /// comes before). `icon` finds an ability's picture by its key. `None`: no cell.
    pub(crate) fn of(
        cell: u8,
        ability: Option<u16>,
        pack: &ContentPack,
        kit: &Kit,
        icon: impl Fn(&str) -> Option<String>,
    ) -> Option<Facts> {
        let (name, kind, action) = cell_of(cell, kit.mode)?;
        let over = say(W::UnlockOver, &[("cell", w(name).into())]);
        let def = ability.and_then(|i| pack.abilities.get(i as usize));
        Some(match (def, ability) {
            (Some(def), Some(index)) => Facts {
                cell,
                over,
                name: crate::words::ability_name(&def.key, &def.ability.name),
                line: find("ability", &def.key, "line")
                    .unwrap_or_default()
                    .to_string(),
                icon: (icon(&def.key), kind),
                action: Some(pressed_by(kit, index).unwrap_or(action)),
            },
            _ => Facts {
                cell,
                over,
                name: String::new(),
                line: w(W::UnlockNothing).to_string(),
                icon: (None, kind),
                action: None,
            },
        })
    }

    /// The banner of it: what it is, its key, and under a rule what is `done` and `next`.
    pub(crate) fn banner(&self, done: String, next: String) -> Banner {
        let named = !self.name.is_empty();
        let said = if named { &self.name } else { &self.line };
        Banner {
            over: if named {
                self.over.clone()
            } else {
                String::new()
            },
            name: if named {
                self.name.clone()
            } else {
                self.over.clone()
            },
            line: self.line.clone(),
            icon: Some((self.icon.0.clone(), self.icon.1.to_string())),
            cap: self.action.map(|action| (action, String::new())),
            said: [self.over.as_str(), said.as_str(), done.as_str()]
                .into_iter()
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join(w(W::RulesJoin)),
            done,
            next,
            ..Banner::default()
        }
    }

    /// The block of a card: picture, kind of news, name, line, and the key at the right.
    /// Returns its height.
    pub(super) fn draw<C: Canvas>(&self, ui: &mut Ui<'_, C>, r: Rect, f: &Frame<'_>) -> f32 {
        let s = ui.scale;
        let side = ICON * s;
        let gap = 9.0 * s;
        let cap = self
            .action
            .map(|action| keys::cap(action, f.keys, f.platform))
            .filter(|cap| !cap.is_empty() && !ui.touch);
        let cap_w = cap.map_or(0.0, |cap| notice::cap_width(ui, cap));
        let x = r.x + side + gap;
        let room = r.w - side - gap - if cap.is_some() { cap_w + gap } else { 0.0 };
        let mut y = r.y;
        ui.text(Style::Text, Ink::Gold, x, y, &self.over);
        y += ui.line_of(Style::Text);
        if !self.name.is_empty() {
            ui.text(Style::Head, Ink::Bone, x, y, &self.name);
            y += ui.line_of(Style::Head);
        }
        y += ui.words(
            Style::Text,
            Ink::Bone,
            Rect::new(x, y, room, 0.0),
            &self.line,
        );
        let high = (y - r.y).max(side);
        ui.icon(
            Rect::new(r.x, r.y, side, side),
            self.icon.0.as_deref(),
            self.icon.1,
            IconState::Ready,
        );
        if let Some(cap) = cap {
            let cy = (r.y + (side - 16.0 * s) * 0.5).round();
            ui.keycap_told(r.x + r.w - cap_w, cy, cap);
        }
        high
    }
}
