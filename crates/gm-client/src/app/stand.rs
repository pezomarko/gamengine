//! How a body stands with its weapon on the screens before the game (LOOK.md 5, CLIENT.md
//! 4.2): which clip of the shared set (MODELS.md 9.1), and between which turns it sways.
//! In the world a hand that holds something plays the armed idle of what it holds, and is
//! seen from behind and from thirty feet away. Here it is looked at for a minute from the
//! front, and those stances put an open hand beside a hilt, an axe's end before a chest, a
//! crossbow and a spear's shaft before a face (the hands have no fingers to close: one
//! bone, modelled flat). So a screen picks, of the same clips, one whose arms close round
//! what they hold. It changes no clip and no grip, and nothing that a zone draws.

/// A clip to stand in, and the turns to be seen from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stand {
    /// The clip's key in the shared set.
    pub(super) clip: &'static str,
    /// The seconds of it that are played, there and back, once in `BREATH_S`: a talker's
    /// hands are still for a part of his talk. `None` plays the clip round as it is.
    still: Option<(f32, f32)>,
    /// The body's yaws at the ends of its sway, the first where it begins.
    pub(super) sway: (f32, f32),
}

/// One breath of a stance that is a part of a clip, in seconds.
const BREATH_S: f32 = 5.0;

/// The sway of a body whose weapon asks for no other: from the three quarters in which the
/// weapon arm (`-Y`, the screen's left) is the nearer one, past the full front, to as far
/// as no weapon comes before the face.
pub(super) const SWAY: (f32, f32) = (28.0, -20.0);

/// The arms folded over the haft: a great axe's head over the right shoulder, a spear's
/// point and a musket's barrel over the left.
const FOLDED: Stand = Stand {
    clip: "arms_folded",
    still: None,
    sway: SWAY,
};

/// The forearms raised before the belt, the right fist round the hilt, the weapon upright
/// beside the head; what the left arm carries is before the chest. Of the talk only the
/// part in which the hands rest.
const RAISED: Stand = Stand {
    clip: "talk",
    still: Some((0.8, 1.15)),
    sway: SWAY,
};

/// The same for a bow, seen from its string's side: from the other the string crosses the
/// face.
const BOW: Stand = Stand {
    sway: (-36.0, 0.0),
    ..RAISED
};

/// The arms at the sides: a crossbow or a pistol hangs from the hand, its muzzle down.
const HANGING: Stand = Stand {
    clip: "idle",
    still: None,
    sway: SWAY,
};

impl Stand {
    /// How a body stands with these props in its right hand and in its left, by their keys;
    /// `None` for empty hands and for a thing nobody has looked at here: it stands as the
    /// world has it.
    pub(super) fn with(right: Option<&str>, left: Option<&str>) -> Option<Stand> {
        let stand = match right? {
            "greataxe" | "warhammer" | "scythe" | "maul" | "spear" | "musket" => FOLDED,
            "sword" | "practice_sword" | "katana" | "axe" | "mace" | "hammer" | "dagger"
            | "greatsword" | "claymore" | "staff" | "thorn_staff" | "wand" => RAISED,
            "bow" => BOW,
            "crossbow" | "pistol" => HANGING,
            _ => return None,
        };
        // Folded arms have no room for a shield, and a tower shield raised before the chest
        // is raised before the face.
        let hangs = match left {
            Some("tower_shield") => true,
            Some(_) => stand.clip == FOLDED.clip,
            None => false,
        };
        Some(if hangs { HANGING } else { stand })
    }

    /// Where in the clip it is, `t` seconds after it was first shown.
    pub(super) fn at(&self, t: f32) -> f32 {
        self.still.map_or(t, |(from, to)| {
            from + (to - from) * (0.5 - 0.5 * (t / BREATH_S * std::f32::consts::TAU).cos())
        })
    }
}

#[cfg(test)]
mod tests;
