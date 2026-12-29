//! The takes (`take.rs`, `film.rs`, `filmed.rs`): one made here, of three frames of one colour
//! each, opened, looked at, compared, saved; and every wrong one with its words.

use std::path::{Path, PathBuf};

use gm_content::grips::KeyRow;
use winit::keyboard::KeyCode;

use super::chooser::{Asks, Chooser};
use super::desk::{Desk, Param, What};
use super::panel;
use super::take::{Take, read};
use super::tests::{Hands, copy, desk_on};
use crate::ui::tests::Recorder;
use crate::ui::{UiInput, UiState};

/// Red, green and blue, 9 by 16 pixels, as JPEG files.
const FRAMES: [&str; 3] = [
    "ffd8ffe000104a46494600010100000100010000ffdb004300140e0f120f0d14121012171514181e32211e1c\
     1c1e3d2c2e243249404c4b47404645505a736250556d5645466488656d777b8182814e608d978c7d96737e81\
     7cffdb0043011517171e1a1e3b21213b7c5346537c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c\
     7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7cffc000110800100009030111000211010311\
     01ffc4001500010100000000000000000000000000000005ffc4001410010000000000000000000000000000\
     0000ffc400160101010100000000000000000000000000000406ffc400141101000000000000000000000000\
     00000000ffda000c03010002110311003f009891a000001fffd9",
    "ffd8ffe000104a46494600010100000100010000ffdb004300140e0f120f0d14121012171514181e32211e1c\
     1c1e3d2c2e243249404c4b47404645505a736250556d5645466488656d777b8182814e608d978c7d96737e81\
     7cffdb0043011517171e1a1e3b21213b7c5346537c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c\
     7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7cffc000110800100009030111000211010311\
     01ffc4001500010100000000000000000000000000000003ffc4001410010000000000000000000000000000\
     0000ffc4001501010100000000000000000000000000000005ffc40014110100000000000000000000000000\
     000000ffda000c03010002110311003f009a72380000ffd9",
    "ffd8ffe000104a46494600010100000100010000ffdb004300140e0f120f0d14121012171514181e32211e1c\
     1c1e3d2c2e243249404c4b47404645505a736250556d5645466488656d777b8182814e608d978c7d96737e81\
     7cffdb0043011517171e1a1e3b21213b7c5346537c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c\
     7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7cffc000110800100009030111000211010311\
     01ffc4001500010100000000000000000000000000000005ffc4001410010000000000000000000000000000\
     0000ffc400160101010100000000000000000000000000000305ffc400141101000000000000000000000000\
     00000000ffda000c03010002110311003f0086de4800007fffd9",
];
const COLOURS: [[u8; 3]; 3] = [[200, 30, 30], [30, 180, 40], [40, 40, 200]];

pub(super) const TAKE: &str = r#"
format = 1
name = "overhead,  filmed"   # a comment
like = "overhead"
show = "warhammer"
fps = 120
frames = 9
moments = [0, 3, 4, 8]
faces = "right"

[blow]
two = true
keys = [
    { t = 0.40, at = [-0.09, 0.00, -0.08], to = [-0.87, 0.00, -0.49], edge = [-0.49, 0.0, 0.87], turn = 0, lean = -25, slide = 0.2 },
    { t = 1.00, at = [-0.31, 0.00, 0.48], to = [-0.33, 0.00, -0.94], edge = [-0.94, 0.0, 0.33], turn = 0, lean = -10, slide = 0.6 },   # filled in
    { t = 2.00, at = [0.48, 0.00, -0.84], to = [0.95, 0.00, -0.30], edge = [-0.30, 0.0, -0.95], turn = 0, lean = 56, slide = 1.0 },
]
"#;

fn bytes(hex: &str) -> Vec<u8> {
    let digits = hex.as_bytes().chunks(2);
    let byte = |d: &[u8]| u8::from_str_radix(std::str::from_utf8(d).expect("hex"), 16);
    digits.map(|d| byte(d).expect("hex")).collect()
}

/// A take of nine frames, red, green, blue and again, beside a table.
pub(super) fn put(table: &Path, folder: &str, text: &str) -> PathBuf {
    let dir = table.with_file_name("takes").join(folder);
    std::fs::create_dir_all(dir.join("frames")).expect("a directory");
    std::fs::write(dir.join("take.toml"), text).expect("take.toml");
    for i in 0..9 {
        let file = dir.join(format!("frames/{:04}.jpg", i + 1));
        std::fs::write(file, bytes(FRAMES[i % 3])).expect("a frame");
    }
    dir
}

fn taken(desk: &Desk, dir: &Path) -> Take {
    read(dir, &desk.table.rows.blows).expect("the take")
}

