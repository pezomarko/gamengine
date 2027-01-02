use super::*;
use gm_core::tick::TickRate;

/// TB-282: on the first spawn in the town the training dummy was the Sorceress, who stands in
/// for its frame, for the second or two its own look was on its way from the site. With the
/// pack, the looks and the bundle that ship: a body is in the scene only as itself.
#[test]
fn a_body_is_not_drawn_before_it_can_be_drawn_as_itself() {
    let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
    let pack = gm_content::load_dir(&assets.join("content"), TickRate::COMBAT).expect("the pack");
    let looks = gm_content::looks::Looks::load_dir(&assets.join("content")).expect("the looks");
    let mut c = Content::load(&assets);
    let dummy = pack.creatures.iter().find(|d| d.key == "dummy").unwrap();
    let frame = gm_model::rig::frame_index(dummy.build.frame);
    let stands_in = c.manifest.as_ref().unwrap().stand_in(frame).unwrap();
    assert_eq!(stands_in.key, "sorceress", "who it was drawn as");
    let in_dummy = Look {
        body: looks.prop_index("dummy"),
        ..Look::EMPTY
    };
    let waits = |c: &Content, look: Option<Look>, body: Option<u16>| {
        not_itself_yet(c, Some(&pack), &looks.props, look, (body, frame))
    };
    // The Sorceress is here (her player chose her on the selector).
    c.avatar_came("sorceress", Some(Some(3)));
    assert!(waits(&c, None, None), "the zone has not said its look");
    assert!(waits(&c, Some(in_dummy), None), "nobody asked for it yet");
    c.avatar_came("dummy", None);
    assert!(waits(&c, Some(in_dummy), None), "it is on its way");
    c.avatar_came("dummy", Some(Some(4)));
    assert!(!waits(&c, Some(in_dummy), None));
    // One that never comes is not waited for: what stands in is better than nobody.
    c.avatar_came("dummy", Some(None));
    assert!(!waits(&c, Some(in_dummy), None));
    // A player of another body of her frame waits for that body's look, not for hers.
    let elder = pack.bodies.iter().position(|b| b.key == "elder");
    let elder = elder.map(|i| i as u16);
    assert!(waits(&c, Some(Look::EMPTY), elder));
    c.avatar_came("elder", Some(Some(5)));
    assert!(!waits(&c, Some(Look::EMPTY), elder));
    // And without a bundle there is nothing to wait for: everybody is a mannequin.
    let none = Content::none("no bundle");
    assert!(!waits(&none, Some(in_dummy), elder));
}
