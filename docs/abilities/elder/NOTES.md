# A8 Elder kit: where I am (designer seat, team Abilities)

Started 2026-12-25 00:49 CET. Pause at 10:00.

## Read (key facts kept in ELDER-KIT.md as I write)
- COMMON.md, A8 brief, A6 brief (7 parts + report form)
- KITS.md Elder table; BEFORE.md (T4) whole; T4 report + architect answers (Mend on another body,
  Purify as Action casts it, no Dispel; reel gains dump hp and `wait status WHO NAME gone`)
- A6 report + architect answers (heavy = flag or windup >= 250; holds; sound table grows: blocked/broken
  beats, delay, reach); A4 architect answers (inks sRGB->linear, rim band 8u own whole/ally dashed/foe teeth,
  status ink for status abilities, other body's area from its own tick)
- AP5 (18 beats: windup strike recovery | cast release travel impact impact_body | hit caught | mark pulse ends |
  cut refused | open parried whiff; fields patch pitch vary gain at stop most layer); AP7a (17 patches,
  f32_port.py, 70 dB floor, 758,626 B of 2 MiB natively, 1,338,526 left)

## Next
- AP10 report; CLIPS-AS-BUILT x2; SOLDIER-KIT.md form (sections 0-8); SORCERESS-KIT.md settled rules
- repo: abilities.toml Elder rows, sounds.toml on main, anims.toml, FEEL.md, LOOK.md 13, SOUND.md, bodies, props

## 01:05 read further
- AP10 (hold on drawn strike, `contact` mark decided; flinch only from a blow's word; jolt 1.2 deg heavy given;
  no jolt for blocked). Clips as built x2 (measure on own .gmm + props, key the arm holding a prop: library free
  arm wrecks it; key times on frames; first drawn frame of a wind-up 14% (0.12 s fade); `after` not there).
- SOLDIER-KIT 0 (conventions list), SORCERESS 0, 1.1 (bolt table form), 1.4 Quickening, 1.6 Seal, 1.9 marks,
  2 telegraphs (5 parts: faint fill, filled part, front ring 4u C 0.75, rim band 8u, side pattern), 2.3 Seal
  circle (sweep hand), 2.4 own/ally/foe, 2.6.

## 01:20 repo facts gathered (main 673404b5; skills/standard a35e4b3c has her sets' form, AP6a)
- rows: wand 120ms bolt 2000u/s r3 4 blunt; mend 150ms bolt 1600 r6 g0.1 dmg0 -> regen 8s mag5 (cd 2s, focus1,
  move .7); brace block arc120 mit .5 1 sta/hit move .7; purify 200ms cyl r160 h96 self_feet cleanse+regen 6s
  mag2 allies los (cd10s focus3); briar 300ms cyl r140 aim500 10s/1s 1 grass + regen1.5s mag3 allies, aspect
  grass, no los, exclude_actor false (cd15 focus4 move .5); sanctuary 300ms cyl r160 aim500 10s/1s regen1.5s
  mag4 + cleanse allies, no los (cd40s focus_share 600, move .5); grass_blow 100ms bolt 1800 r3 2 grass; knife
  melee 56/70 100/40/200 4 slash hs30. Mend/Spring/Purify have NO aspect; only Briar is grass.
- wire: Healed{source,target,amount} to everyone in zone, only when health restored; status mask (24 bits)
  every snapshot every body; Cleanse/Dispel never stored/on wire; health only own party, creatures, my target;
  area spawn carries owner, def(kit idx), radius, harmful flag. HUD: whole health known only for creatures
  (content) and companions (squad) -> no friend bar for players at all (target frame, party rows: none).
- IDENTITY: heal ink 180,250,180/240,255,240/30,110,60 (motes rising, ring from feet; two sines 660->990);
  grass 60,205,115/200,255,190/15,80,40; "helpful area takes heal"; Cleanse: heal ring sweeping up 0.3 s,
  harmful marks pop off; closest pair grass/heal 14.6. Block focus: `block_weapon` ting 1.6/2.5 kHz.
- sounds.toml `at`: body head tip palm_l palm_r spawn feet chest over aim impact hit contact listener;
  status sets `status/<name>` (regen, cleanse valid names).

## 01:45 measured (elder/fk_overview.txt, fk_zap_idle.txt, clash_detail.txt; main 673404b5)
- her mesh 52.7 u tall, 8,313 v / 8,692 t; hips 27.6, head bone 45.9, shoulders 4.7 off centre, arm 16.5 u to prop_r
- wand: tip (11.21,-0.68,0) prop space, 11.2 u past the grip, butt x -4.25, 1.3 u thick, 150 tris
- book (focus): box x +-4.26, y -0.51..6.24, z +-1.22 (8.5 x 6.8 x 2.4 u), centre (0,2.86,0), face normal prop Z;
  idle: book centre (2.4,4.8,22.9) at her left hip, its corner 1.1 u into thigh_l (20 v); zap: the library's
  free arm puts the book BEHIND her (x -10, y 8.6, z 24.7) through every cast -> key the left arm
- zap tip at strike 0.20: (28.5,-4.4,41.9); idle tip (5.3,-6.0,34.6)
- focus hold = OTHER -> guard is the procedural shield arm (anim.rs GUARD: upper_arm_l ry(-50) rx(-60), fore rz(-85))
- zone: area pulses at spawn tick + every interval (11 pulses for 10 s; removed at last); instant area echo
  100 ms; statuses (Regen) pulse on zone whole seconds (now % hz == 0); cleanse drops dispellable non-boons
  (boons: haste fortify regen stealth fury) -> Slow Root Bleed Burn Chill Shock Silence Weaken Expose Taunt
  (+ anything applied dispellable); stagger from blows undispellable.
## design direction (settle with numbers)
- heal in Grass's ink (brief) : help in Grass's LIGHT half (C fill, M line), harm (Briar) in Grass's DARK half
  (E fill, M highlight): lightens vs darkens the floor = survives colour-blindness; + shape/motion/sound.

## 02:00 ELDER-KIT.md: header + part 0 written (0.1-0.7)
TODO verify claims written in part 0: "7.1: 31 to 38 CIEDE2000 between the two fills on every ground"
(colour_check.py must produce it; fix the number if different). Files promised in the data table:
recipes.toml make_recipes.py sounds.toml sounds_check.py patches.toml render_patches.py clips.toml
kit_wav.toml reel.ui reel-action.ui reel-fps.ui reel.conf timeline.py field_check.py colour_check.py
fx_budget.py voices.py (+ audio/A8/kit-mock.wav). Clip names promised: idle_focus (carried idle).
Decisions in part 0: Regen's ink = Grass (heal ink of IDENTITY not used); help = Grass light half (C fill),
harm = dark half (E fill); focus block sound = board knock + page flutter (not iron); parry ink for guard.
Next: timeline.py, then part 1 (abilities), recipes via make_recipes.py.

## 02:25 part 1 appended to ELDER-KIT.md (938 lines total); recipes.toml 38 beats (make_recipes.py)
- the status/regen and status/cleanse tables are in recipes_tables.md: insert them in 2.1 / 2.2.
- clips promised: idle_focus, wand_zap, mend_lift, ward (+ward_jolt), purify_wash (0.70 s strike .27),
  field_plant (0.80 s strike .40), field_raise (0.90 s strike .40), flick_focus (bolt_r + left arm);
  hold focus = ["focus"]; BOOK targets written in part 1.
- sounds promised: wand(cast charge .22 tip; release blunt_swing 1.85 .55 + launch 1.40 .20; impact_body
  blunt_hit 1.25 .75; impact 1.45 .45; cut blunt_swing 2.2 .25), mend(cast charge .28; release boon_land
  1.45 .5; impact_body heal_rise 1.0 .85; impact heal_rise 1.6 .3; cut boon_end 1.6 .3), status/regen pulse
  heal_rise 1.30 .28 body most 2, status/cleanse mark cleanse_lift 1.0 .7 body most 3, purify (cast charge
  .28 palm_l; release cleanse_lift .8 .85 + heal_rise .8 .5 at feet), briar (cast grass_charge charge .55;
  release thorn_burst 1.0 .95 aim; pulse grass_hit .8 .3 aim; caught grass_hit 1.15 vary .06 .5 hit most 3;
  ends grass_wither 1.0 .5; cut grass_wither 1.6 .35), sanctuary (cast charge .32; release heal_rise .75 .95
  + spring_bubble .9 .55 aim; pulse spring_bubble 1.0 .3; ends boon_end .9 .45), grass_blow (cast
  grass_charge charge .30 palm_r; release grass_hit 1.7 .4; impact_body grass_hit 1.0 .8; impact 1.35 .4;
  cut grass_wither 1.8 .3), brace (open page_flutter 1.0 .3 palm_l; blocked/broken as comments).
- grass_charge must be 340 ms long (pitches 1.09/1.13, 3.11/3.40 written).
Next: part 2 (heal, lift, field, guard, Classic) with field_check.py + colour_check.py numbers.

## 02:35 facts for part 2 (field cost, cameras)
- today fx.rs `area` (1094): 3 full sectors at 7.5 deg (fill 0.10->0.26 alpha, rim ring w = r*0.06 clamp 1.5..4
  at 0.9, a wave ring every 1/0.9 s) = 288 tris per area, HARM [1,.5,.12] HELP [.25,.9,.45] (as linear).
  Mine: Briar field 192 (fill 48 + band 48 + thorns 96), Spring 148, Purify circle 192 (cast only).
  -> four fields today 1,152 tris; mine 4 x 192 = 768 at most. Same one disc of fill each.
- cameras: reuse ../sorceress/telegraph_check2.py (Cam, action_cam, classic_cam, fp_cam, at_edge, circle).
- part 2 to write: 2.1 heal (+HUD needs: whole health of a player on the wire, health for own team near,
  rule under name), 2.2 lifted (rule: cleansable bit clearing on a body in a cleanse pulse's reach within a
  band interval -> lift; Purify washes everyone reached; Spring only where a bit clears), 2.3 fields
  (first tick circle, edge inside/outside friend/foe, not hiding, 4 fields cost, pulses, end, harm vs help),
  2.4 guard (held, struck by kind pitches: slash 1.10 pierce 1.25 blunt 0.90 gain .85; heavy + blunt_hit .6 .5;
  broken; bolts pass), 2.5 Classic placing (circle follows pointer; over a body under it; after the click
  stays on the point while she walks; target within 500 + sight else her facing).

## 02:50 checks run: field_check.txt, colour_check.txt; harm rim now 2 stripes (E->M, M->C) 96 tris; part 0 claim fixed
- field_check: Briar r140 own Action 200-500 u: band 7.5-31 px all patterns read; Classic 200-400: 7-14.4;
  onlooker 10 m 7.9-12.9 (reads), 30 m 4.2-5.2 (teeth/dashes read but side), 60 m smudge 2.4-2.8;
  inside: 15-36 px; end warning 8->3 u: 8.1 px change at 10 m, 3.3 at 30, 1.7 at 60. band hides 14% (feet).
- colour_check: help fill C .12 vs floor: normal 7.2-24.4, least 2.6 (ring sand deutan); harm fill E .18:
  normal 3.8-10.2, least 0.2 (dungeon floor deutan): dark fill invisible on dark floor -> rim/thorns carry it;
  help vs harm fills side by side 6.4-18.4; rim tops C .90 least 14.6; M vs E stripes 43.7-44.8;
  lifted inks vs the wash: root/weaken 11.0 (grass on grass: the flakes are darker M), shock 16.3, expose 15.9,
  others 22-46; Regen motes over shirt 12.1, red 49, floors 24-32.
Next: write part 2 (2.1-2.5) into ELDER-KIT.md.
## 03:05 part 2 appended. Next: fx_budget.py (verify '1.6 % of the frame' and 776 vs 1,152), then part 3 patches
## 03:12 fx_budget.txt done (4 fields: fills 8.3%, bands 3.5%; busiest 2,275 tris). Next: part 3 patches

## 03:45 sound done: patches.toml (9), render_patches.txt (75.8-84.5 dB under RMS, 97,706 B 16-bit;
native total 856,332 = 40.8% of 2 MiB; +air 63.5%; browser floats 1,712,664 (+air 2,664,560 = 127%: the air
already overflows a browser's 2 MiB before her kit: 2,469,148)), audio/A8/{float,16bit}/*.wav, sounds.toml
(9 sets 32 lines, sounds_check.txt: no problem), kit_wav.toml (66 cues), audio/A8/kit-mock.wav 27.4 s,
mock_levels.txt (Briar's strike frame 0.71: strike + 3 pricks + her own hurt; proposals: own hurt from a
pulse at 0.45; no pulse line on the release tick (the strike is the first pulse) ), voices.txt (mean 4.7,
99th 12, most 22, 0 over 32, 0.1 dropped/run).
Next: part 3 text, clips.toml, part 4, reel scripts + part 5, part 6, 7, 8. Then the report.
## 03:55 part 3 appended. Next: clips.toml, part 4 (FP, Classic, styles)
## 04:05 clips.toml written (9 clips, 8 plays, [holds] focus). Next: part 4
## 04:12 part 4 appended. Next: reel scripts (reel.ui Classic town; reel-guard.ui; reel-action.ui arena; reel-fps.ui; reel.conf), part 5
## 04:25 reel.ui reel-guard.ui reel-action.ui reel-fps.ui reel.conf written. Next: part 5 text
## (real clock 01:29: the times above are guesses; work is ahead of plan)
## 01:35 part 5 appended (+shotlist.txt). Next: part 6 needs, part 7 checks, part 8 hand-over
## 01:40 part 6 appended. Next: part 7 checks, part 8 hand-over; then re-read whole page for consistency
## 01:45 part 7 appended. Next: part 8 hand-over, then a full read-through for consistency
## 01:50 part 8 appended; page 1673 lines; data table complete; removed my 3 pyc files from soldier/ sorceress/ (run checks with PYTHONDONTWRITEBYTECODE=1). Next: consistency pass (grep), then report
## 02:05 reach_check.py added: 3 targets moved (purify BOOK (6,14,30); field_plant TIP (20,-8,28); field_raise TIP
(22,-5,37)); 0 out of reach. Page and clips.toml updated. All checks re-run byte-identical before that.
Remaining: the final report (lead with the architect's decisions). Pause at 10:00.

## 02:10 DONE. ELDER-KIT.md complete (parts 0-8, 1,680 lines); data in elder/; audio in audio/A8/.
Report = the final message (decisions first). Nothing in any repository or worktree was changed, built or run.