/// The colour in the middle of what the film shows now, and which frame it is.
fn colour(desk: &mut Desk) -> (usize, [u8; 3]) {
    let (frame, seen) = desk.film().expect("a film");
    let picture = seen.expect("a picture");
    assert_eq!(picture.size, (9, 16));
    let at = (8 * 9 + 4) * 4;
    let c = &picture.pixels[at..at + 3];
    (frame, [c[0], c[1], c[2]])
}

fn near(a: [u8; 3], b: [u8; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 12)
}

#[test]
fn the_time_line_s_moment_has_its_frame() {
    let path = copy("take-frames");
    let dir = put(&path, "one", TAKE);
    let mut desk = desk_on(&path);
    let take = taken(&desk, &dir);
    let long = Take {
        moments: [0, 116, 168, 319],
        frames: 320,
        ..take.clone()
    };
    for (moment, frame) in [
        (0.0, 0),
        (0.5, 58),
        (1.0, 116),
        (1.5, 142),
        (2.0, 168),
        (2.5, 244),
        (3.0, 319),
        (-1.0, 0),
        (9.0, 319),
    ] {
        assert_eq!(long.frame_of(moment), frame, "{moment}");
    }
    // On the bench, by the time line; and a frame's own picture with it.
    assert_eq!(desk.open_take(take), Ok(false));
    for (share, frame) in [(0.0, 0), (1.0, 3), (1.5, 4), (2.0, 4), (2.5, 6), (3.0, 8)] {
        desk.seek(share / 3.0);
        let (now, seen) = colour(&mut desk);
        assert_eq!(now, frame, "{share}");
        assert!(near(seen, COLOURS[frame % 3]), "{share}: {seen:?}");
    }
    // Played and stepped, it goes with the bodies.
    desk.seek(0.0);
    desk.play();
    let mut last = 0;
    for _ in 0..600 {
        desk.tick(1.0 / 120.0);
        let (now, _) = colour(&mut desk);
        let want = desk.filmed().expect("open").take.frame_of(desk.moment());
        assert_eq!(now, want);
        last = last.max(now);
    }
    assert_eq!(last, 8);
    desk.seek(1.0 / 3.0);
    let before = desk.t;
    desk.step(1);
    assert!(desk.t > before && colour(&mut desk).0 >= 3);
}

#[test]
fn an_opened_take_is_new_from_this_with_its_moments() {
    let path = copy("take-made");
    let files = || {
        let read = |f: &str| std::fs::read(path.with_file_name(f)).expect(f);
        (read("grips.toml"), read("anims.toml"))
    };
    let before = files();
    let dir = put(&path, "one", TAKE);
    // By hand: the weapon, the game's movement, New from this.
    let mut by_hand = desk_on(&path);
    by_hand.take_weapon("warhammer");
    assert_eq!(by_hand.movement().as_deref(), Some("overhead"));
    by_hand.make("Overhead, filmed").expect("made");
    // The take, from wherever the bench is.
    let mut desk = desk_on(&path);
    desk.take_hold("staff");
    let take = taken(&desk, &dir);
    let keys: Vec<KeyRow> = take.row.keys.clone();
    assert_eq!((keys.len(), keys[1].lean, keys[2].t), (3, -10.0, 2.0));
    assert_eq!(desk.open_take(take.clone()), Ok(false));
    assert_eq!(desk.weapon, "warhammer");
    assert_eq!(desk.movement().as_deref(), Some("overhead_filmed"));
    assert_eq!(desk.player(), by_hand.player());
    assert_eq!(desk.table.rows.plays, by_hand.table.rows.plays);
    let mut want = by_hand.table.rows.clone();
    let row = want.blows.get_mut("overhead_filmed").expect("the copy");
    assert!(row.two);
    row.keys = keys;
    assert_eq!(desk.table.rows, want);
    assert!(files() == before);
    // A change is a change, one Undo takes all of the opening back, and Save keeps it.
    let rows = desk.table.rows.clone();
    desk.set(Param::Lean, 12.0);
    assert!(desk.table.rows != rows);
    desk.undo(false);
    assert!(desk.table.rows == rows);
    desk.undo(false);
    assert!(!desk.table.changed() && desk.film_size().is_none());
    desk.undo(true);
    assert!(desk.film_size().is_some());
    desk.save();
    assert!(!desk.said.0.starts_with("Not saved"), "{}", desk.said.0);
    // Opened again, it is the one he has, as he left it, and not a second one.
    let mut again = desk_on(&path);
    assert!(again.table.rows.blows.contains_key("overhead_filmed"));
    again.take_hold("staff");
    assert_eq!(again.open_take(take), Ok(false));
    assert_eq!(again.movement().as_deref(), Some("overhead_filmed"));
    assert!(!again.table.changed() && again.film_size() == Some((9, 16)));
    // Another name, and back: it is the film's movement still.
    again.rename("Down it comes").expect("named");
    assert!(again.film_size().is_some());
}

