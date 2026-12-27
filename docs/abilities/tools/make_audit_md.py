"""Makes AUDIT.md from audit.toml (draft A2, team Abilities). Usage:
    python3 -I make_audit_md.py audit.toml > AUDIT.md"""
import sys, tomllib

d = tomllib.load(open(sys.argv[1], 'rb'))
S = d['summary']
rows = d['ability']
out = []
w = out.append

def esc(s):
    return str(s).replace('|', '/').replace('\n', ' ')

w('# The audit of every ability: what it shows and sounds like today, and the target')
w('')
w('Draft A2 of team Abilities, 2026-12-24. Read against `main` at `01c8fb99`; nothing in the')
w('repository was changed, built or run. The source of this page is `audit.toml` beside it (one')
w('table per row of `assets/content/abilities.toml`); `tools/make_audit_md.py` makes the page from')
w('it and `tools/build_audit.py` made it. The targets are written in the terms of `IDENTITY.md`;')
w('the order in which the team closes the rows, and why, is `KITS.md`.')
w('')
w('## How to read it')
w('')
w('- **Row** is the ability\'s place in `abilities.toml`, which stored builds name abilities by.')
w('  **Name** is the words table\'s (`assets/words/en.toml`), which wins over the row\'s own `name`')
w('  (they differ for Backcut, Downcut, Second Stab, Rising Stab, Hook, Belt Knife, the six Flicks')
w('  and Drill Swing).')
w('- **Timing** is in milliseconds and ticks, `(64 Hz / 20 Hz)`: combat zones run at 64, the play')
w('  stack\'s town at 20 (`scripts/dev/play.sh` `--hz 20`), and milliseconds round up to ticks')
w('  (`gm-core/src/tick.rs` 43). A clip is stretched to these ticks; nothing here changes one.')
w('- **Today** cells are derived from the tables and the client\'s rules (next section) and checked')
w('  by hand against the code. **Target** cells are proposals. A cell that should stay empty says')
w('  "by design, none" and why.')
w('- **Holds** (`anims.toml [holds]`): blade = sword, katana, axe, mace, hammer, practice sword;')
w('  heavy = greatsword, claymore, greataxe, warhammer, scythe, maul; staff = staff, thorn staff;')
w('  gun = crossbow, musket, pistol; empty = no prop; anything else (the focus) is "other".')
w('- Everywhere today, a body whose health the frame knows (the own, the party\'s, a creature\'s, the')
w('  own target) sparks and is lit 0.14 s when hit, and numbers float (`fx.rs` 770-842, 1013-1032);')
w('  since protocol v32 every hit\'s number and spark reach everyone (LOOK.md 13.13). Rows do not')
w('  repeat this.')
w('')
w('## The numbers (today)')
w('')
bs = S['by_state']
w(f"- **{S['rows']} rows**: {bs.get('in a starter kit', 0)} in a body's starter kit (its first weapon, in Action and Classic or First")
w(f"  Person), {bs.get('by weapon (in no starter kit)', 0)} brought only by a weapon or an element nobody starts with, "
  f"{bs.get('by element choice (the empty hands of a magic body of that element)', 0)} empty-hand flicks of an element no")
w(f"  body starts with, {bs.get('creature only', 0)} a creature's alone, 1 retired (`backstab`).")
st = S['stances']
w(f"- **Stance** (what the body does, `script_anim`): {st['blow']} blows (wind-up, swing, recover), {st['cast']} casts, "
  f"{st['guard'] + st['parry']} guards, {st['dash']} dashes, 1 leap, 1 blink.")
