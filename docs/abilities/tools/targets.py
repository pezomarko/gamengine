"""The targets of the audit: for each ability, what its clip, effect, sounds, telegraph, status
visual and First Person view should be, in the terms of IDENTITY.md. Hand-written design;
`build_audit.py` merges it with the derived "today" cells."""

# ---------- shared phrases ----------

def wedge(kind, extra=''):
    return (f"the wedge as today (true reach and arc, filling through the wind-up), filled in the {kind} "
            f"colours, the side shown by the rim (own whole, ally dashed, foe double){extra}")

UNPARRY = '; a broken outer rim: it cannot be parried'
HEAVY = '; a thicker rim: heavy'

def blow_fx(kind, shape, extra='', heavy=False):
    s = (f"strike: the {kind} {shape} sweeping the arc in its active ticks; hit: the {kind} hit shape "
         f"at `Hit.at`, both bodies held for the authored hit-stop")
    if heavy: s += ', a camera impulse'
    if extra: s += '; ' + extra
    return s

def blow_use(kind, heavy=False):
    return (f"`{kind}_swing{'_heavy' if heavy else ''}` at the strike tick, the own and another's alike "
            f"(today the own swing sounds at the wind-up's first tick)")

def blow_hit(kind, heavy=False, extra=''):
    s = (f"`{kind}_hit{'_heavy' if heavy else ''}` on a body; `block_shield` or `block_weapon` on a guard; "
         f"`parry` on a parry; on a miss the swing alone")
    return s + ('; ' + extra if extra else '')

def fp_blow(kind, heavy=False):
    return (f"the view model's swing as today (back, across, half back), the {kind} crescent crossing under "
            f"the eye, the hit-stop held on the view model" + ('; a view impulse on a hit' if heavy else ''))

def cast_glow(el, where='the hands'):
    verb = 'glow' if ('hands' in where or ' and ' in where or 'feet' in where) else 'glows'
    return f"from the cast's first tick {where} {verb} in the {el} core (two glints growing with the cast)"

def bolt_use(el, pitch='', area=False):
    p = f" (pitch {pitch})" if pitch else ''
    today = ("today another's cast sounds at its first tick and the area's `burst` when it appears" if area else
             "today another's cast sounds at its first tick, the release is unheard until `launch` a round trip later")
    return (f"`{el}_charge` from the cast's first tick{p}; `{el}_release` at the release tick, the own and "
            f"another's alike ({today})")

def bolt_hit(el, extra=''):
    s = f"`{el}_impact` where it ends, on a body, or quieter on the world"
    return s + ('; ' + extra if extra else '')

def fp_bolt(el, holder='the weapon\'s head'):
    return (f"{holder} glows in the {el} core through the cast; a flash and today's kick at the release; the "
            f"missile as others see it")

FP_GUARD = 'by design, none: First Person has no guard (MODES.md 3.7)'
NO_STATUS = 'by design, none: it applies no status'
BOLT_TELE = 'by design, no ground mark: a bolt is aimed, not placed; its anticipation is the cast glow on the body'
SELF_TELE = 'by design, none: it lands on its user at once and threatens nobody'

def area_tele(shape, where, el):
    return (f"the true {shape} {where} from the cast's first tick, filling as the cast runs (as the melee wedge "
            f"does), in the {el} colours, the side in the rim's pattern")

T = {}

def t(key, clip, effect, use, hit, tele, status, fp, notes=''):
    T[key] = dict(clip=clip, effect=effect, sound_use=use, sound_hit=hit, telegraph=tele,
                  status=status, first_person=fp, notes=notes)

# ---------- the melee primaries ----------

t('sword', "keep `slash` (the chain's first cut)",
  blow_fx('slash', 'crescent'), blow_use('slash'), blow_hit('slash'), wedge('slash'), NO_STATUS, fp_blow('slash'))
t('sword_2', "keep `cut` (own row): a cut back across, unlike the first",
  blow_fx('slash', 'crescent', 'drawn the other way across (left to right) so the chain reads'),
  blow_use('slash') + '; pitch 1.08 so the second cut answers the first', blow_hit('slash'), wedge('slash'), NO_STATUS,
  fp_blow('slash') + ', the trail the other way')
t('sword_3', "keep `smash` (own row); the target falls by the knockdown clip (see status)",
  blow_fx('slash', 'crescent', 'a vertical crescent down to the floor and a blunt dust ring where it ends', heavy=True),
  blow_use('slash', heavy=True), blow_hit('slash', heavy=True), wedge('slash', HEAVY),
  'Knockdown on the struck body (IDENTITY 5: a keyed fall, the dust ring, `LayToIdle` at the end)', fp_blow('slash', True))
t('hammer', "an own row: `smash` (an overhead crush) in place of the blade's `slash`, which sweeps a hammer like a sword",
  blow_fx('blunt', 'arc', 'a shock ring on the floor where the head lands'), blow_use('blunt'), blow_hit('blunt'),
  wedge('blunt'), NO_STATUS, fp_blow('blunt'), 'ignores Hardened (bypass magic shield): its hit ring cracks a Fortify mark')
t('staff', "keep `slash` (the staff swung as a stick from a low coil)",
  blow_fx('blunt', 'arc'), blow_use('blunt') + '; pitch 1.15 (a light stick)', blow_hit('blunt'), wedge('blunt'),
  NO_STATUS, fp_blow('blunt'), 'the lent Mender preset swings this blow holding a wand: no blow row for a wand, so a procedural blow today; give the wand hold a blow row (`punch`) or the Mender the staff')
