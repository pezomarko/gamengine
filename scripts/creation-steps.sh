# Sourced by the gates that make a character through the client's screens (check-screens.sh,
# check-items.sh, check-party.sh, check-look.sh, check-smithy.sh): the one place that knows the way through
# creation (docs/START.md 3, docs/CLIENT.md 4.3; crates/gm-client/src/front/). A change to
# those screens changes the lines here, and every gate with them.

# The UI script from the first step of creation to the character standing in the world:
# name, body (a key of assets/content/bodies.toml), its name on the screens, style (action |
# rpg | fps). Three steps, by the widgets' ids: who are you (the body picked, its name on
# the card), how do you play (the style picked), your name (typed, and said free by the
# hub before Begin is pressed). Begin makes the character with the body's own build and
# enters at once: the script ends in the game, in the start zone, and the account's list
# of characters is not shown on the way.
creation_steps() { # name, body, body's name, style
  cat <<EOS
wait screen create body
click #create.body.$2
expect #create.body.$2 picked
expect "$3"
click #create.next
wait screen create style
click #create.style.$4
expect #create.style.$4 picked
click #create.next
wait screen create name
field #create.name
type $1
expect "$1 is free."
click #create.begin
wait screen game
EOS
}
