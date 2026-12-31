//! The controls (CLIENT.md 4.5): what the keys do for the style played, on what the
//! hands are on. The rows, their keys and their order are the action map's (`keys::PAGE`,
//! MODES.md 13); the words are the table's (`ui.controls`).

use super::pages::{WINDOW, bar_note, number_row, window_for};
use super::*;

/// A line of the page: its group, the caps of its keys (none under fingers), what they do.
pub(super) struct Line {
    pub group: keys::Group,
    pub caps: Vec<&'static str>,
    pub words: &'static str,
}

/// What a finger does for a row of the page, a sentence each: a phone has no key to show a
/// cap of, and `bar`, `second` and `menu` are names of nothing a player has seen named.
fn finger(action: keys::Action, style: keys::Style, dash: bool) -> Option<W> {
    use keys::Action as A;
    let classic = style == keys::Style::Rpg;
    Some(match action {
        A::Forward | A::Left | A::Back | A::Right => W::UiFingersMove,
        A::Pick => W::UiFingersTarget,
        A::Look if classic => W::UiFingersTurnCamera,
        A::Look => W::UiFingersLook,
        A::Zoom => W::UiFingersZoom,
        A::Jump if dash => W::UiFingersDash,
        A::Jump => W::UiFingersJump,
        A::Sit => W::UiFingersSit,
        A::Attack if classic => W::UiFingersAttackBar,
        A::Attack if style == keys::Style::Fps => W::UiFingersShoot,
        A::Attack => W::UiFingersAttack,
        A::Second if classic => W::UiFingersSecondHold,
        A::Second => W::UiFingersSecond,
        A::Scope => W::UiFingersScope,
        A::Guard => W::UiFingersGuard,
        A::Skill(_) => W::UiFingersSkills,
        A::Item(_) => W::UiFingersItems,
        A::Weapon(_) => W::UiFingersWeapons,
        A::Use => W::UiFingersUse,
        A::OpenJourney => W::UiFingersJourney,
        A::Menu => W::UiFingersMenu,
        _ => return None,
    })
}

/// What a row of the action map's page does, in the table's words. `None`: a row the
/// table has no words for is not shown.
fn does(action: keys::Action, style: keys::Style, dash: bool) -> Option<W> {
    use keys::Action as A;
    Some(match action {
        A::Forward | A::Left | A::Back | A::Right => W::UiControlsMove,
        A::Pick => W::UiControlsTarget,
        A::Look if style == keys::Style::Rpg => W::UiControlsTurnCamera,
        A::Look => W::UiControlsLook,
        A::Zoom => W::UiControlsZoom,
        A::Jump if dash => W::UiControlsDash,
        A::Jump => W::UiControlsJump,
        A::Crouch => W::UiControlsCrouch,
        A::Walk => W::UiControlsWalkSlow,
        A::Sit => W::UiControlsSit,
        A::Attack => W::UiControlsAttack,
        A::Second => W::UiControlsSecond,
        A::Scope => W::UiControlsScope,
        A::Guard => W::UiControlsGuard,
        A::QuickSkill => W::UiControlsQuickSkill,
        A::Skill(_) => W::UiControlsSkills,
        A::Item(_) => W::UiControlsItems,
        A::Weapon(_) => W::UiControlsWeaponInHand,
        A::Reload => W::UiControlsReload,
        A::NextTarget => W::UiControlsNextTarget,
        A::Lock => W::UiControlsLock,
        A::Use => W::UiControlsUse,
        A::OpenCharacter => W::UiControlsMe,
        A::OpenGear => W::UiControlsGear,
        A::OpenSkills => W::UiControlsSkillsWindow,
        A::OpenBag => W::UiControlsInventory,
        A::OpenJourney => W::UiControlsJourney,
        A::OpenPeople => W::UiControlsPeople,
        #[cfg(not(target_arch = "wasm32"))]
        A::OpenGm => W::UiMenuGm,
        A::Menu => W::UiControlsMenu,
        A::Controls => W::UiMenuKeys,
        A::Chat => W::UiControlsChat,
        A::Report => W::UiControlsReport,
        A::StallOpen | A::StallClose => W::UiControlsStallOpen,
        // (The dodge is said on the jump's line: they are one key.)
        A::Dodge | A::Travel | A::Preset(_) | A::Viewport => return None,
    })
}

fn group_words(group: keys::Group) -> W {
    match group {
        keys::Group::Move => W::UiControlsGroupMove,
        keys::Group::Fight => W::UiControlsGroupFight,
        keys::Group::Windows => W::UiControlsGroupWindows,
        keys::Group::People => W::UiControlsGroupPeople,
    }
}