t('dagger', "keep `jab`", blow_fx('slash', 'short crescent'), blow_use('slash') + '; pitch 1.25 (a small blade)',
  blow_hit('slash'), wedge('slash'), NO_STATUS, fp_blow('slash'))
t('dagger_2', "keep `stab` (own row)", blow_fx('pierce', 'thrust line'), blow_use('pierce'), blow_hit('pierce'),
  wedge('pierce'), NO_STATUS, fp_blow('pierce') + ', a straight jab instead of a sweep')
t('dagger_3', "an own row: a rising stab, keyed from `stab` with the point turned up and the body rising onto the toes (today the hold's `jab`, the same as the first stab)",
  blow_fx('pierce', 'thrust line', 'drawn rising; the struck body is thrown up (see status)', heavy=False),
  blow_use('pierce') + '; pitch 0.95', blow_hit('pierce', extra='an `air_release` as the body leaves the ground'),
  wedge('pierce'), 'Launched on the struck body (IDENTITY 5)', fp_blow('pierce') + ', the jab rising')
t('knife', "keep `jab` (what others see of a gunman's knife)",
  blow_fx('slash', 'short crescent'), blow_use('slash') + '; quiet (gain 0.5): "silent" in MODES.md 3.7',
  blow_hit('slash'), wedge('slash'), NO_STATUS, fp_blow('slash'))
t('knife_hands', "keep `jab`", blow_fx('slash', 'short crescent'), blow_use('slash') + '; pitch 1.25',
  blow_hit('slash'), wedge('slash'), NO_STATUS, fp_blow('slash'))
t('fists', "keep `punch` (own row)", blow_fx('blunt', 'short arc', 'a small ring at the fist'),
  blow_use('blunt') + '; pitch 1.3, short (a fist, not a weapon)', blow_hit('blunt'), wedge('blunt'), NO_STATUS,
  'no arms in First Person: a short view nudge forward at the strike and the blunt ring at the hit; nothing drawn of a hand')
t('fists_2', "the library's unused `Melee_Hook` and `Melee_Hook_Rec` (UAL2): a hook, as the words call it (today `punch` again)",
  blow_fx('blunt', 'short arc', 'swept from the side (a hook)'), blow_use('blunt') + '; pitch 1.2',
  blow_hit('blunt'), wedge('blunt'), NO_STATUS, 'as the fists, the nudge sideways')
t('greatsword', "a two-handed horizontal sweep (keyed: `slash` with the left hand on the haft, as `smash_two` is made) in place of the overhead `smash_two` every two-hander shares",
  blow_fx('slash', 'wide crescent', heavy=True), blow_use('slash', True), blow_hit('slash', True), wedge('slash', HEAVY),
  NO_STATUS, fp_blow('slash', True))
t('claymore', "the same two-handed sweep as the greatsword, its reach",
  blow_fx('slash', 'wide crescent', heavy=True), blow_use('slash', True), blow_hit('slash', True), wedge('slash', HEAVY),
  NO_STATUS, fp_blow('slash', True))
t('greataxe', "keep `smash_two` (over the head and into the ground: MODELS.md 9.1's strongest clip)",
  blow_fx('slash', 'vertical crescent', 'a blunt dust ring where the head meets the floor', heavy=True),
  blow_use('slash', True), blow_hit('slash', True), wedge('slash', HEAVY), NO_STATUS, fp_blow('slash', True))
t('warhammer', "keep `smash_two`",
  blow_fx('blunt', 'arc', 'a wide shock ring on the floor at the head', heavy=True), blow_use('blunt', True),
  blow_hit('blunt', True), wedge('blunt', HEAVY), NO_STATUS, fp_blow('blunt', True))
t('scythe', "a low reaping sweep in both hands (keyed from `slash`, lowered, the left hand on the haft)",
  blow_fx('slash', 'wide low crescent', heavy=True), blow_use('slash', True), blow_hit('slash', True),
  wedge('slash', HEAVY), NO_STATUS, fp_blow('slash', True))
t('axe', "the library's unused `Sword_Regular_B` (+`_Rec`): a heavier diagonal chop unlike the sword's cut",
  blow_fx('slash', 'diagonal crescent'), blow_use('slash') + '; pitch 0.9', blow_hit('slash'), wedge('slash'),
  NO_STATUS, fp_blow('slash'))
t('mace', "an own row: `smash` one-handed (an overhead blow that staggers)",
  blow_fx('blunt', 'arc', 'a shock ring at the head'), blow_use('blunt'), blow_hit('blunt'), wedge('blunt'),
  NO_STATUS, fp_blow('blunt'))
t('katana', "keep `slash`", blow_fx('slash', 'thin crescent'), blow_use('slash') + '; pitch 1.15', blow_hit('slash'),
  wedge('slash'), NO_STATUS, fp_blow('slash'))
t('spear', "keep `thrust`", blow_fx('pierce', 'thrust line', 'a long narrow line, 24 degrees, as the wedge'),
  blow_use('pierce'), blow_hit('pierce'), wedge('pierce', HEAVY), NO_STATUS, fp_blow('pierce') + ', a straight thrust')
