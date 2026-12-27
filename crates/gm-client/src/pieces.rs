//! The fitting room of loose models (CONTENT.md 7.9): many pictures of many `.gmm` files from
//! one headless run, in the game's own renderer, in a map's light and beside the pack's own
//! models. `--headless --pieces FILE`: a picture a line,
//!
//! ```text
//! OUT.png eye=F,L,U,YAW,PITCH [stand=MODEL@F,L,YAW[,SCALE]]... [hold=FILE.gmm]
//! ```
//!
//! in units forward, left and up of where `--start` (or the map's start) stands a body's
//! feet, the yaws measured from its own; a pitch looks down. `MODEL` is a key of the scenery
//! pack or the path of a scenery `.gmm`. `hold` puts a prop's `.gmm` in the right hand of the
//! crowd's one body (`--crowd 1`), and that picture is measured from the body's feet, with
//! forward the way it faces: an eye at `110,0,40` with yaw 180 looks it in the face.

use std::collections::HashMap;
use std::path::PathBuf;

use glam::Vec3;
use gm_bsp::{Bsp, PropPost};
use gm_model::Model;

use crate::avatars::Avatars;
use crate::render::{Gpu, Renderer, view_proj};
use crate::{Error, Options};

struct Shot {
    out: PathBuf,
    /// Forward, left, up; yaw, pitch.
    eye: [f32; 5],
    /// The model, forward, left, yaw, scale.
    stand: Vec<(String, [f32; 4])>,
    hold: Option<String>,
}

fn numbers<const N: usize>(text: &str, last: f32) -> Result<[f32; N], String> {
    let mut out = [last; N];
    let mut n = 0;
    for (i, part) in text.split(',').enumerate() {
        *out.get_mut(i)
            .ok_or(format!("too many numbers in `{text}`"))? = part
            .trim()
            .parse()
            .map_err(|e| format!("`{part}` in `{text}`: {e}"))?;
        n = i + 1;
    }
    if n + 1 < N {
        return Err(format!("too few numbers in `{text}`"));
    }
    Ok(out)
}

fn shot(line: &str) -> Result<Shot, String> {
    let mut words = line.split_whitespace();
    let out = PathBuf::from(words.next().ok_or("an empty line")?);
    let (mut eye, mut stand, mut hold) = (None, Vec::new(), None);
    for word in words {
        let (what, value) = word
            .split_once('=')
            .ok_or(format!("`{word}`: what is it?"))?;
        match what {
            "eye" => eye = Some(numbers::<5>(value, 0.0)?),
            "stand" => {
                let (model, at) = value.rsplit_once('@').ok_or("stand=MODEL@F,L,YAW")?;
                stand.push((model.to_string(), numbers::<4>(at, 1.0)?));
            }
            "hold" => hold = Some(value.to_string()),
            _ => return Err(format!("`{what}` is not a word of a shot")),
        }
    }
    Ok(Shot {
        out,
        eye: eye.ok_or("a shot needs an eye")?,
        stand,
        hold,
    })
}

fn turned(yaw: f32, forward: f32, left: f32) -> Vec3 {
    let (s, c) = yaw.to_radians().sin_cos();
    Vec3::new(c * forward - s * left, s * forward + c * left, 0.0)
}

/// What the pictures are taken with: the headless run's own.
pub struct Studio<'a> {
    pub gpu: &'a Gpu,
    pub renderer: &'a mut Renderer,
    pub avatars: &'a mut Avatars,
    pub bsp: &'a Bsp,
    /// The content, which a frame's end may ask for a body's pictures.
    pub content: &'a mut crate::content::Content,
    pub target: &'a wgpu::Texture,
    /// The feet and the yaw of the body at the start.
    pub at: (Vec3, f32),
}

