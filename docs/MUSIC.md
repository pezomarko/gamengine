# Music (v1)

The contract for the game's music: what a piece is, the clock it is read by, the bank of
recorded notes it is played on, how a note becomes a voice and how voices are given out,
a piece's life, its layers and stings, its levels, and which piece plays where. It is the
composer's page (package C2, 2026-12-24: `drafts/music/PLAYER-SPEC.md` of the teams'
folder, which held the test vectors, a reference model in Python and a second reader
written from the page alone) made a rule of the game by the architect's answers of
2026-12-24 19:00, under the director's delegation.

Code follows this document; a change to either goes in one commit. What is built
(2026-12-24, package M1): sections 2 to 6 as code both builds share
(`gm-model/src/music/`), the streams made from their scores and the bank, checked by the
fast lane (13). Sections 7 to 11 are built in the client (2026-12-25, package M2): one
conductor of their rules, run natively in the mixer's callback and in a browser on the frame
ahead of its audio clock (`gm-client/src/sound/music.rs`, `music_web.rs`; 15 says how). The
director is the ear, and judges from files (13.3, 13.5).

## 1. Principles

1. **A sequencer in the game plays notes on a small bank of recorded single notes.** A
   piece is a stream of a few kilobytes (the first set's nine are 6,885 bytes; eleven, with
   the two lands' pieces of 2026-12-26, are 9,545: 17); the bank is
   fetched once (1,950,828 bytes). Rejected: music as audio files (0.59 MB a minute, 4.7 MB
   for the first set, a decoder natively, streaming, 35 MB a piece decoded in a browser);
   the game's own synthesiser alone (no asset bytes, and far from orchestral).
2. **Music has its own clock, voices and volume**, apart from the game's sounds: it never
   takes a voice from a sword, a crowd never silences the flute (6), and it has its own
   setting (10).
3. **Nothing on the wire.** Which piece plays and when follows from what the client knows
   already (11): the map, the zone's welcome, an encounter's state, the own body's place.
4. **The same bits in every build.** The player's arithmetic is IEEE's four operations,
   `sqrt` and `floor`, and the module's own series for its curves (3.6), as the
   synthesiser's is (SOUND.md 2): a piece rendered natively and in wasm32 is the same
   samples.
5. **Silent until the bank has come.** There is no stand-in for the bank (12): a client
   fetches it behind what a first session needs, and the music begins when it is there.
   Where a voice's samples come from stays behind one interface (the bank's notes), so
   that another source can be added later without touching the sequencer.

## 2. The stream (`GMS2`)

All numbers are little-endian. A `varint` is seven bits a byte, low bits first, the top bit
saying that another byte follows (at most five bytes). Times are in **ticks**; a **unit** is
`ticks a unit` ticks (48 in the first set, whose unit is an eighth note).

### 2.1 The bytes

| Bytes | Field | What |
|---|---|---|
| 4 | magic | `GMS2` |
| 1 | kind | 0 a piece (it loops and rests: 7); 1 a layer (no clock of its own: 8.2); 2 a sting (once: 9) |
| 1 | ticks a unit | 48 |
| 1 | units a bar | 6 in six-eight, 8 in four-four, 12 in twelve-eight |
| 2 | tempo | units a minute at tick 0 |
| 1 | gain | signed, half decibels: the stream's own gain, on every note of it (5.4) |
| 3 | danger | three pitches (MIDI numbers): the centre, the fifth, the note under the centre. A piece: the notes the danger round takes over it, 0 0 0 if none is played over it. A layer: the three notes it is written on |
| 1 | plays | a piece: times through its loop before it closes and rests; else 0 |
| 1 | rest | a piece: bars of rest at the tempo of its head; else 0 |
| varint | length | ticks |
| varint, varint | loop | the ticks the loop begins and ends at, both bar lines; 0 and 0 in a sting. Before the loop is played once; after it is the piece's close |
| 1 | tracks | how many |
| 4 a track | track | instrument (2.2); layer (0 `base`, 1 `danger`, 2 `holy`); gain, half decibels, signed; place between the ears in 64ths, signed (-64 left, 64 right) |
| varint | events | how many |
| an event | | varint: ticks since the event before; then a byte. **Under 128, a note** of the track of that number: its pitch (a byte, 60 middle C), its length in ticks (varint), its level (a byte, 1 to 127). **128, a change of tempo**: the new tempo (two bytes). In the order of their ticks; at one tick a change of tempo comes first, then the notes by track and pitch |

A note is five to seven bytes. The reader refuses, in a sentence that says what and where:
a stream whose magic is not `GMS2`; an event byte over 128; a stream that does not end where
its last event ends, or ends inside a field; and (2026-12-24, M1, so that nothing damaged
reaches a voice) a head with 0 ticks a unit, units a bar or tempo, a kind over 2, danger
notes that are neither three pitches nor 0 0 0, a loop that is not a stretch of the
stream (a piece's and a layer's ends after tick 0), a track of an instrument over 13, a
layer over 2 or a place outside -64 to 64, a note of a track the stream lacks, a pitch over
127, a level of 0 or over 127, a length of 0 ticks, a tempo of 0, an event past the
stream's length, and a varint of more than 32 bits.

### 2.2 The instruments

| Number | Name | Number | Name |
|---|---|---|---|
| 0 | `harp` | 7 | `choir_men` |
| 1 | `flute` | 8 | `lowstrings` |
| 2 | `violins` | 9 | `drum` |
| 3 | `violas` | 10 | `oboe` |
| 4 | `celli` | 11 | `bell` |
| 5 | `basses` | 12 | `lute` |
| 6 | `choir_women` | 13 | `handdrum` |

### 2.3 The test vector

`assets/music/scores/test-vector.score`, built to `assets/built/music/test-vector.gms`: 81
bytes, SHA-256 `ed0dc307cc16027ec59c5232f3f34cdf0e0a20fc682cb0b904e43db2b088ae78`. Not
music: one of everything a reader must get right. A test holds its bytes as the composer's
page printed them, and `gm-tools music check` that the built file is those bytes.

```
00000000: 474d 5332 0030 0690 00fd 0000 0002 01e0  GMS2.0..........
00000010: 06a0 02e0 0602 0000 fced 0100 0010 0900  ................
00000020: 0032 3048 3000 3930 40f0 0180 9000 0000  .20H0.90@.......
00000030: 3290 0134 0000 3990 0134 0001 4dc0 014c  2..4..9..4..M..L
00000040: 9001 003e 1834 3001 51b8 024c f001 8078  ...>.40.Q..L...x
00000050: 00                                       .
```

It reads: kind 0, 48 ticks a unit, 6 units a bar, tempo 144, gain -1.5 dB, no danger
notes, plays 2, rest 1 bar, length 864, loop 288 to 864; track 0 the harp, base, -2 dB,
-19/64; track 1 the flute, base, 0 dB, 16/64; nine events: at 0 the harp's D3 (50) of 48
ticks at 72; at 48 its A3 (57), 48, 64; at 288 tempo 144, the harp's D3 and A3 of 144 at
52 and the flute's F5 (77) of 192 at 76; at 432 the harp's D4 (62), 24, 52; at 480 the
flute's A5 (81), 312, 76; at 720 tempo 120.

