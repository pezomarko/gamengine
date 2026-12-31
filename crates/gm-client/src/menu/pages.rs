use super::*;

/// What a row of the menu does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Resume,
    Open(keys::Action),
    Travel,
    Settings,
    Keys,
    Fullscreen,
    Leave,
    Title,
    Quit,
}

/// A row of the menu: its id, its words, the action whose key cap it shows (none: no key
/// does it), and what it does. `None`: the rule between two groups.
type Entry = Option<(Id, W, Option<keys::Action>, Does)>;

/// A row of the menu is this many dots high, and a window's own parts take this much of
/// its width and height (`Ui::window`: the edge, the bar, the room under it).
const ROW: f32 = 21.0;
/// The same under fingers (WEB.md 3.5), where the menu stands in two columns.
const FINGER_ROW: f32 = 40.0;
pub(super) const WINDOW: (f32, f32) = (24.0, 52.0);

/// The menu's rows, grouped as mockup 16 groups them: back to the game; the character's
/// windows and the ways out; the settings; leaving. What is not offered is not there.
fn entries(offers: Offers) -> Vec<Entry> {
    use keys::Action as A;
    let mut out: Vec<Entry> = vec![Some((
        id!("menu.back"),
        W::UiMenuResume,
        Some(A::Menu),
        Does::Resume,
    ))];
    let mut group: Vec<Entry> = Vec::new();
    if offers.character {
        let window = |id, words, action| Some((id, words, Some(action), Does::Open(action)));
        group.push(window(
            id!("menu.character"),
            W::UiMenuCharacter,
            A::OpenCharacter,
        ));
        group.push(window(
            id!("menu.inventory"),
            W::UiMenuInventory,
            A::OpenBag,
        ));
        // The journey map, once a screen is behind its key.
        if keys::screen_key(A::OpenJourney).is_some() {
            group.push(window(
                id!("menu.journey"),
                W::UiMenuJourney,
                A::OpenJourney,
            ));
        }
    }
    if offers.people {
        let action = A::OpenPeople;
        group.push(Some((
            id!("menu.people"),
            W::UiMenuPeople,
            Some(action),
            Does::Open(action),
        )));
    }
    // (A keyboard opens the line with a key, which the corner of the frame names.)
    if offers.people && offers.platform == keys::Platform::Touch {
        let action = A::Chat;
        group.push(Some((
            id!("menu.chat"),
            W::UiMenuChat,
            None,
            Does::Open(action),
        )));
    }
    if offers.travel {
        group.push(Some((
            id!("menu.travel"),
            W::UiMenuTravel,
            None,
            Does::Travel,
        )));
    }
    #[cfg(not(target_arch = "wasm32"))]
    if offers.gm {
        let action = A::OpenGm;
        group.push(Some((
            id!("menu.game_master"),
            W::UiMenuGm,
            Some(action),
            Does::Open(action),
        )));
    }
    let mut last: Vec<Entry> = Vec::new();
    if offers.leave {
        last.push(Some((
            id!("menu.leave"),
            W::UiMenuToCharacters,
            None,
            Does::Leave,
        )));
    }
    if offers.title {
        let words = W::UiMenuToTitle;
        last.push(Some((id!("menu.title"), words, None, Does::Title)));
    }
    if offers.quit {
        last.push(Some((id!("menu.quit"), W::UiMenuQuit, None, Does::Quit)));
    }
    let mut settings: Vec<Entry> = vec![
        Some((
            id!("menu.settings"),
            W::UiMenuSettings,
            None,
            Does::Settings,
        )),
        Some((
            id!("menu.keys"),
            W::UiMenuKeys,
            Some(A::Controls),
            Does::Keys,
        )),
    ];
    if let Some(on) = offers.page_fullscreen {
        let words = if on {
            W::UiMenuLeaveFullscreen
        } else {
            W::UiMenuFullscreen
        };
        settings.push(Some((
            id!("menu.fullscreen"),
            words,
            None,
            Does::Fullscreen,
        )));
    }
    for part in [group, settings, last] {
        if !part.is_empty() {
            out.push(None);
            out.extend(part);
        }
    }
    out
}

/// The top of a line of `style` that stands in the middle of `r`'s height.
pub(super) fn mid<C: Canvas>(ui: &Ui<'_, C>, style: Style, r: Rect) -> f32 {
    (r.y + (r.h - (ui.line_of(style) - 5.0 * ui.scale)) * 0.5).round()
}

