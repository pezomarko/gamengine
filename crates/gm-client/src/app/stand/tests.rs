//! The eight bodies as creation shows them, drawn on the processor from the committed
//! bundle: with what each arrives holding, in every style, through the whole of its sway.

use std::path::{Path, PathBuf};

use gm_core::vocab::Mode;
use gm_model::Model;
use gm_model::clips::ClipSet;
use gm_model::manifest::Manifest;
use gm_model::raster::{self, ModelSoup, Raster, Soup, Window as Frame};
use gm_model::rig::bone;

use super::super::*;
use super::*;
use crate::front::{Arrival, Looks};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn built(file: &str) -> Vec<u8> {
    let path = assets().join("built/content").join(file);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

struct Bundle {
    pack: ContentPack,
    manifest: Manifest,
    clips: ClipSet,
}

fn bundle() -> Bundle {
    Bundle {
        pack: gm_content::load_dir(&assets().join("content"), TickRate::COMBAT).expect("the pack"),
        manifest: Manifest::decode(&built("manifest.gmc")).expect("the manifest"),
        clips: ClipSet::decode(&built("clips.gmk")).expect("the clips"),
    }
}

/// A body of creation in a stance, in its own space: what is drawn of it, which of its
/// triangles are the face, and what it holds.
struct Figure {
    body: Drawn,
    face: Vec<u32>,
    held: Vec<Drawn>,
}

struct Drawn {
    points: Vec<Vec3>,
    soup: ModelSoup,
}

/// One frame of the doll, small: enough to count a face in.
const FRAME: Frame = Frame {
    x0: -1.0,
    x1: 1.0,
    z0: -1.0,
    z1: 1.0,
    width: 240,
    height: 240,
};

impl Bundle {
    fn model(&self, kind: &str, file: &str) -> Model {
        Model::decode(&built(file)).unwrap_or_else(|e| panic!("{kind} {file}: {e}"))
    }

    /// What a body holds in its right hand and in its left when it arrives, by model.
    fn holds(&self, body: usize, mode: Mode) -> [Option<String>; 2] {
        let looks = Looks(Some(&self.manifest));
        let came = Arrival::of(&self.pack, &self.pack.bodies[body], mode, looks);
        [came.hand, came.off].map(|t| self.manifest.template(&t)?.model.clone())
    }

    fn figure(&self, body: usize, held: [Option<&str>; 2], (clip, at): (&str, f32)) -> Figure {
        let def = &self.pack.bodies[body];
        let frame = gm_model::rig::frame_index(def.frame);
        let look = self
            .manifest
            .avatar_of(Some(&def.key), frame)
            .expect("a look");
        let model = self.model("body", &look.file);
        let pivots = model.pivots.map(Vec3::from);
        let clip = self.clips.clip(clip).expect("the clip is in the bundle");
        let pose = clip.sample(at, pivots[bone::HIPS].z);
        let bones = gm_model::skin_matrices(&pivots, model.bone_mask, &pose);
        let soup = ModelSoup::new(&model);
        let points = (0..model.vertices.len())
            .map(|i| {
                let v = &model.vertices[i];
                (0..4).fold(Vec3::ZERO, |sum, k| {
                    let share = f32::from(v.weights[k]) / 255.0;
                    let bone = bones[v.joints[k] as usize];
                    sum + bone.transform_point3(model.position(i)) * share
                })
            })
            .collect();
        // The front of the head, hair and all.
        let of_face = |i: &u32| {
            let i = *i as usize;
            model.vertices[i].joints[0] as usize == bone::HEAD && soup.normals[i].x > 0.2
        };
        let face = soup.indices.chunks_exact(3);
        let face = face.filter(|t| t.iter().all(of_face)).flatten().copied();
        let grips = [
            gm_model::pose::prop_attach(&pivots, &bones),
            gm_model::pose::prop_attach_left(&pivots, &bones),
        ];
        let held = held.into_iter().zip(grips).filter_map(|(key, grip)| {
            let prop = self.model("prop", &self.manifest.prop(key?)?.file);
            let soup = ModelSoup::new(&prop);
            let points = soup.positions.iter();
            let points = points.map(|p| grip.transform_point3(*p)).collect();
            Some(Drawn { points, soup })
        });
        Figure {
            face: face.collect(),
            held: held.collect(),
            body: Drawn { points, soup },
        }
    }
}

/// Where the doll's camera sees the points in a rectangle of this shape: across and up in
/// half frames, and how near.
fn seen(points: &[Vec3], yaw: f32, aspect: f32) -> Vec<Vec3> {
    let vp = doll_view(aspect, true) * Mat4::from_rotation_z(yaw.to_radians());
    let point = |p: &Vec3| {
        let clip = vp * p.extend(1.0);
        Vec3::new(-clip.w, clip.x / clip.w, clip.y / clip.w)
    };
    points.iter().map(point).collect()
}

fn draw(points: &[Vec3], soup: &ModelSoup, indices: &[u32], two_sided: bool) -> Raster {
    let soup = Soup {
        positions: points,
        normals: &soup.normals,
        uvs: &soup.uvs,
        indices,
        two_sided,
    };
    raster::draw_axes(&soup, Vec3::Y, Vec3::Z, Vec3::X, Vec3::X, FRAME, &|_, _| {
        true
    })
}

impl Figure {
    /// The share of the face that what is held hides, of what the body itself leaves to see.
    fn face_hidden(&self, yaw: f32) -> f32 {
        let body = seen(&self.body.points, yaw, 1.0);
        let soup = &self.body.soup;
        let all = draw(&body, soup, &soup.indices, soup.two_sided);
        let face = draw(&body, soup, &self.face, soup.two_sided);
        let held: Vec<Raster> = self
            .held
            .iter()
            .map(|h| draw(&seen(&h.points, yaw, 1.0), &h.soup, &h.soup.indices, true))
            .collect();
        let shows = |i: &usize| face.depth[*i] > f32::MIN && face.depth[*i] >= all.depth[*i];
        let of: Vec<usize> = (0..face.depth.len()).filter(shows).collect();
        assert!(of.len() > 100, "a face is seen at {yaw}: {}", of.len());
        let hidden = |i: &&usize| held.iter().any(|h| h.depth[**i] > face.depth[**i]);
        of.iter().filter(hidden).count() as f32 / of.len() as f32
    }

    /// The farthest any point of the body or of what it holds stands from the middle of
    /// the frame, in half frames: over 1 is cut off. In a wide rectangle and in a narrow one.
    fn reach(&self, yaw: f32) -> f32 {
        let drawn = std::iter::once(&self.body).chain(&self.held);
        drawn
            .flat_map(|d| [0.5, 1.0].map(|aspect| seen(&d.points, yaw, aspect)))
            .flatten()
            .map(|p| p.y.abs().max(p.z.abs()))
            .fold(0.0, f32::max)
    }
}

/// Five yaws of a sway, its ends among them.
fn yaws((from, to): (f32, f32)) -> impl Iterator<Item = f32> {
    (0..5).map(move |i| from + (to - from) * i as f32 / 4.0)
}

#[test]
fn no_weapon_of_creation_hides_a_face_or_leaves_the_frame() {
    let b = bundle();
    let (mut looked_at, mut wrong) = (Vec::new(), Vec::new());
    for body in 0..b.pack.bodies.len() {
        for mode in [Mode::Action, Mode::Fps] {
            let key = &b.pack.bodies[body].key;
            let holds = b.holds(body, mode);
            let held = holds.each_ref().map(Option::as_deref);
            let stand = Stand::with(held[0], held[1])
                .unwrap_or_else(|| panic!("{key} stands with {held:?} as in the world"));
            // (Four of the eight hold in First Person what they hold in Action.)
            if looked_at.contains(&(body, holds.clone())) {
                continue;
            }
            for t in [0.0, BREATH_S / 2.0] {
                let figure = b.figure(body, held, (stand.clip, stand.at(t)));
                for yaw in yaws(stand.sway) {
                    let (hidden, reach) = (figure.face_hidden(yaw), figure.reach(yaw));
                    if hidden >= 0.02 || reach >= 1.0 {
                        wrong.push(format!(
                            "{key} {held:?} {t} s at {yaw}: {hidden:.3} of the face, {reach:.3}"
                        ));
                    }
                }
            }
            looked_at.push((body, holds));
        }
    }
    assert!(looked_at.len() > b.pack.bodies.len(), "{looked_at:?}");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What the playtest saw (PLAY-A A-4, PLAY-C C-5), by the same measure: it can fail.
#[test]
fn the_worlds_armed_idles_do_hide_faces() {
    let b = bundle();
    let body = |key: &str| b.pack.bodies.iter().position(|b| b.key == key).unwrap();
    let hidden = |who: &str, prop: &str, clip: &str, yaw: f32| {
        b.figure(body(who), [Some(prop), None], (clip, 0.0))
            .face_hidden(yaw)
    };
    assert!(hidden("veteran", "crossbow", "aim", 20.0) > 0.1);
    assert!(hidden("whelp", "spear", "idle_spear", 0.0) > 0.1);
    assert!(hidden("sorceress", "staff", "idle", 28.0) > 0.1);
}

#[test]
fn every_weapon_of_the_content_has_a_stand_and_every_stand_its_clip() {
    let b = bundle();
    let items = gm_content::items::load_items(&assets().join("content")).expect("the items");
    let weapons = items.templates.iter().filter(|i| i.kind == "weapon");
    let mut stands = 0;
    for t in weapons.filter_map(|i| b.manifest.template(&i.id)) {
        for left in [None, Some("shield"), Some("tower_shield"), Some("focus")] {
            let stand = Stand::with(t.model.as_deref(), left)
                .unwrap_or_else(|| panic!("the {} has no stand", t.key));
            let clip = b.clips.clip(stand.clip).expect(stand.clip);
            assert!(stand.still.is_none_or(|(_, to)| to < clip.seconds()));
            stands += 1;
        }
    }
    assert!(stands >= 4 * 9, "{stands}");
    assert_eq!(Stand::with(None, Some("shield")), None);
}

#[test]
fn a_breath_goes_there_and_back_within_its_part_of_the_clip() {
    let (from, to) = RAISED.still.unwrap();
    assert_eq!(RAISED.at(0.0), from);
    assert!((RAISED.at(BREATH_S / 2.0) - to).abs() < 1e-3);
    assert!((RAISED.at(BREATH_S) - from).abs() < 1e-3);
    let mut last = from;
    for i in 1..600 {
        let at = RAISED.at(i as f32 / 60.0);
        assert!((from..=to).contains(&at) && (at - last).abs() < 0.01);
        last = at;
    }
    // A clip played whole runs on: the set wraps it.
    assert_eq!(FOLDED.at(7.0), 7.0);
}
