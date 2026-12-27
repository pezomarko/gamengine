"""A8 (2026-12-25): do the Elder's fields read for as long as they last, from inside and from outside, by
friend and by foe? The rims as ELDER-KIT.md 2.3 draws them (a band 8 u tall on the true radius: Briar Patch
r 140, Healing Spring and Purify r 160; the side's pattern on it) projected through each style's camera onto
a 1920x1080 frame, with the Sorceress's camera model (../sorceress/telegraph_check2.py: Action 110 back, 24
right, 12 up from the eye; Classic 240 along the pitch and 90 up; First Person at the eye). A pattern reads
at 4 px, a band at 3 px (her rule). Also: how much of a body standing just behind the rim the band covers,
and how far the end's warning (the band sinking 8 -> 3 u) reads.

    python3 -I field_check.py > field_check.txt
"""
import math
import os
import sys
sys.dont_write_bytecode = True   # leave no cache in the other seats' folders

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sorceress'))
import telegraph_check2 as T  # noqa: E402


def ring_report(cam, label, centre, radius, band=8.0):
    T.BAND = band
    T.circle(cam, label, centre, radius)


def inside(radius, at_r, look_out):
    """A body standing at_r from the centre, its Action camera looking out along the radius (or in)."""
    feet = (at_r, 0.0, 0.0)
    yaw = 0.0 if look_out else 180.0
    cam = T.action_cam(feet, yaw, 8.0)
    # the rim straight ahead of its look, and the rim at 60 deg to the side
    out = []
    for off in (0, 60):
        a = math.radians(off if look_out else 180 + off)
        p = (radius * math.cos(a), radius * math.sin(a), 0.0)
        along = (-math.sin(a), math.cos(a), 0.0)
        r = T.at_edge(cam, p, along)
        if r is None:
            out.append(f'{off:2d} deg: off the frame')
            continue
        band, tw, th, dash, gap, d = r
        out.append(f'{off:2d} deg ({d:4.0f} u): band {band:5.1f} px, teeth {tw:4.1f} x {th:4.1f}, dash {dash:5.1f} '
                   f'-> {T.verdict(band, tw, th, dash, gap)}')
    return out


def main():
    print('# The fields\' rims (8 u band) through the cameras; "near/side/far" are the rim points nearest the camera,')
    print('# at 90 deg, and furthest. Pixel sizes at 1920x1080, 75 deg vertical field.')
    for name, r in (('Briar Patch', 140), ('Healing Spring', 160)):
        print(f'\n== {name}, r {r}')
        for dist in (200, 300, 500):
            ring_report(T.action_cam((0, 0, 0), 0, 6), f'her own Action camera, the field {dist} u ahead (pitch 6 down)', (dist, 0, 0), r)
        for dist in (200, 400):
            ring_report(T.classic_cam((0, 0, 0), 0), f'her own Classic camera (pitch 20), the field {dist} u ahead', (dist, 0, 0), r)
        ring_report(T.fp_cam((0, 0, 0), 0, 10), 'her First Person view, the field 300 u ahead (pitch 10 down)', (300, 0, 0), r)
        for m in (10, 30, 60):
            d = m * 32
            ring_report(T.action_cam((-d - r, 0, 0), 0, 3), f'an onlooker (Action), its eye {m} m from the near rim', (0, 0, 0), r)
        for at_r, look in ((0, True), (r - 30, True), (r - 30, False)):
            print(f'  a body standing in it {at_r} u from the centre, looking {"out" if look else "in"} (its Action camera):')
            for line in inside(r, at_r, look):
                print('    ' + line)
    print('\n== Purify, r 160 at her feet: her own Action camera (she stands at the centre)')
    for off in (0, 60):
        cam = T.action_cam((0, 0, 0), 0, 8)
        a = math.radians(off)
        p = (160 * math.cos(a), 160 * math.sin(a), 0)
        rr = T.at_edge(cam, p, (-math.sin(a), math.cos(a), 0))
        print(f'  {off} deg ahead: ' + ('off the frame' if rr is None else f'band {rr[0]:.1f} px, teeth {rr[1]:.1f} x {rr[2]:.1f} -> {T.verdict(*rr[:5])}'))
    print('\n== The end coming: the band sinking from 8 to 3 u (the last 2 s): its height in px, onlooker at 10/30/60 m')
    for m in (10, 30, 60):
        d = m * 32
        cam = T.action_cam((-d - 140, 0, 0), 0, 3)
        p = (-140, 0, 0)
        h8 = cam.seg(p, (p[0], p[1], 8))
        h3 = cam.seg(p, (p[0], p[1], 3))
        print(f'  {m} m: 8 u = {h8:.1f} px, 3 u = {h3:.1f} px (a change of {h8 - h3:.1f} px)')
    print('\n== What the band hides of a body standing just behind it (seen level, any distance): 8 u of a 56 u body')
    print(f'  {8 / 56:.0%} of its height, its feet and ankles, at alpha 0.80 (the band is coverage: 0.8 of the body\'s colour')
    print('  replaced there); the thorns 6 to 10 u, the motes r 1.6: nothing over the knee. The fill lies on the floor: it')
    print('  covers no body. The walls (96 u) stand once, for 0.25 to 0.30 s, at alpha 0.45 at their foot and 0 at their top.')


main()