t('thrust', "keep `stab` (own row)", blow_fx('pierce', 'thrust line'), blow_use('pierce'), blow_hit('pierce'),
  wedge('pierce'), NO_STATUS, fp_blow('pierce') + ', a straight lunge')
t('hammer_sweep', "keep `slash` (a wide one-handed sweep)", blow_fx('blunt', 'wide arc', heavy=True),
  blow_use('blunt', True), blow_hit('blunt', True), wedge('blunt'), NO_STATUS, fp_blow('blunt', True))
t('backstab', 'by design, none: retired (`retired = true`, offered by no weapon, SKILLS.md 3)',
  'by design, none: retired', 'by design, none: retired', 'by design, none: retired', 'by design, none: retired',
  'by design, none: retired', 'by design, none: retired', 'retired; its `stab` row in anims.toml can go with it')

# ---------- the ranged primaries ----------

t('crossbow', "keep `shoot`; let its tail (the kick) play after the release for its recovery, cut by any new stance (today the script ends at the bolt and the kick is never seen)",
  'release: a flash and a puff at the prod; flight: the pierce needle streak with a short trail, for everybody (today only the own bolt has a colour); hit: the pierce puncture star',
  "`pierce_loose_crossbow` at the release tick; a faint zip in flight", "`pierce_hit` on a body, a thock on the world",
  BOLT_TELE, NO_STATUS, 'the crossbow raised, a kick and a flash at the release (the kick exists); the needle streak away from the view')
t('musket', "the shot has no stance (its script is one tick): play the `shoot` clip's kick on the arms after the shot as presentation; the aim idle as today",
  'a muzzle flash (a burst of short white-yellow rays) and a grey smoke puff that drifts up; the tracer as today; the bullet mark as today',
  "`gunshot` (loud, MODES.md 3.8: the reach of the thunderclap), then `reload` sounds while it reloads; `click_empty` on an empty magazine",
  "`pierce_hit` on a body; a ricochet tick on the world", 'by design, none: a shot is aimed; the cone is the crosshair',
  'Slowed on the hit body (IDENTITY 5)', 'the view kick and the recoil punch as today, plus the muzzle flash at the view model\'s muzzle')
t('pistol', "as the musket: the kick played after the shot", 'a smaller muzzle flash, the tracer, the mark',
  "`pistol_shot`; `reload` while reloading; `click_empty`", "`pierce_hit`", 'by design, none: aimed; the crosshair',
  'Slowed on the hit body', 'kick and flash as the musket, smaller')
t('carbine', "as the musket, at its rate of 100 ms", 'muzzle flashes at the cycle; tracers; marks',
  "`gunshot` pitched 1.2 and shorter, one a shot", "`pierce_hit`", 'by design, none: aimed; the crosshair',
  'Slowed on the hit body', 'kick and flash a shot', 'drawn as the musket until it has a model (abilities.toml)')
t('bow', "keep `draw`", 'release: the string snaps (a short white line at the bow); flight: the pierce needle with a short trail, dropping; hit: the puncture star',
  "`pierce_loose_bow` at the release tick (the draw itself silent, or a soft creak through the 150 ms)",
  "`pierce_hit` on a body; a thock on the world", BOLT_TELE, NO_STATUS,
  'the bow upright in the view; a kick at the release (exists); the needle leaving')
t('volley', "keep `draw`", 'three needles fanned (the spread is the zone\'s); hits as the bow',
  "`pierce_loose_bow` pitched 0.9 with a doubled whip", "`pierce_hit` per arrow, no more than three", BOLT_TELE,
  NO_STATUS, 'as the bow')
t('wand', "keep `zap`", cast_glow('blunt', 'the wand\'s tip') + "; flight: a small blunt-white orb with a faint ring trail; hit: the blunt shock ring",
  "`blunt_swing` pitched 1.4 as a soft whoosh at the release (a bolt of force)", "`blunt_hit` pitched 1.3",
  BOLT_TELE, NO_STATUS, fp_bolt('blunt', 'the wand\'s tip'))

# ---------- the staff's six bolts and the empty hands' flicks ----------

def staff_bolt(key, el, missile, impact, status_txt, pitch=''):
    t(key, "an own row for the staff: `bolt` mirrored with the staff pointed at the target (as `zap` is made for the wand); today the left palm casts and the staff hangs at the side",
      cast_glow(el, 'the left hand and the staff\'s head') + f"; release: a flash at the head; flight: {missile}, for everybody (today another's bolt is amber); impact: {impact}",
      bolt_use(el, pitch), bolt_hit(el), BOLT_TELE, status_txt, fp_bolt(el))

staff_bolt('firebolt', 'fire', 'a flame head with tongues trailing and embers falling off', 'a small fire burst (a ring of tongues)',
           'Burning on the hit body (IDENTITY 5)')
staff_bolt('ice_shard', 'water', 'a long ice shard with a short frost mist', 'the shard shatters into six splinters',
           'Chilled on the hit body: the frost crust, a ring a stack; Freeze at three')
staff_bolt('stone_throw', 'ground', 'a tumbling chunky stone (a few dark-edged quads) with a dust trail, dropping', 'it breaks into debris with a dust ring',
           NO_STATUS, '0.85')
staff_bolt('shadow_dart', 'air', 'a thin dark-violet dart with a streaming wisp trail', 'a small swirl that unravels',
           NO_STATUS, '1.2')
