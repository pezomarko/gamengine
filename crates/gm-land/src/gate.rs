//! A gate across a road that opens by the journey (docs/WORLD.md, "A gate that opens by the
//! journey"; the valley study's E5): a `gm_gate` of a land's places. While it is shut to a
//! character its bar is a wall to that character's body alone (`gm_core::collide::sweep_ward`),
//! in the zone's mover and in the client's prediction, both from the journey the hub reads;
//! its leaves are props whose `when` names the gate (`locked:<key>` the shut ones, `open:<key>`
//! the open ones), drawn by the client for the character who looks.

use gm_bsp::Entity;
use gm_core::collide::Aabb;

/// The most gates one land holds: a few watch posts.
pub const MAX_GATES: usize = 16;

/// A `gm_gate`: its key (what its leaves' `when` and its sentence, `said.gate_<key>`, name),
/// its bar (a box about its `origin` of its `size`: the road closed while it is shut), and the
/// trial whose pass opens it to a bound character (`needs`; none: being bound is enough).
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub key: String,
    pub bar: Aabb,
    pub needs: String,
}

impl Gate {
    /// Whether it is shut to a character that has passed `passed`: it opens to a bound one
    /// (the world opens at the Rite) that has its trial.
    pub fn shut_to(&self, passed: &[String], bound: bool) -> bool {
        !bound || !(self.needs.is_empty() || passed.contains(&self.needs))
    }
}

/// The `gm_gate`s among `places`, in their order. One without a key, an origin or a size of
/// some depth on every axis is left out.
pub fn gates_in(places: &[Entity]) -> Vec<Gate> {
    places
        .iter()
        .filter(|e| e.classname() == "gm_gate")
        .filter_map(|e| {
            let half = e.vec3("size").filter(|s| s.min_element() > 0.0)? * 0.5;
            let at = e.origin()?;
            Some(Gate {
                key: e.get("key").filter(|k| !k.is_empty())?.to_string(),
                bar: Aabb::new(at - half, at + half),
                needs: e.get("needs").unwrap_or("").to_string(),
            })
        })
        .take(MAX_GATES)
        .collect()
}

/// The bars of the gates shut to a character: the walls its body meets.
pub fn shut_bars(gates: &[Gate], passed: &[String], bound: bool) -> Vec<Aabb> {
    let shut = gates.iter().filter(|g| g.shut_to(passed, bound));
    shut.map(|g| g.bar).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use gm_bsp::entity::parse_entities;

    /// The valley's two (W6 4.4): the Narrows open to the bound, the West Pass to the bound
    /// that has passed `spring`; a row without a key or a size is no gate.
    #[test]
    fn a_gate_opens_to_the_bound_that_have_its_trial() {
        let places = parse_entities(
            r#"{ "classname" "gm_gate" "key" "narrows" "origin" "100 0 10" "size" "256 40 144" }
            { "classname" "gm_gate" "key" "pass" "needs" "spring" "origin" "0 500 0" "size" "30 256 144" }
            { "classname" "gm_gate" "origin" "0 0 0" "size" "8 8 8" }
            { "classname" "gm_gate" "key" "flat" "origin" "0 0 0" "size" "8 0 8" }"#,
        )
        .unwrap();
        let gates = gates_in(&places);
        assert_eq!(gates.len(), 2);
        assert_eq!(gates[0].bar.mins, Vec3::new(-28.0, -20.0, -62.0));
        let passed = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
        let shut = |passed: &[String], bound| {
            let keys = gates.iter().filter(|g| g.shut_to(passed, bound));
            keys.map(|g| g.key.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(shut(&[], false), ["narrows", "pass"]);
        assert_eq!(shut(&passed(&["spring"]), false), ["narrows", "pass"]);
        assert_eq!(shut(&passed(&["rite"]), true), ["pass"]);
        assert!(shut(&passed(&["rite", "spring"]), true).is_empty());
        assert_eq!(shut_bars(&gates, &passed(&["rite"]), true), [gates[1].bar]);
    }
}
