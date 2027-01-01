//! Every body of the bundle closes its hands (MODELS.md 9.2): a body added tomorrow is held to
//! the same, and needs nothing here.

use glam::{Vec2, Vec3};
use gm_model::hand::{self, CM, HandShape, Hands, Side};
use gm_model::manifest::Manifest;
use gm_model::rig::{self, FINGERS, HAND_BONES, JOINTS};
use gm_model::{Model, Pose, skin_matrices};

/// The Yard's straw dummy: a thing on a body's skeleton, whose hands are its post's.
const HANDLESS: [&str; 1] = ["dummy"];

fn bodies() -> Vec<(String, Model)> {
    let built = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/built/content/");
    let read = |file: &str| std::fs::read(format!("{built}{file}")).expect(file);
    let manifest = Manifest::decode(&read("manifest.gmc")).expect("the manifest");
    let mut files: Vec<String> = manifest.avatars.iter().map(|a| a.file.clone()).collect();
    files.sort();
    files.dedup();
    let bodies = files.into_iter().map(|f| {
        let model = Model::decode(&read(&f)).expect("a body of the bundle");
        (f.replace("avatars/", "").replace(".gmm", ""), model)
    });
    bodies
        .filter(|(key, _)| !HANDLESS.contains(&key.as_str()))
        .collect()
}

/// How far from the haft's skin each finger's tip and its nearest flesh come: the hand of
/// `side` closed round `radius`, the haft where the hand's seat puts it. In units. (Of the
/// thumb the last bone alone: the ball of it is the palm's flesh, on which the haft lies.)
/// And how far its last bone is from the forefinger.
fn gaps(model: &Model, side: Side, radius: f32) -> ([(f32, f32); FINGERS], f32) {
    let hands = Hands::of_model(model);
    let pivots = model.pivots.map(Vec3::from);
    let pose = hand::shaped(&hands, [HandShape::Round { radius }; 2], Pose::REST);
    let skin = skin_matrices(&pivots, model.bone_mask, &pose);
    let grip = match side {
        Side::Right => gm_model::pose::prop_attach(&pivots, &skin),
        Side::Left => gm_model::pose::prop_attach_left(&pivots, &skin),
    };
    let haft = hands.seated(side, radius, &skin, grip).inverse();
    let mut out = [(f32::MAX, f32::MAX); FINGERS];
    let (mut thumb, mut index) = (Vec::new(), Vec::new());
    for (i, v) in model.vertices.iter().enumerate() {
        let w = v.weights.map(|w| w as f32 / 255.0);
        let main = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap();
        let Some(b) = (v.joints[main] as usize).checked_sub(side.fingers()) else {
            continue;
        };
        if b >= HAND_BONES {
            continue;
        }
        let p: Vec3 = (0..4)
            .map(|k| skin[v.joints[k] as usize].transform_point3(model.position(i)) * w[k])
            .sum();
        let p = haft.transform_point3(p);
        let gap = Vec2::new(p.y, p.z).length() - radius;
        let (tip, any) = &mut out[b / JOINTS];
        if b >= JOINTS - 1 {
            *any = any.min(gap);
        }
        if b % JOINTS == JOINTS - 1 {
            *tip = tip.min(gap);
        }
        match b / JOINTS {
            0 if b == JOINTS - 1 => thumb.push(p),
            1 => index.push(p),
            _ => {}
        }
    }
    let apart = thumb
        .iter()
        .flat_map(|t| index.iter().map(|i| t.distance(*i)));
    (out, apart.fold(f32::MAX, f32::min))
}

/// A thin haft, a sword's grip, a great axe's: every fingertip ends on it, and no finger is in it.
#[test]
fn every_body_closes_its_hands_round_any_haft() {
    let names = ["thumb", "index", "middle", "ring", "pinky"];
    let bodies = bodies();
    assert!(bodies.len() >= 24, "{} bodies", bodies.len());
    let mut wrong = Vec::new();
    for (key, model) in &bodies {
        assert_eq!(model.bone_mask, rig::ALL_BONES, "{key} has all its fingers");
        for side in Side::BOTH {
            for cm in [1.0, 2.0, 4.0] {
                let (gaps, over) = gaps(model, side, cm * CM);
                for (f, (tip, any)) in gaps.into_iter().enumerate() {
                    let (tip, any) = (tip / CM * 10.0, any / CM * 10.0);
                    // (Round a thin one the thumb lies over the forefinger.)
                    let lies = f == 0 && cm < 2.0 && over < 0.8 * CM;
                    if (tip > 8.0 && !lies) || any < -3.0 {
                        wrong.push(format!(
                            "{key} {side:?} {cm} cm {}: the tip {tip:.1} mm off, the nearest {any:.1} ({:.1} from the forefinger)",
                            names[f],
                            over / CM * 10.0
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of them:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