staff_bolt('spark', 'electric', 'a short zigzag that flickers along its way', 'a jagged star and two forks',
           'Shocked on the hit body (0.3 s of crawling lightning)', '1.1')
staff_bolt('thorn', 'grass', 'a thorn: a dark-edged spike with a short leafy trail', 'thorns burst out of the hit point',
           'Bleeding on the hit body (the drops)')

def flick(key, el, missile, impact):
    t(key, "keep `bolt` (an empty hand's palm thrust fits)",
      cast_glow(el, 'the right palm') + f"; flight: {missile}, small; impact: {impact}, small",
      bolt_use(el, '1.35, quieter') , bolt_hit(el, 'pitch 1.35, quieter'), BOLT_TELE, NO_STATUS,
      f"no arms: a small {el} glow at the lower right of the view through the cast, a flash there at the release")

flick('fire_blow', 'fire', 'an ember', 'a puff of tongues')
flick('water_blow', 'water', 'a frost sliver', 'a few splinters')
flick('grass_blow', 'grass', 'a thorn', 'a few thorns')
flick('electric_blow', 'electric', 'a spark', 'a tiny star')
flick('ground_blow', 'ground', 'a grit pellet', 'a small dust ring')
flick('air_blow', 'air', 'a wisp', 'a small swirl')
t('force_blow', "keep `bolt`", cast_glow('blunt', 'the right palm') + '; flight: a small blunt-white orb; impact: a small shock ring',
  "`blunt_swing` pitched 1.5 at the release", "`blunt_hit` pitched 1.4, quiet", BOLT_TELE, NO_STATUS,
  'no arms: a small white glow at the lower right of the view through the cast')

# ---------- guards ----------

t('shield_wall', "keep `shield_up`; on a guard broken, the library's unused `Idle_Shield_Break`",
  'while held: the block arc (150 degrees) as a faint band at the feet; each blocked blow: the block flash on the shield and glancing sparks; a broken guard: the shield thrown aside and a stagger',
  'nothing when raised, or a soft leather creak', "`block_shield` on every blocked blow; `blunt_hit_heavy` when the guard breaks",
  'the guard\'s own arc on the floor while it is held, so the attacker sees where it is shut', NO_STATUS, FP_GUARD)
t('parry', "keep the block clip of the hold (`block`, `block_two`, `block_spear`), raised at three times (exists); keyed parries for a bow and an aimed weapon (procedural today); a short off-balance on a whiff",
  'the window (150 ms): a bright arc flash at the front when it opens; a parry that met a blow: the parry star at the contact and the attacker\'s reel; the riposte: a slash crescent',
  "a short metal scrape when it opens (quiet)", "`parry` as today when it met a blow; `slash_hit` for the riposte",
  'the parry\'s arc as a quick flash at the feet for its 150 ms window', 'Staggered on the attacker (IDENTITY 5)',
  FP_GUARD, 'the guard of every two-hander today (greataxe, staff, spear, bow: no left-hand item, so the bare hands\' parry; BODIES.md 3.4\'s "a two-hander -> Block" is not in the code)')
t('brace', "a keyed guard for a focus in the left hand (the book held up before the chest; procedural today); `block` or `block_two` for a weapon as today",
  'while held: the block arc (120 degrees) as a faint band at the feet; each blocked blow: the block flash and sparks',
  'nothing when raised', "`block_weapon` on every blocked blow (a focus: a dull book thud, pitch 0.7)",
  'the guard\'s own arc on the floor while it is held', NO_STATUS, FP_GUARD)

# ---------- body skills and actives that move ----------

t('dash', "a keyed lunge: the body pitched forward, arms back, over the 150 ms (procedural today)",
  'afterimages: two or three faint copies of the body\'s outline left behind as streaks (air core); the 150 ms untouchable as a faint shimmer',
  "the `dash` whoosh for the own dash too (silent today) and for another's", 'none (no damage)',
  SELF_TELE, 'by design, none: it applies no status; its untouchable time is shown by the shimmer', 'the camera pushes; a short streak at the screen\'s edges')
t('leap', "the library's unused `Jump_Start` (its take-off), `air`, then `Jump_Land` laid over when it lands (today a one-tick cast flick, then `air`)",
  'a dust ring at the take-off and at the landing; the 100 ms untouchable as a shimmer', "a push-off (`blunt_swing` low) at the take-off; `land` as today",
  'none (no damage)', SELF_TELE, 'by design, none: it applies no status', 'the camera rises and falls; nothing on the view model')
t('charge', "a keyed shoulder charge on the stride's legs through the DASH (procedural today), ending in the `bash` shove at 400 ms (today a 4-tick flick of `cast`)",
  'a dust trail behind; at the end the blunt shock ring on whoever it stopped against; the knockdown on them',
  "the `dash` whoosh and footfalls through the run (own silent today); `blunt_swing_heavy` at the shove",
  "`blunt_hit_heavy` and `knockdown_thud` on the body it stops on", 'a line on the floor ahead from the first tick, the charge\'s length (700 u/s x 400 ms = 280 u), so the target can step aside; for another body only if the zone says which ability a DASH is (`acting` rides with a script\'s stances only: one byte a dash, A1 3.3 W3), else the own body\'s alone',
  'Knocked Down on the body it stops on (IDENTITY 5)', 'the camera rushes; a view impulse at the shove')