w(f"- **A clip of its own: {S['clip_own_rows_count']} rows** name an ability in `anims.toml` (14 live and the retired")
w(f"  `backstab`); of these only **{len(S['clip_played_by_no_other_ability'])}** play a clip no other ability and no hold plays (")
w(f"  {', '.join('`' + k + '`' for k in S['clip_played_by_no_other_ability'])}); `fists`, `fists_2` and `pommel` name `punch`, the empty hands'")
w('  clip anyway. Every other row plays its stance\'s clip for what is held.')
w(f"- **No motion at all: {len(S['one_tick_casts_no_motion'])} rows** have a one-tick script, so their cast clip is chosen and")
w(f"  gone within a tick ({', '.join('`' + k + '`' for k in S['one_tick_casts_no_motion'])}); the dash and the charge are a")
w('  procedural pose; a guard with a bow, a gun or a focus is the procedural shield arm.')
w(f"- **An effect of its own: {S['effects_of_their_own']}.** There are six effects, by verb: {S['blows_wedge_and_slash']} blows draw the wedge and")
w(f"  the slash; {S['bolts_tracer']} rows launch a bolt (the own in its damage's colour, everybody else's in the same amber); {S['areas_disc']}")
w(f"  rows lay a disc, orange or green, whatever its shape ({len(S['cones_drawn_as_discs'])} cones drawn as full discs:")
w(f"  {', '.join('`' + k + '`' for k in S['cones_drawn_as_discs'])}); self-buffs, moves and guards draw nothing.")
w(f"- **A sound of its own: {S['sounds_of_their_own']}.** {S['rows_setting_sound_key']} rows set the `sound` key that CONTENT.md 3 defines and the")
w('  manifest carries (`looks.rs` 20, `manifest.rs` 149); no code reads it. Twenty patches serve everything;')
w(f"  {len(S['silent_for_their_own_user_when_used'])} rows make no sound at all for their own user when used")
w(f"  ({', '.join('`' + k + '`' for k in S['silent_for_their_own_user_when_used'])}); a leap is heard only when it lands,")
w('  a charge only at its closing shove.')
w(f"- **Telegraph**: the {S['blows_wedge_and_slash']} blows show their true wedge through the wind-up; one area (`quake`) lies on the")
w(f"  floor through its delay; the other {len(S['casts_with_no_world_sign_before_release'])} casts with a wind-up show nothing in the world")
w('  before their release, only the clip.')
w(f"- **Statuses**: {len(S['statuses_visible_on_a_body_today'])} of the twenty can be seen on a body today "
  f"({', '.join(S['statuses_visible_on_a_body_today'])}); Cleanse and Dispel are instants never on the wire; the other twelve show")
