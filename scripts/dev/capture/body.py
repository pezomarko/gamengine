"""The body finder: MediaPipe's pose model over a list of pictures, in several processes.

A picture's answer is an array (33, 6): x and y in its pixels, how sure (0 to 1), and the same
point in metres about the hips (x to the picture's right, y down, z away from the camera). A
picture with nobody in it is all NaN.
"""
import os
from concurrent.futures import ProcessPoolExecutor
from multiprocessing import get_context

import cv2
import numpy as np

MODEL = os.environ.get("GM_BODY_MODEL", "/model/pose_landmarker_heavy.task")
NOSE, EARS, SHOULDERS, ELBOWS = 0, (7, 8), (11, 12), (13, 14)
WRISTS, HIPS, ANKLES, HEELS, TOES = (15, 16), (23, 24), (27, 28), (29, 30), (31, 32)
WARM = 8  # frames a process reads before its own, so that its follower is on him already


def _some(job):
    """The pictures `first` to `last` of `files`; `fps` 0: each on its own, no following."""
    files, first, last, fps, side = job
    import mediapipe as mp
    from mediapipe.tasks import python as tasks
    from mediapipe.tasks.python import vision

    mode = vision.RunningMode.VIDEO if fps else vision.RunningMode.IMAGE
    finder = vision.PoseLandmarker.create_from_options(
        vision.PoseLandmarkerOptions(
            base_options=tasks.BaseOptions(model_asset_path=MODEL), running_mode=mode, num_poses=1
        )
    )
    out = np.full((last - first, 33, 6), np.nan)
    begin = max(0, first - WARM) if fps else first
    for i in range(begin, last):
        img = cv2.imread(files[i])
        h, w = img.shape[:2]
        small = cv2.resize(img, (side * w // h, side), interpolation=cv2.INTER_AREA)
        rgb = cv2.cvtColor(small, cv2.COLOR_BGR2RGB)
        pic = mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb)
        got = finder.detect_for_video(pic, int((i - begin) * 1000 / fps)) if fps else finder.detect(pic)
        if i < first or not got.pose_landmarks:
            continue
        for k, (p, q) in enumerate(zip(got.pose_landmarks[0], got.pose_world_landmarks[0])):
            out[i - first, k] = (p.x * w, p.y * h, p.visibility, q.x, q.y, q.z)
    return out


def find(files, fps=0, side=960, workers=0):
    """(len(files), 33, 6). `fps`: the pictures follow each other at that pace."""
    n = len(files)
    workers = workers or min(6, max(1, (os.cpu_count() or 2) // 3), max(1, n // 6))
    edges = [n * k // workers for k in range(workers + 1)]
    jobs = [(files, a, b, fps, side) for a, b in zip(edges, edges[1:]) if b > a]
    if len(jobs) == 1:
        return _some(jobs[0])
    with ProcessPoolExecutor(len(jobs), get_context("spawn")) as pool:
        return np.concatenate(list(pool.map(_some, jobs)))
