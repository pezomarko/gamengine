# The bestiary (story content 1, v0)

Every creature of the first book: what it is, where it stands and why, how it fights, and
the one thing a player has to find out to beat it. It fills the roster of `../HOSTS.md` 3
to 15, posts it on the lands of `../LAND.md`, and adds what lives in and on the buried
Giants (`../FLOOD.md`). Lords and apexes (ranks VI and VII) have a short entry here and
their fight in `BOSSES.md`.

Status (2026-12-24): v0, the content lead's. Nothing is built but the seven creatures marked
*exists*, which are kept as they are and given a place in the story. The director's rulings
of 2026-12-24 are followed where the chapters still say otherwise: Zvonimir is the traitor
and the Faithless are his men; the king is Petar Svacic; God made every people and creature;
nobody says what the vileness was; the fairies are vilas; a true Giant is a place.

Second round (2026-12-25): re-read end to end against BOSSES.md, PEOPLE.md and QUESTS.md.
Posts, answers and years were brought in step where the later files had moved on; INDEX.md
lists each change.

2026-12-26, Josip's seventh instruction (`../ENEMY.md`): the Pit is the army of the fallen
angels (section 5), and the cross-bearers are the pope's Templars, a host of men with ranks
in `../HOSTS.md` and no entry here yet (section 15).

## How to read an entry

    ### Name                       what one sees, three words at most, plain letters
    `key` · *the land's word* · host and rank · frame · elements · health
    - Post.    where it stands, and why there
    - Fights.  ability keys of assets/content/abilities.toml, or new ones (list below)
    - Answer.  what a player must find out
    - Line. / Tip.   the two strings for the words table, 90 characters at most
    - Lore.    two or three sentences
    - Look.    what tells it apart at a glance
    - New.     what must be made that does not exist yet

- **Strings.** Everything in straight double quotes is a string for the words table and has
  passed its rules (ASCII, the length limits, the banned words, no exclamation mark). The
  word in italics is the land's own and is lore, not a string.
- **Rank** says what a fight takes (HOSTS.md 2) and is never a level. Proposed health: I 40
  to 70; II 100 to 160; III 90 to 220; IV 300 to 600; V 1,200 to 2,000 (the Warden is 1,500
  at might 2.0); VI 2,500 to 4,000; VII up to 6,000 a body.
- **Bodies.** There are four frames and no fifth. A creature drawn larger is still one of
  the four (the Warden's scale is 1.3). Whatever is too big for one body is several bodies
  in one fight: a hydra is its heads, a dragon is head, claws and tail, the kraken is its
  arms. No body has more than 6,000 health.
- **Short kin.** No true Giant walks. Every giant in this file (ogre, troll, cyclops, sea
  giant) is of the short kin, four or five metres. A titan is a thing made in a Giant's
  image. A Giant of the Making is ground to fight on.
- **Standing again.** Every creature stands again at its post, because Nav is shut since the
  traitor's curse. Only bosses drop anything (PLAN.md 0).
- **Post.** No creature wanders for the sake of it. A pack is one fight; it is named by its
  post, and it has a reason to be there that a player can learn.
- **New.** The body words are: *re-dress* (the man's body that exists, with new clothes and
  head: the cheapest), *small body*, *big body*, *four legs*, *wings*, *serpent*, *many
  legs*, *shapeless*, *rider* (two bodies, one on the other). INDEX.md counts them.

### New abilities used in this file

Most are used by several creatures, and a few by one creature and its boss; INDEX.md has
the count. Names fit the table's 16.

| Key | Name | What it does |
|---|---|---|
| `bite` | Bite | A beast's quick blow: Dagger's numbers, no chain. |
| `claw` | Claw | A raking blow: Axe's numbers; the third leaves Bleeding. |
| `howl` | Howl | Calls the pack: every packmate in hearing joins the fight. Can be interrupted. |
| `horn_call` | Horn Call | A held call that brings the next post's pack unless interrupted. |
| `swoop` | Swoop | Leaves the ground, cannot be struck for a breath, lands on a marked spot. |
| `stone_gaze` | Stone Gaze | A held look down a marked line: who faces it is Rooted long and Exposed. Turning away ends it. |
| `ill_look` | Ill Look | A held look at one target: Weakened and Silenced while sight holds. |
| `siren_song` | Siren Song | Hearers walk to the singer until she is interrupted or Silenced. |
| `screech` | Screech | A cone that Staggers and interrupts. |
| `blood_drink` | Blood Drink | A seize that heals the drinker by what it takes. A stagger breaks it. |
| `rise_again` | Rise Again | Passive: felled, it stands once more after a count, unless the entry's condition is met. |
| `raise_dead` | Raise Dead | Stands up the fallen of its own side nearby. Can be interrupted. |
| `snare` | Snare | A thrown net: Rooted until an ally cuts it or it burns. |
| `dragon_breath` | Dragon Breath | A long cone of the dragon's element, shown on the ground first. |
| `tail_sweep` | Tail Sweep | Knocks down whoever stands behind it. |
| `burrow` | Burrow | Goes under and comes up at a marked spot; cannot be hit while under. |
| `hail` | Hailstorm | Marked circles fall over a wide ground for a while. |
| `thunderbolt` | Thunderbolt | A marked spot, a count, a heavy strike that Shocks and jumps to who stands close. |
| `grasp` | Grasp | Seizes one target: Rooted and squeezed until the holder is Staggered. |
| `fairy_ring` | Fairy Ring | A ring on the ground: who stands in it dances and cannot act until struck or pulled out. |
| `hot_chain` | Hot Chain | A thrown chain: pulls one target to the thrower and leaves Burning. |
| `night_weight` | Night Weight | Sits on one target: Knocked Down and drained until another strikes the sitter. |
| `fever` | Fever | A sickness that lingers and passes to who stands close: Weakened, slowly hurt, until purified. |
| `murk` | Murk | A cloud of ink, mud or flour: those inside see no farther than arm's reach. |
| `sea_fire` | Sea Fire | Fire that burns on water: a pool of Burning that spreads over wet ground. |
| `unsaying` | Unsaying | A held chant: takes one learned ability from a target for a while. Can be interrupted. |
| `trample` | Trample | A run down a marked lane: knocks down all in it. |

## 1. The Yard (Pomer)

### Training Dummy
`dummy` · *lutka* · no host · colossus, standing still · ground · 500 · *exists*
- **Post.** The Training Dummies in the Yard: inside the monastery's wall in Monastery Valley since 2026-12-30 (inside Pomer's south gate before). Whoever walks in is taught.
- **Fights.** It does not.
- **Answer.** None. It is there to be hit.
- **Line.** "It does not hit back. The numbers above it are your damage."
- **Tip.** None; it kills nobody.
- **Lore.** Straw, a post and an old mail shirt of the host's. The Yard's men dress them in the traitor's colours and say nothing about it.
- **Look.** A post with arms; a dented helm; blue and gold rags.
- **New.** Nothing.

### Sparring Master
`yard_master` · *satnik* · the king's host · striker · no element · 30 · *exists*
- **Post.** The three places of the Sparring Ring. Hranimir the satnik, who taught the king, stands at the first; his under-captains Borna and Gojslav stand at the others (PEOPLE.md).
- **Fights.** `drill`, `kick`. Slowly, on purpose.
- **Answer.** Hold the guard, or tap it just before the blow lands.
- **Line.** "Teaches the guard. He swings slowly, on purpose: you can see every blow coming."
- **Tip.** "His swing is slow. Hold your guard, or tap it just before the blow lands."
- **Lore.** Each of the three lost something at the Five Churches in 1089 and does not say what. They teach the parry first, because a traitor's own weapon cuts him when it is turned.
- **Look.** A grey-haired man in a padded coat with a blunt sword.
- **New.** Nothing. Three names for the three places.

## 2. The Faithless (*Nevjernici*) · HOSTS.md 3

The traitor's men: those who swore with Zvonimir to the foreign king and took the gold. The
people's oath says what happens to its breaker: he turns yellow as gold, his own weapon cuts
him, and the earth will not take him. All three are true of these, and all three can be
seen. **The gold shows**: a hireling is yellow at the fingertips, a sworn man to the wrists,
a champion nearly all, and each of the Five Hands has one hand of solid gold, the one he
set to the bargain. They hide their faces, and they pull up the stones so that nobody
else can swear either. **His own weapon cuts him**: from rank IV up, a parried blow wounds the man who
struck it. **The earth will not take him**: they stand again. In the people's law the word
for treason is *nevjera*, and that is what the host is called.

### Cutthroat
`cutthroat` · *nožar* · the Faithless, rank I · infiltrator · air · 60 · *exists*
- **Post.** In threes: the Undercroft's Hall (built). In the Vale, at night, at the boundary stones, which they are paid to pull up. Beside a Gilded, a paymaster or a lookout wherever the Faithless keep a place: the toll bridge on the Stake Road, the High Street and the Cistern at Mirine, the Ridge road in the Quarry Hills, the counting hall on the Unsworn Shore.
- **Fights.** `dagger`, `throwing_knife`, `dash`.
- **Answer.** Three at once is too many for one. Put a wall behind you, or stay with the squad.
- **Line.** "Fast and fragile. They come three at a time and throw knives."
- **Tip.** "Three at once is too many. Stay with your squad and drop them one at a time."
- **Lore.** Hirelings. They swore nothing and so broke nothing; they only took the pay, which is why the yellow has reached no farther than their fingers. Most were hungry before they were wicked.
- **Look.** Thin, hooded, grey; yellow fingertips on the knife.
- **New.** Nothing.

### Lookout
`lookout` · *uhoda* · the Faithless, rank I · infiltrator · air · 40
- **Post.** Alone and high, above a pack: a vineyard hut's roof in the Vale, a lying column in the Quarry Hills, an arch at Mirine. He is posted to be seen too late. Two watch the counting hall on the Unsworn Shore (PM-B31).
- **Fights.** `bow`, `slip`, `horn_call`.
- **Answer.** Look up before stepping in. Reach him or break the call, and the pack below fights alone.
- **Line.** "Watches the road from a height. Blows a horn when he sees you."
- **Tip.** "Look up first. Stop the horn and the men below get no help."
- **Lore.** The traitor kept watchers on his own people before he kept them on his enemies. The horns are the host's own, taken from the dead of 1089.
- **Look.** A man lying flat on a roof with a curved horn; the horn's brass catches the light.
- **New.** Re-dress; `horn_call`.

### Sentinel
`sentinel` · *stražar* · the Faithless, rank II · striker · water · 120 · *exists*
- **Post.** The doors of the Undercroft's Hall, where the row is built and none is posted yet; the sluice of the Black Mill; every bridge where the Faithless take toll.
- **Fights.** `sword`, `crossbow`, `parry`, `overhead`, `dash`.
- **Answer.** It parries what it sees coming. Wait out its heavy blow and strike after.
- **Line.** "A guard with a sword and a crossbow. It parries."
- **Tip.** "It parries what it sees coming. Strike after its swing, not during."
- **Lore.** A sworn man of the traitor's guard: he put his hands between a foreign lord's and was paid for it. The hands went yellow that winter.
- **Look.** Mail, a blue surcoat with the badge cut out, hands the colour of old brass.
- **New.** Nothing.

### Slaver
`slaver` · *robar* · the Faithless, rank II · striker · ground · 130
- **Post.** With a line of roped captives: the night road to the Cistern at Mirine; the reed channels of the Saltmarsh, where the dog-heads hand people over.
- **Fights.** `mace`, `kick`, `snare`. He stuns and takes; he does not kill what he can sell.
- **Answer.** He nets one and drags. Cut the net at once: any blade on it frees your friend. Then the captives have to be walked home.
- **Line.** "Takes people alive for the market. Nets one of you and drags."
- **Tip.** "Cut the net off your friend at once. He cannot fight and pull together."
- **Lore.** The traitor swore before the legate to forbid the sale of men. He swore many things. His men sell the people of the Vale to the dead city and the corsairs' ships.
- **Look.** A net over one shoulder, a short mace, a string of keys; never the first to step forward.
- **New.** Re-dress; `snare`; captives who follow when freed.

### Shield-bearer
`shieldbearer` · *štitonoša* · the Faithless, rank III · striker · ground · 160 · *exists*
- **Post.** The Undercroft's Gate, alone (built).
- **Fights.** `mace`, `shield_bash`, `shield_wall`.
- **Answer.** The shield covers only its front.
- **Line.** "Holds the Gate behind a shield. Blows from the front do little."
- **Tip.** "The shield only covers its front. Get behind it, or hit while it swings."
- **Lore.** Shield-bearer was an office of the court. This one held the shield over the traitor while he swore, and holds a gate for him still. The king's shield-bearer now, Trpislav, wants the shield back and the man left where he falls.
- **Look.** A tower shield with the old royal chequer scraped off; yellow to the elbows.
- **New.** Nothing.

### Venomer
`venomer` · *trovač* · the Faithless, rank III · caster · grass · 50 · *exists*
- **Post.** Behind the line in the Undercroft's Antechamber (built); the loft of the Black Mill.
- **Fights.** `venom_thorn`, `kick`.
- **Answer.** Frail, and always behind somebody. Reach it first, and wash the wounds off before they add up.
- **Line.** "Spits thorns whose wounds keep bleeding."
- **Tip.** "The bleeding killed you, not the thorn. Wash it off at the shrine before wounds add up."
- **Lore.** A court keeps tasters, and tasters know poisons. These are what the traitor's tasters turned their knowledge to when their lord was dead and nobody else would feed them.
- **Look.** A blowpipe of elder wood, green-stained lips, a satchel of thorns.
- **New.** Nothing.

### Scraper
`scraper` · *strugač* · the Faithless, rank III · caster · ground · 90
- **Post.** Wherever a name is cut in stone: boundary marks, church doors, graves. One works by night at Buga's stone in the vineyard with pumice and a chisel; cutthroats guard him. A gang of them is in the Sump with wet clay, inside a ring of braziers (the Ninety-nine, BOSSES.md).
- **Fights.** `stone_throw`, `slip`, `unsaying`.
- **Answer.** The Unsaying is a held chant. Break it with a kick, a spark or a thunderclap; if it lands, what he took comes back after a while.
- **Line.** "Scrapes names off stone. What he unsays, you cannot do for a while."
- **Tip.** "Break his chant with a kick or a spark. Watch his lips, not his hands."
- **Lore.** Journeymen of the Black School, lent to the Faithless. A stone with no name on it holds no oath, so they go from stone to stone. Under Pomer there is a wall where something far older was scraped off the same way.
- **Look.** Stone dust to the elbows, a chisel, a bag of pumice, lips always moving.
- **New.** Re-dress; `unsaying`.

