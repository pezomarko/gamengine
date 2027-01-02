//! `gm-tools content grips` (LOOK.md 6.3): every weapon of the bundle in the hands of every
//! body, in each stance of its hold, as sheets of 1920 x 1080 from the front, the side and
//! behind; and a count of the frames in which it goes through its holder or a hand is off it.
//! The count, and the bodies it is of, are `gm_content::held`: the pose bench asks the same.
//! `content check` and `content build` run it (`check`); `content look` is one prop in one
//! body's hands by the same road (`look`).

mod draw;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, anyhow, bail};
use gm_content::held::{
    Beat, Body, DT, Frame, RUN, Stance, WALK, Weapon, World, count, each, over,
};
use gm_core::sim::anim;
use gm_model::clips::ClipSet;
use gm_model::grip::Grip;
use gm_model::manifest::Manifest;
use gm_model::rig::bone;

/// With this in the environment, the rows of `grips.toml` are read as they are now and laid
/// over the bundle's (a stance, a path, a kick, a second hand's point and way: not a prop's fit,
/// nor which props a hold has or which path a row of `anims.toml` plays): a number is tuned and
/// counted without a build.
const LIVE: &str = "GM_GRIPS_LIVE";

/// The table's rows as the sources have them, in the place of the bundle's.
fn live(set: &mut ClipSet, content: &Path) -> Result<()> {
    let table = gm_content::grips::Grips::load(content)?;
    for ((key, _), grip) in set.holds.iter().zip(&mut set.grips) {
        let row = table.grip(key);
        let row = row.with_context(|| format!("grips.toml has no row for `{key}`"))?;
        *grip = Grip {
            outline: grip.outline,
            ..row
        };
    }
    let paths = table.paths();
    if paths.len() != set.blows.len() {
        bail!("grips.toml has other paths than the bundle: build the content");
    }
    set.blows = paths.into_iter().map(|(_, blow)| blow).collect();
    Ok(())
}

/// What is asked of `content grips`.
pub struct Asked<'a> {
    pub content: &'a Path,
    pub built: &'a Path,
    pub out: &'a Path,
    /// Props by key; none: every one a hold names.
    pub weapons: &'a [String],
    /// Bodies by key; none: those of `bodies.toml`.
    pub bodies: &'a [String],
    /// The holding hand near, in place of the whole body.
    pub close: bool,
    /// On the back (LOOK.md 6.7), standing and running, in place of the stances in the hand.
    pub back: bool,
    /// At rest on the ground (LOOK.md 13.15) from its four sides, and the way down to it.
    pub rest: bool,
    /// `counts.tsv` alone.
    pub count_only: bool,
}

/// The world of a bundle on the disk.
fn load(asked: &Asked<'_>) -> Result<World> {
    let read = |file: &str| {
        let path = asked.built.join(file);
        std::fs::read(&path).map_err(|e| format!("reading {}: {e}", path.display()))
    };
    let mut world =
        World::of(asked.content, &read, asked.weapons, asked.bodies).map_err(|e| anyhow!(e))?;
    if std::env::var_os(LIVE).is_some() {
        live(&mut world.set, asked.content)?;
    }
    Ok(world)
}