/// A row of the menu: a button as wide as the window, its words at its left and the key
/// that does the same from the game at its right (mockup 16).
fn menu_row<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    (id, words, cap): (Id, W, Option<keys::Action>),
    offers: Offers,
) -> bool {
    // (A finger has no keys, and its menu button is not on this page.)
    let cap = cap
        .filter(|_| offers.platform != keys::Platform::Touch)
        .map(|action| keys::cap(action, offers.style, offers.platform))
        .filter(|cap| !cap.is_empty());
    ui.button_row(&id, r, w(words), cap, None)
}

/// The menu's rows from the top of `area`, and the row pressed. (Drawn twice a frame:
/// once into nothing, for the window's height.)
fn menu_body<C: Canvas>(ui: &mut Ui<'_, C>, area: Rect, offers: Offers) -> Option<Does> {
    let s = ui.scale;
    let mut does = None;
    let y = if ui.touch {
        // Rows a finger wide, in two columns: the game's windows and the ways out at the
        // right, under the thumb, and the rest at the left.
        let gap = 8.0 * s;
        let [mut left, mut right] = {
            let halves = ui::Row::new(area, gap).split(2);
            [halves[0], halves[1]].map(|r| Column::new(r, 6.0 * s))
        };
        // (Six at the right are a frame's height: a game master's row goes to the left.)
        let mut room = 6;
        for (id, words, cap, what) in entries(offers).into_iter().flatten() {
            let window = matches!(what, Does::Open(_) | Does::Travel);
            let col = if window && room > 0 {
                room -= 1;
                &mut right
            } else {
                &mut left
            };
            if menu_row(ui, col.take(FINGER_ROW * s), (id, words, cap), offers) {
                does = Some(what);
            }
        }
        left.rest().y.max(right.rest().y)
    } else {
        let entries = entries(offers);
        // (A game master's menu is a row longer than a frame of 360 dots has room for.)
        let gap = if entries.iter().flatten().count() > 10 {
            3.0
        } else {
            4.0
        };
        let mut col = Column::new(area, gap * s);
        for entry in entries {
            match entry {
                Some((id, words, cap, what)) => {
                    if menu_row(ui, col.take(ROW * s), (id, words, cap), offers) {
                        does = Some(what);
                    }
                }
                None => rule(ui, col.take(5.0 * s)),
            }
        }
        col.rest().y
    };
    // There is no pause in a shared world.
    let note = Rect::new(area.x, y, area.w, ui.line_of(Style::Small));
    let words = w(W::UiMenuLive);
    let x = note.x + ((note.w - ui.measure(Style::Small, words)) * 0.5).max(0.0);
    ui.text(Style::Small, Ink::Dim, x.round(), note.y + 3.0 * s, words);
    does
}

/// A window of `id` in the middle of the frame, as large as `content` (in pixels) needs.
pub(super) fn window_for<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: &Id,
    title: W,
    content: (f32, f32),
) -> ui::Window {
    let s = ui.scale;
    let frame = Rect::centred(
        ui.size(),
        content.0 + WINDOW.0 * s,
        content.1 + WINDOW.1 * s,
    );
    let mut tab = 0;
    ui.window(id, frame, (Style::Title, w(title)), &[], &mut tab)
}

/// Words at the right of a window's bar, before its close button (the place, on the
/// menu; the style, on the controls).
pub(super) fn bar_note<C: Canvas>(ui: &mut Ui<'_, C>, inner: Rect, words: &str) {
    let s = ui.scale;
    let bar = Rect::new(inner.x, inner.y - 37.0 * s, inner.w, 28.0 * s);
    let x = bar.x + bar.w - 22.0 * s - ui.measure(Style::Small, words);
    ui.text(
        Style::Small,
        Ink::Dim,
        x.round(),
        mid(ui, Style::Small, bar),
        words,
    );
}

