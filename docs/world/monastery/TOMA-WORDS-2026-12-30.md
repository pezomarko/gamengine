# Brother Toma's questions: the words as written

2026-12-30 19:41 CET, card TB-218 (Monastery 29); amended 2026-12-30 20:55 after the tester's read
of the contract (three `do` lines, the closing line, `questsay` as a family). The contract is
`docs/START.md` 5, "Toma's questions, the contract"; the family and its rules are `docs/WORDS.md`
2.9, 4 and 6. The rows enter `assets/words/en.toml` with the card that builds the table (TB-219);
where that table and this page differ, the table is what the game says and this page is to be put
right.

## How they were checked

Against `assets/words/lint.toml` of this day, by a script of the team (not by `gm-tools words check`,
which knows no family `quest` yet): no banned term; printable ASCII only; no exclamation mark,
pipe or double space; no string starts in lower case; every placeholder is one the lint knows
(`{ability}`, `{cell}`, `{stage}`, `{name}`); and every string is inside its limit with each
placeholder filled at its longest (an ability's name 16, "Weapon skill", "The Antechamber",
"Glagolje"). The longest: 87 of 90 (`questsay.leap.ask`), 63 of 64 (`quest.toma_body.do`). The
team's tester ran the first text's 35 rows through the lint itself (`gm_words::lint::entry`): no
finding.

## What fills the placeholders

- `{ability}`: the name of the ability that sits in the asked cell in the character's own hands
  at the moment brother Toma speaks or the line is drawn (`ability.<key>.name`).
- `{cell}`: the cell's name (`cell.<key>.name`), at the head of the sentence only.
- `{stage}`: the name of the stage whose pass opens the question (`stage.<key>.name`).
- `{name}`: the letter's name (`quest.<key>.letter`).

## The limits to add to `lint.toml`

```toml
"quest.*.ask" = 90
"quest.*.do" = 64
"quest.*.letter" = 12
"questsay.*.ask" = 90
"questions.title" = 28
"questions.lit" = 60
"questions.state_*" = 64
"questions.*" = 90
```

## The rows

```toml
# Brother Toma's questions (docs/START.md 5, "Toma's questions, the contract").
# The family `quest`: the second name is a row of the pack's table of quests.
#   ask     what he says over his head (a person's line: 90)
#   do      the line under the objective (64)
#   letter  the name of the letter an answer lights

[quest.toma_attack]
ask = "What is {ability} worth if it lands on nothing? Land it on the Sparring Master."
do = "Land {ability}, your attack, on the Sparring Master."
letter = "Az"

[quest.toma_guard]
ask = "A blow you see coming is half a blow. Turn one of the master's with {ability}."
do = "Turn a blow of the Sparring Master's with {ability}."
letter = "Buki"

[quest.toma_body]
ask = "{ability} was yours before any weapon was. Do you know it? Show the master."
do = "Use {ability}, your body skill, as you fight the master."
letter = "Vidi"

[quest.toma_second]
ask = "The Yard gave you {ability}. Is a thing given a thing known? Use it and see."
do = "Use {ability}, your second move. A miss is no answer."
letter = "Glagolje"

[quest.toma_weapon]
ask = "Past the Gate your weapon has more to say. Will {ability} speak in the Dungeon?"
do = "Use {ability}, your weapon skill, in the Dungeon."
letter = "Dobro"

[quest.toma_signature]
ask = "The Rite woke {ability} in your weapon. Do you know what woke? Use it."
do = "Use {ability}, your signature. A miss is no answer."
letter = "Jest"

# His own sentence for an ability, in place of `ask`, where he has one: the key is the ability's.
# Optional rows: an ability that is renamed keeps its sentence ({ability} is its name), and one
# that leaves the content leaves its row behind without a fault (the lint's `Orphan` lets the
# family `questsay` be). A family, so that code can ask for a row by the ability's key.
[questsay.charge]
ask = "{ability}: is a wall a door, if you are heavy enough? Show the master."

[questsay.bellow]
ask = "{ability}: can a voice be a shield? Let the master hear yours."

[questsay.overhead]
ask = "{ability}: one blow, and meant. Show the master that you mean it."

[questsay.leap]
ask = "{ability}: is the blow that finds you gone not the best turned? Show the master."

[questsay.haste]
ask = "{ability}: time is the one coin all men spend. Spend yours before the master."

[questsay.purify]
ask = "{ability}: what clings to you can be washed off. Show the master how."

[questsay.dash]
ask = "{ability}: where is the blow, and where are you? Show the master."

[questsay.slip]
ask = "{ability}: can he strike what he cannot find? Show the master."

[questsay.kick]
ask = "{ability}: the oldest argument there is. Use it, and mean it."

# The journey's tab, the line at an answer, and what he says when he asks nothing.
[questions]
title = "Brother Toma's questions"
state_answered = "Answered: {name}"
state_later = "Asked after {stage}"
state_empty = "Empty in your hands: not asked"
lit = "{name} is lit in the cloister."
empty = "{cell}: nothing sits there in these hands. I will not ask."
later = "No more for now. I ask again after {stage}."
all = "Az, Buki, Vidi, Glagolje, Dobro, Jest. I, who know the letters, say that it is good."
```

## Notes for whoever changes them

- Every `do` line names the ability in the asked cell, because the answer is that cell's own use
  (START.md 5): `quest.toma_guard.do` takes the Guard's own name (Parry, Shield Wall, Block).
- The first three name the Sparring Master because the deed is done against him. A round of his
  done by other means (a companion's blow, a blow left by stepping out) is no answer, and no line
  here says that it is.
- "A miss is no answer." is the rule "used so that it tells" in five words, for an ability that
  deals damage of its own; any other answers when it has been carried through, and the line is
  still true of it.
- `questions.all` is the six letters' names and what the old sentence they make means. It is the
  only line of brother Toma's that is not his own. The names stand as names (capitals, commas), as
  the `letter` rows have them.
- `questsay` is a family (`[questsay.<ability's key>]` with `ask`), so that code can ask for a row
  by the ability's key; a flat section of fixed keys could not be reached that way.
- Brother Toma's and Sveti Ćiril's rows as people (`person.toma`, `person.ciril`: name, the form
  in a sentence, line, prompt, greeting) are written with the card that posts them (TB-216).
