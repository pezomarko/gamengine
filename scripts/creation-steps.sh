# Sourced by the gates that make a character through the client's screens (check-screens.sh,
# check-items.sh, check-party.sh, check-look.sh, check-smithy.sh) or walk one through the
# dungeon (check-dungeon.sh, check-journey.sh): the one place that knows the way through
# creation (docs/START.md 3, docs/CLIENT.md 4.3; crates/gm-client/src/front/). A change to
# those screens changes the lines here, and every gate with them.

# The UI script from the first step of creation to the character standing in the world:
# name, body (a key of assets/content/bodies.toml), its name on the screens, style (action |
# rpg | fps). Three steps, by the widgets' ids: who are you (the body picked, its name on
# the card), how do you play (the style picked), your name (typed, and said free by the
# hub before Begin is pressed). Begin makes the character with the body's own build and
# enters at once: the script ends in the game, in the start zone, and the account's list
# of characters is not shown on the way.
#
# A man of one of the four bodies that have one (bodies.toml `man_of`, docs/BODIES.md 6.10)
# has no face of his own in the row: his woman's is pressed, then the switch over the body.
woman_of() { # body: her key, for a man; nothing for any other body
  awk -v k="\"$1\"" '$1=="[[body]]" {f=0} $1=="key" && $3==k {f=1} f && $1=="man_of" {gsub(/"/,"",$3); print $3; exit}' \
    "$(dirname "${BASH_SOURCE[0]}")/../assets/content/bodies.toml"
}

creation_steps() { # name, body, body's name, style
  local face; face="$(woman_of "$2")"
  cat <<EOS
wait screen create body
click #create.body.${face:-$2}
${face:+click #create.form.man
expect #create.form.man picked
}expect #create.body.${face:-$2} picked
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

# A character has passed the Yard (by its name; the hub's database, GM_TEST_DATABASE_URL):
# before it nothing leaves a character, and a stall, a trade and the tavern refuse it
# (docs/ECONOMY.md 9.2), and the dungeon's first room is shut to it (docs/START.md 5, "In
# order"). For a gate whose business is the stall, or the dungeon, and not the Yard.
past_the_yard() { # name
  local made
  made="$(psql "$GM_TEST_DATABASE_URL" -qAtc "insert into trials (character_id, trial, zone, secs) \
    select id, 'yard', 'gate', 0 from characters where name = '$1' \
    on conflict (character_id, trial) do update set zone = trials.zone returning 1" 2>&1)" || true
  [[ "$made" == 1 ]] || { echo "$1 was not taken past the Yard: ${made:-no such character}"; return 1; }
}