### The Gilded
`gilded` · *pozlaćeni* · the Faithless, rank IV · colossus · ground · 450, might 1.4
- **Post.** One at each place the Faithless mean to keep: the Black Mill's wheel-house, the toll bridge on the Stake Road, the High Street of Mirine before the Prefect's House. Four of their shades stand in the Purse's church at the Five Churches (FC-D4).
- **Fights.** `warhammer`, `overhead`, `fortify`, `stomp`.
- **Answer.** Blades slide off the gold. Parry his heavy blow: his own weapon turns and cuts him, and the wound is flesh. Strike there.
- **Line.** "A sworn traitor, more gold than man. Blades slide off the gold."
- **Tip.** "Parry his heavy blow and his own weapon cuts him. Strike where it bleeds."
- **Lore.** One of those who took the most. The gold has reached his chest; he is slow, he does not tire and he does not eat. He would give all of it back, and nobody is left to take it.
- **Look.** A big man in half a harness; the bare half is dull gold with a man's veins in it.
- **New.** Big body (the Warden's will do, gilded); the rule that a parried blow wounds a sworn Faithless.

### Paymaster
`paymaster` · *rizničar* · the Faithless, rank IV · caster · fire · 300
- **Post.** In the middle of any large pack of hirelings, by the pay-chest: the Robbers' Wood on pay night, the Market of Men, the Ridge road where he buys the Horde's goodwill. One sits at the counting in the hall on the Unsworn Shore, where the Purse pays the hooded (PM-B31).
- **Fights.** `crossbow`, `slip`, `war_standard`, `tail_wind`. Men near the chest take less and move faster.
- **Answer.** The men fight for pay. Fell him, or kick the chest over, and the hirelings of rank I run for the coin and home.
- **Line.** "Carries the foreign pay-chest. Men fight hard beside it."
- **Tip.** "Go for him and the chest. Unpaid men remember they have homes."
- **Lore.** The gold still comes, eight years after the man who sold the kingdom for it. Nobody in Pomer can say by which road. The paymasters know, and each knows only his own stage of it.
- **Look.** A clerk's gown over mail, a chest on a strap, gold to the wrists and at the teeth.
- **New.** Re-dress; a chest that can be overturned; hirelings that flee.

### The Warden
`warden` · *čuvar* · the Faithless, rank V · colossus · ground · 1,500, might 2.0 · *exists*
- **Post.** The Warden's Chamber, in front of the block the valley church's altar was cut from (built; "the first stone" until 2026-12-30, when the Undercroft was under Pomer).
- **Fights.** `maul`, `stone_throw`, `quake`, `stomp`.
- **Answer.** Leave the ring on the ground before it bursts.
- **Line.** "The dungeon's keeper. Enormous, slow, and the ground shakes where it points."
- **Tip.** "When a ring appears on the ground, leave it. The Quake lands a moment later."
- **Lore.** Keeper of the vault under Pomer. He opened it for the traitor's men, who took out what the kingdom paid the foreign lords with. The earth will not take him, so he stands on it, in front of the stone he was set to keep. Fight in BOSSES.md.
- **Look.** Half again a man's height, a maul, a ring of keys grown into a golden fist.
- **New.** Nothing.

### Market-master
`market_master` · *tržnik* · the Faithless, rank V · striker · water · 1,400, might 1.8
- **Post.** The Market of Men, on the dry bed of the Cistern under Mirine, by lamplight.
- **Fights.** `mace`, `snare`, `charge`, `bellow`; he opens the sluice.
- **Answer.** Free the chained while he is held. Each freed captive shuts one sluice. Fight in BOSSES.md.
- **Line.** "Sells people by lamplight in the old cistern. Keeps the keys himself."
- **Tip.** "Free the chained while you fight. He cannot watch you and them."
- **Lore.** The traitor's oath to the legate forbade this trade, and his own market-master runs it. He sells to the dead Prefect's household, who still need servants, and to Vala.
- **Look.** A fat man in a wet cloak, lamp on a pole, keys at the belt, gold to the shoulders.
- **New.** Re-dress; a room that floods by stages.

### The Seal
`hand_seal` · *Pečat* · the Faithless, rank VI · striker · grass · 3,000 · one of the Five Hands
- **Post.** The Black Mill in Monastery Valley; its last room is the Jaw of the Sleeper.
- **Line.** "Stanimir the miller. He pressed the kingdom's seal on the bargain."
- **Tip.** "By night he is a wolf and thorn holds him. By day he is a miller. Come by night."
- **Lore.** Stanimir of the Lasnicici kept the kingdom's seal, and his price was the Vale's mills. He has the seal still. A Kept of the Black School gave him a face to wear by day, for one kinsman's blood each new moon. Fight in BOSSES.md.
- **Look.** A floury miller with one golden hand; at night a grey wolf with one golden forepaw.
- **New.** Two shapes (man, wolf: four legs).

### The Ford
`hand_ford` · *Brod* · the Faithless, rank VI · colossus · water · 3,200 · one of the Five Hands
- **Post.** The Sunken Court in the Saltmarsh, a buried house whose upper windows are its doors.
- **Line.** "Drzivoj of the salt. He showed the foreign host where to cross."
- **Tip.** "He cannot drown and cannot leave the water. Break his pot, then fight him dry."
- **Lore.** Drzivoj of the Polecici sold the crossings, and his price was the salt toll. He carried off the sceptre, which says whose the roads and the fords are. A water-man holds his soul under a pot, so he cannot drown; he has opened the sea-gate so that the lagoon rises and he can walk farther each month. Fight in BOSSES.md.
- **Look.** Bloated, barnacled, a sceptre in a golden hand that will not open.
- **New.** Big body; water that rises and falls in a fight.

### The Pen
`hand_pen` · *Pero* · the Faithless, rank VI · caster · electric · 2,800 · one of the Five Hands
- **Post.** The Prefect's House in Mirine, as steward to a governor five hundred years dead.
- **Line.** "Sudislav the judge. He wrote the bargain in letters the people cannot read."
- **Tip.** "Every sentence he reads comes true on the ground. Read the marks and step out."
- **Lore.** Sudislav of the Kukari, law-men, drew up the charter in Latin and was paid with a judge's seat for life, which he has not been allowed to leave. He has the charter. He buys the Prefect's servants at the Market of Men. Fight in BOSSES.md.
- **Look.** A lean judge in a dead empire's steward's chain; the writing hand is gold and still writes.
- **New.** Re-dress; marked-ground blows read aloud before they land.

### The Purse
`hand_purse` · *Kesa* · the Faithless, rank VI · infiltrator · fire · 2,600 · one of the Five Hands
- **Post.** The Brass Caves on the Unsworn Shore, as the property of the ifrit Rangaros.
- **Line.** "Pribigoj of the ships. He counted the gold, and kept some."
- **Tip.** "He is owned. Strike him and his owner answers. Deal with the owner first."
- **Lore.** Pribigoj of the Kacici counted out the foreign gold. He took the banner the legate gave and bought passage south with it. The price was more than he had. He sold the one thing left, and a binder's ifrit holds the deed. Fight in BOSSES.md.
- **Look.** A quick man in a brass collar; the counting hand is gold and shackled to his belt.
- **New.** Re-dress; a body that cannot be hurt while another lives.

### The Witness
`hand_witness` · *Svjedok* · the Faithless, rank VI · caster · ground · 3,400 · one of the Five Hands
- **Post.** The Pit's Mouth, under the Maze in the Ponor.
- **Line.** "Vitomisl. He stood witness to the bargain, and he took the crown."
- **Tip.** "He carries his face in his hands. Make him drop it."
- **Lore.** Vitomisl of the Lapcani stood witness to the bargain and carried the crown off the field in 1089, the one the traitor took from a foreign hand. He went down to ask the Lame One for a face he could show. He was given it, to carry. Fight in BOSSES.md.
- **Look.** A tall man with a smooth blank head, holding his own face before it like a mask, in a golden hand.
- **New.** Re-dress with a blank head; a carried face that is its own body.

### Nemir the Voice
`nemir` · *Glas* · the Faithless, rank VII · caster · air · 6,000 · one of a kind
- **Post.** The School at the Five Churches, which has no door by day. Twelve go in.
- **Line.** "He spoke the bargain aloud, in a tongue the people did not have."
- **Tip.** "What he unsays, another of the twelve must say. Nobody wins this alone."
- **Lore.** The traitor's interpreter. He spoke the oath to the foreign lords for him, and called the war at the assembly in 1089. A pupil of the Black School and its next master; Nemir is a school-name, and his own is scraped out of every book. His tongue is gold. Fight in BOSSES.md.
- **Look.** A slight man in a scholar's black, no shadow, a golden tongue when he speaks.
- **New.** Re-dress; the twelve-speaker rule.

### The Traitor King
`traitor_king` · *Kralj izdajica* · the Faithless, rank VII · striker · ground, electric · 6,000 · one of a kind
- **Post.** Against Tuga's stone at the Five Churches, where the people killed him in 1089. Fight in BOSSES.md.
- **Line.** "Zvonimir, eight years dead, still saying the curse against the stone."
- **Tip.** "No blade bites until twelve have spoken the oath. Then put him down."
- **Lore.** He swore the people's kingdom to foreign lords and took a foreign king's sister, and a foreign claim came in with her. He called the people to a war over the sea. They killed him and say so. The curse was his last treason.
- **Look.** A crowned shade with a face of beaten gold, one hand on the stone.
- **New.** Re-dress; the oath of twelve.

## 3. The Khagan's Horde (*Obri*) · HOSTS.md 4

The old masters of the land: beaten by the Seven five hundred years ago, broken by a duke
and the Franks three hundred years ago, and never gone. The proverb is the people's: *they
perished like the Obri*. They hold the far shoulder of Perun's Brow and
the Ring, send scouts to count the carts in the Quarry Hills, and call themselves heirs of
the Giants, because the short kin march with them. God made them as he made everything, and
the mud took most of them too. None of them has a face or a name from any living nation: the
lords carry names of their own, and the people call the rest by what they see.

The orcs among them are a peaceful race, usually (Josip, 2026-12-25; `../ENEMY.md`). The
Templars used them as slaves. Freed, they are enraged against every human, not only
Templars, and the old masters point that rage at the people.

### Goblin
`goblin` · *škrat* · the Horde, rank I · striker · ground · 45
- **Post.** In fives at the outer fires of the Ridge Camp, and on the ridge above Klesari with tally sticks, counting carts. An orc drives each five. One five keeps the watch-fires on the far shoulder of the Brow.
- **Fights.** `thrust`, `kick`.
- **Answer.** They are brave while somebody bigger watches. Fell the driver and the five run.
- **Line.** "Small, many, and brave only while somebody bigger is watching."
- **Tip.** "Kill the one who drives them. The rest run."
- **Lore.** The Horde's camp-folk: they carry, count and steal. A goblin's tally stick is exact. One sits in Pomer's stocks and will tell anyone how many carts left Klesari this month.
- **Look.** Waist-high, grey-green, a spear too long for it, a notched stick at the belt.
- **New.** Small body; packs that break when their driver falls.

### Goblin Slinger
`goblin_slinger` · *praćar* · the Horde, rank I · caster · air, ground · 40
- **Post.** On the Lying Columns above the cart road. They stone the oxen, not the carters: a stopped cart is what they are sent for.
- **Fights.** `stone_throw`, `slip`.
- **Answer.** They hold high ground and scatter from a blade. Use the columns for cover and climb round.
- **Line.** "Slings stones from the rocks. Aims at the oxen first."
- **Tip.** "Do not stand in the open under them. Climb round and they scatter."
- **Lore.** The stone that is not carted is a wall that is not built. Whoever sends them wants Pomer's walls as they are when the spring comes.
- **Look.** A goblin on a column with a sling and a pouch of river stones.
- **New.** Small body.

### Orc
`orc` · *ork* · the Horde, rank II · striker · ground · 150
- **Post.** The gate of the Ridge Camp; the watch-fires on the far shoulder of the Brow; one behind every five goblins.
- **Fights.** `axe`, `shield_bash`, `charge`, `primal_rage`.
- **Answer.** Hurt, he rages: he hits harder and guards nothing. Give ground until it burns out, then strike.
- **Line.** "A slave of the Templars once. He hates every human now, and bleeding makes it worse."
- **Tip.** "When he roars, give ground. The rage ends, and then he is open."
- **Lore.** The Horde's foot. Herders and wolf-keepers by nature, and peaceful: the Templars put them in chains, and what came out of the chains hates anything with a human face. The old masters hold that the land was theirs before the people swore on it, and that an oath does not make a theft a title. Some orcs have read the old empire's stones and can quote them.
- **Look.** A head taller than a man, grey-green, tusked, in lamellar and wolf-skin.
- **New.** Re-dress with a new head.

### Orc Bowman
`orc_archer` · *strijelac* · the Horde, rank II · infiltrator · air · 110
- **Post.** In pairs on the skyline above the Ridge Camp; the lower turns of the Thunder Stair.
- **Fights.** `bow`, `volley`, `dash`.
- **Answer.** The horn bow outreaches yours and he backs off as you come. Pin him between two, or walk in behind a raised shield.
- **Line.** "A horn bow that outreaches yours. Backs away as fast as you come."
- **Tip.** "Do not chase in a straight line. Pin it between two of you."
- **Lore.** The bow of horn and sinew is the one thing of the Horde's that the king's host has copied and admits to.
- **Look.** A short recurved bow, a quiver at the hip, no shield.
- **New.** Re-dress with a new head.

### Wolf Rider
`wolf_rider` · *vučji jahač* · the Horde, rank III · two bodies, a striker on a striker · grass · wolf 160, rider 45
- **Post.** The dusk patrol between the Ridge Camp and the Brow, in threes. They carry the count of carts to the Ring.
- **Fights.** Wolf: `bite`, `leap`, `trample`. Rider: `thrust`, `throwing_knife`.
- **Answer.** The wolf does the killing. Root the wolf and the rider is thrown; on foot he is a goblin. Kill the rider first and the wolf goes for whoever is nearest, goblins too.
- **Line.** "A goblin on a war wolf. The wolf does the killing."
- **Tip.** "Root the wolf and the rider falls off. On foot it is only a goblin."
- **Lore.** The war wolves were the Wolf Shepherd's once. The Horde takes cubs from his forests, crops their ears and breaks them to the saddle in the pens of the Ridge Camp. He counts every wolf on the Brow and these are not in the count, which is one of the things he holds against the Horde.
- **Look.** A wolf the size of a pony in a leather bard; a goblin strapped to the saddle.
- **New.** Rider; four legs; `bite`, `trample`.

### War Drummer
`war_drummer` · *bubnjar* · the Horde, rank III · caster · air · 140
- **Post.** In the middle of any Horde pack of more than five; one on each of the Ring's nine banks. One at Ogrim's fire in the Ridge Camp, in the Quarry Hills (QH-T3).
- **Fights.** `staff`, `tail_wind`, `bellow`. While he drums the pack is Quickened and does not tire.
- **Answer.** He beats in threes and the third beat can be broken. Silence the drum first.
- **Line.** "Beats the pace for the rest. While he drums they do not tire."
- **Tip.** "Silence the drum first. Break his beat on the third stroke."
- **Lore.** Nine drums on nine banks wake what sleeps in the Ring. They have never all sounded at once since the old war. The drummers practise.
- **Look.** An orc with a kettle drum slung in front and two bone sticks.
- **New.** Re-dress; a drum heard across a fight.

### Kam
`kam` · *kam* · the Horde, rank IV · caster · electric · 350
- **Post.** The spirit-tent of the Ridge Camp; with each tudun in the Ring. In a storm of their own drumming, three on the summit of the Brow, turning the lightning on the Old Oak.
- **Fights.** `spark`, `thunderbolt`, `mend`, `haste`.
- **Answer.** He heals his own: break the mending or kill him first. When he sits and sings he has left his body, and the body cannot step aside.
- **Line.** "The host's spirit-man. Heals his own and calls thunder on you."
- **Tip.** "When he sits and sings he is out of his body. That is when to hit it."
- **Lore.** The kams say the thunder is older than the Thunderer and answers whoever calls it properly. The old priests on the Brow say it answers and remembers who called.
- **Look.** A robe hung with iron and feathers, a hand drum, eyes rolled white when he sings.
- **New.** Re-dress; `thunderbolt`.

### Troll
`troll` · *trol* · the Horde, rank IV · colossus · grass, ground · 550, might 1.4
- **Post.** Under the bridge below the Powder Mill, which it was sent to pull down and has made its home. The ram-yard of the Ridge Camp. Two on chains at Kraghak's banks in the Ring, on the Brow (PB-K3).
- **Fights.** `fists`, `slam`, `stone_throw`. Its wounds close by themselves.
- **Answer.** Fire stops the healing. Keep it Burning or the fight starts again.
- **Line.** "Its wounds close while you watch. It throws what it can lift."
- **Tip.** "Fire stops the healing. Keep it burning or start again."
- **Lore.** Short kin, the people say, gone to seed: all the old strength and none of the old craft. The Horde uses trolls on walls and bridges. A troll under a bridge takes toll from both sides.
- **Look.** Four metres, long arms, moss on the shoulders, skin that knits like bark.
- **New.** Big body; wounds that close unless Burning.

### Ogre
`ogre` · *Obar* · the Horde, rank V · colossus · ground · 1,600, might 2.0
- **Post.** The keeper of a camp. Ogrim holds the Ridge Camp (BOSSES.md).
- **Fights.** `warhammer`, `slam`, `stomp`, `bellow`, `stone_throw`; he throws the nearest goblin.
- **Answer.** Slow to turn. After the great blow his club sticks in the ground: strike then, from behind.
- **Line.** "A div of the short kin, four metres of him. Slow to turn, and hungry."
- **Tip.** "After the great blow his club sticks in the ground. Strike then, from behind."
- **Lore.** The Horde's own word for its great ones is the name of the host, and they say it means heir. The people say *div* for anything big and leave the old giants out of it.
- **Look.** A belly, a tree for a club, a helm made of a cauldron.
- **New.** Big body.

### Cyclops
`cyclops` · *jednook* · the Horde, rank VI · colossus · ground, fire · 3,200
- **Post.** The second bank of the Ring: he is its gate. Fight in BOSSES.md.
- **Line.** "One eye, and a boulder for whatever it sees."
- **Tip.** "When he lifts a boulder the eye is open. That is the only time to shoot."
- **Lore.** Short kin of the smith's line: they forged for the Giants, they say. The Horde feeds him and he throws for them, and he would rather be at an anvil.
- **Look.** Five metres, a smith's apron of ox-hides, one eye under a ridge of bone.
- **New.** Big body; boulders that land on marked ground.

### Tudun
`tudun` · *tudun* · the Horde, rank VI · striker · each his own · 3,000
- **Post.** The Khagan's three governors, each holding three of the Ring's nine banks: Goras (*Goraš*) the Loud, Kilgar the Flayer, Kraghak the Breaker. Fights in BOSSES.md.
- **Line.** "A governor of the Khagan. He holds three banks of the Ring."
- **Tip.** "Each tudun fights his own way. Learn one before you meet the next."
- **Lore.** Each rules in the sleeping Khagan's name and each means to rule in his own when the sleeper does not wake. They agree on one thing: the land is owed.
- **Look.** Orcs in gilded lamellar under horse-tail standards, one red, one white, one black.
- **New.** Re-dress.

### Behemoth
`behemoth` · *behemot* · the Horde, rank VII · colossus · ground · three bodies of 5,000
- **Post.** Chained at the outer gate of the Ring. It pulled the Horde's wagon-fort in the old war. Fight in BOSSES.md.
- **Line.** "The beast that broke the old walls. Its chain is the only kind thing here."
- **Tip.** "It is three fights: the head, and each forefoot. Never stand before the head."
- **Lore.** The monks have a word for it out of their book. The Horde dug its kind out of the red earth as calves, they say, in ground no plough has opened since the mud.
- **Look.** A horned, plated beast as long as a ship, a chain on each foot.
- **New.** Four legs, several bodies.

### The Khagan
`khagan` · *kagan* · the Horde, rank VII · colossus · electric, ground · 6,000 · one of a kind
- **Post.** Asleep at the middle of the Ring, in the hollow the people call the Eye. Fight in BOSSES.md.
- **Line.** "The old master of this land, asleep five hundred years. He is not dead."
- **Tip.** "Nine drums wake him. Every drum you silence is strength he does not have."
- **Lore.** When the Seven beat him, the Horde's lord lay down in the middle of his fort and has not got up. A duke broke the Ring round him two hundred years later and left him breathing. The tuduns rule for him. He dreams the land as it was when it paid him.
- **Look.** A lord of the short kin on a bier of shields, in armour the old empire gave as tribute.
- **New.** Big body.

## 4. Nav (the dead) · HOSTS.md 5

Nav is shut to the people of this land since the traitor's curse, so its dead walk. Few of
them are enemies by will. They are the unburied, the unnamed, the unpaid and the still on
duty, and most of their answers are rites the people already know: fire, a blunt blow, dry
ground, a light, a stake of hawthorn, a furrow.

### Skeleton
`skeleton` · *kostur* · Nav, rank I · striker · ground · 50
- **Post.** The Street of Tombs at Mirine, by coffins whose lids are pushed off. Churchyards where no bell rings. The ranks of the Dead Host on the field of the Five Churches, by night (FC-N1).
- **Fights.** `sword`, `brace`, `rise_again` (unless the last blow was blunt).
- **Answer.** A blade knocks it over. A mace, a hammer, a staff or a shield scatters it for good.
- **Line.** "Bones in old mail. Cut down, they pull themselves together."
- **Tip.** "A hammer or a mace scatters them for good. A blade only knocks them over."
- **Lore.** The oldest dead have nothing left to want. They get up because they can, and do what they did last.
- **Look.** Brown bones, green bronze, a shield with nothing painted on it.
- **New.** A bone body on the man's rig; `rise_again`.

### The Drowned
`drowned` · *utopljenik* · Nav, rank I · striker · water · 60
- **Post.** The Ship Graves and the Stake Road at high water; mill-ponds in the Vale after rain.
- **Fights.** `fists`, `grasp`, `rise_again` (unless it falls on dry ground).
- **Answer.** It pulls toward the water. Fight it on dry ground, or it stands again.
- **Line.** "Comes out of the water for whoever walks beside it. Drags them in."
- **Tip.** "Fight it on dry ground. In the water it gets up again."
- **Lore.** A water-man keeps drowned souls under upturned pots on the bottom. The bodies are what he has no use for, and he sends them back up for more.
- **Look.** White, swollen, weed in the hair, river water running out of the mouth.
- **New.** Re-dress; `grasp`.

### Restless
`restless` · *nemirnik* · Nav, rank II · striker · ground · 140
- **Post.** The graveyards on the Vale road, by night; thickest in the Twelve Days. Each walks home and stands at its own door. On the Street of Tombs at Mirine, one gets up when its stone is moved.
- **Fights.** `fists`, `overhead`, `rise_again` (unless Burning when it falls).
- **Answer.** It fights only what stands between it and its door. Burn it as it falls. On the night the dead are fed it is not burnt: fed at its own table, it goes back by itself (QUESTS.md, YR-6).
- **Line.** "A dead neighbour walking home. It hits whoever stands in its way."
- **Tip.** "Burn it as it falls or it stands again. Fire is the whole answer."
- **Lore.** Buried properly, by people who loved them, and up again anyway. That is the curse at its plainest. The households of Mlini know each one by its walk, and do not open. It does not knock. The one who knocks is something else.
- **Look.** Grave clothes, bare feet, earth on the hands; a face somebody knows.
- **New.** Re-dress.

### Legion Dead
`legion_dead` · *legionar* · Nav, rank II · striker · ground · 130
- **Post.** In ranks of four on the High Street and in the Baths of Mirine. They keep the watches of a garrison five hundred years gone. One rank answers a drum left sounding when the Khagan wakes, in the Ring on the Brow (PB-K4).
- **Fights.** `thrust`, `shield_wall`, `brace`.
- **Answer.** Four shields move as one from the front. Take the end man from the side and the wall opens. They do not cross the boundary stones.
- **Line.** "The empire's dead, still in rank. Four shields that move as one."
- **Tip.** "Do not push the front. Take the end man from the side and the wall opens."
- **Lore.** Their orders stand: no armed man, living or dead, crosses the line until relief comes. They are waiting for the relief. They ask for the watchword in a tongue only monks have.
- **Look.** Rust-red plates, square shields, a standard with its eagle broken off.
- **New.** Re-dress; a rank that moves together.

### Barrow-dead
`barrow_dead` · *gomilnik* · Nav, rank III · striker · water · 200
- **Post.** The Nameless Barrow in the Quarry Hills, which is Klukas's; the mounds on the Brow's shoulder. One in each, on his own slab.
- **Fights.** `greatsword`, `overhead`, `chill_wave`, `will_of_steel`.
- **Answer.** He rises when something of his is lifted: take nothing that is his and there is no fight. On his slab nothing bites him. Knock him off it with a kick, a bash, a charge or a gust, then strike.
- **Line.** "A chief who would not leave his mound. Cold comes off him like breath."
- **Tip.** "On his own slab nothing bites him. Knock him off it, then strike."
- **Lore.** Most are chiefs of the peoples before the people, buried with what they owned and unwilling to stop owning it. The one in the Nameless Barrow is of the Seven, and lies still for whoever takes the people's own tally and nothing else (QUESTS.md, QH-S2). The dog-heads dig for them and are sorry when they find them.
- **Look.** A tall dead man in a boar-tusk helm, frost on the blade, grave goods round his feet.
- **New.** Re-dress.

### Screamer
`screamer` · *drekavac* · Nav, rank III · infiltrator · air · 100
- **Post.** Outside the light at lonely chapels, mills and fords. One haunts the mill road in the Vale. One screams in the Baths of Mirine at dusk.
- **Fights.** `shadow_slash`, `dash`, `screech`.
- **Answer.** It is strong in the dark and Exposed in a light. Do not follow the cry: stand by a lamp or a shrine and let it come.
- **Line.** "The cry in the dark is one who was buried without a name."
- **Tip.** "Do not follow the cry. Stand in the light and let it come to you."
- **Lore.** The people say a screamer is quiet for good once a name is said over its grave. Finding the grave is the hard part, and the name is harder.
- **Look.** Long, thin and grey, mostly mouth; seen only at the edge of lamplight.
- **New.** Re-dress; `screech`; light that weakens.

### Vampire
`vampire` · *kudlak* · Nav, rank IV · infiltrator · air, water · 380, might 1.3
- **Post.** A door in Mlini, at night: he knocks, and whoever answers sickens. Another keeps the upper town of Vala: the old prince, who lies under his own hall's threshold (QUESTS.md, US-T9).
- **Fights.** `claw`, `blood_drink`, `vanish`, `rise_again` (unless his grave is staked).
- **Answer.** Hurt enough, he goes to mist and is whole again at his grave. Find the grave first and stake it with hawthorn. Then he stays down.
- **Line.** "Knocks at night and drinks from who answers. Blades open him and he closes."
- **Tip.** "Find his grave first and stake it with hawthorn. Then he stays down."
- **Lore.** The people's remedy is older than the Cross and the priests use it too. The krsnik on the Brow, born in a caul, is the one man who meets a kudlak on even terms.
- **Look.** A red-faced, well-fed corpse in his burial shirt, smiling.
- **New.** Re-dress; `blood_drink`; a grave that can be staked.

### Vukodlak
`vukodlak` · *vukodlak* · Nav, rank IV · striker · grass · 420, might 1.4
- **Post.** The mill road of the Vale and the lower woods of the Brow, by night. By day he is a man with a trade, and no fight.
- **Fights.** `claw`, `bite`, `leap`, `howl`, `primal_rage`. His wounds close in the dark.
- **Answer.** Thorn stops the healing and thorn holds him: a thorn blow, a briar, a root. Other roots he breaks at once.
- **Line.** "A man by day. By night a wolf that heals as fast as you cut."
- **Tip.** "Thorn stops his healing and holds him. Nothing else holds him long."
- **Lore.** Nobody is born one. It is a price, a punishment or a bargain, and the man by day often does not know what he owes. The greatest of them grinds corn in the Vale.
- **Look.** A wolf too long in the leg, with a man's eyes.
- **New.** Four legs; a second shape by day.

### Mora
`mora` · *mora* · Nav, rank V · caster · air · 1,200
- **Post.** The sleeping houses of Solila, between midnight and cock-crow. She comes in by the keyhole.
- **Fights.** `night_weight`, `shadow_dart`, `slip`, `vanish`.
- **Answer.** She is not to be killed. She sits on one sleeper at a time, and somebody else must strike her off. Hold until cock-crow, then see who comes asking for salt.
- **Line.** "A weight on the chest of a sleeper. By day she is somebody's neighbour."
- **Tip.** "She sits on one at a time. The others must strike her off."
- **Lore.** The old women's remedy is to say to her: come tomorrow and I will give you salt. Whoever comes in the morning to borrow salt is the mora, and does not know it.
- **Look.** A grey shape crouched on a chest; long hair hanging; no face until morning.
- **New.** Shapeless; `night_weight`; a fight that ends at cock-crow.

### Guard Rider
`guard_rider` · *konjanik* · Nav, rank V · striker, horse and man one body · water, ground · 1,500, might 1.8
- **Post.** The King's Road by the Watch, and the Assembly Mound. The traitor's mounted guard, killed with him in 1089.
- **Fights.** `spear`, `trample`, `greatsword`, `overhead`.
- **Answer.** He rides a marked lane. Step out of it and root the horse; on foot he is slow.
- **Line.** "A horseman of the traitor's guard, eight years dead. He rides you down."
- **Tip.** "Step out of his lane and root the horse. On foot he is slow."
- **Lore.** They died round their lord and nobody buried them, by the assembly's order. Twelve are captains, and the captains were men of one kindred. Their widows still live in Pomer.
- **Look.** A mailed rider on a horse that is mostly ribs; a blue pennon gone white.
- **New.** Rider; a marked lane.

### Plague Maiden
`plague_maiden` · *Kuga* · Nav, rank V · caster · grass, air · 1,300
- **Post.** She comes to one village on one night of the winter: Mlini, the first year. She goes from door to door.
- **Fights.** `fever`, `poison_cloud`, `slip`.
- **Answer.** She is not beaten in the street. A furrow ploughed round the village that night is a line she cannot cross: keep her and the sick off the plough-team until the furrow closes.
- **Line.** "A woman in white going from door to door. Who she touches sickens."
- **Tip.** "Do not stand close to the sick. Close the furrow and she cannot cross."
- **Lore.** Pomer itself is named for such a furrow, the learned say. The people's version needs twin oxen, a plough and somebody willing to walk beside it in the dark.
- **Look.** Very tall, barefoot, in white, with a red kerchief; she does not hurry.
- **New.** Re-dress; `fever`; a furrow that is drawn during the fight.

### The Kept
`kept` · *zadržani* · Nav, rank VI · caster · water · 3,000
- **Post.** One behind each great wrong of the land. Sadron, who gave the Seal his face, sits under the Black Mill's stones; Keltuzar teaches at the School; Galdot talks. Fights in BOSSES.md.
- **Line.** "The pupil the Black School kept as its fee. He has no shadow."
- **Tip.** "He stands again until his own name is read aloud to him. Find the page."
- **Lore.** Twelve go into the School and eleven come out. The twelfth is kept. He does not die, he does not leave, and he takes a school-name that belongs to no tongue.
- **Look.** A dried scholar, ink to the elbows, a wheel-bound book; lamplight goes through him and throws nothing.
- **New.** Re-dress; a body with no shadow.

### The Prefect
`prefect` · *namjesnik* · Nav, rank VI · striker · ground · 3,500 · one of a kind
- **Post.** The cellars of the Prefect's House in Mirine. Fight, or no fight, in BOSSES.md.
- **Line.** "The last governor of the dead city. He asks if you are the relief."
- **Tip.** "He holds the line he swore to hold. Know his decree before you draw."
- **Lore.** He sent for help and it did not come. He is still waiting, and his household with him. He broke no oath, which makes him the one lord of the dead who can be released by a word.
- **Look.** A grey man in a general's cloak at a table of unanswered letters.
- **New.** Re-dress.

### Bone Dragon
`bone_dragon` · *koštani zmaj* · Nav, rank VII · colossus · ground, water · three bodies of 6,000
- **Post.** Over the Five Churches by night, once all five doors are open. Fight in BOSSES.md.
- **Line.** "A dragon's skull, flying on wings built from a Giant's hand."
- **Tip.** "The great crossbows bring it down. Break the joints of both wings together."
- **Lore.** The five mounds under the five churches are knuckles. The Thirteenth dug the hand out and hung a dragon's skull on it, a trophy from the fifth church. It is the one apex of the book that turns on a Giant.
- **Look.** Finger bones as long as masts, webbed with fog; a horned skull between them.
- **New.** Wings; several bodies; a fight in the air over marked ground.

### The Dead Host
`dead_host` · *mrtva vojska* · Nav, rank VII · many bodies · an event
- **Post.** The field of the Five Churches, by night: the traitor's retinue, still camped. Fight in BOSSES.md.
- **Line.** "The traitor's host, dead and under arms. Its camp fires give no heat."
- **Tip.** "Its twelve captains hold it together. Call each one home, or cut him down."
- **Lore.** They came to the assembly armed, at their lord's call, to make the people march. They did not go home. The Watch hears them drill.
- **Look.** Ranks in fog; lights of a camp nobody has pitched.
- **New.** An event of many packs with twelve named captains.

### The Thirteenth
`thirteenth` · *Trinaesti* · Nav, rank VII · caster · all six · 6,000 · one of a kind
- **Post.** The master's chair of the School. Fight in BOSSES.md.
- **Line.** "The master of the Black School. He was kept twelve times."
- **Tip.** "He teaches as he fights. Whatever he shows you once, he uses twice."
- **Lore.** Every class leaves one behind, and the master is what is left when the same man is kept by twelve classes. He has forgotten more names than the kingdom has stones.
- **Look.** Twelve shadows and no body to throw them, round a chair.
- **New.** Shapeless; a body made of shadows.

## 5. The Pit (*Bjesovi*) · HOSTS.md 6

Below the roots, lower than Nav. A fiend needs asking in: every one of them is here because
somebody signed. They keep to the Ponor, below the Maze, and to whatever mill, crossroads or
cellar a bargain was struck in. They are the army of the fallen angels, and dark magic and
blood magic come from them (`../ENEMY.md`). The lord they show is the Lame One. The one
above him nobody has seen.

### Imp
`imp` · *bjes* · the Pit, rank I · caster · fire, air · 40
- **Post.** In threes: the wheel-pits of night mills, the Hanging Bridge, the Mouth.
- **Fights.** `firebolt`, `blink`.
- **Answer.** It blinks away from the nearest blade. Come at it from two sides, or silence it.
- **Line.** "A small fiend that throws fire and is elsewhere when you swing."
- **Tip.** "It blinks away from the nearest blade. Come at it from two sides."
- **Lore.** Imps carry the Pit's messages and collect its small debts. They love mills, because a mill grinds for whoever feeds it.
- **Look.** Knee-high, soot-black, a tail, ember eyes; it laughs when it lands.
- **New.** Small body.

### Hell-hound
`hell_hound` · *pakleni pas* · the Pit, rank II · striker · fire · 150
- **Post.** The far end of the Hanging Bridge; the track of anybody who owes the Pit.
- **Fights.** `bite`, `leap`, `flame_burst`.
- **Answer.** It runs down whoever runs. Stand, and brace when it leaps: it lands Staggered.
- **Line.** "Black, hot and patient. It runs down whoever runs."
- **Tip.** "Do not run. Brace when it leaps and it lands badly."
- **Lore.** Sent after debtors. It does not want you unless you are between it and one.
- **Look.** A black hound with smoke at the jaws and prints that scorch.
- **New.** Four legs.

### Orko
`orko` · *orko* · the Pit, rank II · infiltrator · air · no fight
- **Post.** The night road: between Mlini and the monastery, under Vala's cliff, by the Arena Gate. It was not there a moment ago.
- **Fights.** It does not. Struck, it drops its rider from a height.
- **Answer.** Mount it and it grows, and carries you somewhere you did not ask. Each one goes to one place. Learn which.
- **Line.** "A small donkey on the night road. It was not there a moment ago."
- **Tip.** "It drops whoever strikes it. Get off when it stops, not before."
- **Lore.** The coast's own trickster. It has left people on the Bell Tower's roof, on the Stack and in the middle of the Hanging Bridge. Nobody has been hurt who sat still.
- **Look.** A donkey no higher than a dog that stands between your knees and rises.
- **New.** Four legs; a ride between two fixed places.

### Horned Demon
`horned_demon` · *rogati* · the Pit, rank III · striker · fire, ground · 200
- **Post.** The galleries under the Maze; the crossroads above Slapovi on nights when somebody has come to sign.
- **Fights.** `greataxe`, `charge`, `tiger_roar`.
- **Answer.** A brand on its chest glows before it runs. It cannot turn once it runs: stand before a wall, step aside, and it is Staggered against the stone.
- **Line.** "Horns, hooves and a brand that glows before it runs at you."
- **Tip.** "Stand before a wall and step aside. It cannot turn once it runs."
- **Lore.** The Pit's bailiffs. They come for what was signed away, and are polite about it until somebody argues.
- **Look.** Goat-legged, red-black, a brand like a seal on the breastbone.
- **New.** Re-dress with horns and hooves.

### Fire Fiend
`fire_fiend` · *ognjeni* · the Pit, rank IV · caster · fire · 400, might 1.3
- **Post.** The furnace hall above the Pit's Mouth; the Powder Mill, once, if the outcasts get their way.
- **Fights.** `fireball`, `flame_burst`, `sea_fire`. It drinks from any fire near it.
- **Answer.** Put out the braziers first: water, frost or a hand on the cover. Chilled, it casts slowly.
- **Line.** "A fiend made of forge-fire. Where it walks, the ground burns."
- **Tip.** "Put out the fires round it first. It drinks from them."
- **Lore.** The Fire-smith's priests say a fire fiend is a hearth-fire that was sworn falsely over. The monks say it is a devil. Both put it out the same way.
- **Look.** A man's shape in flame with a clinker core.
- **New.** Shapeless; fires in the room that feed it.

### Three-headed Hound
`three_heads` · *troglavi pas* · the Pit, rank V · colossus · fire · three heads of 600
- **Post.** The stair of the Pit's Mouth. One head always watches. Fight in BOSSES.md.
- **Fights.** One head has `bite`, one `flame_burst`, one `howl`, which brings imps.
- **Answer.** It need not die. Stagger all three heads within one breath of each other and it sleeps, and the stair is open until it wakes.
- **Line.** "Three heads on the stair down. One of them is always awake."
- **Tip.** "Stagger all three heads together and it sleeps. One at a time does nothing."
- **Lore.** The monks know it from the old empire's poets and the people know it from the Pit's own stair. Both agree it takes no bribe twice.
- **Look.** A hound as high as a horse; three necks, three chains, one collar.
- **New.** Four legs, three bodies; a sleep that opens a door.

### Tormentor
`tormentor` · *mučitelj* · the Pit, rank V · striker · fire · 1,500, might 1.9
- **Post.** The Chain Hall under the Maze. Zeron keeps those who signed. Fight in BOSSES.md.
- **Fights.** `hot_chain`, `whirlwind`, `overhead`.
- **Answer.** The chain takes whoever stands farthest. Keep a pillar between him and that one: a wrapped chain holds him.
- **Line.** "Keeper of those who signed. His chain is hot and long."
- **Tip.** "Keep a pillar between him and your healer. A wrapped chain holds him."
- **Lore.** He keeps accounts as a steward does. Every link of the chain is somebody's name.
- **Look.** A horned jailer with a red chain wound round one arm to the shoulder.
- **New.** Re-dress; `hot_chain`.

### Prince of Fiends
`prince_of_fiends` · *knez bjesova* · the Pit, rank VI · colossus · fire, ground · 3,800
- **Post.** Manorot, at the foot of the Pit's Mouth, where the bargains are witnessed. Fight in BOSSES.md.
- **Line.** "A lord of the Pit. He offers each of you one thing, and means it."
- **Tip.** "Whoever takes his offer fights for him. Refuse, and tell the others to."
- **Lore.** Manorot witnesses the Pit's larger bargains as a bishop witnesses a charter. He has never broken one, and likes to say so to people who have.
- **Look.** Winged, tusked, ink-black, a ring on every finger and each ring a seal.
- **New.** Big body with wings.

### The Lame One
`lame_one` · *Hromi* · the Pit, rank VII · caster · fire, air · 6,000 · one of a kind
- **Post.** Wherever a bargain is owed. In this book: the Pit's Mouth, and the fog on the King's Road under Gvozd. Fight in BOSSES.md.
- **Line.** "He limps, he is courteous, and everything he says is true."
- **Tip.** "He can take nothing that was not offered. Offer nothing."
- **Lore.** The people's name for the lord of the Pit, who fell far and landed badly. He never says whom he fell behind. He wins by keeping his word better than men keep theirs. The crown that went down the Ponor is in his keeping.
- **Look.** A lean traveller with a stick, one foot turned, a good cloak; no horns unless asked.
- **New.** Re-dress.

## 6. Dragonkind (*Zmajevi*) · HOSTS.md 7

In this land a dragon is not simply an enemy. The people's *zmaj* keeps hail off the fields
and fights the storm-beast that brings it; a village with a dragon in its hill counts itself
lucky and pays what is owed. The mud took most of them. The few that were left were deep in
caves, the people say, and their young are still there: the blind white newts of the cave
pools. Six great ones lie in six lands, one for each element.

### Dragon's Young
`dragon_spawn` · *zmajevo mlado* · Dragonkind, rank I · infiltrator · water · 40
- **Post.** Every pool of the Dragon Pools in the Ponor, in fives; the holy-water stoup of the Hermit's Cave, once.
- **Fights.** `bite`.
- **Answer.** They are blind and feel the water move. Cross by the stones and they do not know you are there. Each one killed is counted by their mother.
- **Line.** "The dragon's young: white, blind, as long as your arm. They feel you wade."
- **Tip.** "They are blind. Stay out of the water and they do not know you are there."
- **Lore.** The monks call it the man-fish for its skin. The millers say it is what a dragon is for its first hundred years, and leave bread at the pools.
- **Look.** A pale newt with pink gills and no eyes.
- **New.** Small body, four legs; creatures that sense only water.

### Fire Newt
`fire_newt` · *daždevnjak* · Dragonkind, rank II · striker · fire · 110
- **Post.** The wet beech woods of the Brow after rain; the woodpile of the Powder Mill, which is the worst place it could choose.
- **Fights.** `bite`, `firebolt`. Its skin burns a bare hand.
- **Answer.** Slow, and hot to touch: do not strike it with fists. Chilled, it goes to sleep.
- **Line.** "Black and yellow, slow, hot to the touch. It comes out with the rain."
- **Tip.** "Do not strike it with your hands. Chill it and it sleeps."
- **Lore.** The people say it is born in the hearth and that it puts fires out by walking through them. Both are wrong. It starts them.
- **Look.** A black newt as long as a man, blotched yellow, steaming in the wet.
- **New.** Four legs.

### Drake
`drake` · *zmajče* · Dragonkind, rank II · striker · the land's element · 150
- **Post.** The upper ledges of the Dragon Pools; the Griffin Cliffs, robbing nests; the sea caves under the Stack.
- **Fights.** `bite`, `claw`, `flame_burst` (or its land's cone), `tail_sweep`.
- **Answer.** Breath in front and tail behind. The flank is the place to stand.
- **Line.** "A young dragon, wingless yet. Breath in front, tail behind."
- **Tip.** "Stand at its side. The front burns and the back knocks you down."
- **Lore.** A spawn that lived its hundred years. It has its eyes now, and its temper, and no sense yet.
- **Look.** A lizard as long as an ox-cart, buds where the wings will be.
- **New.** Four legs; `tail_sweep`.

### Old Serpent
`old_serpent` · *stoljetna zmija* · Dragonkind, rank III · infiltrator · grass · 200
- **Post.** The ruined wall of the Queen's Island; the path to the Hermit's Cave. Under one flat stone each.
- **Fights.** `bite`, `venom_bolt`, `grasp`.
- **Answer.** It coils the smallest of you and squeezes. Only a stagger makes it let go.
- **Line.** "A snake nobody has seen for a hundred years. It is growing legs."
- **Tip.** "When it coils someone, stagger it. It lets go for nothing else."
- **Lore.** A snake that no human eye falls on for a hundred years becomes a dragon, the people say. So whoever sees one has just cost it everything, and it knows.
- **Look.** A viper as thick as a thigh with stubs of forelegs and a horn on the snout.
- **New.** Serpent.

### Basilisk
`basilisk` · *bazilisk* · Dragonkind, rank III · striker · ground · 220
- **Post.** The Statue Garden in the Ponor; the wet galleries of the Under-Quarry; the Baths of Mirine.
- **Fights.** `bite`, `tail_sweep`, `stone_gaze`.
- **Answer.** Its stare runs down a line on the ground. Turn your back to it, or meet it with a raised shield and the look goes home.
- **Line.** "A lizard the size of a calf. Its look turns the legs to stone."
- **Tip.** "Turn your back when it stares. Or meet the look with a raised shield."
- **Lore.** Hatched by a toad from a cock's egg, the monks' book says. The millers say it is a drake that looked at itself in a pool too long.
- **Look.** Eight-legged in the old pictures; here four, a crest, and eyes like wet slate.
- **New.** Four legs; `stone_gaze`; a shield that turns the look.

### Wyvern
`wyvern` · *šarkanj* · Dragonkind, rank IV · infiltrator · air · 480, might 1.4
- **Post.** The Griffin Cliffs, at war with the griffins over the ledges; the High Pass.
- **Fights.** `swoop`, `bite`, `venom_bolt`, `gust`.
- **Answer.** In the air it is safe. It lands on a marked spot after every swoop: be there, and root it. Rooted, it cannot take off.
- **Line.** "Two legs, two wings and a sting. It fights from the air and lands to kill."
- **Tip.** "Be where it lands. Root it and it cannot take off again."
- **Lore.** The storm-scholars ride these when no dragon will have them. A wyvern that has been ridden is easy to tell: it lands near people.
- **Look.** Bat-winged, grey, a barbed tail; the bit-scars at the mouth if it was ridden.
- **New.** Wings; `swoop`.

### Hydra
`hydra` · *troglav* · Dragonkind, rank V · colossus · water · three heads of 500
- **Post.** The lowest of the Dragon Pools, where the river slows before the Mouth.
- **Fights.** Two heads `bite`; one spits `venom_bolt`; the body `tail_sweep`.
- **Answer.** A head that falls grows back double unless its stump is Burning. Burn the stump as the head falls.
- **Line.** "Three heads now. Cut one and count again."
- **Tip.** "Burn the stump as the head falls, or two grow where one was."
- **Lore.** The millers of Slapovi lose a wheel to it every few years and have stopped rebuilding the lowest mill.
- **Look.** A grey-green bulk in the pool and three necks like wet rope.
- **New.** Serpent, several bodies; a head that grows back.

### Pool Mother
`pool_mother` · *mati zmajeva* · Dragonkind, rank VI · colossus · water · 3,600 · one of a kind
- **Post.** Oniksa, in the deepest cave of the Dragon Pools. Fight, or no fight, in BOSSES.md.
- **Line.** "Oniksa, mother of the pools. Her young are white and blind. She is neither."
- **Tip.** "She counts her young. Every one you killed on the way down, she knows."
- **Lore.** She is black, as one newt in ten thousand is, and she sees. She is Studen's daughter and has outlived every mill on the river.
- **Look.** A long black dragon with red gills, wingless, shining wet.
- **New.** Serpent with four legs.

### Zeravac
`zeravac` · *Žeravac* · Dragonkind, rank VII · colossus · fire · bodies of 6,000 · one of a kind
- **Post.** Asleep under the Arena at Mirine, round an egg older than the Arena. Fight in BOSSES.md.
- **Line.** "The fire dragon asleep under the Arena. The sand above him is warm."
- **Tip.** "He wakes by stages. Stop at the first and he sleeps again."
- **Lore.** The empire built its ring of stone over a warm place and never asked why the sand needed no drying. The sand-keeper knows, and rakes quietly.
- **Look.** Ember-red under ash-grey scale; one eye opening in a crack of the Arena's ground.
- **New.** Big body with wings, several bodies.

### Studen
`studen` · *Studen* · Dragonkind, rank VII · colossus · water · bodies of 6,000 · one of a kind
- **Post.** The cold water under the Mouth, where the river goes. Fight in BOSSES.md.
- **Line.** "The frost dragon under the Mouth. The falls freeze where he breathes."
- **Tip.** "Three layers of his cold and you are ice. Stand in the mist and they thaw."
- **Lore.** The river goes down to him and nobody knows where it comes up. The Hermit says it comes up as winter.
- **Look.** White and blue, long as the gorge is wide, rime on every scale.
- **New.** Big body, several bodies.

### Trnovita
`trnovita` · *Trnovita* · Dragonkind, rank VII · colossus · grass · bodies of 6,000 · one of a kind
- **Post.** Coiled in the ribs of the Sleeper, under the hawthorn hill in Monastery Valley. Fight, or none, in BOSSES.md.
- **Line.** "The thorn dragon of the Vale, coiled in the Sleeper's ribs. She keeps the hail off."
- **Tip.** "She is owed the first cup of the feast. Pay it and there is no fight."
- **Lore.** The Vale's own dragon. She fights the hail-beast over the vineyards every summer and is paid in the first cup of Buga's feast. The feast has not been kept for eight years.
- **Look.** Green-black, hung with hawthorn in flower, winter or not.
- **New.** Big body, several bodies.

### Grmalj
`grmalj` · *Grmalj* · Dragonkind, rank VII · colossus · electric · bodies of 6,000 · one of a kind
- **Post.** The black tarn high on Perun's Brow, which the people say is an eye. Fight in BOSSES.md.
- **Line.** "The thunder dragon in the black tarn. The storm-scholars ride him when he lets them."
- **Tip.** "Stand apart. His bolt jumps from one of you to the next."
- **Lore.** A thirteenth pupil who is not kept may ride a dragon and bring hail, the tales say. This is the dragon. He chooses his rider for reasons no rider has learned.
- **Look.** Blue-black, long-whiskered, light crawling under the skin.
- **New.** Big body with wings, several bodies.

### Kamenjar
`kamenjar` · *Kamenjar* · Dragonkind, rank VII · colossus · ground · bodies of 6,000 · one of a kind
- **Post.** Under the Quarry Hills, wound through the ribs of the Giant that lies there. Fight in BOSSES.md.
- **Line.** "The stone dragon under the quarry. When he turns over, the hills move."
- **Tip.** "He is the cave you stand in. Fight what he sends up and let the rest sleep."
- **Lore.** The cutters call a tremor *the pozoj stirring*. When they reach a rib in the red earth, they argue over whose it is, his or the Giant's, and they close the cut.
- **Look.** A wall of grey scale that is seen to be a flank only when it breathes.
- **New.** A boss that is its room.

### Vihor
`vihor` · *Vihor* · Dragonkind, rank VII · colossus · air · bodies of 6,000 · one of a kind
- **Post.** The Stack off the Unsworn Shore. When the corsairs' watch-fire is out, he is home. Fight in BOSSES.md.
- **Line.** "The wind dragon of the Stack. When the watch-fire is out, he is home."
- **Tip.** "He takes one of you up with him. Hold on to something that is fixed."
- **Lore.** The corsairs pay him a tenth of every cargo, left on the Stack's ledge. It is the only tax they have ever paid on time.
- **Look.** Grey-white, narrow, more wing than body.
- **New.** Big body with wings, several bodies.

## 7. The Green Court (the vilas) · HOSTS.md 8

The vilas and those who serve them hold the oak forest of Perun's Brow and keep Kosenc's
stone, which will not speak to men since the kings' axes came for the oaks. One is a vila;
several are vilas. A fight with the Court is a quarrel, and most of its quarrels can be ended
by leaving, by paying or by keeping a promise. The men and women they have taught are the
*vilenjaci*, and the game calls them elves.

### Sprite
`sprite` · *vilinčić* · the Green Court, rank I · caster · grass, air · 40
- **Post.** In fives at the edge of the Grove and round Drvar, where they hide the cutters' axes.
- **Fights.** `thorn`, `slip`.
- **Answer.** They never close and they are leading you somewhere. Do not chase. Killing them is remembered in the Grove.
- **Line.** "A swarm of small bright things that sting and laugh. The Court's children."
- **Tip.** "Do not chase them into the trees. That is where they are leading you."
- **Lore.** They take iron and leave it in the high branches. The foreman of Drvar pays a boy to climb.
- **Look.** Hand-sized, winged, green and gold, never still.
- **New.** Small body with wings.

### Shepherd's Wolf
`shepherds_wolf` · *vuk* · the Green Court, rank I · striker · grass · 60
- **Post.** In packs of three to five on the Brow. Each hunts what the Wolf Shepherd gave it at his feast, and nothing else.
- **Fights.** `bite`, `leap`, `howl`.
- **Answer.** One of the pack howls for the rest: take that one first. A character with the Shepherd's leave, or the Court's, is not hunted at all.
- **Line.** "A wolf of the Shepherd's count. It hunts what it was given, and no more."
- **Tip.** "One of them howls for the rest. Take that one first."
- **Lore.** Once a year the Wolf Shepherd calls every wolf and tells it what it may kill in the year to come. Somebody has been cutting oaks. The woodcutters' oxen are on this year's list.
- **Look.** A grey forest wolf with a notch cut in one ear.
- **New.** Four legs; `howl`.

### Satyr
`satyr` · *silvan* · the Green Court, rank II · caster · grass · 120
- **Post.** The outer glades of the Grove. In the Vale at vintage, wherever there is new wine: one sleeps it off in the monastery's cellar.
- **Fights.** `staff`, `kick`, `fairy_ring`, `entangle`.
- **Answer.** Who hears the pipes inside his ring dances. Break the piping with a kick, or pull the dancer out.
- **Line.** "Goat legs and a set of pipes. Whoever hears them dances."
- **Tip.** "Break the piping with a kick. Or pull the dancer out of the ring."
- **Lore.** The empire carved him on its altars as the god of the woods, and one such carving in this country has the people's letters cut beside it. He remembers being a god. He prefers the wine.
- **Look.** Horned, goat-legged, a reed pipe, vine leaves, usually asleep.
- **New.** Re-dress with horns and hooves; `fairy_ring`.

### Elf
`elf` · *vilenjak* · the Green Court, rank III · infiltrator · grass, air · 150
- **Post.** The bounds of the Grove, in the trees. They shoot the axe out of a cutter's hand first. The Vila's archers stand in the king's line at Gvozd, if their land's stone has spoken (GV-R2).
- **Fights.** `bow`, `deadeye`, `slip`, `vanish`.
- **Answer.** The first arrow lands at your feet on purpose. Stop there and nothing follows. In a fight they move after every shot: go where the leaves stir.
- **Line.** "An archer of the Court. The first arrow is a warning. There is no second."
- **Tip.** "It moves after every shot. Go where the leaves stir, not where the arrow came from."
- **Lore.** A people of their own, older in these woods than the kingdom, and the vilas are their ladies. Some were born to it. Some were children who strayed, and came back taller.
- **Look.** Tall, grey-green cloak, a bow of yew, hair bound with ivy; no iron on them at all.
- **New.** Re-dress.

### Centaur
`centaur` · *kitovras* · the Green Court, rank IV · striker · ground, air · 450, might 1.4
- **Post.** The high meadows under the Thunder Stair, on the bounds the Court agreed with the first dukes. They keep the Court's law.
- **Fights.** `spear`, `bow`, `charge`, `trample`.
- **Answer.** He challenges one of you. Fight him alone and his kind stand back. If the squad joins in, so do they.
- **Line.** "Half horse, and the Court's law-keeper. He fights one of you, if you let him."
- **Tip.** "He challenged one of you. Keep the rest out and his kind stay out too."
- **Lore.** The boundary between the Court and the kingdom was walked by a centaur and a duke together, and both swore to it. The centaurs have kept their half.
- **Look.** A bearded man's body on a bay horse's, a spear, a herald's green baldric.
- **New.** Four legs with a man's upper body; a duel that keeps others out.

### Unicorn
`unicorn` · *jednorog* · the Green Court, rank V · striker · grass, water · 1,300
- **Post.** The heart of the Grove, and whatever fight the Court is losing.
- **Fights.** `charge`, `mend`, `purify`, `dispel`.
- **Answer.** It heals the Court's side. Break the healing and hold it off. Do not kill it: nothing in the forest forgives that, and the Court's leave is lost.
- **Line.** "White, horned, and the Court's healer. Nothing in the forest forgives its death."
- **Tip.** "It heals the others. Break the healing, hold it off, and do not kill it."
- **Lore.** It will come to one who has kept every promise and to nobody else. The Court uses this as a test and so, quietly, do the abbess's nuns.
- **Look.** A white horse-goat with a cloven hoof, a beard and one spiral horn.
- **New.** Four legs.

### Winged Horse
`winged_horse` · *krilati konj* · the Green Court, rank V · striker · air · 1,200
- **Post.** The top meadow of the Thunder Stair at dawn. The vilas' mounts graze there.
- **Fights.** `swoop`, `gust`, `trample`.
- **Answer.** It is caught, not killed. It throws whoever grabs at it. Stand through three flights without striking and it lets one of you put a hand on it.
- **Line.** "The vilas' mount. It lets itself be caught by one who can hold on."
- **Tip.** "It throws whoever grabs at it. Wait for it to land, and stand your ground."
- **Lore.** Every hero of the people's songs had one, and each was a vila's gift that came with a condition.
- **Look.** A dun horse with a swan's wings folded like a cloak.
- **New.** Four legs with wings.

### Walking Oak
`walking_oak` · *hrast hodač* · the Green Court, rank V · colossus · grass, ground · 1,800, might 2.0
- **Post.** The stumps above Drvar, at night. It walks down to where the felled trunks are stacked.
- **Fights.** `slam`, `stomp`, `entangle`, `briar`.
- **Answer.** It roots itself to strike and cannot turn while rooted: get behind it. An axe bites deeper than a sword. Fire works, and the Grove does not forgive it.
- **Line.** "An oak that got up. It roots itself to strike and cannot turn."
- **Tip.** "When its roots go down, get behind it. An axe bites deeper than a sword."
- **Lore.** The fleet that held the sea was built of the Brow's oaks. The forest has not finished being angry about it.
- **Look.** A hollow oak on root-legs, a rook's nest in its head.
- **New.** Big body.

### Vila
`vila` · *vila* · the Green Court, rank VI · caster · by her kind · 3,000
- **Post.** One at each of the Court's waters and heights. The Vila of the Spring in the Vale asks strangers one question. Fights in BOSSES.md.
- **Line.** "A lady of the Court. What she promises she does, and she holds you to yours."
- **Tip.** "She is strongest inside her ring. Fight her outside it, or not at all."
- **Lore.** Three kinds: of the cloud, of the water, of the wood. Each helps a hero she has chosen and ruins a man who lies to her, and both stories end the same way if he boasts.
- **Look.** A tall woman in white with unbound hair to the knee; the feet are not shown.
- **New.** Re-dress.

### The Vila of the Brow
`vila_of_brow` · *Vila s Čela* · the Green Court, rank VII · caster · air, grass · one of a kind · not a kill
- **Post.** The Grove, and the stone she keeps. Her test is in BOSSES.md.
- **Line.** "The lady of the Court. She keeps the stone that will not speak to men."
- **Tip.** "You broke a promise in her hearing. Go back and keep it."
- **Lore.** She remembers the Seven. She gave the first dukes the oaks for one fleet and was asked for a second.
- **Look.** A vila of the cloud: white, crowned with oak leaves, a bow she does not need to draw.
- **New.** Re-dress.

### The Old Oak
`old_oak` · *Stari hrast* · the Green Court, rank VII · colossus · electric, grass · an apex
- **Post.** The summit of Perun's Brow: the one oak, struck a hundred times and alive. Its trial in BOSSES.md.
- **Line.** "The oak on the summit. The Thunderer has struck it a hundred times."
- **Tip.** "It is not to be felled. Stand the storm, and take what falls."
- **Lore.** The old faith's holiest tree and the Tree's own image. Whoever comes up with an axe meets the storm first, then the roots.
- **Look.** A split, black-barked oak against the sky, green at the top.
- **New.** A boss that is its ground; `thunderbolt`.

## 8. The Stonefolk · HOSTS.md 9

The dwarves cut the Seven's stones and were paid in a promise the kingdom forgot. They are
strangers, not enemies: the fights here are with their vermin, their outcasts and the things
they made and shut in. They mine the old footings, the Giants' work, for stone no quarry
gives. Asked about the first age they say what everyone says, that those people were vile,
and no more.

### Kobold
`kobold` · *malić* · the Stonefolk, rank I · infiltrator · ground · 45
- **Post.** The Old Lead Mine in the Vale; the worked-out galleries of the Quarry Hills. In fours, each with a candle.
- **Fights.** `dagger`, `stone_throw`.
- **Answer.** It will not fight in the dark. Put its candle out with a kick, a gust or water, and it runs.
- **Line.** "A miner's pest with a candle on its head. It knocks before the roof falls."
- **Tip.** "Put its candle out and it runs. It will not fight in the dark."
- **Lore.** Miners hear them knocking in the rock. Three slow knocks mean a fall is coming; the pattern the kobolds use among themselves is the one the Dwarf Door answers to.
- **Look.** Knee-high, grey, a tallow candle stuck to its cap.
- **New.** Small body.

### Gnome
`gnome` · *macić* · the Stonefolk, rank II · caster · electric, ground · 100
- **Post.** The sheds of the Powder Mill, stealing powder; the machine rooms of the Under-Quarry.
- **Fights.** `pistol`, `slip`, `quake` (as traps set beforehand).
- **Answer.** His ground is trapped: watch the ground, not him. Get behind him and take the red cap, and he gives up and bargains.
- **Line.** "A red cap, clever hands and a room full of things that go off."
- **Tip.** "Watch the ground, not him. Take the red cap and he gives up."
- **Lore.** The coast says whoever snatches a macic's cap may ask for treasure. What he gives is true and never what was meant.
- **Look.** Thigh-high, a beard, a red cap, pockets full of wire.
- **New.** Small body; a cap that can be taken.

### Dwarf Outcast
`dwarf_outcast` · *prognanik* · the Stonefolk, rank III · striker · fire, ground · 190
- **Post.** The upper galleries of the Under-Quarry. They sell powder to anyone: to the Faithless, and to the Horde.
- **Fights.** `axe`, `shield_bash`, `fortify`, `fireball` (a thrown flask).
- **Answer.** He cannot be knocked down. When he lights a fuse both hands are busy: strike then, or kick the flask back.
- **Line.** "A dwarf with no hall. He throws what powder he cannot sell."
- **Tip.** "When he lights a fuse both his hands are busy. That is your moment."
- **Lore.** Tvrdan put them out for selling the thunder to strangers. They say he keeps it for a kingdom that has not paid for seven stones.
- **Look.** Chest-high and as broad, a singed beard, a bandolier of clay flasks.
- **New.** Re-dress, short and broad.

### Dwarf Shot
`dwarf_shot` · *gromar* · the Stonefolk, rank III · caster · electric · 150
- **Post.** The galleries behind the Dwarf Door, where they shoot only peace-breakers. The outcasts have their own in the Under-Quarry. Their guns stand in the king's line at Gvozd, if their land's stone has spoken (GV-R2).
- **Fights.** `musket`, `carbine`, `brace`.
- **Answer.** One shot, a long time loading. Wait for it behind stone, then run at him.
- **Line.** "A dwarf behind a thunder-pipe. One shot, a long time loading."
- **Tip.** "Wait for the shot behind stone. Then run at him while he loads."
- **Lore.** The thunder weapons are the Stonefolk's, proved at the Powder Mill and sold only to those the dwarves will see. A character's own musket came through that door.
- **Look.** A dwarf at a loophole, a slow-match glowing.
- **New.** Re-dress, short and broad.

### Rune-cutter
`rune_cutter` · *rezar* · the Stonefolk, rank IV · caster · ground · 400
- **Post.** The sealed doors of the Under-Quarry, which an outcast cutter is unsealing one by one.
- **Fights.** `seal_of_silence`, `fortify`, `quake`. He cuts his marks in the ground and they stay.
- **Answer.** Step off the marks, or break them with a heavy blow on the ground. Without them he is only a dwarf.
- **Line.** "Cuts strokes and notches in the ground. Each mark does one thing, for long."
- **Tip.** "Step off his marks or break them with a heavy blow. Then he is only a dwarf."
- **Lore.** The Stonefolk's writing is strokes and notches, cut and never drawn. It is the oldest of the three scripts, and the maker's mark that the kingdom forgot is written in it.
- **Look.** A dwarf with a mallet, a chisel and knees white with dust.
- **New.** Re-dress; marks that can be broken.

### Gargoyle
`gargoyle` · *kamena zvijer* · the Stonefolk, rank V · infiltrator · ground, air · 1,300
- **Post.** Above the door in the White Face. On the gables of churches whose carving was never paid for.
- **Fights.** `swoop`, `claw`, `stone_throw`, `fortify`.
- **Answer.** On its perch it is stone and nothing bites. It is flesh in the air and for a few breaths after it lands.
- **Line.** "Carved by dwarves to watch a door. It is stone until you have walked past."
- **Tip.** "On its perch it is stone. Strike it in the air, or just after it lands."
- **Lore.** The beasts on the people's altar screens, the griffins and the birds in the knotwork, are the same hand's work. The ones on screens were paid for.
- **Look.** A winged stone beast with the knot's three strands cut down its back.
- **New.** Wings; stone when still.

### Golem
`golem` · *kameni sluga* · the Stonefolk, rank VI · colossus · ground · 3,600
- **Post.** The lowest gallery of the Under-Quarry, under the ribs. It still has its orders. Fight in BOSSES.md.
- **Line.** "A stone servant with a word in its mouth. It does what the word says."
- **Tip.** "Do not try to break it. Change the word."
- **Lore.** The dwarves closed the Under-Quarry and left it to keep the galleries shut. Its word says: let nothing up. It was not told what to do about people coming down.
- **Look.** Blocks pinned with bronze, taller than the gallery it stands in, a slot where a mouth would be.
- **New.** Big body; a word that can be changed.

### Tvrdan
`tvrdan` · *Tvrdan, kralj pod gorom* · the Stonefolk, rank VII · colossus · ground, fire · one of a kind · not a kill
- **Post.** The hall behind the Dwarf Door. He names the price of Klukas's stone. His bout in BOSSES.md.
- **Line.** "The Mountain King. He was paid in a promise, and he has kept the receipt."
- **Tip.** "Three falls and the bout is his. He does not strike a man who is down."
- **Lore.** He does not want gold. He wants the kingdom to say whose work its stones are, which is what was promised.
- **Look.** A dwarf as broad as a door, a grey beard plaited in three strands, a hammer nobody else lifts.
- **New.** Re-dress, short and broad.

## 9. The Tower and the East · HOSTS.md 10

Learning that went wrong, and learning from abroad. The storm-scholars of the thirteenth
school; the engines of the eastern emperor, who says the dead city is his; the Saracen
binders of the Unsworn Shore and what they keep in brass. The Greeks and the Saracens are
people, met to talk to. What is fought is what they made or bound.

### Homunculus
`homunculus` · *čovječuljak* · the Tower, rank I · caster · fire or water, by its flask · 40
- **Post.** Round any scholar at work: the diggings in the Baths of Mirine, the cells on the Thunder Stair. In threes, each fetching something.
- **Fights.** `firebolt` or `ice_shard`, whichever flask it is holding; `slip`.
- **Answer.** It is carrying something to its master, and he is stronger when it arrives. Stop it on the way.
- **Line.** "A bottle-born servant no higher than your knee. It fetches for its master."
- **Tip.** "It is carrying something to its master. Stop it before it arrives."
- **Lore.** Grown in a flask from a recipe the monks are forbidden to copy and have copied. It lives a year and wants only to be useful.
- **Look.** A grey doll of a man with a glass stopper in its back.
- **New.** Small body; a servant that runs errands in a fight.

### Apprentice
`apprentice` · *dijak* · the Tower, rank II · caster · one element each · 110
- **Post.** The High Street of Mirine, copying inscriptions for a master. Some are people to talk to. Those in the School's pay are not.
- **Fights.** `wand`, one of `firebolt`, `ice_shard`, `spark`; `blink`.
- **Answer.** It has learned one spell. Get close and it has nothing else.
- **Line.** "A pupil with one spell and a great deal of confidence."
- **Tip.** "It knows one spell. Get close and it has nothing else."
- **Lore.** Twelve to a class. They are told that one of the twelve is kept, and each is sure it will be one of the other eleven.
- **Look.** A patched gown, ink on the fingers, a wax tablet at the belt.
- **New.** Re-dress.

### Automaton
`automaton` · *mjedeni konjanik* · the Tower, rank III · striker · electric, ground · 180
- **Post.** The gate of the Greeks' Camp, where they are sentries and leave the peaceful alone. One has run down and walked off into the Baths.
- **Fights.** `thrust`, `charge`, `brace`. The same round, exactly, every time.
- **Answer.** It repeats itself. Watch one round, then stand where it does not strike. Frozen, its gears jam.
- **Line.** "A brass horseman from the emperor's clock. It does the same thing every time."
- **Tip.** "It repeats itself exactly. Watch one round, then stand where it does not strike."
- **Lore.** The emperor's clock has twelve brass horsemen, one for each hour. The envoy brought four as a gift for the king and has not yet said what he wants for them.
- **Look.** A hollow brass rider on a wheeled horse, a key between the shoulders.
- **New.** Rider, rigid; a fixed round of blows.

### Walking Statue
`walking_statue` · *kip* · the Tower, rank III · colossus · ground · 210
- **Post.** The forum and the High Street of Mirine, by night. Each is a citizen of the dead city with a piece missing, and is looking for it.
- **Fights.** `slam`, `overhead`.
- **Answer.** Marble turns a blade. Strike from the side where the piece is missing: the break is soft.
- **Line.** "Marble, a citizen of the dead city, missing a piece and looking for it."
- **Tip.** "Marble turns a blade. Strike from the side where the piece is missing."
- **Lore.** The villages burn the city's marble for lime. An arm goes into the kiln and the rest gets down from its plinth. Whoever brings a piece back sees a statue climb up again and stand.
- **Look.** A white senator or matron lacking an arm, a hand or a face.
- **New.** Re-dress in stone; a weak side.

### Wizard
`wizard` · *grabancijaš* · the Tower, rank IV · caster · electric, air · 380
- **Post.** The cells of the Thunder Stair. In high summer, a village door in the Vale: a ragged scholar asks for milk.
- **Fights.** `thunderbolt`, `hail`, `gust`, `blink`.
- **Answer.** The calm is at his feet: he cannot call hail on himself. Get close and stagger him, and the book leaves his hand.
- **Line.** "A ragged scholar of the thirteenth school. He asks for milk, then calls hail."
- **Tip.** "The calm is at his feet. Get close and knock the book out of his hand."
- **Lore.** The pupil of the thirteenth school who was not kept. He may ride a dragon and lead the hail. Give him milk and he leads it past your vineyard to somebody else's.
- **Look.** A torn black gown, a book on a chain, bare feet, a wet hat.
- **New.** Re-dress; `hail`.

### Bronze Lion
`bronze_lion` · *mjedeni lav* · the Tower, rank IV · striker · fire, ground · 500, might 1.4
- **Post.** A pair at the door of the Prefect's House, eight hundred years old. A newer pair before the envoy's tent, which only roars.
- **Fights.** `bite`, `leap`, `tiger_roar`.
- **Answer.** One roars while the other leaps, and each covers the other's pause. Pull one away and both have a gap.
- **Line.** "One of a pair from the emperor's throne. It roars, and its twin leaps."
- **Tip.** "Never stand before both. Pull one away and each has a pause."
- **Lore.** The emperor's throne has lions that roar by bellows, to frighten envoys. It works on envoys.
- **Look.** A gilt-bronze lion with a hinged jaw and a bellows in its chest.
- **New.** Four legs, rigid.

### Genie
`genie` · *duh* · the East, rank V · caster · air · 1,300
- **Post.** Wherever a binder has set one to guard: the outer doors of the Brass Caves. One sits in a lamp in Pomer's market that nobody can light.
- **Fights.** `gust`, `whirlwind`, `blink`, `illusion_slash`.
- **Answer.** It is bound to a vessel, and the vessel is in the room. Reach the vessel: who holds it is obeyed, and who breaks it has freed a genie.
- **Line.** "A spirit of the air bound to a vessel. It fights because it was told to."
- **Tip.** "It is bound to a vessel in the room. Reach the vessel, not the genie."
- **Lore.** The binders say God made them of wind before he made men of earth, and that binding one is a sin they mean to repent of later.
- **Look.** A man to the waist and a turning wind below it.
- **New.** Shapeless below the waist; a vessel that commands.

### Ifrit
`ifrit` · *ifrit* · the East, rank V · colossus · fire · 1,800, might 2.0
- **Post.** The inner halls of the Brass Caves. They serve Rangaros, who holds their deeds. He is their lord, of rank VI, and has a hearing or a fight of his own in the counting hall (BOSSES.md).
- **Fights.** `fire_blow`, `flame_burst`, `fireball`, `charge`.
- **Answer.** It wears its flame like a coat, and the coat is what burns you. Water or frost puts it out for a while.
- **Line.** "A spirit of smokeless fire. It keeps the letter of every bargain."
- **Tip.** "Water puts out the flame it wears. Hit it while the coat is out."
- **Lore.** Bound by contract, not by a vessel, and proud of the difference. An ifrit reads a bargain more carefully than the man who wrote it.
- **Look.** Brass-skinned, horned with flame, a written collar.
- **New.** Big body.

### Naga
`naga` · *naga* · the East, rank VI · striker · water, ground · 3,400 · one of a kind
- **Post.** The treasury door of the Brass Caves. Fight in BOSSES.md.
- **Line.** "A serpent-woman from farther east than the binders. She guards what is not hers."
- **Tip.** "She strikes twice for each blow of yours. Make her turn: the coil is slow."
- **Lore.** She took a binder's wage three binders ago and has outlived all three. She is owed, and she is counting.
- **Look.** A woman to the hips, a cobra's hood behind her head, a coil as long as a ship's boat.
- **New.** Serpent with a woman's upper body.

### Titan
`titan` · *mjedeni div* · the Tower, rank VII · colossus · electric, ground · bodies of 6,000 · an apex
- **Post.** The end of the High Street in Mirine. Some mornings it stands somewhere else. Fight in BOSSES.md.
- **Line.** "The bronze giant of the dead city. Some mornings it stands somewhere else."
- **Tip.** "It is a made thing with a Giant's tooth in its chest. Open the chest."
- **Lore.** The empire dug up a Giant and made a thing in its image, a third of the size, to hold the harbour. It stood still while it was given oil. Nobody has oiled it for five hundred years.
- **Look.** Green bronze, as tall as the aqueduct, a door in its breast.
- **New.** Big body, several bodies; a boss one climbs.

## 10. The Deep · HOSTS.md 11

Under every land, and spoken of in none. The caves are where the mud drained away, and
what lives in them has been there a long time: the eyeless cave-folk, harpies in the shafts,
the snake-haired women, the bull-heads of the Maze, and a court of the vilas that went under.

### Cave-folk
`cave_folk` · *špiljar* · the Deep, rank I · striker · ground · 55
- **Post.** In fives in the lower galleries of the Old Lead Mine and the Under-Quarry, on the ledges of the Mouth, and all through the approach to the Maze.
- **Fights.** `thrust`, `brace`.
- **Answer.** They hunt by sound. A thunder weapon brings the next pack. A thunderclap or a roar staggers every one that hears it.
- **Line.** "Eyeless and pale. It hears your heart from across the cave."
- **Tip.** "They hunt by sound. A thunderclap staggers every one that hears it."
- **Lore.** They trade with nobody who shouts, and fear the dwarves' pipes above all things. Salt left quietly at a fork is paid for with a line of white stones along the safe ledge. Their priests carry the only eye the tribe has.
- **Look.** Hunched, white, smooth where the eyes should be, ears like a bat's.
- **New.** Re-dress with a new head; creatures that sense sound.

### Cave Stalker
`cave_stalker` · *stropnik* · the Deep, rank I · infiltrator · ground · 50
- **Post.** The roofs of low galleries: the deepest level of the Old Lead Mine, the first turnings of the Maze.
- **Fights.** `backstab`, `dagger`, `slip`.
- **Answer.** Dust falls before it does. Step aside and it lands Exposed.
- **Line.** "Hangs from the roof of a low gallery and drops on the last in line."
- **Tip.** "Dust falls before it does. Step aside and it lands badly."
- **Lore.** The cave-folk's hunters. They take the last of a line because the last is not heard to stop.
- **Look.** A cave-man flat against the roof, long-fingered, upside down.
- **New.** Re-dress; a drop from above.

### Harpy
`harpy` · *harpija* · the Deep, rank II · infiltrator · air · 110
- **Post.** The arches of the aqueduct at Mirine, where they eat what is left for the dead. The Hanging Bridge in the Ponor.
- **Fights.** `swoop`, `claw`, `screech`.
- **Answer.** It cannot swoop under a roof. Fight from a doorway or an arch and it has to land and walk.
- **Line.** "A woman's face, a vulture's body and a voice like tearing cloth."
- **Tip.** "It cannot swoop under a roof. Fight from a doorway and it has to walk."
- **Lore.** The people leave bread and wine on the tombs at All Souls. The harpies take it, which the people count as an insult to the dead and the dead seem to also.
- **Look.** Grey wings, a hag's face, talons, rags of its last meal.
- **New.** Wings.

### Pale Archer
`pale_archer` · *podzemni vilenjak* · the Deep, rank III · infiltrator · water, air · 160
- **Post.** The Roots under Perun's Brow; the upper ring of the Maze. They serve the vila who went under.
- **Fights.** `bow`, `shadow_dart`, `vanish`.
- **Answer.** It aims at whoever carries the light. Let your strongest carry the lamp, or put it out and meet them blind.
- **Line.** "An elf of the Court that went under. It shoots at whoever carries the light."
- **Tip.** "It aims at the light. Let your strongest carry the lamp."
- **Lore.** They followed their lady down when the first fleet was cut, and have not forgiven the Court for staying up, or the kingdom for the axes.
- **Look.** Chalk-white, black-eyed, a bow strung with root.
- **New.** Re-dress; a carried lamp that draws fire.

### Evil Eye
`evil_eye` · *urok* · the Deep, rank III · caster · air · 130
- **Post.** With any large pack of cave-folk: a blind elder carries it in a cage of bone on a pole.
- **Fights.** `ill_look`, `shadow_dart`.
- **Answer.** The eye sees where the pole points. Break the line with a pillar, or stagger the bearer and the look swings away.
- **Line.** "A blind elder carrying one great eye in a cage. The eye does the looking."
- **Tip.** "The eye sees where the pole points. Stagger the bearer and it looks away."
- **Lore.** The people fear the ill look of a neighbour and tie red thread against it. The cave-folk have made the fear into a thing and feed it.
- **Look.** A lidless eye as big as a head in a bone lantern, held up over the pack.
- **New.** Re-dress with a carried eye; `ill_look`.

### Medusa
`medusa` · *zmijokosa* · the Deep, rank IV · caster · ground, grass · 420, might 1.3
- **Post.** The Statue Garden above the Maze, among those who came before you.
- **Fights.** `bow`, `venom_thorn`, `stone_gaze`.
- **Answer.** The snakes rise just before she looks. Get behind a statue: stone cannot be turned to stone.
- **Line.** "Snakes for hair and a bow. The snakes rise just before she looks."
- **Tip.** "When the snakes rise, get behind a statue. Stone cannot be turned to stone."
- **Lore.** Ljutica's daughters. The miller of Slapovi has a daughter in that garden and goes up at noon, when they sleep, to talk to her.
- **Look.** A woman in a green shift, a hood of vipers, a short horn bow.
- **New.** Re-dress with a head of snakes.

### Minotaur
`minotaur` · *bikoglav* · the Deep, rank V · colossus · ground · 1,700, might 2.0
- **Post.** The gates of the Maze, one at each. Karn, at the outer door, talks before he fights and would rather talk.
- **Fights.** `greataxe`, `charge`, `bellow`, `earthshaker`.
- **Answer.** He needs a straight run. Fight him at a corner and he cannot charge.
- **Line.** "A bull's head on a giant's shoulders. He knows every turning."
- **Tip.** "He needs a straight run. Fight him at a corner and he cannot charge."
- **Lore.** The bull-heads have kept the Maze since before the people came. They say they were shut in. They do not say by whom, and the door has no lock on the inside.
- **Look.** Short kin in height, horned, a nose-ring, an axe with two blades.
- **New.** Big body with a bull's head.

### Manticore
`manticore` · *mantikora* · the Deep, rank VI · striker · grass, fire · 3,300 · one of a kind
- **Post.** The middle ring of the Maze. The lord's hound. Fight in BOSSES.md.
- **Line.** "A lion's body, a man's face, a tail that throws spines. It talks as it kills."
- **Tip.** "The tail throws at the farthest of you. Stand close and it has only teeth."
- **Lore.** It asks each party the way out and eats those who do not know. It has never been told, and it has asked for a very long time.
- **Look.** Red, maned, three rows of teeth in an old man's face.
- **New.** Four legs with wings.

### Dark Vila
`dark_vila` · *crna vila* · the Deep, rank VI · caster · water, ground · 3,000 · one of a kind
- **Post.** Ildina, in the Roots under Perun's Brow. Fight, or none, in BOSSES.md.
- **Line.** "Ildina, a vila who went under. She has not seen the sky since the first fleet."
- **Tip.** "She fights in the dark she brought. Carry a light and keep it lit."
- **Lore.** Sister to the Vila of the Brow. When the Court gave the dukes their oaks she called it a sale and went down. Half the Court's elves went with her.
- **Look.** A vila with hair gone white and eyes gone black, crowned with roots.
- **New.** Re-dress.

### Medusa Queen
`medusa_queen` · *Ljutica* · the Deep, rank VI · caster · ground · 3,500 · one of a kind
- **Post.** The inner court of the Statue Garden. Fight in BOSSES.md.
- **Line.** "Ljutica, queen of the garden. Every statue here was looking at her."
- **Tip.** "Do not look for her. Look for her shadow on the ground."
- **Lore.** The people's word for a viper is her name. She keeps her statues as other queens keep a court, and she is lonely in a way she will explain if allowed.
- **Look.** Tall, crowned with horned vipers, a serpent's body from the knees.
- **New.** Serpent with a woman's upper body.

### Lord of the Maze
`lord_of_maze` · *Gospodar labirinta* · the Deep, rank VII · colossus · ground, fire · 6,000 · one of a kind
- **Post.** He walks the Maze, and Muhlo's stone stands at its middle. Fight in BOSSES.md.
- **Line.** "The lord of the bull-heads. He holds the stone at the middle of the Maze."
- **Tip.** "His bellow tells you where he is. When it stops, he is behind you."
- **Lore.** The Maze is the cellar of a buried house: a Giant's footings with men's corridors cut through them. He has never been out of it and does not believe there is an out.
- **Look.** A bull-head half again the size of the others, horns tipped with bronze, scars like a map.
- **New.** Big body; a boss that roams.

## 11. The Marsh-kin · HOSTS.md 12

The Saltmarsh's own. They are no host under one lord: the dog-heads raid, dig and sell, and
the lizard-folk hold the reed channels and held them before there were salt pans.

### Great Dragonfly
`dragonfly` · *vilin konjic* · the Marsh-kin, rank I · infiltrator · air · 40
- **Post.** In threes over the reed channels. The lizard-folk fly them as other people fly hawks.
- **Fights.** `bite`, `dash`.
- **Answer.** It darts in a straight line and hovers between darts. Step aside and hit it in the hover.
- **Line.** "A dragonfly as long as an arm. It hovers, then it is on you."
- **Tip.** "It darts in a straight line. Step aside and hit it while it hovers."
- **Lore.** The people's word for it means the vila's little horse. Nobody has seen a vila on one, but the name is older than the kingdom.
- **Look.** Blue-green, glass-winged, jaws like shears.
- **New.** Wings.

### Midge Cloud
`midge_cloud` · *roj* · the Marsh-kin, rank I · caster · air · 45
- **Post.** Over still water on the Stake Road at dusk and dawn.
- **Fights.** It bites all over at once: slow hurt and Weakened while one stands in it.
- **Answer.** A blade goes through it. Fire, smoke or a gust scatters it.
- **Line.** "A grey cloud over the reeds that bites all over at once."
- **Tip.** "A blade goes through it. Fire, smoke or a gust scatters it."
- **Lore.** The salt-workers burn wet reed in iron pots along the causeway. A pot that has gone out means somebody did not come back to tend it.
- **Look.** A standing haze with a whine in it.
- **New.** Shapeless; a body blades do not hurt.

### Psoglav
`psoglav` · *psoglav* · the Marsh-kin, rank II · striker · ground · 140
- **Post.** The far end of the Stake Road; the gate of the Dog-king's Mound; Solila's edge, on a raid.
- **Fights.** `axe`, `bite`, `charge`.
- **Answer.** They smell blood, and all go for whoever is Bleeding. Bind the wound, or let the one behind the shield be the one who bleeds.
- **Line.** "A man's body, a dog's head, iron teeth. It smells who is bleeding."
- **Tip.** "They all go for whoever bleeds. Bind the wound or stand behind a shield."
- **Lore.** They take the living to sell and the dead to eat. The people have feared them since the old homeland and tell children the dog-heads can smell a lie.
- **Look.** A hound's head on a man's shoulders, grey teeth, rags of other people's clothes.
- **New.** Re-dress with a dog's head.

### Psoglav Digger
`psoglav_digger` · *grobar* · the Marsh-kin, rank II · striker · ground · 120
- **Post.** Down a pit in a graveyard on the Vale road; at the Nameless Barrow in the Quarry Hills, where the Horde has hired them to open it. Two on the Dog-king's Mound in the Saltmarsh, which is everything they have dug up (SM-S3).
- **Fights.** `mace`, `murk` (thrown earth), `bite`.
- **Answer.** Do not jump into the pit. It comes up loaded and slow: wait at the edge.
- **Line.** "A dog-head with a spade, down a hole in a graveyard."
- **Tip.** "Do not jump into the pit. It comes up loaded and slow. Wait at the edge."
- **Lore.** They dig up what the people bury, and what was buried long before the people. The bone-diggers of Vala buy from them and do not ask.
- **Look.** A dog-head caked in red earth with a spade and a sack.
- **New.** Re-dress with a dog's head; `murk`.

### Lizard Spear
`lizard_spear` · *gušter* · the Marsh-kin, rank III · striker · water · 170
- **Post.** The reed channels on both sides of the Stake Road. They hold them as a kindred holds its land.
- **Fights.** `thrust`, `tail_sweep`, `dash`, `burrow` (under water).
- **Answer.** It goes under and comes up behind the last of you. Chilled, it is slow twice over: frost on the water is the answer.
- **Line.** "A lizard that walks upright and keeps the reed channels. Cold slows it."
- **Tip.** "It goes under and comes up behind you. Chill the water and it is slow."
- **Lore.** The salt pans were theirs. They have a law, a count of their dead and a claim, and one of them has been exiled for saying the claim could be argued instead of fought.
- **Look.** Green-brown, crested, a fish-spear, wet.
- **New.** Re-dress with a lizard's head and tail.

### Lizard Skulker
`lizard_skulker` · *puhač* · the Marsh-kin, rank III · infiltrator · grass, air · 120
- **Post.** In the reeds beside every crossing the lizard-folk mean to close.
- **Fights.** `venom_thorn`, `vanish`, `poison_cloud`.
- **Answer.** Reeds that move against the wind are hiding it. Burn them or blow them flat.
- **Line.** "A blowpipe in the reeds. You see the dart before you see the lizard."
- **Tip.** "Reeds that move against the wind are hiding it. Burn them or blow them flat."
- **Lore.** The venom is from a marsh frog and does not kill. The lizard-folk say this is mercy. The salt-workers say it keeps the catch fresh.
- **Look.** Mottled like reed shadow, a long pipe, eyes at the waterline.
- **New.** Re-dress with a lizard's head and tail.

### Pack-lord
`pack_lord` · *vođa čopora* · the Marsh-kin, rank IV · striker · ground · 480, might 1.4
- **Post.** At the head of every raid on Solila; the gate of the Mound.
- **Fights.** `greataxe`, `charge`, `tiger_roar`, `howl`.
- **Answer.** He throws his head back to howl, and a howl brings two more. Break it. When he falls the pack carries off its dead and goes.
- **Line.** "The biggest dog-head, on a horse's legs. When he howls, more come."
- **Tip.** "He throws his head back to howl. Break it, or count on two more."
- **Lore.** The old tales give the dog-heads a horse's legs and one eye. Only the lords have the legs. Nobody has asked them about the eye.
- **Look.** A dog-head on hooves, taller than a rider, a necklace of bells.
- **New.** Re-dress with a dog's head and a horse's legs.

### Dog-king
`dog_king` · *Pasji kralj* · the Marsh-kin, rank V · colossus · ground · 1,600, might 2.0 · one of a kind
- **Post.** Hogar, on the Dog-king's Mound, on a heap of everything his people dug up. Fight in BOSSES.md.
- **Fights.** `warhammer`, `bellow`, `stone_throw` (bones), `howl`.
- **Answer.** He throws bones for the pack to fetch. Do not stand where one lands.
- **Line.** "Hogar, king of the dog-heads, on a mound of everything they dug up."
- **Tip.** "He throws bones for his pack to fetch. Do not stand where one lands."
- **Lore.** He sells the living to the Faithless and the old dead to the bone-diggers, and he has a king's opinion of himself. The Mound is older than he is and nobody has looked at what it is a mound of.
- **Look.** A huge grey dog-head in a crown hammered from church plate.
- **New.** Big body with a dog's head.

### Marsh Wyvern
`marsh_wyvern` · *blatni šarkanj* · the Marsh-kin, rank V · infiltrator · water, grass · 1,400
- **Post.** The Ship Graves. It nests in the ribs of a broken hull beside the captain's, and hunts the mud between the wrecks.
- **Fights.** `swoop`, `burrow` (through mud), `venom_bolt`, `bite`.
- **Answer.** It dives into the mud and comes up under you. It cannot come up through timber: stand on the wreck.
- **Line.** "A mud-coloured wyvern that nests in a wreck. It comes up from under you."
- **Tip.** "It cannot come up through timber. Stand on the wreck, not the mud."
- **Lore.** The wrecks are the old dukes' blockships, sunk to shut the lagoon against a fleet. They did their work. Now something lives in them.
- **Look.** Brown, slick, wings like wet leather, a crest of reed.
- **New.** Wings; `burrow`.

### Marsh Hydra
`marsh_hydra` · *sedmoglava* · the Marsh-kin, rank VI · colossus · water, grass · seven heads of 500
- **Post.** Coiled round Lobel's stone on the Dukes' Islet, which shows at the lowest tide. Fight in BOSSES.md.
- **Line.** "Seven heads, coiled round the drowned stone on the Dukes' Islet."
- **Tip.** "Seven heads and one tide. Burn each stump, and watch the water."
- **Lore.** It came up the lagoon when the water rose and took the islet as a nest. The dukes under it do not walk. It may be the only thing in the marsh keeping them down.
- **Look.** A black-green knot of necks on a white stone, at low water.
- **New.** Serpent, several bodies.

### The Bukavac
`bukavac` · *Bukavac* · the Marsh-kin, rank VII · colossus · water · bodies of 6,000 · an apex
- **Post.** The open lagoon, at night. Fight in BOSSES.md.
- **Line.** "Six legs, twisted horns and a boom like a drum under water. It comes at night."
- **Tip.** "The boom comes before the leap. When the lagoon goes quiet, leave the water."
- **Lore.** The people named it for the bittern, whose boom it has. It climbs out of the water onto boats and men. No salt-worker has seen it and lived, and all of them have heard it.
- **Look.** A slick six-legged bulk with horns like a wrung cloth.
- **New.** Six legs, several bodies.

## 12. The Elements (*Stihije*) · HOSTS.md 13

Nobody sends an elemental. It happens where something went wrong with fire, water or earth:
a hearth sworn falsely over, a spring fouled, a quarry cut that killed men, a vineyard with
no family left to prune it. Put the wrong right and it does not stand again.

### Wisp
`wisp` · *svjećica* · the Elements, rank I · caster · fire, air · 40
- **Post.** Off the Stake Road in the Saltmarsh, at night, over the deep mud. On the field of the Five Churches.
- **Fights.** `firebolt`, `blink`.
- **Answer.** It hurts only those who leave the road to reach it. Stay on the stakes.
- **Line.** "A small light over the marsh. It wants you to follow it off the road."
- **Tip.** "It hurts only those who leave the road. Stay on the stakes."
- **Lore.** The people say each is somebody who drowned with a lamp in his hand. The salt-workers count them, and the count has gone up every year since 1089.
- **Look.** A candle flame with nothing under it.
- **New.** Shapeless.

### Ember
`ember_elemental` · *žeravica* · the Elements, rank II · striker · fire · 130
- **Post.** Burnt mills; charcoal clamps on the Brow; the Arena's sand at night, which is warmer than it should be.
- **Fights.** `fire_blow`, `flame_burst`.
- **Answer.** Fire feeds it. Water or frost shrinks it to nothing.
- **Line.** "A walking heap of live coals. Fire feeds it. Water shrinks it."
- **Tip.** "Do not use fire on it. Water or frost shrinks it to nothing."
- **Lore.** A fire that was left to burn out alone. The Fire-smith's priests say it is looking for a hearth.
- **Look.** Coals in the rough shape of a child, grey outside, red in the joints.
- **New.** Shapeless.

### Rime
`rime_elemental` · *inje* · the Elements, rank II · caster · water · 130
- **Post.** The spray of the Mouth in winter; frozen mill-races in the Twelve Days; the north side of the Brow. On the day the White Lady is drowned they walk beside the straw woman to the river (QUESTS.md, YR-2).
- **Fights.** `water_blow`, `ice_shard`, `chill_wave`.
- **Answer.** Count its breaths: the third freezes you. Step out before it, and bring fire.
- **Line.** "Frost in the shape of something walking. Three of its breaths and you are ice."
- **Tip.** "Count its breaths. Step out before the third, and bring fire."
- **Lore.** Winter is a lady who is drowned every spring, the old women say, and until then she has servants.
- **Look.** A figure of hoar-frost that creaks.
- **New.** Shapeless.

### Thorn
`thorn_elemental` · *trnjak* · the Elements, rank III · colossus · grass · 180
- **Post.** The Lasnicici's vineyard beside Buga's stone, gone wild since the family that pruned it died. The edge of the Grove.
- **Fights.** `grass_blow`, `briar_burst`, `entangle`.
- **Answer.** It roots whoever comes near. Stay out of its ring; a blade cuts a rooted friend free.
- **Line.** "A hedge that has pulled itself up and walks. It roots whoever comes near."
- **Tip.** "Stay out of its ring. A blade cuts a friend free of the roots."
- **Lore.** A vine nobody prunes for eight years goes back to what it was. Prune the vineyard and this one does not stand again.
- **Look.** Bramble and old vine wound into a walking stack.
- **New.** Shapeless.

### Whirlwind
`wind_elemental` · *vijavica* · the Elements, rank III · caster · air · 160
- **Post.** The open turns of the Thunder Stair; the Giant's Causeway; the High Pass.
- **Fights.** `air_blow`, `gust`, `whirlwind`.
- **Answer.** It throws people off high places. Put a wall behind you, not a drop. It cannot throw what is Rooted.
- **Line.** "A whirl of wind with grit in it. It throws people off high places."
- **Tip.** "Put a wall behind you, not a drop. It cannot throw what is rooted."
- **Lore.** The old faith's Scatterer has grandchildren, and these are the ones he does not own to.
- **Look.** A turning column of dust and dead leaves.
- **New.** Shapeless.

### Storm
`storm_elemental` · *olujnik* · the Elements, rank IV · caster · electric · 420, might 1.3
- **Post.** The summit paths of the Brow in bad weather; any storm-scholar's cell.
- **Fights.** `electric_blow`, `static`, `thunderbolt`, `thunderclap`.
- **Answer.** Its bolt jumps between those who stand close, and it strikes the tallest thing. Stand apart and do not be the tallest.
- **Line.** "A thunderhead come down to walk. Its bolt jumps from one of you to the next."
- **Tip.** "Stand apart. It strikes the tallest thing, so do not be it."
- **Lore.** The Thunderer strikes liars. A storm that walks about by itself has lost track of whom it was sent for.
- **Look.** A dark cloud at head height with light inside.
- **New.** Shapeless.

### Stone
`stone_elemental` · *kamenjak* · the Elements, rank V · colossus · ground · 1,500, might 1.9
- **Post.** The spoil heap under the White Face, where a cut went wrong and buried a gang.
- **Fights.** `ground_blow`, `slam`, `quake`, `earthshaker`, `fortify`.
- **Answer.** Edges do nothing. Only heavy blows count, and after it slams its heart-stone shows: hit that.
- **Line.** "A heap of quarry spoil with a shape and a grudge. Edges do nothing to it."
- **Tip.** "Only heavy blows count. After it slams, its heart-stone shows. Hit that."
- **Lore.** Eleven cutters are under that heap and were never dug out. Dig them out and bury them, the master cutter says, and it will lie down.
- **Look.** White rubble walking, with eleven pairs of boots somewhere in it.
- **New.** Big body.

### Living Fog
`living_fog` · *magla* · the Elements, rank V · caster · water, air · 1,200
- **Post.** The field of the Five Churches, always. The King's Road, for forty days this winter.
- **Fights.** `murk`, `chill_wave`. It cannot be struck where it is thin.
- **Answer.** It parts you from each other. Stay within reach; blow it thin with wind and the cold heart of it shows.
- **Line.** "The fog on the field is one thing, and it is hunting."
- **Tip.** "It parts you from each other. Stay within reach, and blow it thin with wind."
- **Lore.** The Watch rings a hand-bell every hundred breaths so that its patrols can find the way back. A column of the pope's Templars is somewhere in the same fog, as lost as anybody.
- **Look.** Fog with a colder, darker place in it that moves against the wind.
- **New.** Shapeless; a body that can be hit only at its heart.

### Firebird
`firebird` · *ognjena ptica* · the Elements, rank VI · infiltrator · fire, air · 3,000 · one of a kind
- **Post.** The highest arch of the Arena at Mirine, above the warm sand. It came for the heat. Its fight, or its feather, in BOSSES.md.
- **Line.** "A bird of fire the size of a boat. One feather lights a hall for a year."
- **Tip.** "Do not try to kill it. Take one feather while it feeds, and run."
- **Lore.** The envoy's Varangian knows it from the tales of his own country and gives it that country's name. The monks say phoenix. The sand-keeper says it eats embers and is no trouble.
- **Look.** Gold and red, a tail like a comet, too bright to look at straight.
- **New.** Wings.

### The Ala
`ala` · *Ala* · the Elements, rank VII · caster · air, water · bodies of 6,000 · an apex
- **Post.** Over the vineyards of Monastery Valley at harvest, in any year the Vale's dragon is not there to meet it. Fight in BOSSES.md.
- **Line.** "The hail-beast. A black cloud with a mouth, coming for the vineyards."
- **Tip.** "It is fought from the ground, in the vines. Hold the rows until the dragon comes."
- **Lore.** It eats harvests. Every village that has a dragon has one to keep the Ala off, and pays the dragon for it. The Vale has not paid in eight years.
- **Look.** A storm front with a wolf's jaw and a snake's length.
- **New.** Shapeless, several bodies; `hail`.

## 13. The Tide · HOSTS.md 14

What the sea sends up, and those who live off it. The corsairs are people of the kingdom's
own tongue who took neither oath nor baptism: some are enemies, and many are not.

### Fish-folk
`fish_folk` · *glavoč* · the Tide, rank I · striker · water · 50
- **Post.** The bar of the Saltmarsh and the sea-gate, which they hold open. In fives, and one of the five carries a conch.
- **Fights.** `thrust`, `snare`; the conch-bearer has `horn_call`, which brings five more from the water.
- **Answer.** Dry, they are slow. Draw them up the beach and take the conch first.
- **Line.** "Big-headed, wide-mouthed, out of the sea in fives. One carries a conch."
- **Tip.** "Draw them up the beach. Dry, they are slow. Take the conch first."
- **Lore.** They want the lagoon deeper, and somebody has told them how to get it. They do not know whose errand they are on.
- **Look.** A goby's head on a man's body, a fish-spear, a net of weed.
- **New.** Re-dress with a fish's head.

### Corsair
`corsair` · *gusar* · the Tide, rank II · striker · water, air · 140
- **Post.** The boats that raid the bar; the Wreckers' Lights. In Vala itself only against those who break Vala's peace. Three crews stand in the king's line at Gvozd, if their land's stone has spoken (GV-R2).
- **Fights.** `sword`, `throwing_knife`, `kick`, `dash`.
- **Answer.** He kicks sand, then stabs: guard after the kick. With his captain down he yields, and sparing him is remembered in Vala.
- **Line.** "A sea-robber of your own tongue who swore to nobody."
- **Tip.** "He kicks sand, then stabs. Guard after the kick."
- **Lore.** The dukes' fleet was manned by their grandfathers. They say the kingdom left them, not the other way about, and three of their ships still sail under an old duke's name.
- **Look.** A red cap, a short sword, bare feet, a tattooed cross or none.
- **New.** Re-dress; enemies that yield.

### Wrecker
`wrecker` · *svjetlar* · the Tide, rank II · infiltrator · fire · 120
- **Post.** The Wreckers' Lights, on the cliff path, by night.
- **Fights.** `backstab`, `snare`, `firebolt` (a thrown lamp).
- **Answer.** The light you are walking toward is his, and the path to it is netted. Put out his lantern: he has stared at it so long that he is blind without it.
- **Line.** "Shows a false light on the cliff and waits where the ship comes in."
- **Tip.** "Put out his lantern. He is blind without it."
- **Lore.** Vala's prince hangs wreckers when he catches them. He says a corsair robs a ship and a wrecker robs the sea.
- **Look.** A hooded man with a lantern on a pole and a boat-hook.
- **New.** Re-dress.

### Siren
`siren` · *sirena* · the Tide, rank III · caster · water, air · 150
- **Post.** The Siren Rocks, out of reach. One of them talks.
- **Fights.** `siren_song`, `screech`, `ice_shard`.
- **Answer.** Whoever hears her walks into the sea. A shout drowns the song: a roar, a bellow or a thunderclap frees those near you.
- **Line.** "She sings from a rock. Whoever hears her walks into the sea."
- **Tip.** "A shout drowns the song. Roar or bellow, and your friends stop walking."
- **Lore.** The song is in the hearer's own tongue and is always about going home. The corsairs sail past with a drummer beating.
- **Look.** A woman to the waist, a grey seal below, hair like weed.
- **New.** A woman's upper body on a seal's; `siren_song`.

### Drowned Captain
`drowned_captain` · *utopljeni kapetan* · the Tide, rank IV · striker · water · 500, might 1.4
- **Post.** The largest wreck of the Ship Graves. Captain Muncimir and his crew come up with every tide to sail a ship that is on the bottom.
- **Fights.** `sword_3`, `overhead`, `war_standard`, `raise_dead`.
- **Answer.** His crew stands again while he stands, and he stands again while the watch is on. Ring the ship's bell: it ends the watch, and they lie down.
- **Line.** "Captain of a ship that sank. He and his crew come up with every tide."
- **Tip.** "Ring the ship's bell. It ends the watch, and the crew lies down."
- **Lore.** He sank his own ship on a duke's order, to shut the lagoon, and stayed aboard to see it done properly. Nobody told him the war was over.
- **Look.** A bearded man in a mail coat grown over with mussels.
- **New.** Re-dress; a bell that ends the fight.

### Sea-witch
`sea_witch` · *morska vještica* · the Tide, rank IV · caster · water, electric · 380
- **Post.** A hut of wreck-timber on the Siren Rocks. She sells wind to corsairs and is a person to deal with until somebody cheats her.
- **Fights.** `thunderbolt`, `chill_wave`, `murk`, `static`.
- **Answer.** She unties three knots in a rope, and the third is a storm. Break her hold before the third comes loose.
- **Line.** "Sells wind in a knotted rope. The third knot is a storm."
- **Tip.** "She unties three knots. Break her hold before the third comes loose."
- **Lore.** The foreign king's law says that witches do not exist and are not to be tried. She has had it read to her and finds it a comfort.
- **Look.** An old woman in sealskin with a rope of three knots at her belt.
- **New.** Re-dress.

### Vodenjak
`vodenjak` · *vodenjak* · the Tide, rank V · caster · water · 1,400
- **Post.** Deep mill-ponds; the Pot Hall of the Sunken Court, where the Pot-keeper is one to bargain with (BOSSES.md).
- **Fights.** `grasp`, `water_blow`, `chill_wave`, `raise_dead` (the drowned).
- **Answer.** He keeps drowned souls under upturned pots. Turn his pots over: every soul let out is strength he loses.
- **Line.** "The water-man. He keeps the souls of the drowned under pots, on the bottom."
- **Tip.** "Turn his pots over. Every soul let out is strength he loses."
- **Lore.** He is courteous, he plays dice, and his left coat pocket drips whatever the weather. A miller who shares a pond with one loses a child or pays him another way.
- **Look.** A green-coated man with frog's eyes and wet footprints.
- **New.** Re-dress; pots that can be turned.

### Sea Serpent
`sea_serpent` · *morska zmija* · the Tide, rank V · colossus · water · head 900, coil 900
- **Post.** The channel between the Giant's Causeway and the Stack. It fights people on the reef from the water.
- **Fights.** `bite`, `grasp`, `tail_sweep`.
- **Answer.** It reaches only the low gaps between the reef's great stones. Stand on the high ones. When it lays its neck across the reef, cut.
- **Line.** "A serpent as long as the reef. It lays its neck across the rocks to take you."
- **Tip.** "Stand on the high stones. When its neck lies across the reef, cut."
- **Lore.** The reef is a spine, the corsairs say, and the serpent comes to it as a dog comes to a grave.
- **Look.** A grey-blue neck as thick as a barrel, a horse's mane of weed.
- **New.** Serpent, two bodies.

### Sea Giant
`sea_giant` · *morski div* · the Tide, rank VI · colossus · water, ground · 3,800 · one of a kind
- **Post.** Waist-deep off the Giant's Causeway, which he tends. Fight in BOSSES.md.
- **Line.** "A div of the sea, five metres of him. He says the reef is his grandfather."
- **Tip.** "He fights from the water. Make him climb the reef, where he is slow."
- **Lore.** Short kin. He sets back the stones that storms shift and takes a toll in fish from Vala for it. He will not be told that the reef is fifty of him long.
- **Look.** Barnacled to the ribs, a beard of kelp, an anchor for a club.
- **New.** Big body.

### Kraken
`kraken` · *neman* · the Tide, rank VII · colossus · water · arms of 3,000 · an apex
- **Post.** The deep water off the end of the Causeway. Fight in BOSSES.md.
- **Line.** "Arms out of deep water, each thicker than a mast. The rest stays down."
- **Tip.** "You fight the arms. Each one cut is one less holding the ship."
- **Lore.** The corsairs' word for it is only *the monster*. It has taken three of the prince's ships and he will pay well, for once, to anybody.
- **Look.** Eight arms; nobody has seen what they belong to.
- **New.** Serpent, several bodies.

## 14. Beasts · HOSTS.md 15

No host, no lord, no malice. A beast has ground, young or hunger, and the answer is usually
to know which. It is winter: the snakes are awake only where the ground is warm.

### Wolf
`wolf` · *vuk* · beast, rank I · striker · grass · 55
- **Post.** The sheepfolds of the Vale in a hard winter; the edge of the Robbers' Wood. In fours.
- **Fights.** `bite`, `leap`, `howl`.
- **Answer.** They circle, and one comes from behind. Keep a fire or a wall at your back.
- **Line.** "A hungry wolf in a hard winter. It is not alone."
- **Tip.** "They circle and one comes from behind. Keep a fire or a wall at your back."
- **Lore.** Not in the Shepherd's count: these crossed the river on the ice from the pens of the Ridge Camp. They were his once, taken as cubs. He wants them home, not dead.
- **Look.** Thin, grey, ribs showing, both ears cropped short.
- **New.** Four legs.

### Boar
`boar` · *vepar* · beast, rank II · striker · ground · 150
- **Post.** The oak woods and the vineyards of the Vale, rooting up vines. One on the Brow at the Grove's edge, where the white hind leads a Huntress past it (PM-B23).
- **Fights.** `charge`, `claw` (tusks).
- **Answer.** It comes straight and does not stop. Step aside at the last moment, or brace a spear and let it come.
- **Line.** "A wild boar in the vines. It comes straight and does not stop."
- **Tip.** "Step aside at the last moment, or set a spear and let it come."
- **Lore.** The monastery's cellarer pays for boars, in wine.
- **Look.** Black, bristled, yellow tusks.
- **New.** Four legs.

### Lynx
`lynx` · *ris* · beast, rank II · infiltrator · air · 100
- **Post.** The Lying Columns; the rocks of the Brow. It takes the last sheep in the line, and the wolves get the blame.
- **Fights.** `leap`, `claw`, `vanish`.
- **Answer.** It will not fight in the open. Stand in the open and wait.
- **Line.** "A big spotted cat that drops from the rocks on the last in line."
- **Tip.** "It will not fight in the open. Stand in the open and wait."
- **Lore.** The cutters say a lynx sees through stone. It sees through cutters, at any rate.
- **Look.** Tufted ears, a short tail, a stare.
- **New.** Four legs.

### Horned Viper
`horned_viper` · *poskok* · beast, rank I · infiltrator · grass · 40
- **Post.** Warm ground only, this winter: the Arena's sand, the Baths of Mirine, the Statue Garden.
- **Fights.** `bite`, with a venom that keeps Bleeding.
- **Answer.** It does not move until you do. Watch warm stones, and wash the venom out.
- **Line.** "A small grey viper with a horn on its nose. It does not move until you do."
- **Tip.** "You stepped on it. Watch warm stones, and wash the venom out."
- **Lore.** The people's name means the one that jumps. One island off the coast has none, and a saint is given the credit.
- **Look.** Grey zigzag, a horn, the length of a forearm.
- **New.** Serpent, small.

### Bear
`bear` · *medvjed* · beast, rank III · colossus · ground · 220
- **Post.** The beech woods of the Brow, woken from its den by the cutters; the monastery's bee-yard in the Vale.
- **Fights.** `claw`, `slam`, `bellow`.
- **Answer.** It stands up before it strikes, and its belly is open while it stands.
- **Line.** "A brown bear woken in winter. It stands up before it strikes."
- **Tip.** "When it stands up, its belly is open. Strike then and step back."
- **Lore.** The old people do not say its name in the forest. They say *the honey-eater*, which is what the name means anyway.
- **Look.** Brown, huge, thin for a bear.
- **New.** Four legs.

### Cave Spider
`cave_spider` · *pauk* · beast, rank II · infiltrator · grass · 120
- **Post.** The side workings of the Old Lead Mine; the dry wells of the Maze. Its web closes a gallery.
- **Fights.** `bite`, `leap`, `snare` (a web).
- **Answer.** What the web holds, it eats first. Cut or burn a friend free at once.
- **Line.** "A spider the size of a sheep. What its web holds, it eats first."
- **Tip.** "Cut your friend out of the web at once. It goes for who is stuck."
- **Lore.** The kobolds keep them as the people keep cats.
- **Look.** Pale, long-legged, eyes like wet pebbles.
- **New.** Many legs.

### Bat Swarm
`bat_swarm` · *šišmiši* · beast, rank I · caster · air · 45
- **Post.** The roof of any cave with a way to the sky.
- **Fights.** `murk` (a face full of wings), small bites.
- **Answer.** Do not swing at them. They scatter from fire and from a roar.
- **Line.** "A roof full of bats, and then a face full of bats."
- **Tip.** "They scatter from fire and from a roar. Do not swing at them."
- **Lore.** Where the bats come out at dusk, a cave goes in. The bone-diggers find their digs that way.
- **Look.** A black, squeaking cloud.
- **New.** Shapeless.

### Vulture
`vulture` · *sup* · beast, rank I · infiltrator · air · 60
- **Post.** Wherever something is dying. A ring of them in the sky marks a fight that is over or a traveller who is down.
- **Fights.** `swoop`, `claw`.
- **Answer.** It comes only for the badly hurt. Bind your wounds and it loses interest.
- **Line.** "A great pale vulture. It waits for the hurt to stop moving."
- **Tip.** "It comes only for the badly hurt. Bind your wounds and it goes."
- **Lore.** The shepherds read them like a letter. Three circling low over the Robbers' Wood has meant the same thing all winter.
- **Look.** White head, brown wings wider than a door is tall.
- **New.** Wings.

### Eagle
`eagle` · *orao* · beast, rank II · infiltrator · air · 90
- **Post.** The ledges of the Thunder Stair.
- **Fights.** `swoop`, `claw`.
- **Answer.** Raise a shield when its shadow crosses you, and leave its ledge.
- **Line.** "The Thunderer's bird. It stoops on whoever climbs toward its nest."
- **Tip.** "Raise a shield when its shadow crosses you. Then leave its ledge."
- **Lore.** The old faith holds that killing one on the Brow brings a storm within three days. It has not been tested lately.
- **Look.** Dark gold, a wingspan of two men.
- **New.** Wings.

### Shark
`shark` · *morski pas* · beast, rank III · striker · water · 200
- **Post.** The channel at the Siren Rocks; the mouth of the lagoon; the low gaps of the Giant's Causeway when a wave washes over.
- **Fights.** `bite`, in a straight rush through the water.
- **Answer.** It comes to blood in the water. Get out; if you cannot, do not bleed.
- **Line.** "A grey fin in the channel. It comes to blood in the water."
- **Tip.** "Get out of the water. If you cannot, do not bleed."
- **Lore.** The people call it the sea-dog and eat it when they can.
- **Look.** A fin, and then all of it.
- **New.** A swimmer.

### Aurochs
`aurochs` · *tur* · beast, rank IV · colossus · ground · 550, might 1.4
- **Post.** The wet meadow between the Vale and the Saltmarsh. One bull.
- **Fights.** `charge`, `trample`, `slam`.
- **Answer.** The meadow is his and he wants nothing else. Leave it and he lets you go. Stay, and stand beside a tree.
- **Line.** "A wild bull as high as a man at the shoulder. The meadow is his."
- **Tip.** "Leave his meadow and he lets you go. Stay, and stand beside a tree."
- **Lore.** The last in the country, the hunters say. The king's horn was cut from his sire, and the king has forbidden the hunt.
- **Look.** Black, a pale stripe down the back, horns that curve forward.
- **New.** Four legs.

### Griffin
`griffin` · *grif* · beast, rank IV · striker · air, ground · 520, might 1.4
- **Post.** The Griffin Cliffs. It nests there, at war with the wyverns over the ledges.
- **Fights.** `swoop`, `claw`, `grasp`, `screech`.
- **Answer.** It fights for the nest and will not leave the eggs. Back away from the ledge and it does not follow. It pins one of you under its claws: only a stagger frees them.
- **Line.** "An eagle's head and wings on a lion. It will not leave its eggs."
- **Tip.** "It fights for the nest. Back away from the ledge and it does not follow."
- **Lore.** They are carved on half the altar screens in the kingdom. Whoever kills the wyvern that robs a nest can walk that ledge afterwards and not be looked at.
- **Look.** Tawny, white-headed, a beak like a pick.
- **New.** Four legs with wings.

## 15. Men of no host

Enemies who are only people. The living neighbours of the kingdom (Hungarians, Venetians,
Greeks, Normans, the Saracens) are never in this file: they are met to talk to, in
PEOPLE.md. The cross-bearers were in that list until 2026-12-26. They are the pope's
Templars, sworn enemies and a host of their own (`../HOSTS.md`, the pope's host), and
their entries are still to be written (`../ENEMY.md` 8): the one Templar met so far is
talked to (Gilem, PEOPLE.md).

### Robber
`robber` · *razbojnik* · no host, rank I · striker · ground · 60
- **Post.** The Robbers' Wood in the Vale, in fours at the road.
- **Fights.** `mace`, `kick`.
- **Answer.** He wants your purse, not your life. With his chief down, or hurt enough, he throws his club away and can be spared.
- **Line.** "A hungry man with a club in the Robbers' Wood. Last year he had a plough."
- **Tip.** "He wants your purse, not your life. Stand together and he thinks again."
- **Lore.** Runaways from a great kindred's estate, where they were not free, and free men who lost their fields to a debt. The steward wants them back alive. The reeve wants them hanged.
- **Look.** A sheepskin, a club, feet wrapped in rags.
- **New.** Re-dress; enemies that yield.

### Robber Bowman
`robber_bowman` · *zasjednik* · no host, rank I · infiltrator · air · 45
- **Post.** In the trees over the forest road. The first arrow is for the cart-horse.
- **Fights.** `bow`, `slip`.
- **Answer.** He cannot shoot straight down. Get under his tree.
- **Line.** "Shoots from a tree above the forest road, then climbs higher."
- **Tip.** "Get under his tree. He cannot shoot straight down."
- **Lore.** Most were the estate's huntsmen. They know which deer are the kindred's, and eat those first.
- **Look.** A hunter's green, a self bow, a rope round the waist.
- **New.** Re-dress.

### Robber Chief
`robber_chief` · *Ratimir* · no host, rank IV · striker · ground · 400, might 1.3 · one of a kind
- **Post.** The charcoal-burners' clearing in the middle of the Robbers' Wood.
- **Fights.** `axe`, `sword`, `whirlwind`, `kick`. Two weapons, no shield.
- **Answer.** He can be heard instead of fought (QUESTS.md). In a fight: parry the first blow and strike before the second.
- **Line.** "Ratimir, who leads the men of the Wood. He was a free man with a field."
- **Tip.** "He fights with both hands and no shield. Parry the first, strike before the second."
- **Lore.** He lost his land to a debt he says was written after he had put his mark to it. He cannot read, so he cannot prove it. Somebody who can read could.
- **Look.** A grey-bearded farmer in a dead man's mail, an axe in one hand and a sword in the other.
- **New.** Re-dress.

## 16. The Buried (what lives in and on the Giants)

A Giant of the Making is a place: a hill that is a sleeper, a ridge that is a spine, a reef,
a brow, a hand. Nothing here is a Giant. These are what live in the bone and the red earth,
and what was shut in the houses the mud covered. Ask anyone what the people of that age were
and the answer is the same: bad, vile, wicked, turned from God. Nobody says what they did,
and nothing in these places says it either.

### Bone Louse
`bone_louse` · *koštana uš* · the Buried, rank I · infiltrator · ground · 45
- **Post.** In fives in every gallery of Giant bone: the rib in the Quarry Hills, the hollow stones of the Causeway, the Jaw, any hole dug in the Sleeper.
- **Fights.** `bite`, and it holds on: each one holding leaves you Slowed.
- **Answer.** Knock them off each other. Fire makes them let go.
- **Line.** "A louse the size of a dog. It lived on a Giant and has not noticed the change."
- **Tip.** "It bites and holds. Knock them off each other. Fire makes them let go."
- **Lore.** The bone-diggers say the size of the louse tells the size of the head it came from, and then go quiet.
- **Look.** Grey, flat, six hooked legs, blind.
- **New.** Many legs.

### Mud-man
`mud_man` · *blatnjak* · the Buried, rank II · striker · ground, water · 140
- **Post.** Wherever the red earth is opened deep: the red cuts of the Quarry Hills, the hole a boy is digging in the Sleeper, the Sump.
- **Fights.** `fists`, `grasp`, `rise_again` (unless it is dry or Frozen when it breaks).
- **Answer.** Wet, it closes over every wound. Dry it with fire, or freeze it, and then break it. It fights only what stands between it and the way up.
- **Line.** "Red mud in the shape of a man who drowned in it. It is climbing."
- **Tip.** "Wet, it closes over every wound. Dry it with fire or freeze it, then break it."
- **Lore.** Where the mud filled a man it kept his shape, and when a digger opens the hollow the shape stands up. It is a cast and not the man. All of them walk uphill.
- **Look.** A man of red clay with no face, one arm raised, still wet.
- **New.** Re-dress in mud.

### Rib Wasp
`rib_wasp` · *osa* · the Buried, rank II · infiltrator · air, grass · 100
- **Post.** Paper nests the size of houses hung between a Giant's ribs: the Quarry Hills, the Sleeper.
- **Fights.** `venom_thorn`, `dash`.
- **Answer.** Killing wasps does nothing: the nest sends more. Smoke the nest, or burn it.
- **Line.** "A wasp as long as a hand, from a paper nest hung in a Giant's ribs."
- **Tip.** "Killing wasps does nothing. Smoke the nest, or burn it."
- **Lore.** The paper is chewed bone. A nest burns with a white flame and leaves a powder the dwarves pay for.
- **Look.** Black and bone-white, a sting like an awl.
- **New.** Wings; a nest that sends more.

### Clay Watchman
`clay_watchman` · *glinenjak* · the Buried, rank III · colossus · ground · 210
- **Post.** A niche beside one door of a buried house: the Sunken Court and the buried roof under the Dog-king's Mound, the Footing under Pomer, the outer Maze.
- **Fights.** `slam`, `stomp`, `fortify`.
- **Answer.** Blades skid off fired clay; a hammer cracks it. It guards one door and does not follow past it.
- **Line.** "A figure of fired clay from a buried house. It guards one door."
- **Tip.** "Blades skid off fired clay. A hammer cracks it. It does not leave its door."
- **Lore.** Men's work of the first age, man-sized, set by doors a man could use in houses built for Giants. Something rattles inside each one. The dwarves buy the shards and do not say why.
- **Look.** A smooth red figure, taller than a man, no face, hands the size of spades.
- **New.** Re-dress in clay.

### Bone Borer
`bone_borer` · *grizlica* · the Buried, rank III · striker · ground · 200
- **Post.** The Causeway and the Ribs. It eats the tunnels the bone-diggers walk in.
- **Fights.** `burrow`, `bite`.
- **Answer.** It comes up under whoever stands still. Keep moving, and hit the soft back as it turns to go down.
- **Line.** "A grub as long as a boat that eats tunnels in Giant bone."
- **Tip.** "It comes up under whoever stands still. Keep moving, and hit it as it turns."
- **Lore.** The diggers hate it for spoiling good bone and need it for the galleries. A digger who hears chewing under his feet does not finish his sentence.
- **Look.** A white, ringed grub with a brown head like a helmet.
- **New.** Serpent; `burrow`.

### Marrow Worm
`marrow_worm` · *moždinski crv* · the Buried, rank IV · colossus · water, ground · 500, might 1.4
- **Post.** The marrow gallery: the hollow of the great rib under the Quarry Hills, which is the diggers' deepest dig. The diggers work its near end. The worm has the far end, and they reach that only in a season with no tremors (Kamenjar, BOSSES.md).
- **Fights.** `grasp`, `bite`, `murk`.
- **Answer.** It is blind and follows warmth. Throw fire where you want it to go, and strike it in the open.
- **Line.** "A pale worm in the marrow of a Giant's bone. It follows warmth."
- **Tip.** "Throw fire where you want it to go. It follows warmth, not you."
- **Lore.** Giant bone taken from where a marrow worm has lain is the heaviest and the best, and no digger has brought any out twice.
- **Look.** As thick as a cask, the colour of tallow, a ring of hooks for a mouth.
- **New.** Serpent.

### Sealed Steward
`sealed_steward` · *ključar* · the Buried, rank V · colossus · ground, fire · 1,500, might 2.0 · one of a kind
- **Post.** The Footing, the lowest course under Pomer's Undercroft: a sealed hall with a table laid in it. Fight in BOSSES.md.
- **Fights.** `slam`, `overhead`, `earthshaker`, `fire_blow`.
- **Answer.** It is at its work. Upset something on the table and it stops to set it right, and turns its back.
- **Line.** "A servant of fired clay, three metres of it, still laying a table for a Giant."
- **Tip.** "Upset something on the table. It stops to set it right, and turns its back."
- **Lore.** Made by men of the first age to wait on someone fifty metres tall. It has kept the hall ready for ten thousand years. It says words nobody knows, always the same ones, and waits for an answer.
- **Look.** Red clay banded with green bronze, a lamp in its chest that has not gone out.
- **New.** Big body in clay; a table to upset.

### The Ninety-nine
`ninety_nine` · *Devedeset i devet* · the Buried, rank VI · many bodies · ground, water · an event
- **Post.** The Sump under the Mouth in the Ponor, where the mud of this country drained with whatever went down in it. In BOSSES.md.
- **Line.** "The Sump is full of men of red mud, and all of them are climbing."
- **Tip.** "They follow a light. One of you carries the lamp away. The rest work."
- **Lore.** Of every hundred men, one lived. The people call the rest by their number. Nobody goes down to look at them, and the Hermit, who has, will not describe it.
- **Look.** A slope of red figures, hundreds, each with one arm raised.
- **New.** Many mud-men at once; a lamp they follow.

## 17. Every rank of every host

| Host | I | II | III | IV | V | VI | VII |
|---|---|---|---|---|---|---|---|
| The Faithless | cutthroat, lookout | sentinel, slaver | shieldbearer, venomer, scraper | gilded, paymaster | warden, market_master | the Five Hands | nemir, traitor_king |
| The Horde | goblin, goblin_slinger | orc, orc_archer | wolf_rider, war_drummer | kam, troll | ogre | cyclops, tudun | behemoth, khagan |
| Nav | skeleton, drowned | restless, legion_dead | barrow_dead, screamer | vampire, vukodlak | mora, guard_rider, plague_maiden | kept, prefect | bone_dragon, dead_host, thirteenth |
| The Pit | imp | hell_hound, orko | horned_demon | fire_fiend | three_heads, tormentor | prince_of_fiends | lame_one |
| Dragonkind | dragon_spawn | fire_newt, drake | old_serpent, basilisk | wyvern | hydra | pool_mother | the six great dragons |
| The Green Court | sprite, shepherds_wolf | satyr | elf | centaur | unicorn, winged_horse, walking_oak | vila | vila_of_brow, old_oak |
| The Stonefolk | kobold | gnome | dwarf_outcast, dwarf_shot | rune_cutter | gargoyle | golem | tvrdan |
| The Tower and the East | homunculus | apprentice | automaton, walking_statue | wizard, bronze_lion | genie, ifrit | naga; Rangaros, lord of the ifrits | titan |
| The Deep | cave_folk, cave_stalker | harpy | pale_archer, evil_eye | medusa | minotaur | manticore, dark_vila, medusa_queen | lord_of_maze |
| The Marsh-kin | dragonfly, midge_cloud | psoglav, psoglav_digger | lizard_spear, lizard_skulker | pack_lord | dog_king, marsh_wyvern | marsh_hydra | bukavac |
| The Elements | wisp | ember, rime | thorn, whirlwind | storm | stone, living_fog | firebird | ala |
| The Tide | fish_folk | corsair, wrecker | siren | drowned_captain, sea_witch | vodenjak, sea_serpent | sea_giant | kraken |
| Beasts | wolf, horned_viper, bat_swarm, vulture | boar, lynx, cave_spider, eagle | bear, shark | aurochs, griffin | | | |
| Men of no host | robber, robber_bowman | | | robber_chief | | | |
| The Buried | bone_louse | mud_man, rib_wasp | clay_watchman, bone_borer | marrow_worm | sealed_steward | ninety_nine | (a Giant is a place) |