#[test]
fn the_game_s_own_is_seen_in_the_same_moment() {
    let path = copy("take-game");
    let dir = put(&path, "one", TAKE);
    let mut game = desk_on(&path);
    game.take_weapon("warhammer");
    game.show(&super::own::Row::Movement("overhead".into()));
    let mut desk = desk_on(&path);
    let take = taken(&desk, &dir);
    desk.open_take(take).expect("opened");
    let hand = |d: &Desk| d.drawn(false).map(|b| b.right.w_axis);
    let mut most = 0.0f32;
    for i in 0..=20 {
        desk.seek(i as f32 / 20.0);
        game.stand_at(desk.t);
        desk.film();
        desk.put_against(false);
        let (his, t) = (hand(&desk), desk.t);
        desk.put_against(true);
        assert!(desk.is_against() && desk.t == t);
        for (a, b) in hand(&desk).into_iter().zip(hand(&game)) {
            assert!((a - b).length() < 1e-3, "{i}: {a} {b}");
        }
        most = most.max((hand(&desk)[1] - his[1]).length());
    }
    assert!(most > 10.0, "they are not alike: {most}");
    // Whatever he changes is seen: his own is back.
    desk.pick(1);
    desk.set(Param::Lean, 3.0);
    assert!(!desk.is_against());
    // On another movement there is no film; back on it there is.
    desk.put_against(true);
    let what = desk.what;
    desk.set_what(What::Carry);
    assert!(desk.film().is_none() && !desk.is_against());
    desk.set_what(what);
    assert!(desk.film().is_some());
}

#[test]
fn a_wrong_take_says_what_is_wrong() {
    let path = copy("take-wrong");
    let mut desk = desk_on(&path);
    let dir = put(&path, "bad", TAKE);
    let mut says = |text: String, words: &str| {
        std::fs::write(dir.join("take.toml"), text).expect("take.toml");
        desk.read_takes();
        let (said, bad) = desk.said.clone();
        let whole = format!("The take bad cannot be opened: {words}");
        assert!(bad && said.starts_with(&whole), "{said}");
        assert!(!said.contains('`') && !desk.table.changed());
    };
    let with = |from: &str, to: &str| {
        assert!(TAKE.contains(from), "{from}");
        TAKE.replacen(from, to, 1)
    };
    says(with("frames = 9", "frames = 0"), "it has no frames");
    says(
        with("frames = 9", "frames = 10"),
        "a frame is missing, frames/0010.jpg",
    );
    says(
        with("frames = 9", "frames = 12"),
        "3 of its 12 frames are missing, the first is frames/0010.jpg",
    );
    says(
        with("fps = 120", "fps = = 120"),
        "its take.toml is not well written (",
    );
    says(
        with("\"overhead\"\n", "\"overheat\"\n"),
        "it is of the movement \u{201c}overheat\u{201d}, and there is none of that name",
    );
    says(
        with("[0, 3, 4, 8]", "[0, 4, 3, 8]"),
        "its moments are out of order (0, 4, 3, 8)",
    );
    says(
        with("[0, 3, 4, 8]", "[0, 3, 4, 9]"),
        "its moments (0, 3, 4, 9) go past its last frame",
    );
    says(
        with("[0, 3, 4, 8]", "[0, 3, 8]"),
        "its moments are not four frames",
    );
    says(
        with("\"right\"", "\"up\""),
        "it does not say which way he faces",
    );
    says(
        with("format = 1", "format = 3"),
        "it is written in the format 3",
    );
    says(
        with("t = 1.00", "t = 2.50"),
        "the game does not take its movement: a path is 1 to 32 keys in the order",
    );
    says(
        with("at = [0.48", "at = [1.48"),
        "the game does not take its movement: t = 2: to and edge are directions, at is within",
    );
    says(
        with("edge = [-0.94, 0.0, 0.33], ", ""),
        "the game does not take its movement: every key names its edge",
    );
    says(with("[blow]", "[blew]"), "it has no movement");
    std::fs::remove_file(dir.join("take.toml")).expect("removed");
    desk.read_takes();
    assert!(
        desk.said.0.contains("its take.toml cannot be read"),
        "{}",
        desk.said.0
    );
    // A frame that is no picture: the first, and the take does not open; another, and it is
    // said where the frame would be.
    let dir = put(&path, "bad", TAKE);
    std::fs::write(dir.join("frames/0001.jpg"), b"no picture").expect("written");
    let take = taken(&desk, &dir);
    let why = desk.open_take(take.clone()).expect_err("no picture");
    assert!(
        why.starts_with("The frame 0001.jpg of this take cannot be shown"),
        "{why}"
    );
    assert!(!desk.table.changed() && desk.film_size().is_none());
    put(&path, "bad", TAKE);
    let whole = bytes(FRAMES[1]);
    std::fs::write(dir.join("frames/0005.jpg"), &whole[..whole.len() / 2]).expect("written");
    desk.open_take(take).expect("opened");
    desk.seek(2.0 / 3.0);
    let (frame, seen) = desk.film().expect("a film");
    assert!(frame == 4 && seen.is_err());
    // A weapon there is none of is said, and the take is open with another.
    let mut desk = desk_on(&path);
    let take = Take {
        show: Some("great_axe".into()),
        ..taken(&desk, &put(&path, "bad", TAKE))
    };
    desk.open_take(take).expect("opened");
    let (said, bad) = &desk.said;
    assert!(*bad && said.contains("\u{201c}great_axe\u{201d}"), "{said}");
    assert!(desk.film_size().is_some());
}