t('blink', "a presentation gesture: a crouch and vanish at the old place, a straightening at the new (the move is instant)",
  'a swirl of air ribbons and shadow wisps at the old place, another at the new, a faint streak between them',
  "`blink` (an inhale out, a puff in)", 'none (no damage)', SELF_TELE, 'by design, none: it applies no status',
  'a short swirl at the screen\'s edges as the view jumps (where a kit holds it in First Person)')

# ---------- the body skills and weapon skills that hit ----------

t('overhead', "keep `smash` (own row)", blow_fx('slash', 'vertical crescent', 'a blunt dust ring where it lands', heavy=True),
  blow_use('slash', True), blow_hit('slash', True), wedge('slash', HEAVY), NO_STATUS, fp_blow('slash', True))
t('illusion_slash', "an own row: a fast horizontal cut that sends the wave (`slash` at the release tick; today the left palm's `bolt` with the sword at the side)",
  cast_glow('slash', 'the blade') + '; release: the crescent leaves the blade; flight: a standing slash crescent, 24 u tall, flying 450 u, passing through up to three bodies; hit: a cut line on each',
  "`slash_swing` at the release, then a thin whistle in flight (`air_release` pitched 1.4, quiet)", "`slash_hit` on each body it passes through",
  'a faint line on the floor ahead from the cast\'s first tick, its 450 u flight, its width the crescent\'s',
  NO_STATUS, 'the blade glows through the 150 ms; the crescent leaves the view model')
t('break_armor', "an own row: a heavier cut (the library's `Sword_Regular_C`'s strongest stroke, or `cut` slowed), distinct from the plain sword",
  blow_fx('slash', 'crescent', 'the hit leaves the Exposed and Weakened marks'),
  blow_use('slash', True), blow_hit('slash', extra='a glassy crack (`air_tick`) as the armour breaks'),
  wedge('slash'), 'Exposed and Weakened on the struck body, both 12 s (IDENTITY 5)', fp_blow('slash'))
t('shadow_slash', "an own row: a crouching lunge-stab (keyed from `stab`, the body low and forward); today the dagger's plain `jab`",
  blow_fx('pierce', 'thrust line', 'drawn dark (air\'s shadow edge) and the knockdown', heavy=False),
  blow_use('pierce') + ' with a shadow inhale before it', blow_hit('pierce', extra='a wet tear for the bleed'),
  wedge('pierce', UNPARRY), 'Knocked Down 2 s and Bleeding 10 s on the struck body', fp_blow('pierce'))
t('whirlwind', "a keyed spin: the body turns a full circle with the blade level in both hands over the active ticks (today the overhead `smash_two`)",
  blow_fx('slash', 'full-circle crescent', 'the crescent runs all round', heavy=True),
  blow_use('slash', True) + ', drawn out over the spin', blow_hit('slash', True), wedge('slash', HEAVY) + ' (a full circle)',
  NO_STATUS, 'the view model sweeps a full circle (the camera stays); the crescent rings the view')
t('kick', "keep `kick` (own row)", blow_fx('blunt', 'short arc', 'the struck body is shoved back'), blow_use('blunt'),
  blow_hit('blunt'), wedge('blunt'), NO_STATUS, 'no legs in First Person: a short view nudge and the blunt ring at the hit')
t('shield_bash', "keep `bash` (own row)", blow_fx('blunt', 'short arc', 'a shock ring at the shield\'s face'),
  blow_use('blunt'), blow_hit('blunt', extra='`block_shield` layered (shield on body)'), wedge('blunt', UNPARRY),
  NO_STATUS, 'by design, not in First Person: a shield bash does not shoot, so the style takes no second move from the shield (the kick plays there)')
t('pommel', "keep `punch` (own row): the weapon hand jabs", blow_fx('blunt', 'short arc'), blow_use('blunt') + '; pitch 1.1',
  blow_hit('blunt'), wedge('blunt'), NO_STATUS, fp_blow('blunt'))
t('staff_sweep', "keep `slash` (the staff's hold)", blow_fx('blunt', 'wide arc'), blow_use('blunt'), blow_hit('blunt'),
  wedge('blunt'), NO_STATUS, 'by design, not in First Person: the staff\'s second move does not shoot')

# ---------- secondaries that shoot ----------

t('throwing_knife', "keep `throw` (own row)", 'flight: a small spinning blade (a crescent turning) 300 u and gone; hit: the puncture star',
  "`pierce_loose_bow` pitched 1.5 (a flick), a zip in flight", "`pierce_hit`", BOLT_TELE, NO_STATUS,
  'by design, not in First Person: the dagger\'s second move does not come with a gun')
t('mend', "keep `zap` with a wand; `bolt` with anything else (a toss)",
  cast_glow('heal', 'the hand') + '; flight: a heal mote with a short sparkle trail; on whoever it hits: the heal motes rising',
  "`heal_land` pitched 1.2 at the release (soft)", "`heal_land` on the body it heals, then a quiet shimmer at each Regen pulse",
  BOLT_TELE, 'Mending on whoever it hits (IDENTITY 5)', fp_bolt('heal', 'the wand\'s tip'))