/// The page's lines for a style on a platform: the action map's own (`keys::page`:
/// nothing that cannot be pressed there, no window that is not built, the game master's
/// key for a game master), each with its keys one by one, to be drawn as caps (a row of
/// one action shows every key of it, a row of several the first key of each: a test holds
/// them to the map's own string), and with the table's words for what they do. `dash`: the
/// body played has a dash, which the action style plays on the jump's key.
pub(super) fn lines(style: keys::Style, platform: Platform, gm: bool, dash: bool) -> Vec<Line> {
    let fingers = platform == Platform::Touch;
    let dash = dash && style == keys::Style::Action;
    let mut out = Vec::new();
    for line in keys::page(style, platform, gm) {
        // The row of the map the line was made from: the one that says the same.
        let Some(row) = keys::PAGE.iter().find(|row| {
            row.styles & keys::style_bit(style) != 0
                && row.group == line.group
                && row.does == line.does
        }) else {
            continue;
        };
        let take = if row.actions.len() > 1 { 1 } else { usize::MAX };
        let mut caps: Vec<&'static str> = Vec::new();
        for action in row.actions.iter().filter(|_| !fingers) {
            for cap in keys::caps(*action, style, platform).take(take) {
                if !caps.contains(&cap) {
                    caps.push(cap);
                }
            }
        }
        // A pad's hand of several in one cap (`keys::joined`).
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(one) = keys::joined(&caps).filter(|_| platform == Platform::Pad) {
            caps = vec![one];
        }
        let words = match fingers {
            true => finger(row.actions[0], style, dash),
            false => does(row.actions[0], style, dash),
        };
        if let Some(words) = words {
            out.push(Line {
                group: row.group,
                caps,
                words: w(words),
            });
        }
    }
    out
}

/// A row as it is drawn: a group's heading (the group, and no caps), or the caps of a
/// line and what they do.
pub(super) type Drawn<'l> = (Option<keys::Group>, &'l [&'static str], &'static str);

/// The lines in columns: a group's heading, then its lines. Two columns where the frame
/// has the room (the hands, then the windows and the people), else one.
pub(super) fn columns(lines: &[Line], two: bool) -> Vec<Vec<Drawn<'_>>> {
    let mut cols: Vec<Vec<Drawn<'_>>> = vec![Vec::new()];
    let mut group = None;
    for l in lines {
        if group != Some(l.group) {
            group = Some(l.group);
            if two && l.group == keys::Group::Windows {
                cols.push(Vec::new());
            }
            let heading: Drawn<'_> = (Some(l.group), &[], w(group_words(l.group)));
            cols.last_mut().expect("a column").push(heading);
        }
        cols.last_mut()
            .expect("a column")
            .push((None, &l.caps, l.words));
    }
    cols
}

/// A row is this many dots high, a column this wide where the frame has the room, and this
/// far from the next.
const LINE: f32 = 17.0;
const COLUMN: (f32, f32) = (290.0, 12.0);
/// The lock's box stands this far under the last row.
const LOCK_GAP: f32 = 4.0;

/// Where a column's words begin and how wide it is, in pixels: never narrower than its own
/// caps and words, whatever they are. What the frame has no room for is taken from the
/// breadth a column does not need.
pub(super) fn widths<C: Canvas>(ui: &Ui<'_, C>, cols: &[Vec<Drawn<'_>>]) -> Vec<(f32, f32)> {
    let s = ui.scale;
    let needs = cols.iter().map(|rows| {
        let caps = |row: &Drawn<'_>| {
            let wide = row.1.iter().map(|cap| ui.cap_width(cap) + 3.0 * s);
            wide.sum::<f32>()
        };
        let reach = rows.iter().map(caps).fold(0.0, f32::max);
        // (Under fingers no line has a cap: the sentences stand at the left.)
        let gap = if reach > 0.0 { reach + 5.0 * s } else { 0.0 };
        let lines = rows.iter().filter(|row| row.0.is_none());
        let words = lines.map(|row| ui.measure(Style::Text, row.2));
        (gap, gap + words.fold(0.0, f32::max))
    });
    let mut cols: Vec<(f32, f32)> = needs.collect();
    let whole = |need: f32| need.max(COLUMN.0 * s);
    let between = cols.len().saturating_sub(1) as f32 * COLUMN.1;
    let room = ui.size().0 - (WINDOW.0 + between) * s;
    let mut over = cols.iter().map(|(_, need)| whole(*need)).sum::<f32>() - room;
    for (_, wide) in &mut cols {
        let gives = (whole(*wide) - *wide).min(over.max(0.0));
        over -= gives;
        *wide = whole(*wide) - gives;
    }
    cols
}