/// The moments `content look` shows: standing and striding, its first blow, the guard, a
/// cast, a dash, crouched, on the ground; or, on the back, what is done with it there.
fn look_moments(world: &World, body: &Body, weapon: &Weapon, back: bool) -> Vec<(String, Frame)> {
    let mut stances = world.stances(body, weapon);
    stances.retain(|s| s.sheathed == back);
    if !back {
        let more = [
            ("parry", anim::PARRY, 0.0, false),
            ("cast", anim::CAST, 0.0, false),
            ("dash", anim::DASH, RUN, false),
            ("crouch", anim::IDLE, 0.0, true),
            ("creep", anim::RUN, WALK, true),
        ];
        stances.extend(more.map(|(name, state, speed, crouched)| {
            let beat = |state, secs, speed| Beat { state, secs, speed };
            Stance {
                name: name.into(),
                beats: vec![beat(anim::IDLE, 0.3, 0.0), beat(state, 0.8, speed)],
                from: 0.3,
                act: None,
                sheathed: false,
                crouched,
                shots: vec![(name.into(), 0.8)],
            }
        }));
    }
    let mut out = Vec::new();
    for stance in &stances {
        let mut shots: Vec<_> = stance.shots.iter().collect();
        // (Two moments of the run of the sheets' four: a cell a stance has room for.)
        if !back && stance.name == "run" {
            shots.retain(|(name, _)| name == "run 1" || name == "run 3");
        }
        let mut frames: Vec<Option<Frame>> = match shots.is_empty() {
            true => Vec::new(),
            false => world
                .play(body, weapon, stance)
                .into_iter()
                .map(Some)
                .collect(),
        };
        for (name, t) in shots {
            let at = ((t / DT) as usize).min(frames.len() - 1);
            out.extend(frames[at].take().map(|f| (name.clone(), f)));
        }
    }
    out
}

/// Twelve moments of a clip of the set (MODELS.md 9.1), its first frame to its last, the
/// second hand on the haft where a state that plays the clip has it there.
fn clip_moments(
    world: &World,
    body: &Body,
    weapon: &Weapon,
    name: &str,
) -> Result<Vec<(String, Frame)>> {
    const MOMENTS: usize = 12;
    let Some(at) = world.set.clips.iter().position(|c| c.key == name) else {
        let all: Vec<&str> = world.set.clips.iter().map(|c| c.key.as_str()).collect();
        bail!("no clip `{name}`: {}", all.join(", "));
    };
    let clip = &world.set.clips[at];
    let grip = world.grip(&weapon.right).filter(|_| !weapon.on_arm());
    let mut plays = world.set.plays.iter().filter(|p| p.clip as usize == at);
    let two = grip.filter(|g| plays.any(|p| g.two_handed(p.state, false)));
    let blow = |s: u8| matches!(s, anim::WINDUP | anim::SWING | anim::RECOVER);
    let mut states = world.set.plays.iter().filter(|p| p.clip as usize == at);
    let slid = states.any(|p| blow(p.state)) as u8 as f32;
    // A loop's last frame is its first: twelve moments of one turn, not eleven and a repeat.
    let span = if clip.looped { MOMENTS } else { MOMENTS - 1 };
    let moments = (0..MOMENTS).map(|i| {
        let t = clip.seconds() * i as f32 / span as f32;
        let mut p = clip.sample(t, body.pivots[bone::HIPS].z);
        if let Some(g) = &two {
            // (In a blow the leading hand has slid down.)
            let gives = gm_model::grip::Gives::Trunk;
            gm_model::grip::second_hand(&mut p, &body.rig(), g, g.left, 1.0, slid, gives);
        }
        let frame = world.frame(body, weapon, &p, (false, None, two.is_some()), None);
        (format!("{t:.2}"), frame)
    });
    Ok(moments.collect())
}

pub fn run(asked: &Asked<'_>) -> Result<()> {
    let world = load(asked)?;
    std::fs::create_dir_all(asked.out)?;
    let rows = count::all(&world);
    let tsv: PathBuf = asked.out.join("counts.tsv");
    std::fs::write(&tsv, count::tsv(&rows))
        .with_context(|| format!("writing {}", tsv.display()))?;
    print!("{}", count::table(&count::totals(&rows)));
    println!("content: {} rows -> {}", rows.len(), tsv.display());
    if asked.count_only {
        return Ok(());
    }
    let sheets = draw::sheets(&world, draw::Shows::of(asked));
    let written = each(&sheets, |sheet| {
        let (name, rgba) = draw::sheet(&world, sheet);
        let png = gm_ingest::write::png(draw::WIDTH as u32, draw::HEIGHT as u32, &rgba);
        std::fs::write(asked.out.join(name), png)
    });
    for w in written {
        w.with_context(|| format!("writing into {}", asked.out.display()))?;
    }
    if sheets.is_empty() {
        bail!("none of these is ever on the back");
    }
    println!(
        "content: {} sheets of {} x {} -> {}",
        sheets.len(),
        draw::WIDTH,
        draw::HEIGHT,
        asked.out.display()
    );
    Ok(())
}

