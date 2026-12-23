use super::*;
use gm_core::sim::buttons;

/// MODES.md 11.3, LOOK.md 3.2: `F` uses a kit in every mode (the first item cell's
/// key), and `8`, `9`, `0` the other cells. The press is sampled per tick from the
/// keys pressed since the last one; the RPG mode builds its frame another way and
/// must still read them.
#[test]
fn f_is_the_kit_in_every_mode() {
    let modes: [(&str, bool, Option<crate::rpg::RpgFrame>); 3] = [
        ("action", false, None),
        ("fps", true, None),
        ("rpg", false, Some(crate::rpg::RpgFrame::default())),
    ];
    for (mode, gun, rpg) in modes {
        for (i, key) in BAR_KEY_CODES.iter().enumerate() {
            let mut input = Input::default();
            input.keys.insert(*key);
            input.just_pressed.insert(*key);
            let first = input.sim_input(0.0, 0.0, 0.0, None, gun, rpg);
            assert!(
                first.buttons & buttons::USE != 0,
                "{mode}: {} just pressed is USE",
                BAR_KEYS[i]
            );
            assert_eq!(
                first.use_slot,
                i as u8 + 1,
                "{mode}: the cell of {}",
                BAR_KEYS[i]
            );
            // Held on, it is pressed once: the next tick carries it no more.
            let second = input.sim_input(0.0, 0.0, 0.0, None, gun, rpg);
            assert!(
                second.buttons & buttons::USE == 0 && second.use_slot == 0,
                "{mode}: {} held is not pressed again",
                BAR_KEYS[i]
            );
        }
    }
}

/// MODES.md 12: Ctrl crouches in every mode; `X` keeps its part in each (the FPS
/// mode's crouch beside Ctrl, the action mode's guard, nothing in the RPG mode); with
/// Ctrl held, Space is a jump in the action mode even while the dash is ready.
#[test]
fn ctrl_crouches_in_every_mode_and_x_keeps_its_part() {
    let modes: [(&str, bool, Option<crate::rpg::RpgFrame>, u16); 3] = [
        ("action", false, None, buttons::GUARD),
        ("fps", true, None, buttons::CROUCH),
        ("rpg", false, Some(crate::rpg::RpgFrame::default()), 0),
    ];
    for (mode, gun, rpg, x) in modes {
        let mut input = Input::default();
        input.keys.insert(KeyCode::ControlLeft);
        let held = input.sim_input(0.0, 0.0, 0.0, None, gun, rpg);
        assert!(held.buttons & buttons::CROUCH != 0, "{mode}: Ctrl crouches");
        assert!(
            held.buttons & buttons::GUARD == 0,
            "{mode}: Ctrl guards no more"
        );
        let mut input = Input::default();
        input.keys.insert(KeyCode::KeyX);
        let held = input.sim_input(0.0, 0.0, 0.0, None, gun, rpg);
        assert_eq!(
            held.buttons & (buttons::CROUCH | buttons::GUARD),
            x,
            "{mode}: what X holds"
        );
    }
    // The action mode's Space: the dash while it is ready, a jump with Ctrl held.
    let space = |ctrl: bool| {
        let mut input = Input::default();
        input.keys.insert(KeyCode::Space);
        input.just_pressed.insert(KeyCode::Space);
        if ctrl {
            input.keys.insert(KeyCode::ControlLeft);
        }
        input.sim_input(0.0, 0.0, 0.0, Some(2), false, None)
    };
    let dodge = space(false);
    assert_eq!(dodge.ability, 2);
    assert!(dodge.buttons & buttons::JUMP == 0);
    let jump = space(true);
    assert_eq!(jump.ability, 0);
    assert!(jump.buttons & buttons::JUMP != 0 && jump.buttons & buttons::CROUCH != 0);
}