pub fn run(opts: &Options, book: &std::path::Path, s: &mut Studio<'_>) -> Result<(), Error> {
    let text = std::fs::read_to_string(book).map_err(|e| format!("{}: {e}", book.display()))?;
    let view = s
        .target
        .create_view(&wgpu::TextureViewDescriptor::default());
    let mut props: HashMap<String, usize> = HashMap::new();
    let mut taken = 0;
    for (n, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let shot = shot(line).map_err(|e| format!("{}:{}: {e}", book.display(), n + 1))?;
        s.avatars.crowd_prop = match &shot.hold {
            Some(file) => Some(match props.get(file) {
                Some(slot) => *slot,
                None => {
                    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
                    let model = Model::decode(&bytes).map_err(|e| format!("{file}: {e}"))?;
                    let slot = s.renderer.characters.add_model(s.gpu, &model);
                    props.insert(file.clone(), slot);
                    slot
                }
            }),
            None => None,
        };
        let held = shot.hold.as_ref().and(s.avatars.crowd_feet(0));
        let (feet, yaw) = held.unwrap_or(s.at);
        let things = shot
            .stand
            .iter()
            .map(|(model, [f, l, turn, scale])| PropPost {
                model: model.clone(),
                origin: feet + turned(yaw, *f, *l),
                yaw: yaw + turn,
                scale: *scale,
                detail: false,
                when: None,
            })
            .collect();
        s.renderer.scenery.stand(s.gpu, s.bsp, things);
        let [f, l, up, turn, pitch] = shot.eye;
        let camera = feet + turned(yaw, f, l) + Vec3::Z * up;
        // Twice: what a frame asks for (an avatar's texture) is there in the next.
        for frame in 0..2 {
            draw(
                opts,
                s,
                &view,
                (camera, yaw + turn, pitch),
                held.is_some(),
                frame,
            );
        }
        crate::shot::grab(s.gpu, s.target).write(s.gpu, &shot.out)?;
        taken += 1;
    }
    println!("pieces: {taken} pictures");
    Ok(())
}

fn draw(
    opts: &Options,
    s: &mut Studio<'_>,
    view: &wgpu::TextureView,
    (camera, yaw, pitch): (Vec3, f32, f32),
    body: bool,
    frame: usize,
) {
    let leaf = s.bsp.leaf_for_point(camera);
    let seen = (leaf != 0).then(|| s.bsp.visible_faces(leaf));
    s.renderer.set_visible_faces(s.gpu, seen.as_deref());
    let mut boxes = Vec::new();
    s.avatars.begin_frame();
    if body {
        let (time, dt) = (1.0 + frame as f32 / 60.0, 1.0 / 60.0);
        let characters = &s.renderer.characters;
        s.avatars.push_crowd(
            time,
            frame as u64,
            dt,
            camera,
            s.bsp,
            characters,
            &mut boxes,
        );
    }
    crate::fx::blobs(s.bsp, &s.avatars.shadows, camera, &mut s.renderer.fx);
    s.renderer.air_at(camera, f32::INFINITY);
    let (w, h) = (opts.width.max(1), opts.height.max(1));
    let vp = view_proj(camera, yaw, pitch, w as f32 / h as f32);
    s.renderer.hud.begin((w, h));
    s.renderer.render(s.gpu, view, vp, &boxes, &s.avatars.draws);
    s.avatars
        .end_frame(s.gpu, &mut s.renderer.characters, s.content);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shot_is_read_word_by_word() {
        let s = shot("a/b.png eye=-64,0,40,0,20 stand=barrel@0,-32,90 stand=/x/y@z.gmm@0,8,0,0.5")
            .expect("a shot");
        assert_eq!(s.out, PathBuf::from("a/b.png"));
        assert_eq!(s.eye, [-64.0, 0.0, 40.0, 0.0, 20.0]);
        assert_eq!(s.stand[0], ("barrel".into(), [0.0, -32.0, 90.0, 1.0]));
        assert_eq!(s.stand[1], ("/x/y@z.gmm".into(), [0.0, 8.0, 0.0, 0.5]));
        assert!(s.hold.is_none());
        for bad in [
            "",
            "a.png",
            "a.png eye=1,2",
            "a.png eye=0,0,0,0,0 stood=x@1,2,3",
        ] {
            assert!(shot(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn forward_and_left_turn_with_the_yaw() {
        assert!(turned(90.0, 10.0, 0.0).distance(Vec3::new(0.0, 10.0, 0.0)) < 1e-4);
        assert!(turned(90.0, 0.0, 10.0).distance(Vec3::new(-10.0, 0.0, 0.0)) < 1e-4);
    }
}