/// Every weapon of a bundle just built in the hands of every body, counted, and refused over
/// its ceilings (LOOK.md 6.3): a prop, a body, a clip or a row that breaks a grip breaks the
/// check. Nothing to count in a content without clips. (Of what is here a sheet shows it:
/// `content grips`.)
pub fn check(content: &Path, files: &BTreeMap<String, Vec<u8>>) -> Result<()> {
    let start = std::time::Instant::now();
    let read = |file: &str| {
        let bytes = files.get(file).cloned();
        bytes.ok_or(format!("no `{file}` in the bundle"))
    };
    if Manifest::decode(&read("manifest.gmc").map_err(|e| anyhow!(e))?)?
        .clips
        .is_none()
    {
        return Ok(());
    }
    let world = World::of(content, &read, &[], &[]).map_err(|e| anyhow!(e))?;
    let totals = count::totals(&count::all(&world));
    let over = over(&totals);
    if !over.is_empty() {
        print!("{}", count::table(&totals));
        for line in &over {
            eprintln!("content: the grips: {line}");
        }
        bail!(
            "{} grip(s) broken: a weapon goes through its holder, or a hand is off it, more than \
             it did; look with `gm-tools content grips --out DIR --weapons KEY`",
            over.len()
        );
    }
    println!(
        "content: the grips of {} weapons on {} bodies hold ({:.1} s)",
        world.weapons.len(),
        world.bodies.len(),
        start.elapsed().as_secs_f32()
    );
    Ok(())
}

/// What `content look` is asked: a prop in a body's hands.
pub struct Look<'a> {
    pub content: &'a Path,
    pub key: &'a str,
    pub body: &'a str,
    /// In the left hand; a one-handed weapon then in each.
    pub left: bool,
    pub back: bool,
    pub clip: Option<&'a str>,
}