#[test]
fn a_take_is_opened_and_compared_by_hand() {
    let path = copy("take-hands");
    // Without a take there is nothing of it on the screen.
    let mut h = Hands::on(desk_on(&path));
    assert!(h.state.find_id("pose.takes").is_none());
    // One that is put there while the bench is open is found.
    put(&path, "one", TAKE);
    std::fs::create_dir_all(path.with_file_name("takes").join(".half")).expect("made");
    h.desk.tick(3.0);
    h.frame();
    h.click("pose.takes");
    assert!(h.state.shows("Overhead, filmed") && h.state.shows("of Overhead"));
    assert_eq!(h.desk.takes.list.len(), 1);
    h.down(KeyCode::Enter, "");
    h.frame();
    h.frame();
    assert_eq!(h.desk.movement().as_deref(), Some("overhead_filmed"));
    assert!(h.panel.list.is_none() && h.state.shows("Frame 4 of 9"));
    // (Seen as he was from the first.)
    assert_eq!((h.camera.turn, h.camera.over), (90.0, 4.0));
    h.click("pose.view.front");
    assert_eq!(h.camera.turn, 0.0);
    h.click("pose.film.turn");
    assert_eq!(h.camera.turn, 90.0);
    h.click("pose.film.who.game");
    assert!(h.desk.is_against() && h.state.shows("The game's own: Overhead"));
    h.click("pose.film.who.film");
    assert!(!h.desk.is_against());
    h.click("pose.film.close");
    assert!(h.desk.film_size().is_none() && h.state.find_id("pose.film.who").is_none());
}

/// The film, its buttons and the bodies' names stand beside each other at the window's sizes,
/// of an upright film and of one that lies.
#[test]
fn a_film_has_room_beside_the_bodies() {
    let path = copy("take-room");
    let dir = put(&path, "one", TAKE);
    let mut desk = desk_on(&path);
    let take = taken(&desk, &dir);
    desk.open_take(take).expect("opened");
    desk.takes.look(&path, 9.0);
    for size in [
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1384.0),
        (2560.0, 1440.0),
    ] {
        for list in [false, true] {
            let mut canvas = Recorder::with_bundle(size.0, size.1);
            let mut state = UiState::default();
            let mut camera = super::view::Camera::new();
            let mut bench = panel::Panel::default();
            if list {
                desk.read_takes();
                bench.list = Some(Chooser::new(Asks::Take, &desk));
            }
            let input = UiInput::default();
            let mut ui = panel::begin(&mut canvas, &mut state, &input);
            bench.frame(&mut ui, &input, &mut desk, &mut camera, false);
            ui.end();
            assert_eq!(state.duplicate_ids, Vec::<String>::new());
            assert_eq!(state.clipped, Vec::<String>::new());
        }
        let s = f32::from(panel::scale_of(size));
        let free = panel::free_of(size, s, true);
        for film in [(540, 960), (960, 540), (9, 16)] {
            let at = panel::film_of(free, s, Some(film)).expect("a place");
            let bodies = panel::bodies_of(free, s, Some(film));
            let apart = bodies.x + bodies.w <= at.x && at.x + at.w <= free.x + free.w;
            assert!(apart && at.y + at.h <= free.y + free.h, "{size:?} {film:?}");
            // (Three names of some 113 dots.)
            assert!(bodies.w >= 352.0 * s, "{size:?} {film:?}: {bodies:?}");
            let shape = at.w / at.h - film.0 as f32 / film.1 as f32;
            assert!(shape.abs() < 0.01, "{size:?} {film:?}: {at:?}");
        }
    }
}