/// The columns from the top left of `area`: the caps of every row first, then the words
/// of all of them one column's breadth of caps to the right (`widths`). A group's heading is
/// on the record under `keys.group.<group>`, for a script that asks whether a group is there.
fn body<C: Canvas>(ui: &mut Ui<'_, C>, area: Rect, cols: &[Vec<Drawn<'_>>], widths: &[(f32, f32)]) {
    let s = ui.scale;
    let mut x = area.x;
    for (rows, (gap, wide)) in cols.iter().zip(widths) {
        for (n, (_, caps, _)) in rows.iter().enumerate() {
            let mut at = x;
            for cap in caps.iter() {
                at += ui.keycap_told(at, area.y + n as f32 * LINE * s, cap) + 3.0 * s;
            }
        }
        for (n, (group, _, words)) in rows.iter().enumerate() {
            let row = Rect::new(x, area.y + n as f32 * LINE * s, *wide, 16.0 * s);
            let y = super::pages::mid(ui, Style::Text, row);
            match group {
                Some(group) => {
                    let wide = ui.text(Style::Text, Ink::Gold, x, y, words);
                    ui.saw(ui::Seen {
                        kind: ui::SeenKind::Label,
                        id: Some(Id::of("keys.group", group.name())),
                        text: words.to_string(),
                        rect: Rect::new(x, y, wide, ui.ascent()),
                        style: Style::Text,
                        ground: ui::Ground::Wood,
                        off: false,
                        picked: false,
                    });
                }
                None => {
                    ui.text(Style::Text, Ink::Bone, x + gap, y, words);
                }
            }
        }
        x += wide + COLUMN.1 * s;
    }
}

/// A pad's two settings (MODES.md 18) in `r`, one over the other (`stacked`) or side by
/// side: the look's speed, 1 to 10, and its up and down the other way. Whether one changed.
fn pad_settings<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    settings: &mut Settings,
    stacked: bool,
) -> bool {
    let h = ui.button_height();
    let halves = match stacked {
        true => vec![
            Rect::new(r.x, r.y, r.w, h),
            Rect::new(r.x, r.y + r.h - h, r.w, h),
        ],
        false => ui::Row::new(r, 8.0 * ui.scale).split(2),
    };
    let look = i32::from(settings.pad_look.clamp(1, 10));
    let said = say(W::UiSettingsSensitivityValue, &[("n", look.into())]);
    let step = number_row(
        ui,
        halves[0],
        &id!("keys.pad_look"),
        W::UiControlsPadLook,
        &said,
        (look == 1, look == 10),
    );
    if step != 0 {
        settings.pad_look = (look + step).clamp(1, 10) as u8;
    }
    let invert = ui.checkbox(
        id!("keys.pad_invert"),
        halves[1],
        w(W::UiControlsPadInvert),
        &mut settings.pad_invert,
    );
    step != 0 || invert
}

