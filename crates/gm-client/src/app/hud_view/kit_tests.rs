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

#[test]
fn use_asked_in_a_window_reaches_the_tick_and_no_key_does() {
    let rpg = crate::rpg::RpgFrame::default();
    for (gun, rpg) in [(false, None), (true, None), (false, Some(rpg))] {
        let held = || {
            let mut input = Input::default();
            for key in [
                KeyCode::KeyW,
                KeyCode::KeyF,
                KeyCode::KeyR,
                KeyCode::KeyX,
                KeyCode::Digit1,
                KeyCode::Digit9,
                KeyCode::Space,
                KeyCode::ControlLeft,
                KeyCode::ShiftLeft,
            ] {
                input.keys.insert(key);
                input.just_pressed.insert(key);
            }
            input.mouse.extend([MouseButton::Left, MouseButton::Right]);
            input
        };
        let sent = |input: &mut Input| {
            let f = input.sim_input(0.0, 0.0, 0.0, Some(2), gun, rpg);
            (f.buttons, f.use_slot, f.ability, f.forward, f.side)
        };
        let nothing = (0, 0, 0, 0.0, 0.0);
        let mut input = held();
        input.let_go();
        assert_eq!(sent(&mut input), nothing);
        for cell in 1..=gm_core::sim::BAR_CELLS as u8 {
            let mut input = held();
            input.use_asked = Some(cell);
            input.let_go();
            assert_eq!(sent(&mut input), (buttons::USE, cell, 0, 0.0, 0.0));
            assert_eq!(sent(&mut input), nothing, "asked once, used once");
        }
    }
}

#[test]
fn use_asked_in_a_fight_waits_for_the_blow_as_the_key_does() {
    let mut rpg = crate::rpg::Rpg::new();
    let mut input = Input {
        use_asked: Some(3),
        ..Input::default()
    };
    App::rpg_keys(&mut rpg, &mut input, &[]);
    assert_eq!((rpg.item, input.use_asked), (None, Some(3)));
    let body = crate::rpg::Body {
        id: 7,
        origin: glam::Vec3::ZERO,
        frame: gm_core::vocab::ArchetypeFrame::Colossus,
        crouched: false,
        enemy: true,
        unhurt: false,
    };
    rpg.keep_on(true);
    rpg.target = Some(7);
    rpg.ask(crate::rpg::Act::Primary);
    assert!(rpg.fights());
    App::rpg_keys(&mut rpg, &mut input, &[body]);
    assert_eq!((rpg.item, input.use_asked), (Some(3), None));
    App::rpg_keys(&mut rpg, &mut input, &[body]);
    assert_eq!(rpg.item, Some(3), "it still waits for the blow");
}

#[test]
fn every_use_that_begins_nothing_has_its_reason() {
    use gm_core::sim::{ItemRefusal, Mover};
    let mut ready = Mover::new(glam::Vec3::ZERO, 0.0);
    ready.mv.on_ground = true;
    ready.bar[1] = 3;
    let why = |m: &Mover, alive, full| Why::of(m, alive, full, 1, 100);
    assert_eq!(why(&ready, true, false), None);
    assert_eq!(why(&ready, true, true), Some(Why::FullHealth));
    assert_eq!(why(&ready, false, false), Some(Why::Dead));
    let mut air = ready;
    air.mv.on_ground = false;
    assert_eq!(
        why(&air, true, true),
        Some(Why::Body(ItemRefusal::InTheAir))
    );
    let mut using = ready;
    using.use_until = Some(120);
    assert_eq!(
        why(&using, true, false),
        Some(Why::Body(ItemRefusal::Using))
    );
    assert_eq!(
        Why::of(&ready, true, false, 0, 100),
        Some(Why::Body(ItemRefusal::Empty))
    );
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

/// MODES.md 11.3: a press of an item's key that used nothing says why, in a sentence with
/// what to do in it; the log and the report have the reason's word, for a second.
#[test]
fn a_kit_that_is_refused_says_what_is_in_the_way() {
    use gm_core::sim::ItemRefusal::*;
    let lists = gm_words::lint::shipped();
    let now = Instant::now();
    let ago = now - std::time::Duration::from_secs_f32(KIT_NOTE_SECS + 0.1);
    assert_eq!(kit_note_of(None), None);
    let mut said = std::collections::HashSet::new();
    for (why, stack, word, says) in [
        (Why::Dead, "kit", "dead", "Not while you are dead."),
        (
            Why::FullHealth,
            "kit",
            "at full health",
            "You are at full health.",
        ),
        (
            Why::Body(Empty),
            "kit",
            "nothing to use",
            "You have no Bandage left.",
        ),
        (
            Why::Body(Empty),
            "",
            "nothing to use",
            "Nothing is set on that key. Drag supplies onto the bar in your inventory.",
        ),
        (
            Why::Body(InTheAir),
            "kit",
            "not in the air",
            "Not in the air. Land first, then use it.",
        ),
        (
            Why::Body(Moving),
            "kit",
            "in a move",
            "Your hands are busy with a move. Use it when the move is over.",
        ),
        (
            Why::Body(Reloading),
            "kit",
            "reloading",
            "You are reloading. Use it when the gun is loaded.",
        ),
        (
            Why::Body(Using),
            "kit",
            "using one already",
            "You are using one already.",
        ),
        (
            Why::Body(Staggered),
            "kit",
            "staggered",
            "You are staggered. Use it when you stand firm again.",
        ),
    ] {
        let stack = (!stack.is_empty()).then(|| stack.to_string());
        let mut note = NotUsed {
            at: now,
            why,
            stack,
        };
        assert_eq!(note.said(), says);
        assert!(gm_words::lint::drawn(says, &lists).is_empty(), "{says}");
        assert!(said.insert(says), "{why:?} says what another says");
        assert_eq!(kit_note_of(Some(&note)), Some(word));
        note.at = ago;
        assert_eq!(kit_note_of(Some(&note)), None);
    }
}

/// LOOK.md 3.2: the cells stand 56 dots apart in a narrow frame and 60 in a wide one;
/// the item cells sit after the abilities, a wider gap between, and the bar as a whole
/// stays centred, a cell and its name plate over the margin.
#[test]
fn the_item_cells_follow_the_abilities_a_gap_apart() {
    let s = 2.0;
    let cell_h = 80.0 * s;
    let rects = hotbar_rects((1280.0, 720.0), s, 7 + 4, 4, cell_h);
    assert_eq!(rects.len(), 11);
    let step = rects[1].x - rects[0].x;
    assert_eq!(step, 56.0 * s);
    assert_eq!(rects[0].w, CELL * s);
    assert_eq!(
        rects[7].x - rects[6].x,
        step + 10.0 * s,
        "the gap before the items"
    );
    assert_eq!(rects[8].x - rects[7].x, step);
    let left = rects[0].x;
    let right = 1280.0 - (rects[10].x + rects[10].w);
    assert!((left - right).abs() <= 1.0, "{left} vs {right}");
    assert!(left >= 0.0, "eleven cells fit 640 dots");
    assert_eq!(rects[0].y, 720.0 - MARGIN * s - cell_h);
    // Without items, as before; and in a wide frame the cells stand further apart.
    let plain = hotbar_rects((1280.0, 720.0), s, 7, 0, cell_h);
    assert_eq!(plain[6].x - plain[5].x, step);
    let wide = hotbar_rects((1920.0, 1080.0), s, 7, 1, cell_h);
    assert_eq!(wide[1].x - wide[0].x, 60.0 * s);
}
