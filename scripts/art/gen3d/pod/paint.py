#!/usr/bin/env python3
"""Pictures on a rented card: FLUX.2 [klein] 4B through diffusers, four steps, whole precision.

    paint.py JOBS.json        a list of {"prompt", "seed", "width", "height", "out", "refs": [..]}

The jobs are pc/paint.py's: what runs on the owner's card in 75 s a picture runs here in two.
"""
import json
import sys
import time
from pathlib import Path

import torch
from diffusers import Flux2KleinPipeline
from PIL import Image

jobs = [j for j in json.loads(Path(sys.argv[1]).read_text()) if not Path(j["out"]).exists()]
t0 = time.time()
pipe = Flux2KleinPipeline.from_pretrained("models/klein", torch_dtype=torch.bfloat16).to("cuda")
print(f"paint: loaded in {time.time() - t0:.1f} s", flush=True)
for job in jobs:
    t0 = time.time()
    refs = [Image.open(r).convert("RGB") for r in job.get("refs", [])]
    image = pipe(prompt=job["prompt"], **({"image": refs} if refs else {}), width=job["width"], height=job["height"],
                 num_inference_steps=job.get("steps", 4), guidance_scale=1.0,
                 generator=torch.Generator("cpu").manual_seed(job["seed"])).images[0]
    Path(job["out"]).parent.mkdir(parents=True, exist_ok=True)
    image.save(job["out"])
    print(f"paint: {job['out']} {time.time() - t0:.1f} s, peak {torch.cuda.max_memory_allocated() / 2**30:.1f} GB", flush=True)