w('  nothing on the body (the own HUD chip only).')
w(f"- **First Person**: {S['in_first_person_kits_possible']} rows can be in a First Person kit (what shoots, the bare hands, the knife,")
w('  the kick, body skills, the Signatures of the staff, wand, bow and crossbow); its view model swings on a blow')
w('  and kicks on a bolt, and shows nothing for a cast, an area or a buff.')
w('')
w('## How today\'s cells were derived')
w('')
w('| Cell | Rule (file:line at `01c8fb99`) |')
w('|---|---|')
w('| stance | the first step decides: a melee arc gives wind-up, swing, recover by its own ticks; anything else is CAST while the script runs; a dash or charge wins over both; the guard\'s block or parry wins over a script (`gm-core/src/sim/zone.rs` 2587-2604, 2618-2661) |')
w('| script length | the latest step\'s time plus the length of a melee arc, a dash or a charge; a bolt, an area or a status adds nothing, so a cast\'s script ends at its release; at least one tick (`gm-core/src/build.rs` 1420-1454; the script is cleared when it ends, `sim/mover.rs` 717-743) |')
w('| clip | of the rows for the stance: the ability\'s own, else the hold\'s, else any hold\'s; of several, the one whose clip strike is nearest the ability\'s time to its first step by ratio, the first when that time is zero (`gm-model/src/clips.rs` 386-454, `anim.rs` 303-333); a guard goes by the left hand\'s hold when it holds something, and a left-hand thing with no row is the procedural shield arm (`anim.rs` 631-640); the dummy and the smith never act and choose nothing |')
w('| effect | a blow: the wedge in the wind-up and the slash on entering the swing, from the first step only (`fx.rs` 770-842, `app/view.rs` 333-348); a bolt: the own tracer in `damage_ink`, another\'s amber at radius 3 (`app/online.rs` 2056-2099, 2315-2383); an area: a disc of the wire\'s radius, a cone\'s length (`sim/zone.rs` 285-293, `gm-server/src/session.rs` 692-711), orange if `harmful` (`vocab.rs` 491), a burst when first seen, an instant area kept 100 ms on the wire (`sim/zone.rs` 265-267, 1863-1890) |')
w('| sound | another body: `swing` on entering SWING, `cast` on entering CAST, `dash`, `stagger`, `death`, `parry` (a window closed within 0.25 s), `hit` when a carried health falls; a bolt: `launch` at its first sample, `impact` where it vanished; a harmful area: `burst` (`sound/cues.rs` 183-340); the own body: `swing` for the predicted `Action::Swing`, which is pushed when the arc\'s step starts, at the wind-up\'s first tick (`sim/mover.rs` 1394-1421), `cast` for a predicted `Fire` or `Area` at the release, nothing for its dash or its buffs (`cues.rs` 345-433); the twenty patches `synth.rs` 206-414 |')
w('| telegraph | what is drawn before the strike: only the wedge, and a delayed area\'s disc |')
w('| status visual | a body\'s tint for stagger and root (darker), taunt (red), haste (brighter), one at a time (`avatars.rs` 587-600); the DOWN and STAGGER stances; Freeze applies Root (`status.rs` 208-226); Stealth culls a body from others beyond its radius (`gm-server/src/session.rs` 492); Cleanse and Dispel are never stored (`status.rs` 146-160) |')
w('| First Person | which rows a First Person kit can hold: primaries that shoot or are a body\'s own melee (`build.rs` 54-64), the weapon\'s second move and spell when they shoot, the left hand\'s second move, no guard, the body skill, the Signature of a held weapon (`gm-content/src/worn.rs` 25-50, 88-175); what it shows: the view model\'s swing by stance and its kick on a `Fire` (`app/online.rs` 2562-2634, `avatars.rs` 727-790) |')
w('| hit-stop | `hit_stop_ms` is loaded into the vocabulary (`gm-content/src/lib.rs` 904, `vocab.rs` 420) and read by nothing |')
w('')
w('## The table: one row per ability')
w('')
w('Short cells; the full cells and the targets are in the cards below and in `audit.toml`. "Sound" is')
w('what is heard when it is used; "(unseen)" marks a status nothing shows on a body today.')
w('')
w('| Row | Key | Name | Who has it | Verbs | Timing ms | Clip today | Effect today | Sound today | Telegraph | Statuses | First Person |')
w('|---|---|---|---|---|---|---|---|---|---|---|---|')
for r in rows:
    s = r['short']
    w(f"| {r['row']} | `{r['key']}` | {esc(r['name'])} | {esc(s['who'])} | {esc(s['verbs'])} | {esc(s['timing'])} | {esc(s['clip'])} | {esc(s['effect'])} | {esc(s['sound'])} | {esc(s['telegraph'])} | {esc(s['status'])} | {s['first_person']} |")
w('')
w('## The rows, in the order the table is closed')
w('')
w('Each ability once, in the group where it is first needed (`KITS.md` says why this order).')
w('')
LABEL = [('clip', 'Clip'), ('effect', 'Effect'), ('sound_use', 'Sound on use'), ('sound_hit', 'Sound on hit'),
         ('telegraph', 'Telegraph'), ('status_visual', 'Status visual'), ('first_person', 'First Person')]
group = None
for r in sorted(rows, key=lambda r: r['order']):
    if r['group'] != group:
        group = r['group']
        w(f"### {group}")
        w('')
    w(f"#### {r['row']} `{r['key']}`: {r['name']}")
    w('')
    w(f"- **State**: {r['state']}; slot {r['slot']}" + (f"; needs {r['element'].title()}" if r['element'] else '') + f"; stance: {r['stance']}")
    for x in r['who']:
        w(f"- **Who**: {x}")
    w(f"- **Verbs**: " + '; '.join(r['verbs']))
    w(f"- **Timing**: {r['timing']}")
    if r.get('notes'):
        w(f"- **Note**: {r['notes']}")
    w('')
    w('| | Today | Target |')
    w('|---|---|---|')
    for k, lab in LABEL:
        w(f"| {lab} | {esc(r['today'][k])} | {esc(r['target'][k])} |")
    w('')
print('\n'.join(out))
