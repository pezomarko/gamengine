//! Scenery ingestion (CONTENT.md 14) on the repository's own models: what the pipeline
//! bakes is accepted under its class and built to the committed bytes, and what is over a
//! class or is no scenery file is refused with the reason.

use std::path::PathBuf;

use gm_ingest::scenery::{Class, bounds, ingest_scenery};
use gm_ingest::synth;
use gm_model::{Model, limits};

const BASE: Class = Class { hero: false };
const HERO: Class = Class { hero: true };

fn assets() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn source(key: &str) -> Vec<u8> {
    std::fs::read(assets().join(format!("scenery/src/{key}.glb"))).unwrap()
}

fn built(name: &str) -> Vec<u8> {
    std::fs::read(assets().join(format!("built/content/world/scenery/{name}"))).unwrap()
}

#[test]
fn the_barrel_is_scenery_of_the_base_class_and_builds_to_the_committed_bytes() {
    let (report, ingested) = ingest_scenery(&source("barrel"), BASE);
    assert!(report.ok, "{:?}", report.violations);
    let i = ingested.unwrap();
    assert_eq!(report.frame, "scenery");
    assert_eq!(report.facts.triangles, 824);
    assert_eq!(report.facts.texture, [256, 256]);
    assert!(!report.facts.cutout);
    let m = &i.model;
    assert!(m.is_scenery() && !m.is_prop() && !m.is_overlay());
    assert_eq!(Model::decode(&i.gmm).unwrap(), *m);
    // It stands on its origin, in the map's units: a barrel 0.7 m across and 0.9 m high.
    let b = bounds(m);
    assert!(b.min[2].abs() < 0.05, "{b:?}");
    assert!((28.0..29.5).contains(&b.max[2]), "{b:?}");
    for k in 0..2 {
        assert!((10.5..12.0).contains(&b.max[k]) && (-12.0..-10.5).contains(&b.min[k]));
    }
    // The same bytes every time, and the bytes in the repository; the ETC2 variant too.
    let again = ingest_scenery(&source("barrel"), BASE).1.unwrap();
    assert_eq!(again.gmm, i.gmm);
    assert_eq!(i.gmm, built("barrel.gmm"));
    assert_eq!(i.etc.as_deref(), Some(&built("barrel.etc.gmm")[..]));
    assert!(i.gmm.len() <= limits::SCENERY_MAX_FILE_BYTES);
    // A base model is a hero model too: the class is a ceiling.
    assert_eq!(
        ingest_scenery(&source("barrel"), HERO).1.unwrap().gmm,
        i.gmm
    );
}

#[test]
fn a_pine_is_a_cutout_taller_than_any_prop_and_has_no_etc2_variant() {
    let (report, ingested) = ingest_scenery(&source("pine_a"), BASE);
    assert!(report.ok, "{:?}", report.violations);
    let i = ingested.unwrap();
    assert!(report.facts.cutout && i.model.cutout() && i.model.is_scenery());
    assert!(i.etc.is_none(), "ETC2 RGB8 carries no cutout");
    let b = bounds(&i.model);
    assert!(b.max[2] > 2.0 * limits::PROP_MAX_EXTENT && b.max[2] <= limits::MAX_EXTENT);
    // The trunk's foot is the origin: the crown reaches further to one side than the other.
    assert!(
        b.min[2].abs() < 0.05 && b.min[0] < -64.0 && b.max[0] > 64.0,
        "{b:?}"
    );
    assert_eq!(i.gmm, built("pine_a.gmm"));
}

#[test]
fn a_hero_model_is_refused_as_a_base_one_with_the_reason() {
    // The weapon stand: 2,955 triangles and a 512 atlas.
    let (report, ingested) = ingest_scenery(&source("weapon_stand"), BASE);
    assert!(!report.ok && ingested.is_none());
    let said = report.violations.join("\n");
    assert!(said.contains("triangles; the budget is 1500"), "{said}");
    assert!(said.contains("the atlas is 512 x 512"), "{said}");
    let (report, ingested) = ingest_scenery(&source("weapon_stand"), HERO);
    assert!(report.ok, "{:?}", report.violations);
    let i = ingested.unwrap();
    assert_eq!(report.facts.texture, [512, 512]);
    assert!(i.model.triangles() <= limits::SCENERY_HERO_MAX_TRIANGLES);
    assert_eq!(i.gmm, built("weapon_stand.gmm"));
}

#[test]
fn what_is_not_a_scenery_file_is_refused_and_nothing_panics() {
    for junk in [&b""[..], b"glTF", b"not a model at all", &[0u8; 64]] {
        let (report, ingested) = ingest_scenery(junk, HERO);
        assert!(!report.ok && ingested.is_none() && !report.violations.is_empty());
    }
    // A held prop of flat colours: its swatch strip is no baked atlas.
    let sword = synth::sword_prop(0.85).build();
    let (report, ingested) = ingest_scenery(&sword, BASE);
    assert!(!report.ok && ingested.is_none());
    assert!(report.violations.iter().any(|v| v.contains("the atlas is")));
    // A truncated file of the repository's own.
    let barrel = source("barrel");
    let (report, ingested) = ingest_scenery(&barrel[..barrel.len() / 2], BASE);
    assert!(!report.ok && ingested.is_none());
}