## 3. The clock

1. **Music has a clock of its own**: the mixer's count of samples (in a browser the audio
   context's time), never the frame. A frame that stalls does not make the harp stumble.
2. **A tick is `rate x 60 / (tempo x ticks a unit)` samples**, `rate` the mixer's (191.40625
   at 144 and 22,050 Hz; 416.667 at 48,000). An event's time is the time of the event
   before plus its ticks at the tempo in force, kept as a fraction (an `f64`); **a voice
   starts on the nearest sample, a half going up**, inside the block.
3. **A change of tempo** holds from its tick on. A note is as long as its ticks: a change of
   tempo inside it moves its end. (The changes counted are those of the stretch the note is
   read in, the loop's pass or what stands before or after it; a note that runs past its
   stretch's end is timed on at the tempo there. No note of the first set does.)
4. **The loop.** When the reading reaches the loop's end and goes round again (7), it jumps
   to the loop's start: the time does not jump, sounding voices go on, nothing is cut or
   faded. The events at the loop's first tick are read again, and a change of tempo among
   them sets the tempo: a piece whose tempo changes has one there (`gm-tools music build`
   warns if not).
5. **Reading ahead.** A held voice starts up to 120 ms before its note (5.3), so the reader
   runs **150 ms ahead** of the clock and gives each voice the sample it starts on. What is
   decided "now" (a layer comes in, a piece stops) takes hold on notes not yet read.
6. **The arithmetic** (2026-12-24, M1). Times, a voice's cursor and its step are `f64`; a
   sample is the linear interpolation of two in `f32`, as the mixer's; a voice's envelope is
   an `f32` multiplied a sample. The curves (`2^x` for a pitch, `10^(dB/20)`, `e^x` for a
   release, `sin` and `cos` for a place) are `gm_model::music::num`'s series in `f64`, never
   a platform's: `gm_model::det` is `f32` only, and a cursor must be finer than an `f32`
   (5.1). Milliseconds become samples exactly, the nearest, a half going up.
7. **The test vector** (`gm_model::music::clock`'s tests): one sitting of 2.3 at 22,050 Hz,
   from its first tick to the moment it begins again. "Sample" counts from the first tick.

| Sample | What |
|---|---|
| 0 | tick 0: the harp's D3 at 72; its 48 ticks end at 9,188 |
| 9,188 | tick 48: the harp's A3 at 64; ends at 18,375 |
| 55,125 | tick 288: pass 1 begins; tempo 144; the harp's D3 and A3 at 52 (end at 82,688), the flute's F5 at 76 (ends at 91,875) |
| 82,688 | tick 432: the harp's D4 at 52; ends at 87,281 |
| 91,875 | tick 480: the flute's A5 at 76, 312 ticks; **ends at 154,350** (240 ticks at 144, 72 at 120) |
| 137,813 | tick 720: tempo 120 |
| 170,888 | tick 864, the loop's end: pass 2 begins at tick 288; tempo 144; the three notes |
| 198,450 | tick 432: the harp's D4; ends at 203,044 |
| 207,638 | tick 480: the flute's A5; ends at 270,113 |
| 253,575 | tick 720: tempo 120 |
| 286,650 | tick 864: the loop's end and the stream's: nothing stands after the loop. The rest: one bar at the head's tempo, 55,125 samples |
| 341,775 | the rest's end: the piece begins again from tick 0 at tempo 144 |

9,187.5, 82,687.5 and 137,812.5 are halves that went up. At 48,000 Hz the same moments fall
on 0, 20,000, 120,000, 180,000, 200,000 (the A5 ends at 336,000), 300,000, 372,000,
432,000, 452,000, 552,000, 624,000, and it begins again at 744,000.

## 4. The bank (`GMB1`)

### 4.1 The bytes

| Bytes | Field | What |
|---|---|---|
| 4 | magic | `GMB1` |
| 1 | instruments | 14, in the order of 2.2 |
| 1 | notes | 20 |
| 6 an instrument | | family (a byte: 0 harp, 1 flute, 2 strings, 3 choir, 4 lowstrings, 5 drum, 6 oboe, 7 bell, 8 handdrum); kind (a byte: 5.2); release in ms (2 bytes); lead in ms (a byte); level in half dB (signed) |
| 18 a note | | family; the note it stands for (a MIDI number); rate in Hz (2 bytes); its root as measured, in cents (2 bytes: 7903 is G5 and 3 cents); samples (4 bytes); loop start, loop end (4 bytes each, samples; both 0 without a loop) |
| 2 a sample | | every note's samples one after the other, in the order of the rows: signed 16-bit, one channel; full scale is 32,768 |

The reader refuses a magic that is not `GMB1`, another number of instruments than 14, a
family over 8 or a kind over 4, a note of no samples or of rate 0, a loop that is not a
stretch of its note, a file that is not exactly its tables and its samples, an instrument
whose family has no note, and a held instrument with a note without a loop. When the bank
is loaded every note is measured once: its level in 64 equal parts of its length and the
level of its loop (the RMS of each), for 6.3.

### 4.2 The instruments of the first bank

| Number | Instrument | Family | Kind | Release | Lead | Level |
|---|---|---|---|---|---|---|
| 0 | `harp` | harp | rings | | | -4.5 dB |
| 1 | `flute` | flute | held | 160 ms | 30 ms | -4.0 |
| 2 | `violins` | strings | held | 550 | 100 | -5.0 |
| 3 | `violas` | strings | held | 550 | 100 | -4.0 |
| 4 | `celli` | strings | held | 550 | 100 | -3.5 |
| 5 | `basses` | strings | held | 550 | 100 | -7.0 |
| 6 | `choir_women` | choir | held | 650 | 120 | -2.5 |
| 7 | `choir_men` | choir | held | 650 | 120 | -1.5 |
| 8 | `lowstrings` | lowstrings | rings | | | -3.5 |
| 9 | `drum` | drum | as it is | | | +4.0 |
| 10 | `oboe` | oboe | held | 140 | 30 | -5.5 |
| 11 | `bell` | bell | rings | | | +1.0 |
| 12 | `lute` | harp | stopped | 250 | | -3.5 |
| 13 | `handdrum` | handdrum | tuned | | | +4.0 |

The level is the instruments' balance (found by measurement) with the one gain (-3.8 dB)
that puts the valley's loop at -20 LUFS: with these levels a piece's loop measures -20 LUFS
at a music gain of 1, and 10 reckons from that.

### 4.3 In the repository

`assets/music/music.gmb` is **committed as it was built** (1,950,828 bytes, SHA-256
`db7efbccd53972c53487ea5e332f381baaf1d41bfcb0c068710a2f4e700ac8a4`, pinned in
`assets/music/bank.toml`, which `tools/bank.py` wrote beside it with every note's hash and the
files it was cut from). Its twenty notes are cut from 40 files of three libraries
(`assets/music/sources.toml`, one row a file with its address, bytes, SHA-256 and licence;
`assets/music/SOURCES.sha256`): 15 of *VS Chamber Orchestra: Community Edition* and 6 of the
*Versilian Community Sample Library* (CC0 1.0), 19 long tones of *VocalSet* (CC BY 4.0: the
four choir notes, credited in `assets/content/LICENSES.md`). The composer's scripts that cut
it are kept in `scripts/music/` as the record of how (as they ran on 2026-12-24: Python with
numpy, scipy, soundfile and the WORLD vocoder, `pyworld`). It is not rebuilt in the fast lane
(the libraries are not fetched there); its hash is checked there (13.2). A new bank is a new
pin, built by those scripts, and its own commit.

**Rebuilt on another machine** (since 2026-12-25): the scripts read the libraries from a cache
outside the repository, the directory `GM_MUSIC_CACHE` names (by default
`~/.cache/gamengine/music`). It holds `instruments/VSCO-2-CE`, `instruments/VCSL` and
`instruments/VocalSet`, each the library as its address in `assets/music/sources.toml` gives
it (the files at the paths `assets/music/SOURCES.sha256` lists, under `instruments/`), and the
scripts' own tables in `analysis/`: the choir's, `analysis/choir_zones.json`, is the copy kept
beside the scripts (`scripts/music/choir_zones.json`, as `choirbuild.py` writes it from
VocalSet's long tones; without it the sampler has no choir), and the zones' pitches are
measured and written there on the first run. `python -I
scripts/music/bank.py build --out DIR` cuts the bank into `DIR` (its `music.gmb`, `bank.toml`
and `SOURCES.sha256` are the three files committed here); `verify --out DIR` checks the
libraries and a fresh cut against `DIR`. The same libraries give the same bytes: on
2026-12-25 a fresh cut with the cache named by the variable and by its default was
`music.gmb` to the byte (the package's log).

## 5. How a note is played

### 5.1 Which note of the bank, and at what pitch

A note takes, of its instrument's family, the bank's note **whose "note it stands for" is
nearest its pitch; of two equally near, the lower**, and is played at

    ratio = 2 ^ ((pitch - root / 100) / 12)

a cursor stepping through the note's samples by `ratio x note's rate / mixer's rate` a
sample, the sample put out the linear interpolation of the two it lies between. The ratio is
held to 0.25 to 4 (the first set stays within 0.67 to 1.50). The cursor is an `f64`: past
32,768 samples an `f32` steps in 1/256 of a sample, a noise 60 dB down under a held note.

### 5.2 The five kinds

| Kind | The voice | The note's length |
|---|---|---|
| 0 **rings** (harp, bell, low strings) | plays the bank's note from its first sample to its last (while the cursor lies before the last) | ignored |
| 1 **held** (flute, oboe, strings, choirs) | starts its lead before the note's time; plays the note's beginning; when the cursor reaches the loop's end it goes back by the loop's length (the neighbour of the loop's last sample is its first); is **let go** at the note's end | how long it is held |
| 2 **stopped** (lute) | as `rings`, let go when the note's length is over | how long it rings |
| 3 **as it is** (the big drum) | plays its note at a ratio of 1 whatever the pitch | ignored |
| 4 **tuned** (the hand drum) | plays its note at `2 ^ ((pitch - 60) / 12)` | ignored |

**Let go**: from the note's end sample on, the voice's gain is multiplied every sample by
`exp(-6.9078 / n)`, `n` the release in samples, which brings it to -60 dB over the
release; after `n` samples of it the voice is free. The loop goes on turning meanwhile. A
voice has no other envelope: a note's beginning is the recording's own.

### 5.3 The lead

A bow and a breath speak late (measured in the bank's notes: the flute reaches half its
level 41 to 47 ms after its first sample, the oboe 20 to 33, the strings 44 to 289, the
choir 109 to 170). A held instrument's voice starts its `lead` before its note's time (30
ms the winds, 100 the strings, 120 the choir) and is held from there to the note's end.
Rings, stopped and drums have none: their first sample is their stroke.

### 5.4 The gain, and the place between the ears

A voice's gain is the product of the note's level `(level / 127) ^ 2`; its track's gain;
its instrument's level (4.2); **its own stream's gain** (the piece's on the piece's notes,
the round's on the round's, a sting's on its own: a layer is as loud over one piece as over
another); what 7 to 10 put on its stream or layer while it sounds (a fade, the ducking);
and the music's volume (10). Nothing changes a note's timbre with its level. The place is
the track's, by constant power: left `cos`, right `sin` of `(pan / 64 + 1) x 45 degrees`.

### 5.5 The test vector

The voices of the first pass of 2.3 on the bank at 22,050 Hz, with nothing of 7 to 10 and
a volume of 1 (`gm_model::music::voice`'s tests):

| Note's time | Note | Bank note, ratio | Voice starts | Then | Gain left, right |
|---|---|---|---|---|---|
| 0 | harp D3, 72 | `harp_50`, 1.000000 | 0 | plays out: 52,919 samples | 0.10894, 0.06712 |
| 9,188 | harp A3, 64 | `harp_62`, 0.749154 | 9,188 | plays out: 64,752 samples (its first, and 64,751 steps) | 0.08607, 0.05304 |
| 55,125 | harp D3, 52 | `harp_50`, 1.000000 | 55,125 | plays out | 0.05682, 0.03501 |
| 55,125 | harp A3, 52 | `harp_62`, 0.749154 | 55,125 | plays out | 0.05682, 0.03501 |
| 55,125 | flute F5, 76 | `flute_79`, 0.889356 | 54,463 (662 early) | held 37,412 samples (to 91,875), let go over 3,528 (x 0.998044 a sample) | 0.10562, 0.15808 |
| 82,688 | harp D4, 52 | `harp_62`, 1.000000 | 82,688 | plays out | 0.05682, 0.03501 |
| 91,875 | flute A5, 76 | `flute_79`, 1.120519 | 91,213 | held 63,137 (to 154,350), let go over 3,528 | 0.10562, 0.15808 |

## 6. Voices

1. **The music has voices of its own, apart from the game's 32.** Music never takes a voice
   from a sword, and a crowd never silences the flute.
2. **The pool: 32 voices** (decided 2026-12-24; 28 is the fallback if the mixer's block
   says 32 are too many). What the set needs at once, at the most, on the bank: the valley
   20, with its choir 24, with the round 25, with both **29**; the title 18; the City 22,
   with the round 24; Quarry Hills 12, with the round 16; Lake Country 20, with the round
   25 (17); the dungeon 7, with the round 11; the round alone 5; a sting on top of
   whatever plays: `unlock` 6, `trial` 11, `death` 5. At a change of place the old piece
   only fades and the new one starts with its first bars.
3. **When no voice is free**, the new note takes the voice whose **present level is
   lowest**: its gain (both ears, with every fade on it) times the level of its note where
   its cursor is (4.1's 64 parts). A **held** note counts at its loop's level from its first
   sample until it is let go, and then at that level times its release's multiplier. The
   taken voice's last output is carried on by the new voice and dies away in half a
   millisecond, as the mixer's cues do (SOUND.md 4). A note never takes a voice that started
   in the same block (512 frames); when every voice did, the note is not played. Rejected
   (the composer's model, `voicelimit.py`): "what is left of a ringing note, as a straight
   line" and "60 dB down over its length", which take harp notes that are still loud (the
   bank's plucked notes are cut long before they die); and "the measured level, for held
   notes too", which takes a string note before it has spoken. With this rule, on the
   bank: 28 voices lose nothing that can be heard in the set, 24 lose something in one
   combination (the valley's choir during a fight) and nothing elsewhere, 32 leave room for
   a sting.
4. **In a browser** a voice is a source node into a gain and a panner, as an effect's is
   (SOUND.md 5): a held voice is one `AudioBufferSourceNode` with `loop`, `loopStart`,
   `loopEnd`, `playbackRate` and `start(when)`, its letting go a ramp on its gain. The
   reader and the rule of 5 give each voice the same numbers in both builds
   (`gm_model::music::voice::VoiceSpec`).

## 7. A piece's life

A piece is one stream of kind 0; 11 says which piece a place has. The reader does 1 to 4
(`gm_model::music::clock::Reader`); 5 to 8 are the client's.

1. **It begins at its first tick**, at full level (no fade in: every piece is written to
   begin), when its place becomes the place.
2. It plays what stands before its loop once, then **its loop `plays` times**, then what
   stands after it (**its close**: one bar in the valley, the City, Quarry Hills and Lake
   Country; nothing in the
   title, which ends on its toll, and the dungeon, which thins to the air). Voices sounding
   at the stream's end ring on and are let go as they would be.
3. Then **it rests** `rest` bars at the tempo of its head (the valley 36 bars, 90 s; the City
   28, 93 s; Quarry Hills 28, 93 s; Lake Country 32, 80 s; the dungeon 24, 80 s; the title 6, 33 s): the air alone, no layer and no round.
   Then it begins again from tick 0. The numbers are the stream's head's (decided
   2026-12-24: as composed, as long as one pass).
4. **While an encounter is engaged the piece does not come to rest**: at its loop's end it
   goes round again however often it has played. Engaged during the rest: the rest ends and
   the piece begins again from tick 0 at once, the round with it. Engaged during the close:
   the close plays out and the piece begins again without resting.
5. **The same piece, another place**: two places that name the same piece do not restart it.
6. **Another place** (on the land: the body walks over a zone's line, 11): the old
   piece's reader stops at once and its voices fade to nothing over **3 s** (each voice's
   gain by `cos` of a quarter turn over that time), then are freed; the air is alone for
   **2 s**; then the new place's piece begins at its first tick (1), five seconds after
   the line. A place with no piece: the old one fades the same way and nothing begins. A
   place entered with no piece to leave (out of a zone without one): its piece begins at
   once, or when an earlier wait is over. Back over the line within the wait: the piece
   that never began is not heard, and the first begins again from its first tick after a
   wait of its own. What a fight begins in the wait (a round alone) waits too. **Two pieces
   never sound over each other.**

   Decided 2026-12-26 (package MU2) by what the pieces are. The valley is in six-eight on
   D, the City in four-four on G, both at 144 eighths a minute and both on the white keys:
   over each other they would not be sour, but two pulses out of step and two centres,
   and the City's opening (every piece is written to begin, 1) would be said under the
   valley's strings. The zone's name stands in its banner for three seconds (WORLD.md
   2.4): the piece that is left fades under the name, the air is alone for a breath, and
   the new piece begins as the name goes. Rejected: the new piece at once over the fade
   (this point until today: "two pieces may sound over each other", written before a
   border was walked); the old piece played to its phrase's end (the valley's sections
   are eight bars, twenty seconds, a half of one ten: a body is well into the next zone
   under the wrong piece, and a stream marks no phrases); a blend by the distance from
   the line, as the air's over 400 m (a piece is not a level: two pieces half and half
   is both of the above for as long as a body walks along the line); a fade in (1). In
   the country as built the valley and the City share no line (the hills lie between),
   so every border walked today is a piece's and none's: the piece fades into the air,
   or begins out of it at once. The wait is for the walk back over a line, and for the
   day two zones with pieces meet.
7. **A zone left** (`Sound::quiet`): the music's voices fade over one second, every reader
   stops, and the next welcome begins the next place's piece.
8. **The own body dies**: 9.

## 8. Layers

A track's layer says when its notes are started: `base` always; `holy` and `danger` only
while that layer is **in**. A layer that is out starts no notes and costs no voice.

### 8.1 `holy`: the choir at holy places

Part of a piece's own stream (the valley's choir). **In** while the own body stands in a
`gm_area` that says `music "holy"` (the monastery's walls). Coming in: the layer's gain goes
from 0 to 1 over **2 s**, and its held notes whose time is past and whose end is not are
started now, from their first sample, held to their end (without this the choir, whose
notes are five seconds long, would come in up to five seconds late). Going out: the gain
goes to 0 over 2 s; then its voices are freed.

### 8.2 `danger`: the round over a fight

A stream of its own, of kind 1: `danger-6` for a piece in six-eight, `danger-8` in four-four
(the one whose units a bar is the piece's). **In** while an encounter the client was told of
is engaged (`FromZone::Encounter { state: Engaged }`), out when it is `Cleared` or `Reset`.

- **It has no clock of its own.** Its tick is `(the piece's tick - the piece's loop start)
  mod the round's length`: on the piece's bar lines for ever, its first bar on the piece's
  loop start, going round the piece's loop with it, timed by the piece's tempo.
- **Its notes take the piece's three.** A pitch that is one of the round's own `danger`
  pitches becomes the piece's of the same place (centre for centre, fifth for fifth, the
  note under the centre for the note under the centre); any other moves by the difference of
  the centres. The drums (9 and 13) keep their pitch. The round's D2, A2, C2 become D2, A2,
  C2 over the valley; G2, D2, F2 over the City; A2, E2, G2 over the dungeon and over Quarry
  Hills; F2, C2, D2 over Lake Country (17.3).
- **In**: from the piece's first bar line at least the read-ahead (150 ms) away, at full
  level. At the same bar line the piece's `base` and `holy` layers go **3 dB down over
  half a second**.
- **Out**: its gain goes to nothing over **two bars**, counted from the moment the
  encounter cleared; it starts notes during those two bars and none after (2026-12-24, M1:
  the page said "it starts no more notes after that", which read either way; a fade with
  no new notes would fade the tails of half a second's low strings over seven seconds of
  nothing). The piece comes 3 dB back up over the same two bars.
- **Its level is its own** (5.4). It is never laid over a close or a rest. A piece with no
  `danger` pitches (the title) has none.
- **A place may name a round without a piece** (decided 2026-12-24): `gm_danger "danger-8
  D2 A2 C2"` with `gm_music none`; the round then plays alone, on its own clock from its
  first tick, in at once and out over two bars.

## 9. Stings

A stream of kind 2, played **once, at once** (not on a bar line), on the music's voices with
its own gain and tempo: `unlock` when a stage of the journey opened, `trial` when a trial
passed, `death` when the own body died.

- `unlock` and `trial`: everything else of the music goes **9 dB down over 0.1 s**, stays
  there until the sting's stream has ended (its length at its tempo: 3.2 s and 6.4 s) and
  comes back **over 1 s**. The piece goes on reading under it.
- `death`: the piece, its layers and the round fade to nothing over **2 s** and their readers
  stop; the sting plays over that. Nothing plays after it until the own body stands again;
  then the place's piece begins from tick 0.
- A sting that begins while another sounds: the older one's reader stops and its held voices
  are let go. Its notes are D, E, G and A only, so it is right over any piece.
- (2026-12-25, M2.) A trial whose pass opens a cell sends both words at once: an `unlock` within
  a `trial`'s length (6.4 s) of it is not played, the trial's sting stands for both (else the
  unlock would cut the trial off at its first note).

## 10. Levels

1. **A voice's gain** is 5.4's product. With the bank's levels and its own gain a piece's
   loop measures **-20 LUFS** (ITU-R BS.1770, integrated) at a music gain of 1.
2. **The music's volume** is a setting of its own beside the game's: `music`, 0 to 100,
   **default 70**, its gain `(music / 100) ^ 2` as the master's is (0.49 at 70: -6.2 dB),
   and a box "no music". The music's voices are summed, multiplied by it, and added to the
   game's sounds **before** the master gain and the soft clip (SOUND.md 4), which stay the
   last things. With the box ticked no stream is read and the bank is not fetched (natively
   not read from the installation until the box is unticked). Kept as `music` and `no_music`
   (CLIENT.md 8), on the settings page beside the sound's own: the two volumes on one row,
   the two boxes on the row below (2026-12-26; a row of its own until then).
3. **At the default** a piece plays at about -26 LUFS before the master: 2 dB over the wind
   (-28.4) and the own steps (-28.3), 4 to 14 dB under a fight's cues; a sting's loudest
   moment is then -21 to -23 LUFS, about a hit. **The air of a place** (since 2026-12-25,
   SOUND.md 3.3) lies under it: its kinds from -42.2 LUFS (`hall`) to -28.4 (`pass`), every one
   2 dB or more under the music at the default, the valley's `vale` 7 dB under; nothing ducks
   the air, and the music's ducks do not touch it.
4. **Ducking**:

   | When | What goes down | How much | Down over | Back up over |
   |---|---|---|---|---|
   | an encounter is engaged | the piece's `base` and `holy` layers (not the round) | 3 dB | 0.5 s, from the bar line the round comes in on | two bars, as the round goes out |
   | `unlock`, `trial` | everything but the sting | 9 dB | 0.1 s | 1 s, from the sting's end |
   | `death` | everything but the sting | to nothing | 2 s | not: the piece begins again when the body stands |

   The two add in decibels when both hold. A gain that moves is ramped inside the block.
5. **The layers' own gains** are 1 when in: what makes the choir sit 7 dB under the tune and
   the round's strings 4 dB under it is the instruments' levels.

## 11. Which piece plays where

| The client knows | The music |
|---|---|
| the front screens are up (the map `title`) | the piece `title` |
| the zone's welcome names a map, or (on the land) the own body is inside a zone's outline | that place's piece |
| the own body stands in a `gm_area` with `music "holy"` | the `holy` layer in (8.1) |
| `Encounter { state: Engaged }` of an encounter it was told of | the round in (8.2); no rest (7.4) |
| the same encounter `Cleared` or `Reset` | the round out |
| a stage opened, a trial passed, the own body died | a sting (9) |
| the zone was left (`Sound::quiet`) | everything fades over a second (7.7) |

**A place's piece is data** (decided 2026-12-24): a map names its music in its worldspawn as
it names its air, **`gm_music`** (a piece's key, or `none`), and a round with
**`gm_danger`** (8.2); on the land they are among a zone's keys of the air (WORLD.md 2.4).
`music "holy"` is a key of `gm_area`. The client reads them as it reads the air
(`gm_bsp::music`): a map loaded says its own over its name. **On the land** (as built
2026-12-26, package MU2) the same reader reads the zone's air (`land::zone_music`:
`gm_music` and `gm_danger` beside `gm_ambience`) and the land's places (its `gm_area`s
with `music "holy"`), when the own body is in another zone than the last, where the
air's sound is taken (four metres inside the line, WORLD.md 2.4), and the player makes
the border (7.6). On the land nothing goes by a name: a zone that names no piece has
none. The valley's zone and its church, cloister and precinct carry their keys since
the valley was generated; the City's zone is given `gm_music "city"` and `gm_danger
"danger-8 G2 D2 F2"` by its generator's package. Since 2026-12-26 (package MU3, 17)
Quarry Hills' zone names `quarry` and `danger-8 A2 E2 G2` in its row of the pair's table,
and Lake Country's `lake` and `danger-6 F2 C2 D2` in its row of the six zones' table (a
zone of those six may name both in its `[air]` since then; one whose row has no such
line has no piece and the round `danger-8` on D, A, C, as all six had). A zone names the
round of its piece's metre: a round of another is not laid over the piece (8.2). A fight
is what the client already
knows as one: an encounter it was told of engaged (`FromZone::Encounter`), the lock the HUD's
fight holds; the own body's death and its standing again are its `own_alive`. Since
2026-12-25 the town says `gm_music "valley"`, the dungeon `gm_music "dungeon"` and the arena
`gm_music "none"` with `gm_danger "danger-8 D2 A2 C2"` (their generators, rebuilt: only their
entities and this machine's light drift changed). Until a map or a zone says it, by name:

| Place | Piece | A fight |
|---|---|---|
| the map `title` | `title` | none there |
| Monastery Valley (`monastery_valley`; the map `town` until the valley takes it over: the town is where the valley's first half hour is played, decided 2026-12-24, the architect's brief M2) | `valley`; `holy` inside the monastery's walls | `danger-6` on D, A, C |
| the City (`city`, on the land) | `city` | `danger-8` on G, D, F |
| Quarry Hills (`quarry_hills`, on the land; since 2026-12-26, 17) | `quarry` | `danger-8` on A, E, G |
| Lake Country (`lake_country`, on the land; since 2026-12-26, 17) | `lake` | `danger-6` on F, C, D |
| the map `dungeon` | `dungeon` | `danger-8` on A, E, G |
| High Moor, Old Forest, Salt Marsh, River Mouth, Sea Cliffs | **none: the air alone** (decided 2026-12-24: a place without music of its own does not borrow another's) | the round alone, `danger-8` |
| the maps `arena`, `test_room`, `vocab` | none | none |

## 12. Not built, and why

- **The synthesiser's patches as a stand-in for the bank** (the page's way (b)): rejected
  2026-12-24. The twenty patches it needs are 2,343,428 bytes of sound memory, more than the
  bank and over SOUND.md's 2 MiB cap with the game's own; twenty more renders at start; a
  second instrument to balance by ear that nobody has heard. The composer's recipes stay in
  the teams' drafts for the day one is wanted; where a voice's samples come from is one
  interface (the bank's notes).
- **A reverb** (the page's 13): not in the first build (decided 2026-12-24). The previews had
  one; both renderings of the City, with and without, are kept for the director's ear.
- **A decoder for compressed audio**: rejected. FLAC is 69% of the bank and needs one;
  Vorbis breaks the loops' joins; IMA ADPCM (26%) puts its noise 22 to 33 dB under a held
  note. The transport's brotli gives 85% for nothing.
- **MIDI files**: the composer's `.mid` are for a person's sequencer; the game reads streams.

## 13. The tools and the proof

### 13.1 `gm-tools music`

- `build`: every score of `assets/music/scores/` (SCORE-FORMAT, the composer's: a plain text
  a piece) to its stream in `assets/built/music/`, printing each score's warnings (a note
  outside its mode or its instrument's range, a tie to nothing, a piece without `plays` and
  `rest`, a changing tempo the loop's start does not say). A warning is reported and does
  not stop the build: a piece may want a note outside its mode. An error (a bar of the wrong
  length, a loop outside the piece, a gain that is not a half dB) stops it.
- `check`: what the fast lane runs. Every score builds to the bytes of its committed stream;
  every stream reads back by the game's reader with the score's notes; the test vector is
  the page's 81 bytes; the bank has its pinned size and hash, reads, its tables are
  `bank.toml`'s and its notes' hashes too, and every held note's loop joins without a step
  (the step across the join no larger than the largest inside the loop).
- `render PIECE --out FILE.wav [--passes N] [--with danger|holy] [--rate HZ]`: one sitting
  (a sting once; a round alone on its own clock), by the code of 3 to 6 and a plain sum of
  its voices, 0.25 s of silence before the first tick, as 16-bit or `--float` samples.

### 13.2 In the fast lane

`gm-tools music check` (the `assets` job): a stream edited by hand, a score changed without
its stream, a bank changed without its pin, fail it.

### 13.3 What the renders showed

Measured 2026-12-24 (package M1): every stream of the set rendered by `gm-tools music render`
at 44,100 Hz against the composer's model (`seqmodel.py` on the bank, rendered again without
its reverb, which is not built), sample by sample and voice by voice. The game's voices
played through the model's own voice code give the game's render to -97 dBFS or better in
every case (one step of 16 bits is -90): the voices (interpolation, loops, letting go) are
the model's, and every difference is a number of the schedule. Every voice pairs with the
model's, and the most voices at once are 6.2's numbers in every case.

| Loop (its second pass) | LUFS, game (model; the composer's file, with its reverb) | Peak, dBFS | Largest difference, dBFS (under the peak) | Why |
|---|---|---|---|---|
| valley; with the choir; with the round; with both | -20.84 (-20.84; -20.0); -19.96; -19.78; -19.09 | -7.9; -6.9; -4.6; -4.9 | -58.7 (-50.8); -56.6; -56.9; -55.5 | holds and places only |
| title | -20.73 (-20.74; -20.0) | -4.7 | -25.6 (-20.9); once through -52.2 | the model's loop keeps 6 s of tail (below) |
| City; with the round | -20.60 (-20.60; -20.6 dry); -19.80 | -6.4; -3.3 | -42.6 (-36.1) | 14 harp and lute notes on exact halves |
| dungeon; with the round | -20.73 (-20.76; -20.1); -20.03 | -7.4; -2.3 | -15.2 (-7.7); once through -54.1 | the model's loop keeps 6 s of tail |
| the rounds alone (6, 8) | -26.4, -26.3 | -7.5 | -62.7 | places only |
| the stings `unlock`, `trial`, `death` | -17.8, -18.5, -20.2 | -9.6, -7.4, -9.9 | -59.1, -54.3, -59.3 | holds and places only |

The kinds of difference, and which is right by this page:

- **A start on an exact half** (the City's sixteenths at 44,100 Hz: 14 notes): 3.2 says a half
  goes up; the model rounded seconds with Python's `round`, a half to even, so these notes start
  a sample early there. The game follows 3.2.
- **A pass that begins between two samples** (the title's, after its opening at 132): the
  game's clock runs on through the passes (3.4), so 13 notes of its second pass fall a sample
  from where a loop rendered alone puts them; each is the nearest sample of its time on the
  game's clock.
- **A hold one sample longer** (63 to 127 notes a piece): 5.2 holds a voice to its note's end
  sample; the model cut `(length + lead) x rate` down to a whole sample.
- **A place in 64ths** (2.1): up to 0.084 dB in an ear (a track at 0.40 is 26/64, an angle of
  63.3 degrees for 63.0); the page's estimate was "less than 0.05 dB".
- **The composer's loop files** (`title-*-preview.wav`, `dungeon-*-preview.wav`, ways (b) and
  (c)): the model renders a loop round by adding the first 6 s after its end to its beginning,
  so a held note that starts its lead before the loop's first tick and lasts longer (the title's
  violins and violas at bar 3, 10.9 s; the dungeon's held fifth) stops 6 s into those files.
  The game holds it to its end (3.4). Rendered once through, the two agree to -52 and -54 dBFS.

Dry, the loops measure 0.6 to 0.84 dB under -20 LUFS (the levels were found with the
reverb on): within 14.4's 1 dB. The composer's one dry file, `city-c-preview-dry.wav`, is the
model rendered again here to -87 dBFS, 16 bits' rounding. A loop's seam steps less than the
largest step inside it in every case. Native and wasm32 (under Node 24) render the valley
with its choir and its round, and the title with its changes of tempo, to the same bytes.

### 13.4 The score

The streams' source (the composer's format, SCORE-FORMAT of package C2): one plain text file
a piece, a layer or a sting, in `assets/music/scores/`. `gm-tools music build` is a port of
the composer's `score.py` (parse and stream) and writes the same bytes: all ten of the
first set's streams, the test vector's too, are the composer's files byte for byte
(2026-12-24). A line is a setting, a track, a section's heading or bars of one track; `#`
begins a comment (directly after a note's letter it is a sharp).

- Settings: `piece NAME`, `centre D`, `mode dorian` (ionian, dorian, phrygian, lydian,
  mixolydian, aeolian), `metre 6/8`, `unit 1/8`, `tempo 144` (units a minute), `loop FIRST
  LAST` (bars), `kind piece|layer|sting`, `plays N`, `rest BARS`, `danger D2 A2 C2`,
  `gain DB` (the stream's own, in half decibels), `at BAR[.UNIT] tempo N` (a change of
  tempo; a piece whose tempo changes says it at its loop's first bar too).
- `track NAME INSTRUMENT LAYER [gain DB] [pan -1..1]`; `== SECTION FIRSTBAR` (checked);
  `NAME | bar | bar |`, the bars of a section's tracks equal in number, a track without
  lines resting.
- A note `PITCH[:UNITS][~][.][+|-]`: scientific pitch (`C4` is 60, `F#4`, `Bb3`), a length
  in units that may be a fraction (`:1/2`), `~` tied to the next note of its pitch, `.`
  played for half its length, `+`/`-` a notch (8 of 127) louder or softer. `[D3 A3]:6` a
  chord, `r:3` a rest, `%` the bar before again, `ppp pp p mp mf f ff` (28 to 104) a level
  until the next. Every bar's lengths add up to the bar.
- Python's rounding is kept: a gain in half decibels, a place in 64ths and a tempo are
  rounded a half to even.

### 13.5 The music heard in a run (2026-12-25, package M2)

The real client on stage slot 34 (muted; windowed on the slot's Xvfb, the software GPU), with
`--sound-dump` and `--sound-trace` (`music` lines: each voice, its bank note, ratio, gains and
whose; what began, stopped, came in and went out), by a UI script: the title, the town, a fight
at the training ground and out of it, the dungeon and its gate's fights. The files are the
teams' `audio/M2/run.wav` (287 s at 22,050 Hz) and `run.tsv`. What played, from the trace, and
what this page says should (the seconds are the WAV's):

| s | What played | What the page says |
|---|---|---|
| 0.15 | `title` from its first tick | 11: the front screens' piece; 15.5: 150 ms after the order |
| 10.82 | the welcome: the title fades over a second (7.7, `Sound::quiet`) | 7.7 |
| 10.97 | `valley` from its first tick (the town says it) | 7.1, 11 |
| 13.47 | the yard engaged at the entry: the round in, the piece 3 dB down | 8.2: the first bar line at least 150 ms away: 2.5 s, bar 1 |
| 43.70 | the yard reset: the round out over two bars, 14 more of its notes | 8.2 |
| 59.17 | the dungeon's welcome: the valley fades; `dungeon` from 59.32, two held notes leading in before it | 7.6, 7.7, 5.3 |
| 82.66, 139.32, 192.66, 252.66 | the gate engaged: the round in | 8.2: bars 7, 24, 40 and 58 of 3.333 s from the piece's first tick |
| 112.85, 167.03, 225.72 | the gate cleared: the round out | 8.2 |

781 notes, at most 23 of the music's voices at once, none taken, none dropped. The dump's title
(0.2 to 10 s, before the first click) is `gm-tools music render title --rate 22050` times the
music's gain (0.49), through the soft clip and 16 bits, to one step: the largest difference
-90.3 dBFS, its RMS -143.7, the music's -41.4. **Not heard in a run**: a death (the yard's
sparring masters stop at 9 of 114 health and the dungeon's squad won its gate three times in
three runs), a sting (no stage opened and no trial passed in them), the choir (no map has a
holy place yet): their rules are held by the player's tests (`sound::music::tests`).

## 14. What a gate checks

1. The reader: `test-vector.gms` gives the events of 2.3 and, driven for one sitting, the
   times of 3.7 to the sample (tests).
2. The voices: the same stream on the bank gives the voices of 5.5 (tests).
3. The bank: its pin; every held note's loop joins without a step (`music check`).
4. A piece rendered with the game's sounds off: its loop within 1 dB of -20 LUFS at a
   music gain of 1; nothing over -1 dB true peak (13.3).
5. The round comes in on a bar line and is as loud over the dungeon as over the valley; a
   sting ducks the piece 9 dB and gives it back; a change of place frees the old voices
   within 3 s; with the sound gate's fight running, no effect's voice is ever taken by the
   music (the client's package).
6. The sizes: the streams (9,545 bytes since 2026-12-26, the first nine 6,885), the bank (1,950,828 bytes, `budgets.toml`
   `[sound] max_music_bank_bytes`, 2 MiB: its own line, outside a first session's files).

## 15. The player (decided 2026-12-25, package M2)

What the client's package found open, as built (`gm-client/src/sound/music.rs`):

1. **The rules are one conductor**, run a block of 512 samples at a time on the music's own
   clock: it reads every happening up to the block's end and the reading ahead (3.5), queues
   the voices, and says each bus's gain (a piece's `base`, its `holy`, its round, the sting).
   **Natively it runs in the mixer's callback** (the dump's frame clock without a device), whose
   count of samples is the clock: a frame that stalls moves no note. **In a browser it runs on
   the frame**, 0.1 s ahead of the audio context's clock, and every voice is started by that
   clock at its sample (6.4); 15.6 says what may differ.
2. **The bank natively stays `i16` as read** (1,950,828 bytes; the streams' events, read, twelve bytes
   each: the first nine's 14,280 more, the eleven's 19,848 since 2026-12-26); a browser holds it as its own audio buffers, `f32`, twice it.
3. **The voices read ahead wait in a queue of 64 places** (`gm_model::music::queue`, made
   once): the fullest moment of the set has 13 waiting at once (the valley with its
   choir, the round and a trial's sting, at 44,100 Hz). A voice that finds it full
   is not played, and counted.
4. **The block's cost** (release, 44,100 Hz, the whole valley with its choir and the round and
   a trial's sting, every game voice busy; AMD Ryzen 9 9950X, load 20 to 35): **96 to 105 µs**
   a 512-frame block with 20 or more of the music's voices and the game's 32, of which the
   game's 32 alone are 46 to 54; 121 to 130 in the ten blocks with 29. Under SOUND.md 8's 200,
   by half; the music is about 50 µs of it.
5. **Times.** A piece's first tick is the reading ahead (150 ms) after the order that begins
   it, so that no held voice loses its lead; a sting's too (9: "at once" is 150 ms). An order
   takes hold at the next sample rendered; a gain moves in a straight line between two points
   of a block (its first sample, or the order's, and its end): "ramped inside the block"
   (10.4). The old piece's way out is `cos` of a quarter turn over 3 s (7.6); every other fade
   and duck is a straight line in amplitude (a duck from 1 to 0.708 or to 0.355), to nothing
   or back; the ducks of 10.4 multiply, which is to add their decibels.
6. **In a browser** (`music_web.rs`): the conductor runs on the frame, at the audio context's
   rate, up to 0.1 s ahead of its clock, its samples the context's time; each voice its
   `AudioBufferSourceNode` (a buffer a bank note at the note's rate, `playbackRate` the ratio,
   a held note's loop as `loopStart` and `loopEnd`), started at its sample by the context's
   clock, into a gain (its gain in both ears as one, and its letting go a `setTargetAtTime`
   with the release's time constant, `n / 6.9078` samples: the same curve) and a
   `StereoPannerNode` at its track's place (the panner's law is 5.4's), into its bus's gain,
   whose points are the native player's at every block's ends. A ledger of 32 stands for the
   pool: the same rule gives out the same voices (a taken voice dies in half a millisecond
   there too). **A stretch without frames** (a hidden tab, a frame over 0.1 s, a join of a
   zone; since 2026-12-25, review RA4's M1): what should have begun before the audio clock's
   present is not started late and together; a note that is over is counted
   (`music_late=` in the report) and dropped, a held one whose end is to come starts at the
   present and is held to its end, as the holy layer's catch-up does (8.1). The frames of a
   join drive the sound as the front screens' do, so the welcome's piece begins at its first
   tick in both builds. **A zone left** is told to the conductor by the frame's side itself
   (`Music::quiet` sends `Order::Quiet` in both builds; until review RA4's M2 a browser was
   never told). **The bank and the streams** are fetched under the build's stamp (WEB.md 5);
   on the front screens a browser asks only its own cache for them (a request that never
   goes to the network: if they are there the title's piece plays, as on every visit after
   the first), and the site from the first frame in a zone, behind the session's files
   (WEB.md 4.2): a first visit's front screens are silent. A fetch that fails is asked
   again after 2, 4, 8, 16 and 32 s, and given up after six. What may differ from the native
   player, and has **not been measured** (no gate captures a browser's audio): the browser's
   own resampling (not linear) and its ramps between the same points; an order is 0.1 s
   later in a browser. A run of the sound's gate with a piece playing in each browser build
   is owed (review RA4's S3).
7. **Pieces at once**: the place's and two on their way out; a fourth frees the one whose
   fade ends first. The holy layer's catch-up (8.1) keeps the last 16 held notes it read
   while out; coming in, those whose end is to come start: at their time if it is to come,
   at once from their first sample if it has passed.

## 16. Review log

### 16.1 Package M1 (2026-12-24): the player without its mixer

Built from the composer's page; where the page, its model and the code disagreed, 13.3 says
which is right by the page. Found by building it: a round read by itself started no note (its
tracks are on the danger layer, out until engaged): a layer read alone is in at once (11).

## 17. The two lands between the valley and the City (2026-12-26, package MU3)

Every way from the valley to the City leads through Quarry Hills or through Lake Country,
and both had the air alone (11: "a place without music of its own does not borrow
another's"). Each has a piece of its own now, composed from nothing as the first set was:
`assets/music/scores/quarry.score` and `lake.score`, the tenth and eleventh streams of the
client's set (`sound::music::STREAMS`: after the first nine, so that no number of those
moves), each named by its zone (11). How each theme was built bar by bar,
and what the checks by counting said and changed, is the composer's page of this package,
kept outside the repository ("The two lands between the valley and the City: how each piece
was built").

### 17.1 What each is

| | Quarry Hills (`quarry`) | Lake Country (`lake`) |
|---|---|---|
| Mode, metre | A aeolian, four-four | F lydian, six-eight |
| Loop | 28 bars, 93.3 s, and a bar's close | 32 bars, 80 s, and a bar's close |
| The tune | a flute, A4 to F5: each bar a third up and a step up, long, short, long, the next a step higher; the third reaches F, the fourth gives it back | a reed, F4 to F5: a third down and a step down, a note a beat and then a bar's length, the next a step lower; the question stops on B, the answer lets it fall to F |
| Under it | the lute: a bare fifth, a quarter at a time; a hand drum's two taps; violas on A, violins on E | the harp: three plucks a bar; the basses hold F under every bar; celli and violas sway with the chords (F, G, D minor, two bars each) |
| The ground | A, G, D, then E the first time and A the second: it moves by leap | F throughout: it does not move |
| Its middle | the strings hold C, then G; the City's bell, its G, twice, very soft; the flute says its last fall slowly | the harp runs in sixteenths on D minor and on G; a high D |
| Notes, bytes | 246; 1,381 | 218; 1,279 |

Both are written on the first bank's notes: the bank is as it was.

### 17.2 Why a walker does not take one for another

The border's rule (7.6) puts five seconds between two pieces. Each land between has its
walk from one neighbour, its voice from the other, and its mode from neither, so at every
border the mode changes and at least one other thing with it:

| Border | Mode | Metre | The tune's voice | What moves under it |
|---|---|---|---|---|
| valley to Quarry Hills | D dorian to A aeolian | six to four | flute to flute, lower | the harp's wheel to the lute's bare fifths and the taps |
| Quarry Hills to the City | A aeolian to G mixolydian | four, kept | flute to reed | bare fifths in quarters to whole chords in eighths, and the bell near |
| valley to Lake Country | D dorian to F lydian | six, kept | flute to reed | six even eighths a bar to three plucks over a bass that never moves |
| Lake Country to the City | F lydian to G mixolydian | six to four | reed to reed: from a note a beat to a tune in eighths | the rocking harp to the plucked ground and the bell |

A piece's first sound is its own too (7.1: every piece is written to begin): the valley's
harp alone; the City's bell; Quarry Hills' lute and two taps; Lake Country's held strings
under its harp. The four share what the set shares: the seven natural notes, 144 eighths a
minute, and one figure of three notes, which the valley says as it is, the City upside
down, Quarry Hills backwards and Lake Country backwards and upside down.

### 17.3 The round over each

`quarry` names A2, E2, G2 (the dungeon's three) for `danger-8`. `lake` names F2, C2, D2
for `danger-6`: the fifth under the centre, and D for the note under the centre, which is E
and a semitone from the piece's own held F. The round's fifth sounds in its third and
fourth bars, and it is a semitone from each piece's dark note (E from the quarry's F, C
from the lake's B): the quarry has its F only in bars 5 and 13, the lake its B only in bars
that are a round's first or second. That is why both begin with two bars and not four.

### 17.4 Measured (2026-12-26)

The loop's second pass of `gm-tools music render --passes 2` at 44,100 Hz, as 13.3 (the same
measure gives the valley -20.84 LUFS and the City -20.60). Each piece's own gain is the half
decibel that puts its loop nearest its two neighbours' (their mean -20.72), inside 14.4's
1 dB of -20:

| Loop | Its gain | LUFS | Peak, dBFS | With the round: LUFS; peak | Voices at once (with the round) |
|---|---|---|---|---|---|
| `quarry` | +2 dB | -20.91 | -8.2 | -20.21; -3.5 | 12 (16) |
| `lake` | +3 dB | -20.53 | -9.5 | -19.59; -4.0 | 20 (25) |

Not compared with a model: none was run for these two (13.3's was the first set's).
Nobody has heard them: the renders for the director's ear are the package's.

### 17.5 Rejected

- **Quarry Hills in G mixolydian in four with the lute and the reed** (the composer's own
  plan of 2026-12-24): the City's mode, metre, ground and voice five seconds before the
  City's piece. E phrygian (both of the scale's semitones on its own drone: the harshest
  piece of the set at a newcomer's first step out of the valley). D dorian in four (no
  change of colour at the valley's border).
- **Lake Country's tune in the flute** (the same plan): with the valley's voice, metre and
  harp it is the valley's piece in another key.
- **An E in Lake Country, and a B over its held C**: the mode's two semitones both touch
  its drone, so the piece has no E and its fifth moves to D under every B. The B over the
  held F, a tritone, is the mode's own sound and stays.
- **The quarry's tune in two quarters and a half note**: its first three notes so are a
  rock riff's. **The lake's answer down the five-note scale from D**: six notes of a
  pastoral tune for a flute and a reed in six-eight that everybody knows. Both composed
  out; the longest run either piece now shares with a tune of the screen's list is five
  notes (the mark is seven).