impl GameMenu {
    pub(super) fn main<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<(&dyn HubApi, SessionId)>,
        offers: Offers,
        place: Place<'_>,
    ) -> MenuAction {
        let inner = if ui.touch { 390.0 } else { 236.0 };
        let s = ui.fit_window(inner + 24.0, 352.0);
        // What cannot be asked of anybody is not offered.
        let offers = Offers {
            travel: offers.travel && hub.is_some(),
            ..offers
        };
        let wide = inner * s;
        let (_, tall) = ui.dry_run(|dry| {
            menu_body(dry, Rect::new(0.0, 0.0, wide, 0.0), offers);
        });
        ui.dim();
        let win = window_for(ui, &id!("menu"), W::UiMenuTitle, (wide, tall));
        if !place.here.is_empty() {
            bar_note(ui, win.inner, crate::words::place(place.here).0);
        }
        ui.focus_default(&id!("menu.back"));
        let does = menu_body(ui, win.inner, offers);
        if win.closed {
            return MenuAction::Resume;
        }
        match does {
            Some(Does::Resume) => MenuAction::Resume,
            Some(Does::Open(action)) => MenuAction::Open(action),
            Some(Does::Travel) => {
                if let Some((hub, session)) = hub {
                    self.travel.open(hub, session, None, false);
                    self.page = Page::Travel;
                }
                MenuAction::None
            }
            Some(Does::Settings) => {
                self.page = Page::Settings;
                MenuAction::None
            }
            Some(Does::Keys) => {
                self.page = Page::Keys;
                MenuAction::None
            }
            Some(Does::Fullscreen) => MenuAction::PageFullscreen,
            Some(Does::Leave) => MenuAction::Leave,
            Some(Does::Title) => MenuAction::PageTitle,
            Some(Does::Quit) => MenuAction::Quit,
            None => MenuAction::None,
        }
    }

    pub(super) fn settings<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        offers: Offers,
        settings: &mut Settings,
    ) -> MenuAction {
        let s = ui.fit_window(404.0, 352.0);
        let wide = 380.0 * s;
        let mut copy = settings.clone();
        let (_, tall) = ui.dry_run(|dry| {
            settings_body(dry, Rect::new(0.0, 0.0, wide, 0.0), offers, &mut copy);
        });
        ui.dim();
        let win = window_for(ui, &id!("settings"), W::UiSettingsTitle, (wide, tall));
        ui.focus_default(&id!("settings.volume.plus"));
        let changed = settings_body(ui, win.inner, offers, settings);
        if win.closed {
            self.page = Page::Main;
        }
        if changed {
            MenuAction::Changed
        } else {
            MenuAction::None
        }
    }
}

/// The mouse's speed as a player reads it, 1 to 10 across `SENSITIVITY_RANGE`.
fn speed_of(sensitivity: f32) -> i32 {
    let (low, high) = SENSITIVITY_RANGE;
    (((sensitivity - low) / (high - low) * 9.0).round() as i32 + 1).clamp(1, 10)
}

fn sensitivity_of(speed: i32) -> f32 {
    let (low, high) = SENSITIVITY_RANGE;
    low + (high - low) * (speed.clamp(1, 10) - 1) as f32 / 9.0
}

/// A setting that is a number: its name at the left, and at the right the number as a
/// player reads it between a minus and a plus. Returns the step asked for.
pub(super) fn number_row<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    id: &Id,
    name: W,
    value: &str,
    (lowest, highest): (bool, bool),
) -> i32 {
    let s = ui.scale;
    ui.text(
        Style::Text,
        Ink::Bone,
        r.x,
        mid(ui, Style::Text, r),
        w(name),
    );
    let at = Rect::new(r.x + r.w - 120.0 * s, r.y, 120.0 * s, r.h);
    ui.stepper(
        id,
        at,
        value,
        lowest.then(|| w(W::UiSettingsLowest)),
        highest.then(|| w(W::UiSettingsHighest)),
    )
}