t('dispel', "keep `zap`", cast_glow('air', 'the wand\'s tip') + '; flight: a small violet-grey orb; on the hit body: the Dispel ring falling and its boons\' marks shattering',
  "`air_release` pitched 0.9 at the release", "the falling glassy pop of Dispel on the body hit", BOLT_TELE,
  'Dispel on whoever it hits (IDENTITY 5)', fp_bolt('air', 'the wand\'s tip'), 'its colour is Dispel\'s violet-grey, not an element (it has none)')

# ---------- the staff's second moves (blasts) ----------

def staff_cone(key, el, look, status_txt):
    t(key, "an own row: the staff thrust out level in both hands (keyed), the blast from its head; today the left palm's `bolt`",
      cast_glow(el, 'the staff\'s head') + f"; strike: {look} filling the true cone (today a full disc of the cone's length round the feet)",
      bolt_use(el, area=True), f"`{el}_impact` once at the cone's far edge; per body hit the element's hit", area_tele('cone', 'on the floor ahead', el),
      status_txt, 'by design, not in First Person: the staff\'s blasts do not shoot, so the style does not take them')

staff_cone('flame_burst', 'fire', 'a fan of fire tongues leaning outward', 'Burning on the bodies caught')
staff_cone('chill_wave', 'water', 'a fan of frost shards and a hiss of mist', NO_STATUS)
staff_cone('static', 'electric', 'five or six zigzags forking across the cone', NO_STATUS)
staff_cone('gust', 'air', 'streams of wind lines and curling ribbons', NO_STATUS)
t('stomp', "a keyed stamp: a foot raised and stamped (the staff's foot struck with it for a staff); today the left palm's `bolt`",
  cast_glow('ground', 'the feet (dust lifting)') + '; strike: a ring of slabs out to the true circle (128 u) and radial cracks; the debris falls back',
  bolt_use('ground', area=True), "`ground_impact` at the strike; `ground_tick` on each body slowed", area_tele('circle', 'round the feet', 'ground'),
  'Slowed on the bodies caught', 'by design, not in First Person (a blast does not shoot); for the Warden: the stamp under his maul')
t('briar_burst', "an own row: the staff's foot struck on the ground (keyed); today the left palm's `bolt`",
  cast_glow('grass', 'the staff\'s head') + '; strike: thorns burst out of the ground round the true circle (128 u), branching',
  bolt_use('grass', area=True), "`grass_impact` at the strike", area_tele('circle', 'round the feet', 'grass'), 'Rooted on the bodies caught (the thorn binding)',
  'by design, not in First Person: a blast does not shoot')
t('slam', "keep `smash` (own row): the hammer brought down on the ground", 'strike: a blunt shock ring out to the true circle (96 u), dust strokes, a camera impulse',
  "`blunt_swing_heavy` and `ground_release` at the strike", "`blunt_hit` on each body", area_tele('circle', 'round the feet', 'blunt'),
  NO_STATUS, 'by design, not in First Person: it does not shoot')

# ---------- the staff's spells and other areas ----------

t('fireball', "keep `cast` (the long raise for its 400 ms) and point the staff at the target",
  cast_glow('fire', 'the left hand and the staff\'s head') + '; flight: a large flame head (radius 6) with a long tongue trail and falling embers; impact: a fire burst filling the true 96 u sphere\'s footprint, tongues leaning out',
  bolt_use('fire', '0.8') + '; a low roar in flight (fire_charge pitched 0.6)', "`fire_impact` pitched 0.85 and the burst",
  'by design, no ground mark: a bolt is aimed and has no aim point to mark; its anticipation is the cast glow, and the 400 ms raise with the glow is what gives the target time to move',
  'Burning on the bodies in the burst', fp_bolt('fire'))
t('frost_nova', "an own row: the staff's foot struck on the ground, both hands on the shaft (keyed); today the left palm's `bolt`",
  cast_glow('water', 'the staff\'s head') + '; strike: a flat ring of frost shards racing out to 160 u and a six-fold crown; the caught bodies\' frost crusts',
  bolt_use('water', area=True), "`water_impact` at the strike; `freeze_shatter` later for each Freeze it caused", area_tele('circle', 'round the feet', 'water'),
  'Chilled twice on the bodies caught (two rings of frost; a Freeze if it reaches three)', 'by design, not in First Person: an area does not shoot')
t('thunderclap', "an own row: the staff's foot struck on the ground with a clap (keyed)",
  cast_glow('electric', 'the staff\'s head') + '; strike: a ring of zigzags out to 140 u, flickering, and a flash',
  bolt_use('electric', area=True), "`electric_impact` and a thunder roll at the strike", area_tele('circle', 'round the feet', 'electric'),
  'Shocked on the bodies caught', 'by design, not in First Person: an area does not shoot')
t('fortify', "a presentation gesture: the arms crossed before the chest, braced (keyed, about 0.4 s after the tick, cut by any stance); today a one-tick `cast` flick",
  'a ring of small slabs rising round the body and settling at the waist (the Fortify mark)', "`boon_land` with `ground_release` under it",
  'none (no damage)', SELF_TELE, 'Hardened on the caster: the stone mark', 'a short stone-grey edge of the screen and the sound (where a kit holds it in First Person)')
t('haste', "a presentation gesture: a quick upward sweep of the arms, a light spring of the knees (keyed, about 0.3 s, cut by any stance); today a one-tick `cast` flick",
  'a pale ring rising up the body; then the Quickened streaks while it moves', "`boon_land` pitched 1.2",
  'none (no damage)', SELF_TELE, 'Quickened on the caster: today\'s brightening kept, the streaks added', 'a short pale edge of the screen and the sound')