/// WEB.md 3.4: in a browser Shift crouches in every mode and Ctrl does what Shift does
/// natively: the action mode's first ability, the RPG mode's guard, the gun's walk at
/// half speed; and Shift then Space is the action mode's crouch-jump.
#[test]
fn in_a_browser_shift_crouches_and_ctrl_does_shifts_part() {
    let browser = |keys: &[KeyCode]| {
        let mut input = Input {
            shift_crouches: true,
            ..Input::default()
        };
        input.keys.extend(keys.iter().copied());
        input
    };
    let rpg = Some(crate::rpg::RpgFrame::default());
    for (mode, gun, rpg) in [
        ("action", false, None),
        ("fps", true, None),
        ("rpg", false, rpg),
    ] {
        let shift = browser(&[KeyCode::ShiftLeft]).sim_input(0.0, 0.0, 0.0, None, gun, rpg);
        assert!(
            shift.buttons & buttons::CROUCH != 0,
            "{mode}: Shift crouches"
        );
        let ctrl = browser(&[KeyCode::ControlLeft]).sim_input(0.0, 0.0, 0.0, None, gun, rpg);
        assert!(ctrl.buttons & buttons::CROUCH == 0, "{mode}: Ctrl does not");
    }
    let ctrl = |gun, rpg| {
        browser(&[KeyCode::ControlLeft, KeyCode::KeyW]).sim_input(0.0, 0.0, 0.0, None, gun, rpg)
    };
    assert!(
        ctrl(false, None).buttons & buttons::ABILITY1 != 0,
        "the action mode's first ability"
    );
    assert!(
        ctrl(false, rpg).buttons & buttons::GUARD != 0,
        "the RPG mode's guard"
    );
    assert_eq!(ctrl(true, None).forward, 0.5, "the gun's walk");
    assert_eq!(
        browser(&[KeyCode::KeyW])
            .sim_input(0.0, 0.0, 0.0, None, true, None)
            .forward,
        1.0
    );
    let mut jump = browser(&[KeyCode::ShiftLeft, KeyCode::Space]);
    jump.just_pressed.insert(KeyCode::Space);
    let jump = jump.sim_input(0.0, 0.0, 0.0, Some(2), false, None);
    assert_eq!(jump.ability, 0, "no dash");
    assert!(jump.buttons & buttons::JUMP != 0 && jump.buttons & buttons::CROUCH != 0);
}

/// MODES.md 12: the action mode's keys walk along the camera, though the frame's yaw
/// is the aim re-aimed through the crosshair (toward a near wall's point 24 u to the
/// right of the body): a walk straight at a crawl hole goes into it.
#[test]
fn the_keys_walk_along_the_camera_whatever_the_aim() {
    for (keys, want) in [
        (vec![KeyCode::KeyW], glam::Vec3::Y),
        (vec![KeyCode::KeyD], glam::Vec3::X),
        (vec![KeyCode::KeyS], -glam::Vec3::Y),
    ] {
        let mut input = Input::default();
        for k in keys {
            input.keys.insert(k);
        }
        let f = input.sim_input(70.0, 90.0, 0.0, None, false, None);
        assert_eq!(f.yaw, 70.0, "the aim stays the aim");
        let (fwd, right) = gm_core::movement::yaw_vectors(f.yaw);
        let dir = fwd * f.forward + right * f.side;
        assert!((dir - want).length() < 1e-4, "{dir:?} for {want:?}");
    }
}

/// MODES.md 11.3: the item cells say for a second why a press used nothing.
#[test]
fn the_hud_says_why_a_kit_was_refused_for_a_second() {
    let now = Instant::now();
    let ago = now - std::time::Duration::from_secs_f32(KIT_NOTE_SECS + 0.1);
    assert_eq!(kit_note_of(None), None);
    for why in [
        KIT_FULL,
        gm_core::sim::ItemRefusal::InTheAir.word(),
        gm_core::sim::ItemRefusal::HandsBusy.word(),
        gm_core::sim::ItemRefusal::Empty.word(),
    ] {
        assert_eq!(kit_note_of(Some((now, why))), Some(why));
        assert_eq!(kit_note_of(Some((ago, why))), None);
    }
    assert_eq!(KIT_FULL, "at full health");
}

/// LOOK.md 3.2: the item cells sit after the abilities, a wider gap between, and the
/// bar as a whole stays centred.
#[test]
fn the_item_cells_follow_the_abilities_a_gap_apart() {
    let s = 2.0;
    let rects = hotbar_rects((1280.0, 720.0), s, 7 + 4, 4);
    assert_eq!(rects.len(), 11);
    let step = rects[1].x - rects[0].x;
    assert_eq!(step, 43.0 * s);
    assert_eq!(
        rects[7].x - rects[6].x,
        step + 14.0 * s,
        "the gap before the items"
    );
    assert_eq!(rects[8].x - rects[7].x, step);
    let left = rects[0].x;
    let right = 1280.0 - (rects[10].x + rects[10].w);
    assert!((left - right).abs() <= 1.0, "{left} vs {right}");
    // Without items, as before.
    let plain = hotbar_rects((1280.0, 720.0), s, 7, 0);
    assert_eq!(plain[6].x - plain[5].x, step);
}

/// A name that does not fit its cell is broken at a space, never cut while it has one.
#[test]
fn a_cell_s_name_wraps_at_the_space_that_halves_it() {
    use super::bar::name_lines;
    let narrow = |text: &str| text.len() <= 8;
    assert_eq!(name_lines("Parry", narrow), ["Parry"]);
    assert_eq!(name_lines("Ember Flick", narrow), ["Ember", "Flick"]);
    assert_eq!(
        name_lines("Seal of Silence", narrow),
        ["Seal of", "Silence"]
    );
    assert_eq!(
        name_lines("Mighty Strike", |t| t.len() <= 20),
        ["Mighty Strike"]
    );
    assert_eq!(name_lines("Thunderclap", narrow), ["Thunderclap"]);
}
