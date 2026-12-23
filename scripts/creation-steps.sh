# Sourced by the gates that make a character through the client's screens (check-screens.sh,
# check-items.sh, check-party.sh, check-look.sh, check-smithy.sh): the one place that knows the way through
# creation (docs/BODIES.md 3.5 and 6.7; crates/gm-client/src/front.rs, character.rs). A change
# to those screens changes the lines here, and every gate with them.

# The UI script from the screen of bodies to the character standing in the list: name, body
# (a key of assets/content/bodies.toml), its name on the screens, mode (action | rpg | fps).
# Create opens only when all thirty points are placed (BODIES.md 6.7, MATRIX.md 20), so the
# script reads that it is shut before it takes the suggested spread.
creation_steps() { # name, body, body's name, mode
  cat <<EOS
wait screen new character
field name
type $1
click $2
expect "$3  |  "
click Next
wait screen new build
expect "$1, $3"
click "mode $4"
expect "mode $4: on"
expect "30 points still to place"
expect "Create (off: place every point first)"
click "Suggested spread"
expect "attributes   0 of 30 points to place"
click Create
wait screen characters
expect "$1"
expect "$3  |  "
expect "not yet in the world"
EOS
}