/// The settings from the top of `area`; whether one changed. The sound (SOUND.md 3.2),
/// the mouse, the size of everything drawn here, the window.
fn settings_body<C: Canvas>(
    ui: &mut Ui<'_, C>,
    area: Rect,
    offers: Offers,
    settings: &mut Settings,
) -> bool {
    let s = ui.scale;
    let h = ui.button_height();
    // (Under fingers the rows are a finger tall, and the page keeps within 352 dots with the
    // camera's jolt's box by a dot less between them.)
    let gap = if ui.touch { 4.0 } else { 5.0 };
    let mut col = Column::new(area, gap * s);
    let mut changed = false;
    // The sound's volume and the music's own (MUSIC.md 10.2) share a row, and their two boxes
    // the row below it: the music adds no height to the page, which under fingers is as high
    // as it may be (2026-12-26).
    let halves = ui::Row::new(col.take(h), 8.0 * s).split(2);
    let volume = settings.volume.min(100) as i32;
    let said = say(W::UiSettingsVolumeValue, &[("n", volume.into())]);
    let step = number_row(
        ui,
        halves[0],
        &id!("settings.volume"),
        W::UiSettingsVolume,
        &said,
        (volume == 0, volume == 100),
    );
    if step != 0 {
        // To the next ten: a volume somebody wrote by hand lands on the steps.
        let next = if step > 0 {
            (volume / 10 + 1) * 10
        } else {
            (volume + 9) / 10 * 10 - 10
        };
        settings.volume = next.clamp(0, 100) as u8;
        changed = true;
    }
    let music = settings.music.min(100) as i32;
    let said = say(W::UiSettingsVolumeValue, &[("n", music.into())]);
    let step = number_row(
        ui,
        halves[1],
        &id!("settings.music"),
        W::UiSettingsMusic,
        &said,
        (music == 0, music == 100),
    );
    if step != 0 {
        let next = if step > 0 {
            (music / 10 + 1) * 10
        } else {
            (music + 9) / 10 * 10 - 10
        };
        settings.music = next.clamp(0, 100) as u8;
        changed = true;
    }
    let boxes = ui::Row::new(col.take(h), 8.0 * s).split(2);
    changed |= ui.checkbox(
        id!("settings.no_sound"),
        boxes[0],
        w(W::UiSettingsMute),
        &mut settings.mute,
    );
    changed |= ui.checkbox(
        id!("settings.no_music"),
        boxes[1],
        w(W::UiSettingsNoMusic),
        &mut settings.no_music,
    );
    rule(ui, col.take(5.0 * s));
    let speed = speed_of(settings.sensitivity);
    let said = say(W::UiSettingsSensitivityValue, &[("n", speed.into())]);
    let step = number_row(
        ui,
        col.take(h),
        &id!("settings.mouse"),
        if ui.touch {
            W::UiSettingsLookSpeed
        } else {
            W::UiSettingsSensitivity
        },
        &said,
        (speed == 1, speed == 10),
    );
    if step != 0 {
        settings.sensitivity = sensitivity_of(speed + step);
        changed = true;
    }
    // The Classic style has a box of its own; the page is as high as it may be (under a
    // mouse since the keyboard alone has a box too, MODES.md 13.1), so two that stand under
    // each other elsewhere share a row for it.
    let classic = offers.style == keys::Style::Rpg;
    let half = |r: Rect, k: f32| {
        Rect::new(
            r.x + (r.w + 8.0 * s) * 0.5 * k,
            r.y,
            (r.w - 8.0 * s) * 0.5,
            r.h,
        )
    };
    let row = col.take(h);
    let (invert, jolt) = if classic {
        (half(row, 0.0), half(row, 1.0))
    } else {
        (row, col.take(h))
    };
    changed |= ui.checkbox(
        id!("settings.invert_mouse"),
        invert,
        w(if ui.touch {
            W::UiSettingsInvertLook
        } else {
            W::UiSettingsInvert
        }),
        &mut settings.invert,
    );
    // The camera's jolt for heavy blows (FEEL.md 3.6): on unless turned off here.
    changed |= ui.checkbox(
        id!("settings.jolt"),
        jolt,
        w(W::UiSettingsJolt),
        &mut settings.jolt,
    );
    // The Classic style's own (MODES.md 5.7), for who plays it: off unless turned on here.
    if classic {
        changed |= ui.checkbox(
            id!("settings.keep_striking"),
            col.take(h),
            w(W::UiSettingsKeepStriking),
            &mut settings.keep_striking,
        );
    }
    // The keyboard alone (MODES.md 13.1), for who has no mouse: off unless turned on here.
    // A finger has no keyboard to be alone.
    // The count of what the own hand dealt and healed (CLIENT.md 4.7) stands beside it: the
    // HUD has its plate where a mouse plays, and the page no row to spare.
    if !ui.touch {
        let halves = ui::Row::new(col.take(h), 8.0 * s).split(2);
        changed |= ui.checkbox(
            id!("settings.keyboard_only"),
            halves[0],
            w(W::UiSettingsKeyboardOnly),
            &mut settings.keyboard_only,
        );
        changed |= ui.checkbox(
            id!("settings.meter"),
            halves[1],
            w(W::UiSettingsMeter),
            &mut settings.meter,
        );
    }
    rule(ui, col.take(5.0 * s));
    // The size of everything drawn here: what the window gives, or one of three (a file
    // that says 4 is the largest of them).
    let label = col.take(ui.line_of(Style::Text));
    ui.text(
        Style::Text,
        Ink::Bone,
        label.x,
        label.y,
        w(W::UiSettingsTextSize),
    );
    let mut size = settings.ui_scale.min(3) as usize;
    let sizes = [
        ("window", w(W::UiSettingsTextAuto)),
        ("small", w(W::UiSettingsSizeSmall)),
        ("medium", w(W::UiSettingsSizeMedium)),
        ("large", w(W::UiSettingsSizeLarge)),
    ];
    if ui.segmented(&id!("settings.size"), col.take(h), &sizes, &mut size) {
        settings.ui_scale = size as u8;
        changed = true;
    }
    // How fine the world's surfaces are drawn (CONTENT.md 15.2): the device's, or the
    // player's word, from the next place entered.
    col.take(3.0 * s);
    let label = col.take(ui.line_of(Style::Text));
    ui.text(
        Style::Text,
        Ink::Bone,
        label.x,
        label.y,
        w(W::UiSettingsWorldDetail),
    );
    let mut detail = settings.world_detail.min(2) as usize;
    let details = [
        ("device", w(W::UiSettingsDetailAuto)),
        ("low", w(W::UiSettingsDetailLow)),
        ("high", w(W::UiSettingsDetailHigh)),
    ];
    if ui.segmented(&id!("settings.detail"), col.take(h), &details, &mut detail) {
        settings.world_detail = detail as u8;
        changed = true;
    }
    // The window's box and the homing upgrade's switch (MODES.md 17) share the last row: the
    // page has none to spare. A finger has no lock and no sight to let a bolt go by: no
    // switch there.
    // So does "no friendly fire" (MATRIX.md 26): three in the row where a window has its
    // box, two in a browser.
    let homing = !ui.touch;
    if offers.fullscreen || homing {
        rule(ui, col.take(5.0 * s));
        let row = col.take(h);
        let parts = if offers.fullscreen && homing { 3 } else { 2 };
        let cells = ui::Row::new(row, 8.0 * s).split(parts);
        let (window, switch, spare) = match (offers.fullscreen, homing) {
            (true, true) => (cells[0], cells[1], cells[2]),
            (false, true) => (row, cells[0], cells[1]),
            _ => (row, row, row),
        };
        if offers.fullscreen {
            changed |= ui.checkbox(
                id!("settings.fullscreen"),
                window,
                w(W::UiSettingsFullscreen),
                &mut settings.fullscreen,
            );
        }
        if homing {
            changed |= ui.checkbox(
                id!("settings.homing"),
                switch,
                w(W::UiSettingsHoming),
                &mut settings.homing,
            );
            changed |= ui.checkbox(
                id!("settings.spare"),
                spare,
                w(W::UiSettingsSpare),
                &mut settings.spare,
            );
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::tests::{Recorder, SIZES, tidy};
    use crate::ui::{UiInput, UiState};

    /// FEEL.md 3.6, CLIENT.md 4.6: the settings page shows the camera's jolt as a box at every
    /// size it is drawn at, under a mouse and under fingers, whole and in its words, ticked
    /// while it is on; a click turns it off and says the settings changed.
    #[test]
    fn the_settings_show_the_camera_s_jolt_at_every_size() {
        for size in SIZES {
            for touch in [false, true] {
                let mut st = UiState::default();
                let mut settings = Settings::default();
                for on in [true, false] {
                    settings.jolt = on;
                    let mut canvas = Recorder::with_bundle(size.0, size.1);
                    let input = UiInput::default();
                    let mut ui = Ui::begin(&mut canvas, &mut st, &input, "settings", 404.0);
                    ui.touch = touch;
                    let mut menu = GameMenu::default();
                    let offers = Offers {
                        character: true,
                        people: true,
                        gm: false,
                        travel: true,
                        leave: true,
                        title: false,
                        fullscreen: true,
                        page_fullscreen: None,
                        quit: true,
                        style: keys::Style::Action,
                        platform: keys::Platform::Native,
                        dash: false,
                        restyle: None,
                        pad: None,
                    };
                    menu.settings(&mut ui, offers, &mut settings);
                    ui.end();
                    tidy(&canvas, &st, 404.0);
                    let row = st
                        .find_id("settings.jolt")
                        .unwrap_or_else(|| panic!("no box at {size:?}, touch {touch}"));
                    assert!(row.text.contains(w(W::UiSettingsJolt)), "at {size:?}");
                    assert_eq!(row.picked, on, "ticked while on, at {size:?}");
                    assert!(st.clipped.is_empty(), "{:?} at {size:?}", st.clipped);
                }
            }
        }
    }
}
