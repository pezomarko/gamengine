"""A drawn man with a drawn pipe, whose every number is known: no footage of anybody."""
import cv2
import numpy as np

FPS = 120
WIDE, TALL = 540, 960
PIPE = 130.0  # pixels, butt to tip
GRIP = 0.2  # of it lies behind the fist
STOOD = 0.35  # seconds of stillness before
RISE, CUT, BACK = 0.6, 0.35, 0.6
TIMES = (STOOD, STOOD + RISE, STOOD + RISE + CUT, STOOD + RISE + CUT + BACK)


def _ease(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def path(t):
    """An overhead cut in his own frame: the fist from the shoulders' middle (forward, up, in
    pixels), the haft's angle (degrees, 0 forward, 90 up)."""
    a, b, c, d = TIMES
    up, down, home = _ease((t - a) / (b - a)), _ease((t - b) / (c - b)), _ease((t - c) / (d - c))
    angle = 35 + 215 * up - 270 * down + 55 * home
    x = 60 - 110 * up + 150 * down - 40 * home
    y = -120 + 200 * up - 230 * down + 30 * home
    return np.array([x, y]), angle


def man(fist, middle):
    """The body's 33 points for a fist (pixels): shoulders, hips, arms, feet; faces +x."""
    m = np.zeros((33, 6))
    m[:, 2] = 0.99
    m[:, :2] = middle
    put = lambda k, dx, dy: m.__setitem__((k, slice(0, 2)), (middle[0] + dx, middle[1] + dy))
    for k, side in ((11, 1), (12, -1)):
        put(k, 12 * side, 0)
        m[k, 3:] = (0.03 * side, -0.4, 0.17 * side)
        put(k + 12, 8 * side, 150)
        put(k + 16, 10 * side, 390)
        put(k + 18, 10 * side - 15, 400)
        put(k + 20, 10 * side + 30, 402)
        shoulder = m[k, :2].copy()
        d = fist - shoulder
        far = max(1.0, np.hypot(*d))
        bend = np.sqrt(max(0.0, 110.0**2 - (far / 2) ** 2))
        m[k + 2, :2] = shoulder + d / 2 + bend * np.array([d[1], -d[0]]) / far
        for w in (k + 4, k + 6, k + 8):
            m[w, :2] = fist
    return m


def room():
    rng = np.random.default_rng(7)
    r = np.full((TALL, WIDE, 3), (188, 200, 206), np.uint8)
    r[780:] = (70, 95, 120)  # a floor of wood
    cv2.rectangle(r, (400, 700), (520, 790), (30, 28, 28), -1)
    cv2.ellipse(r, (430, 800), (60, 22), 0, 0, 360, (140, 105, 80), -1)  # a blue cloth on it
    return np.clip(r + rng.normal(0, 2, r.shape), 0, 255).astype(np.uint8)


def draw(bare, who, fist, way, long, shade=1.0, hide=False, blue_butt=False):
    """The man and the pipe on the room; `way`: the haft's direction in the picture (x right,
    y down); `shade`: the light on the tip; `hide`: the tip is behind something."""
    img = bare.copy()
    at = lambda p: (int(round(p[0])), int(round(p[1])))
    s, h = who[[11, 12], :2].mean(0), who[[23, 24], :2].mean(0)
    cv2.line(img, at(s), at(h), (22, 20, 20), 60)
    cv2.line(img, at(h), at(who[[27, 28], :2].mean(0)), (22, 20, 20), 44)
    cv2.circle(img, at(s - (0, 45)), 26, (90, 120, 170), -1)
    cv2.line(img, at(who[13, :2]), at(fist), (95, 125, 175), 18)
    way = np.asarray(way, float) / max(1e-6, np.hypot(*way))
    butt, tip = fist - way * GRIP * long, fist + way * (1 - GRIP) * long
    span = lambda a, b: (at(butt + (tip - butt) * a), at(butt + (tip - butt) * b))
    cv2.line(img, *span(0, 1), (120, 116, 112), 8)
    cv2.line(img, *span(0, 0.11), (130, 60, 30) if blue_butt else (120, 215, 225), 10)
    if not hide:
        cv2.line(img, *span(0.78, 0.86), (225, 230, 230), 8)
        cv2.line(img, *span(0.87, 1), tuple(int(c * shade) for c in (130, 60, 30)), 9)
    cv2.circle(img, at(fist), 12, (95, 125, 175), -1)
    return img


def movement(view="side", right=1, yaw=0.0, secs=TIMES[3] + 0.25):
    """(bodies, the haft's ways, its lengths in the picture) of every frame. `yaw`: degrees the
    swing is off the wall."""
    middle = np.array([270.0, 330.0])
    men, ways, longs = [], [], []
    for i in range(round(secs * FPS)):
        fist, angle = path(i / FPS)
        a = np.radians(angle)
        across = right if view == "side" else -1
        flat = np.cos(np.radians(yaw))
        way = np.array([np.cos(a) * flat * across, -np.sin(a)])
        p = middle + (fist[0] * across * flat, -fist[1])
        m = man(p, middle)
        if view == "side" and right < 0:
            for heel, toe in ((29, 31), (30, 32)):
                m[[heel, toe], 0] = m[[toe, heel], 0]
        men.append(m)
        ways.append(way)
        longs.append(PIPE * np.hypot(*way))
    return np.array(men), np.array(ways), np.array(longs)