t('vanish', "a presentation gesture: a crouch and a sweep of the arm as if drawing a cloak (keyed, 0.3 s)",
  'shadow wisps gathering round the body, then the Hidden look', "`stealth_in`", 'none (no damage)', SELF_TELE,
  'Hidden on the caster (IDENTITY 5: darkened, violet wisps; others beyond 256 u are not sent it at all)',
  'a violet edge on the screen while Hidden (where a kit holds it in First Person)')
t('slip', "the same gesture as Stealth, shorter (0.2 s)", 'a puff of shadow wisps, then the Hidden look',
  "`stealth_in` pitched 1.2", 'none (no damage)', SELF_TELE, 'Hidden on the caster for 4 s', 'a violet edge on the screen while Hidden')
t('poison_cloud', "keep `draw` (a venom arrow loosed at the ground ahead)",
  'a short dark-green arrow to the spot; then a low cloud filling the true cylinder (96 u) for its 6 s: air wisps tinted with grass\'s edge, curling, a ring of drops at each pulse',
  "`pierce_loose_bow`, then `air_impact` as the cloud blooms", "a wet tear on each body as its bleed lands, then nothing per pulse but the bleed's drip",
  area_tele('circle', 'where it will bloom (96 u ahead of the bow)', 'air'), 'Bleeding on the bodies in it (pulses each second)',
  'by design, not in First Person: an area does not shoot')
t('war_standard', "a keyed plant: the spear's butt driven into the ground (today the left palm's `bolt`)",
  'a standard (a pole and a cloth: a few quads in the planter\'s side colour) stands where it is planted for the Fortify\'s 12 s; a stone ring spreads to 256 u',
  "a thud (`blunt_hit_heavy` pitched 0.8) and `boon_land` for those it fortifies", 'none (no damage)',
  area_tele('circle', 'round the feet', 'heal') + ' (helpful: heal colours, the side\'s rim)', 'Hardened on the bodies in it (enemies too: it is an area)',
  'by design, not in First Person: a spear is not held there')
t('sanctuary', "keep `zap` (the wand pointed at the place)",
  'a spring: heal motes welling up through the true cylinder (160 u) for its 10 s, a soft ring at each pulse; the Cleanse ring on each ally in it at a pulse',
  "`heal_land` pitched 0.8 as it opens", "a quiet shimmer each pulse; the Cleanse chime when a pulse took something off",
  area_tele('circle', 'at the aim point', 'heal'), 'Mending and Cleanse on the allies in it',
  'the wand\'s tip glows; the spring on the ground ahead')
t('briar', "keep `zap` with a wand; with a staff the staff's pointing row; with a hammer `bolt`",
  cast_glow('grass', 'the hand or the staff\'s head') + '; a patch of branching briars growing through the true cylinder (140 u) for its 10 s, swaying; heal motes on the allies in it',
  bolt_use('grass', area=True), "`grass_tick` each pulse (quiet); a soft shimmer for an ally healed",
  area_tele('circle', 'at the aim point', 'grass'), 'Mending on the allies in it; the grass hit on everyone in it',
  'by design, not in First Person: an area does not shoot')
t('entangle', "keep `bolt` (the left palm thrust at the place)",
  cast_glow('grass', 'the left hand') + '; strike: vines bursting up through the true circle (112 u) and binding the caught',
  bolt_use('grass', area=True), "`grass_impact` at the strike", area_tele('circle', 'at the aim point', 'grass'),
  'Rooted on the bodies caught (the binding)', 'by design, not in First Person: an area does not shoot')
t('bellow', "a keyed roar: the chest out, the head back, the arms spread (today the crossbow's `shoot` for the Veteran, the left palm's `bolt` for the Ironclad)",
  'a shock ring of air rolling out to 256 u; the Taunted marks on the enemies caught; the Fortify mark on the roarer',
  "`roar` at the release (200 ms)", "`taunt_land` on each body taunted", area_tele('circle', 'round the feet', 'blunt'),
  'Taunted on the enemies caught (4 s); Hardened on the roarer (8 s)', 'a view impulse and the roar; the ring on the floor')
t('tiger_roar', "the keyed roar of the Bellow, the weapon raised", 'a shock ring out to 200 u; the Weakened and Staggered marks on the caught',
  "`roar` pitched 0.9", "`stagger` on each body staggered", area_tele('circle', 'round the feet', 'blunt'),
  'Weakened (10 s) and Staggered (0.4 s) on the bodies caught', 'by design, not in First Person: an axe is not held there')
t('purify', "a keyed wash: both arms raised and lowered (today `zap`)",
  'a heal ring rising from the feet out to 160 u; the Cleanse ring on each ally in it; heal motes',
  "`heal_land` pitched 1.2", "the Cleanse chime on each ally it took something off", area_tele('circle', 'round the feet', 'heal'),
  'Cleanse and Mending on the allies in it', 'a soft green edge of the screen and the sound')
t('tail_wind', "a keyed rally: the spear swept overhead and pointed forward (today `bolt`)",
  'a ring of air streams out to 200 u; the Quickened streaks on every ally in it', "`air_release` and `boon_land`",
  'none (no damage)', area_tele('circle', 'round the feet', 'heal'), 'Quickened on the allies in it (12 s)',
  'by design, not in First Person: a spear is not held there')
