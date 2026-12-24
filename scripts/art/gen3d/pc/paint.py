#!/usr/bin/env python3
"""Pictures on the GPU machine: FLUX.2 [klein] 4B (Black Forest Labs, Apache-2.0, weights and
code) with its Qwen3-4B text encoder (Apache-2.0), run by stable-diffusion.cpp (MIT).

    paint.py JOBS.json [--steps 4]

JOBS.json is a list of {"prompt", "seed", "width", "height", "out", "refs": [picture, ...]}. A
job without `refs` paints from its words; one with them edits (the first is "image 1"). A job
whose `out` exists is skipped, so a batch that was stopped goes on where it was. Jobs of one
size and one number of references run in one process: every prompt is encoded first, then the
pictures are painted four at a time, each four written as they are done.
"""
import argparse
import ctypes
import json
import os
import subprocess
import sys
import threading
import time
from itertools import groupby
from pathlib import Path

ROOT = Path(os.environ.get("GM_AI", Path.home() / "gm-ai"))
CLI = ROOT / "sdcpp" / "sd-cli"
DIT = ROOT / "models/flux2/klein-4b-Q6_K.gguf"
TEXT = ROOT / "models/qwen3/qwen3-4b-Q6_K.gguf"
VAE = ROOT / "models/flux2/vae.safetensors"

PROGRAM = """# version: 0.0.0
var {
    jobs = %(jobs)s
}

fn encode(job, text) {
    return encode_prompt(text, job.prompt, width = %(w)d, height = %(h)d)
}

fn reference(path, vae, rng) {
    pixels = image::to_f32(image::load(path), channels = 3)
    return vae_to_dit_latents(vae, vae_encode(vae, pixels, rng = rng))
}

fn references(job, vae) {
    return {seen = map(job.refs, process = reference, vae = vae, rng = make_rng("cuda", seed = job.seed))}
}

fn paint(job, model, conditions, refs, base) {
%(mine)s    predict = %(predict)s
    sigmas = make_sigmas(predict, latent = base, steps = %(steps)d, scheduler = "flux2")
    rng = make_rng("cuda", seed = job.seed)
    start = add_noise(predict, base, tensor::randn_like(base, rng = rng), sigma = sigmas[0])
    return sample(start, sigmas, predict = predict, method = "euler", rng = rng)
}

fn decode(job, latents, first, vae) {
    return image::save(job.out, vae_decode(vae, dit_to_vae_latents(vae, latents[job.i - first])))
}

fn main() {
    model = load_dit(%(dit)s, family = "flux2_klein", params_backend = "cpu")
    text = load_text_encoder(%(text)s, family = "flux2_klein", params_backend = "cpu")
    vae = load_vae(%(vae)s, family = "flux2_klein", params_backend = "cpu")
    base = tensor::zeros(latent_shape(vae, width = %(w)d, height = %(h)d))
    conditions = map(jobs, process = encode, text = text)
    refs = %(refs)s
%(rounds)s    return {done = saved0[0]}
}
"""


def awake():
    """Keeps the card's clocks up while the painter works. It runs on Vulkan, and an NVIDIA
    card that is asked for nothing by CUDA sinks into its idle clocks under it (measured on the
    GTX 1060: 721 MHz and 15 s a step against 1,594 MHz and 6): two hundred kilobytes set
    twice a second hold it at its compute clocks. Without CUDA it does nothing."""
    try:
        cuda = ctypes.CDLL("libcuda.so.1")
        device, context, memory = ctypes.c_int(), ctypes.c_void_p(), ctypes.c_uint64()
        if cuda.cuInit(0) or cuda.cuDeviceGet(ctypes.byref(device), 0) or cuda.cuCtxCreate_v2(ctypes.byref(context), 0, device):
            return
        cuda.cuMemAlloc_v2(ctypes.byref(memory), ctypes.c_size_t(1 << 20))
    except (OSError, AttributeError):
        return
    while True:
        cuda.cuMemsetD32_v2(memory, 0, ctypes.c_size_t(1 << 18))
        cuda.cuCtxSynchronize()
        time.sleep(0.5)


def text(value):
    return json.dumps(value, ensure_ascii=False)


def run(jobs, steps):
    w, h = jobs[0]["width"], jobs[0]["height"]
    edits = bool(jobs[0].get("refs"))
    rows = []
    for i, job in enumerate(jobs):
        Path(job["out"]).parent.mkdir(parents=True, exist_ok=True)
        refs = f", refs = [{', '.join(text(str(r)) for r in job['refs'])}]" if edits else ""
        rows.append(f"{{i = {i}, prompt = {text(job['prompt'])}, seed = {int(job['seed'])}, out = {text(job['out'])}{refs}}}")
    # Four sampled, then the four decoded: the two models change places on the card that often.
    rounds = "".join(
        f"    latents{a} = map(jobs[{a}:{a + 4}], process = paint, model = model, conditions = conditions, refs = refs, base = base)\n"
        f"    saved{a} = map(jobs[{a}:{a + 4}], process = decode, latents = latents{a}, first = {a}, vae = vae)\n" for a in range(0, len(jobs), 4))
    program = PROGRAM % {
        "rounds": rounds,
        "jobs": "[\n        " + ",\n        ".join(rows) + "\n    ]",
        "w": w, "h": h, "steps": steps, "dit": text(str(DIT)), "text": text(str(TEXT)), "vae": text(str(VAE)),
        "predict": ('predictor(model, conditions[job.i], ref_latents = mine.seen, ref_index_mode = "increase")'
                    if edits else "predictor(model, conditions[job.i])"),
        "mine": "    mine = refs[job.i]\n" if edits else "",
        "refs": "map(jobs, process = references, vae = vae)" if edits else "[0]",
    }
    if not edits:
        # The reference functions are not called: leave them out, a program is checked whole.
        a, b = program.index("fn reference("), program.index("fn paint(")
        program = program[:a] + program[b:]
    script = ROOT / "work" / f"paint-{os.getpid()}.dgl"
    script.parent.mkdir(parents=True, exist_ok=True)
    script.write_text(program)
    env = dict(os.environ, LD_LIBRARY_PATH=str(CLI.parent))
    started = time.time()
    code = subprocess.run([str(CLI), "-M", "dgl", "--script", str(script)], env=env, cwd=ROOT).returncode
    done = sum(Path(j["out"]).exists() for j in jobs)
    print(f"paint: {done} of {len(jobs)} pictures of {w}x{h} in {time.time() - started:.1f} s", flush=True)
    script.unlink()
    return code


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("jobs", type=Path)
    ap.add_argument("--steps", type=int, default=4)
    ap.add_argument("--batch", type=int, default=12, help="pictures a process: what a stop loses at most")
    args = ap.parse_args()
    jobs = [j for j in json.loads(args.jobs.read_text()) if not Path(j["out"]).exists()]

    if jobs:
        threading.Thread(target=awake, daemon=True).start()

    def kind(j):
        return (j["width"], j["height"], len(j.get("refs") or []))
    code = 0
    for _, group in groupby(sorted(jobs, key=kind), key=kind):
        group = list(group)
        for at in range(0, len(group), args.batch):
            code = run(group[at:at + args.batch], args.steps) or code
    sys.exit(1 if code else 0)


if __name__ == "__main__":
    main()