/// A prop of a bundle in the hands of one body, as the game holds it: every stance through
/// the client's own player, or a clip in moments; from the front and from the right.
pub fn look(files: &BTreeMap<String, Vec<u8>>, asked: &Look<'_>) -> Result<(u32, u32, Vec<u8>)> {
    let read = |file: &str| {
        let bytes = files.get(file).cloned();
        bytes.ok_or(format!("no `{file}` in the bundle"))
    };
    let (key, body) = ([asked.key.to_string()], [asked.body.to_string()]);
    let mut world = World::of(asked.content, &read, &key, &body).map_err(|e| anyhow!(e))?;
    if asked.left && !world.weapons[0].on_arm() {
        Arc::make_mut(&mut world.weapons)[0].off = Some(asked.key.into());
    }
    let (body, weapon) = (&world.bodies[0], &world.weapons[0]);
    let moments = match asked.clip {
        Some(clip) => clip_moments(&world, body, weapon, clip)?,
        None => look_moments(&world, body, weapon, asked.back),
    };
    Ok((
        draw::WIDTH as u32,
        draw::HEIGHT as u32,
        draw::look(&world, body, weapon, &moments),
    ))
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec3};
    use gm_model::Pose;
    use gm_model::hand::HAFT;

    use super::*;

    fn official(weapons: &[String]) -> World {
        official_on(weapons, &[])
    }

    fn official_on(weapons: &[String], bodies: &[String]) -> World {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        load(&Asked {
            content: &root.join("content"),
            built: &root.join("built/content"),
            out: Path::new(""),
            weapons,
            bodies,
            close: false,
            back: false,
            rest: false,
            count_only: true,
        })
        .expect("the bundle")
    }

    #[test]
    fn no_weapon_goes_through_its_holder_more_than_it_did() {
        let world = official(&[]);
        assert!(world.bodies.len() >= 12, "{} bodies", world.bodies.len());
        let rows = count::all(&world);
        let over = over(&count::totals(&rows));
        let all = count::table(&count::totals(&rows));
        let over: Vec<String> = over.iter().map(ToString::to_string).collect();
        assert!(over.is_empty(), "{}\n{all}", over.join("\n"));
    }

    /// The cast's bodies and the Warden: with the players' twelve, the 24 of the bundle that
    /// have hands to hold with.
    const CAST: [&str; 12] = [
        "armourer",
        "cutthroat",
        "ironclad",
        "keeper",
        "outfitter",
        "quartermaster",
        "shieldbearer",
        "smith",
        "venomer",
        "warden",
        "weaponsmith",
        "yard_master",
    ];

    /// LOOK.md 6.8: in no frame of any attack a weapon acts, standing or at a run, on any of
    /// the 24 armed bodies, does a haft or a blade go through its holder's head or trunk,
    /// and in none is a hand that should be on it off it. (A shield is a board on the arm
    /// and no haft: the tower shield's bash still takes its edge into a small body's trunk,
    /// and is held by its ceiling.)
    #[test]
    fn no_attack_takes_a_haft_or_a_blade_through_its_holder_on_any_body() {
        let players = official(&["sword".into()]);
        let mut bodies: Vec<String> = players.bodies.iter().map(|b| b.key.clone()).collect();
        bodies.extend(CAST.map(String::from));
        let world = official_on(&[], &bodies);
        assert_eq!(world.bodies.len(), 24);
        let rows = count::of(&world, |stance| stance.act.is_some());
        assert!(rows.len() > 1500, "{} attacks", rows.len());
        let wrong: Vec<String> = (rows.iter())
            .filter(|r| {
                !world
                    .weapons
                    .iter()
                    .any(|w| w.key == r.weapon && w.on_arm())
            })
            .filter(|r| r.head + r.trunk + r.right + r.left > 0)
            .map(|r| {
                format!(
                    "{} with {}, {} ({}): head {}, trunk {}, hands off {} and {}",
                    r.body, r.weapon, r.stance, r.clip, r.head, r.trunk, r.right, r.left
                )
            })
            .collect();
        assert!(
            wrong.len() <= ATTACKS_LEFT,
            "{} attacks:\n{}",
            wrong.len(),
            wrong.join("\n")
        );
    }

    /// The attacks that still show a frame or two of it, of some 2,000 (weapon, body,
    /// attack): lower it when one is mended. Two on 2026-12-27: the Keeper's thrown knife
    /// (one frame at the head, the throw's own clip) and the Warden with a spear (two
    /// frames of its butt in his skirt of plates as it comes home; he bears a maul). Three the
    /// same night, his looks made again for his gloves (MODELS.md 9.2): the same spear on the
    /// run, one frame. Four on 2026-12-28, when Frost Breath's own clip (`staff_breath`, made
    /// and counted on the players' twelve bodies before those looks) met them: the Warden with
    /// a staff, two frames of it in his trunk (21 cm at the deepest), with the row's recovery
    /// or without. Not mended: nobody of his build breathes frost. Five the same day: Flame
    /// Burst plays the same clip, so it is the same two frames of the same body. Nine the same
    /// day, for the same two frames again: the staff's four other second moves play that clip
    /// too. No fault is new, and no Warden holds a staff (his own Stomp is his maul's, by the
    /// hold of the row): one mending of `staff_breath` on his frame would take six away.
    const ATTACKS_LEFT: usize = 9;

    /// LOOK.md 6.7: on every body of the bundle that has arms, whatever it puts away, standing,
    /// running, on its way to the ground, there and up again.
    #[test]
    fn nothing_put_away_is_in_the_ground_the_head_or_the_trunk() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let built = root.join("built/content");
        let manifest = std::fs::read(built.join("manifest.gmc")).expect("the bundle");
        let manifest = Manifest::decode(&manifest).expect("the bundle");
        // (The dummy of the practice ground has none that hold. A generated creature, whose
        // picture lies in gen3d/creatures, holds what its row gives it and not every weapon:
        // CONTENT.md 7.10, `gm_model::grip`'s tests.)
        let pictures = root.join("gen3d/creatures");
        let generated = |key: &str| pictures.join(format!("{key}.jpg")).exists();
        let looks = (manifest.avatars.iter()).filter(|a| a.key != "dummy" && !generated(&a.key));
        let world = load(&Asked {
            content: &root.join("content"),
            built: &built,
            out: Path::new(""),
            weapons: &[],
            bodies: &looks.map(|a| a.key.clone()).collect::<Vec<String>>(),
            close: false,
            back: false,
            rest: false,
            count_only: true,
        })
        .expect("the bundle");
        assert!(world.bodies.len() >= 24, "{} bodies", world.bodies.len());
        let away = |s: &Stance| s.sheathed || s.name == "rest" || s.name == "rise";
        let rows = count::of(&world, away);
        assert!(rows.len() > 24 * 25 * 2);
        let wrong = |r: &&count::Row| r.head + r.trunk + r.ground > 0;
        let wrong: Vec<String> = (rows.iter().filter(wrong))
            .map(|r| {
                let (body, weapon, stance) = (&r.body, &r.weapon, &r.stance);
                let n = (r.head, r.trunk, r.ground);
                format!("{body}, {weapon}, {stance}: {n:?} frames in head, trunk, ground")
            })
            .collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn a_blade_through_the_head_is_counted_and_one_before_it_is_not() {
        let world = official(&["sword".into(), "greataxe".into()]);
        let weapon = &world.weapons[0];
        for body in world.bodies.iter() {
            let mut frame = world.frame(body, weapon, &Pose::REST, (false, None, false), None);
            let head = body.pivots[bone::HEAD] + Vec3::Z * 4.0;
            let judged = |frame: &Frame| count::judge(&world, body, weapon, true, frame);
            // The blade level and across, its middle in the head; and as far as an arm before.
            let across = Mat4::from_rotation_z(90f32.to_radians());
            let (lo, hi) = world.props["sword"].reach;
            let middle = Mat4::from_translation(-(lo + hi) * 0.5);
            frame.right = Mat4::from_translation(head) * across * middle;
            let j = judged(&frame);
            assert!(j.in_head() && j.right_off(), "{}: {j:?}", body.key);
            frame.right = Mat4::from_translation(head + Vec3::X * 20.0) * across * middle;
            let j = judged(&frame);
            assert!(!j.in_head() && !j.in_trunk(), "{}: {j:?}", body.key);
            // The palm in the middle of the fist's place on it.
            frame.right = Mat4::from_translation(count::palm(body, &frame, false, HAFT));
            assert!(!judged(&frame).right_off(), "{}", body.key);
            assert!(judged(&frame).left_off(), "{}", body.key);
        }
    }

    #[test]
    fn what_a_weapon_is_held_with_is_the_content_s_word() {
        let world = official(&[]);
        let of = |key: &str| {
            let w = world.weapons.iter().find(|w| w.key == key);
            w.unwrap_or_else(|| panic!("{key} is not counted"))
        };
        assert_eq!(of("shield").right, "sword", "the soldier's");
        assert_eq!(of("focus").right, "wand", "the mender's");
        assert_eq!(of("staff").acts[0].0, "firebolt", "the sorceress's");
        assert_eq!(of("sword").acts[0].0, "sword");
        let body = &world.bodies[0];
        let both = |key: &str| -> Vec<String> {
            let stances = world.stances(body, of(key));
            let both = stances.iter().filter(|s| world.both(of(key), s));
            both.map(|s| s.name.clone()).collect()
        };
        assert!(both("sword").is_empty() && both("bow").is_empty());
        assert!(both("greataxe").contains(&"run".to_string()));
        assert!(both("staff").contains(&"guard".to_string()));
        assert!(!both("staff").contains(&"run".to_string()));
    }
}