t('arrow_rain', "a keyed high draw: `draw` with the bow aimed up at 45 degrees",
  'a volley of needles falls into the true cylinder (160 u) at each pulse for 4 s, each striking with a small puncture star',
  "`pierce_loose_bow` doubled at the release", "a patter of `pierce_hit` (pitch varied) at each pulse",
  area_tele('circle', 'at the aim point', 'pierce'), 'Slowed on the bodies caught', 'the bow raised; the falling needles in the view')
t('earthshaker', "an own row: the weapon brought down on the ground, `smash` (one hand) (today the left palm's `bolt`); a two-hander's left hand stays off the haft until rows can be by hold",
  'strike: slabs heaved up round the true circle (200 u), radial cracks, debris falling; a heavy camera impulse',
  "`ground_release` and `blunt_swing_heavy` at the strike", "`ground_impact` once; `knockdown_thud` for each body felled",
  area_tele('circle', 'round the feet', 'ground'), 'Knocked Down (1.5 s) and Slowed (10 s) on the bodies caught',
  'by design, not in First Person: a hammer is not held there')
t('seal_of_silence', "keep `cast` (the long raise) and point the staff at the place",
  'a sealing ring drawn on the ground at the aim (128 u) through the cast, then struck with a dark flash; the Silenced mark on the caught',
  "`air_charge` pitched 0.7 through the cast; `silence_land` at the strike", "`silence_land` on each body silenced",
  area_tele('circle', 'at the aim point', 'blunt') + ' (Silence\'s violet-grey)', 'Silenced on the bodies caught (8 s)',
  'the staff glows; the ring on the ground ahead')
t('deadeye', "keep `shoot`, its raise stretched over the 300 ms and its kick after",
  'through the cast: a thin aiming line from the crossbow, steadying; flight: a heavy needle streak; hit: a large puncture star and the Exposed crack',
  "`pierce_loose_crossbow` pitched 0.8 at the release", "`pierce_hit` heavy and `air_tick` for the Expose",
  'the aiming line is the telegraph (the bolt still flies where aimed: no homing)', 'Exposed on the hit body (8 s)',
  'the crossbow raised, a kick and a flash')
t('venom_bolt', "keep `shoot`", 'flight: a needle with a dark green trail; hit: the puncture star and drops',
  "`pierce_loose_crossbow`", "`pierce_hit` and a wet tear", BOLT_TELE, 'Bleeding and Slowed on the hit body (15 s)',
  'the crossbow, a kick and a flash')
t('primal_rage', "a presentation gesture: fists clenched, chest out, a short roar (keyed, 0.4 s)",
  'the Fury aura bursting on, a crimson ring rising; the Exposed crack on the caster', "`fury_land`",
  'none (no damage)', SELF_TELE, 'Fury and Exposed on the caster (12 s)', 'by design, not in First Person: an axe is not held there')
t('will_of_steel', "a presentation gesture: the blade planted point down, both hands on the pommel (keyed, 0.5 s)",
  'a ring of stone slabs settling round the caster and heal motes', "`boon_land` with `ground_release`",
  'none (no damage)', SELF_TELE, 'Hardened and Mending on the caster (12 s)', 'by design, not in First Person: a great blade is not held there')

# ---------- the creatures' ----------

t('maul', "keep `smash_two` (own row)", blow_fx('blunt', 'wide arc', 'a wide shock ring and dust where the maul lands; the floor\'s debris jumps', heavy=True),
  blow_use('blunt', True) + ', pitched 0.8 (a boss)', blow_hit('blunt', True), wedge('blunt', HEAVY) + ' (drawn at his 1.3 scale: the reach already is)',
  NO_STATUS, "a creature's: a player sees it from outside")
t('quake', "an own row: the maul raised and slammed down (`smash_two` in the cast stance) at 300 ms; today the left palm's `bolt`",
  'the placing: cracks spread out of the marked circle (150 u) and grow through the 1.3 s; dust rises at its edge; the strike: slabs heave up through the circle, debris, a heavy camera impulse',
  "`blunt_swing_heavy` at the slam; `ground_charge` growing through the delay; `ground_impact` pitched 0.8 at the strike",
  "`knockdown_thud`-weight `blunt_hit_heavy` on each body caught",
  'the true circle at the aim from the placing through the 1.3 s (it exists as a disc today, but its burst plays at the placing: move the burst to the strike)',
  NO_STATUS, "a creature's: a player sees it from outside")
t('drill', "keep `smash` (own row): its 0.7 s rise reads slow and heavy", blow_fx('blunt', 'arc', heavy=False),
  blow_use('blunt') + ', and a creak of the practice sword through the long wind-up (the lesson is to read it)', blow_hit('blunt'),
  wedge('blunt') + '; the parry window shown on the newcomer\'s side would teach the parry (a design choice for the Yard)',
  NO_STATUS, "a creature's: a player sees it from outside")
t('venom_thorn', "the staff's pointing row (as the staff's bolts); today the left palm's `bolt`",
  cast_glow('grass', 'the thorn staff\'s head') + '; flight: a thorn with a dark green trail; hit: thorns and drops',
  bolt_use('grass', '0.9'), bolt_hit('grass', 'a wet tear for the bleed'), BOLT_TELE,
  'Bleeding, up to three deep (one more column of drops a stack)', "a creature's: a player sees it from outside")
