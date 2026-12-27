"""Where each beat of the Soldier's reel falls in its burst (A6, 2026-12-24): the reel tool's burst
keeps consecutive frames, 10.6 ms apart on the stage's software GPU (AP1's proof, 94 a second at
load 2); the town runs at 20 Hz. A burst's frame 1 is the frame its press (or its wait) took effect
in; the press is read by the prediction's next tick, 0 to 50 ms later (AP1: 40.9 ms); the own body's
beats are drawn on its predicted ticks; another body's (the dummy's word, the Master's fall) a
render delay later, 90 to 133 ms at 20 Hz (FEEL.md 3.5: the own hand's word after its drawn strike).
Every range is [the press read at once, read 50 ms late], plus the render delay where it applies.

    python3 -I shotlist.py > shotlist.txt
"""
import math

DT = 10.6
LAG = (0.0, 50.0)
RD = (90.0, 133.0)


def f(t0, t1):
    a, b = 1 + int(math.floor(t0 / DT)), 1 + int(math.ceil(t1 / DT))
    return f'{a}-{b}' if a != b else f'{a}'


def own(ms):
    return f(LAG[0] + ms, LAG[1] + ms)


def other(ms):
    return f(LAG[0] + ms + RD[0], LAG[1] + ms + RD[1])


def from_wait(ms, rd=False):
    return f(ms + (RD[0] if rd else 0), ms + (RD[1] if rd else 0) + DT)


def T(ticks):
    return 50.0 * ticks


ROWS = [
    ('11', 'Sword', 64, [('the coil', own(0) + ' to ' + own(T(3) - 50)), ('the strike', own(T(3))), ('the crescent swept', own(T(3)) + ' to ' + own(T(3) + 100)),
                         ('the dummy\'s word: lit, the number, the cut line', other(T(3))), ('the recovery ends', own(T(3 + 2 + 6)))]),
    ('13', 'Backcut', 60, [('the strike (right to left becomes left to right)', own(T(3))), ('the word', other(T(3))), ('the recovery ends', own(T(3 + 2 + 6)))]),
    ('14', 'Downcut', 100, [('the heavy wedge filling, the heave', own(0) + ' to ' + own(T(6) - 50)), ('the strike', own(T(6))), ('the word, the heavy hit, the dust', other(T(6))),
                            ('the recovery ends', own(T(6 + 2 + 9)))]),
    ('16', 'Shield Bash', 64, [('the standing front running out', own(0) + ' to ' + own(T(3))), ('the strike, the wave', own(T(3))), ('the word', other(T(3))), ('the recovery ends', own(T(3 + 1 + 6)))]),
    ('17', 'Mighty Strike', 110, [('the falling front, the blade up', own(0) + ' to ' + own(T(7) - 50)), ('the strike, the dust along the far edge, the impulse', own(T(7))),
                                  ('the word', other(T(7))), ('the recovery ends', own(T(7 + 2 + 10)))]),
    ('18', 'Illusion Slash', 64, [('the lane, the glow', own(0) + ' to ' + own(T(3))), ('the release', own(T(3))), ('the wave through the dummy (208 u, 173 ms)', own(T(3) + 173)), ('the dummy\'s word', other(T(3) + 173)),
                                   ('the wave\'s end (450 u, 375 ms)', own(T(3) + 375))]),
    ('19', 'Break Armor', 72, [('the strike, the cracked crescent', own(T(4))), ('Exposed and Weakened landing with the word', other(T(4))), ('the recovery ends', own(T(4 + 2 + 8)))]),
    ('21', 'Fists', 40, [('the strike', own(T(2))), ('the word', other(T(2))), ('the recovery ends', own(T(2 + 1 + 5)))]),
    ('21', 'Hook', 40, [('the strike', own(T(2))), ('the word', other(T(2))), ('the recovery ends', own(T(2 + 1 + 6)))]),
    ('22', 'a Drill blocked (from his SWING drawn: the frame of his blow\'s word)', 40, [('his strike and the block: flash, sparks, the jolt begins', from_wait(0)), ('the jolt ends', from_wait(250))]),
    ('23', 'the fall (from his DOWN drawn)', 34, [('thrown back, a foot off the floor', from_wait(0) + ' to ' + from_wait(130)), ('down on his back, the dust, the thud', from_wait(260)), ('the bounce', from_wait(260) + ' to ' + from_wait(310))]),
    ('24', 'the bash staggers him', 70, [('the own strike', own(T(3))), ('his reel begins, the sparks', other(T(3))), ('his reel ends (400 ms)', other(T(3) + 400))]),
    ('25', 'the Sword beats him', 90, [('the own strike', own(T(3))), ('his death drawn', other(T(3)))]),
    ('26', 'Mighty Strike on him whole', 110, [('the own strike', own(T(7))), ('his reel and the heavy flinch begin', other(T(7))), ('his reel ends', other(T(7) + 400)),
                                               ('the hold (2 ticks proposed, the whole active window)', own(T(7)) + ' to ' + own(T(9))), ('the recovery ends (a hold never delays it: 2.3)', own(T(7 + 2 + 10)))]),
    ('31', 'Classic: the Sword (from the wind-up drawn)', 48, [('the strike', from_wait(T(3))), ('the word', from_wait(T(3), rd=True))]),
    ('41', 'First Person: the musket', 48, [('the shot: the flash at the drawn muzzle, the kick, the tracer', own(0)), ('the word on the dummy', other(0)), ('the kick has decayed (0.06 s)', own(60))]),
    ('42', 'First Person: the Kick', 48, [('the dip', own(0) + ' to ' + own(T(3) - 50)), ('the strike, the nod', own(T(3))), ('the word', other(T(3)))]),
    ('43', 'First Person: Mighty Strike', 110, [('the musket raised, the falling front across the view', own(0) + ' to ' + own(T(7) - 50)), ('the strike', own(T(7))), ('the word', other(T(7)))]),
    ('44', 'First Person: the knife', 40, [('the strike', own(T(2))), ('the word', other(T(2))), ('the recovery ends', own(T(2 + 1 + 4)))]),
]


def main():
    print('Frames of each burst (frame 1: the press, or the wait, took effect), 10.6 ms apart, the town at 20 Hz:\n')
    print('(A burst\'s files take about 0.27 s and 0.024 s a frame to write before the next line runs; a still about 0.05 s:')
    print(' measured on the tester\'s soldier-before run, captures/soldier-before/action/a-seq.stamped.log against its frames.tsv.)\n')
    for sheet, what, n, beats in ROWS:
        print(f'{sheet} {what} ({n} frames, {n * DT / 1000:.2f} s)')
        for b, fr in beats:
            print(f'    {b:62s} frames {fr}')


if __name__ == '__main__':
    main()