impl GameMenu {
    /// The controls of the style played (the bar says which: it follows a change of
    /// style made while the page is up), on what the hands are on.
    pub(super) fn keys<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        offers: Offers,
        settings: &mut Settings,
    ) -> MenuAction {
        let s = ui.fit_window(620.0, 352.0);
        // A pad's controls where it was the hands' last (MODES.md 18).
        #[cfg(not(target_arch = "wasm32"))]
        let platform = match offers.pad {
            Some(true) => Platform::Pad,
            _ => offers.platform,
        };
        #[cfg(target_arch = "wasm32")]
        let platform = offers.platform;
        let lines = lines(offers.style, platform, offers.gm, offers.dash);
        let two = ui.size().0 >= (2.0 * COLUMN.0 + COLUMN.1 + 28.0) * s;
        let cols = columns(&lines, two);
        let rows = cols.iter().map(Vec::len).max().unwrap_or(0) as f32;
        let widths = widths(ui, &cols);
        let wide = widths.iter().map(|(_, wide)| wide).sum::<f32>();
        let (first, last) = (widths[0].1, widths[widths.len() - 1].1);
        // The lock's box (MODES.md 16) under the rows: the third person's two styles have
        // the lock, where there is a Tab. And the control style's own switch, where it can
        // be asked for: beside the box where the page has two columns, under it in one.
        let locks = offers.style != keys::Style::Fps && offers.platform != Platform::Touch;
        let h = ui.button_height();
        let restyle = offers.restyle;
        let foot = match (locks, restyle.is_some(), two) {
            (false, false, _) => 0.0,
            (true, true, false) => 2.0,
            _ => 1.0,
        };
        // A pad's look, on the pad's own page (it was the hands' last): under the windows'
        // and the people's lines where that column has the room (it has, the pad's windows
        // being the menu's rows), else a row of its own under the rest.
        let pad_page = offers.pad == Some(true);
        let side = cols.get(1).map(|c| c.len() as f32);
        let beside = side.filter(|n| (n * LINE + 2.0 * LOCK_GAP) * s + 2.0 * h <= rows * LINE * s);
        let pad_row = pad_page && beside.is_none();
        let under = (foot + f32::from(u8::from(pad_row))) * (LOCK_GAP * s + h);
        let content = (
            wide + (cols.len() - 1) as f32 * COLUMN.1 * s,
            rows * LINE * s + under,
        );
        ui.dim();
        let win = window_for(ui, &id!("keys"), W::UiControlsTitle, content);
        let style = say(
            W::UiControlsStyle,
            &[("style", style_name(offers.style).into())],
        );
        bar_note(ui, win.inner, &style);
        ui.focus_default(&id!("keys.close"));
        body(ui, win.inner, &cols, &widths);
        let mut changed = false;
        if locks {
            let at = Rect::new(
                win.inner.x,
                win.inner.y + rows * LINE * s + LOCK_GAP * s,
                first,
                h,
            );
            // The key that locks, on the hands of this page: the action style's lock, the
            // Classic style's next enemy (Tab on a keyboard, R3 on a pad).
            let lock = [keys::Action::Lock, keys::Action::NextTarget]
                .into_iter()
                .map(|a| keys::cap(a, offers.style, platform))
                .find(|cap| !cap.is_empty())
                .unwrap_or_default();
            let spelled = keys::spelled(lock);
            let words = say(
                W::UiControlsLockBox,
                &[("binding", spelled.as_str().into())],
            );
            changed = ui.checkbox(id!("keys.lock"), at, &words, &mut settings.target_lock);
        }
        // The control style (the owner, 2026-12-26: "In menu,controls should be able to
        // switch control style. When out of combat"): the three, the one played picked;
        // or why it cannot be changed now.
        let mut asked = None;
        if let Some(why_not) = restyle {
            let (across, down, wide) = match (locks, two) {
                (true, true) => (first + COLUMN.1 * s, 0.0, last),
                (true, false) => (0.0, LOCK_GAP * s + h, first),
                (false, _) => (0.0, 0.0, first),
            };
            let at = Rect::new(
                win.inner.x + across,
                win.inner.y + rows * LINE * s + LOCK_GAP * s + down,
                wide,
                h,
            );
            match why_not {
                Some(why) => {
                    let y = super::pages::mid(ui, Style::Text, at);
                    let wide = ui.text(Style::Text, Ink::Dim, at.x, y, why);
                    ui.saw(ui::Seen {
                        kind: ui::SeenKind::Label,
                        id: Some(id!("keys.style.why")),
                        text: why.to_string(),
                        rect: Rect::new(at.x, y, wide, ui.ascent()),
                        style: Style::Text,
                        ground: ui::Ground::Wood,
                        off: false,
                        picked: false,
                    });
                }
                None => {
                    let styles = keys::Style::ALL;
                    let options = styles.map(|style| (style.name(), style_name(style)));
                    let played = styles.iter().position(|s| *s == offers.style);
                    let mut now = played.unwrap_or(0);
                    if ui.segmented(&id!("keys.style"), at, &options, &mut now) {
                        asked = styles.get(now).copied();
                    }
                }
            }
        }
        match (pad_page, beside) {
            (true, Some(n)) => {
                let x = win.inner.x + first + COLUMN.1 * s;
                let y = win.inner.y + n * LINE * s + LOCK_GAP * s;
                let at = Rect::new(x, y, last, 2.0 * h + LOCK_GAP * s);
                changed |= pad_settings(ui, at, settings, true);
            }
            (true, None) => {
                let y = win.inner.y + rows * LINE * s + LOCK_GAP * s + foot * (LOCK_GAP * s + h);
                let at = Rect::new(win.inner.x, y, content.0, h);
                changed |= pad_settings(ui, at, settings, false);
            }
            _ => {}
        }
        match win.closed {
            true if self.alone => return MenuAction::Resume,
            true => self.page = Page::Main,
            false => {}
        }
        match (asked, changed) {
            (Some(style), _) => MenuAction::Style(style),
            (None, true) => MenuAction::Changed,
            (None, false) => MenuAction::None,
        }
    }
}
