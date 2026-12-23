#!/usr/bin/env python3
"""Pack the textures of a .glb into one base-colour atlas (MODELS.md 3: one texture) and
remap every primitive's UVs into its material's region of it:

    scripts/art/gltf-atlas.py IN.glb OUT.glb --size 1024 \
        --region MATERIAL=IMAGE.png:x,y,w,h [--region ...] [--tint MATERIAL=r,g,b]
        [--crop MATERIAL ...] [--grey MATERIAL=amount ...]

A region is in atlas pixels, (0, 0) the top left (glTF's UV origin). A material is matched
by its name without Blender's `.001` suffix; a material not named is an error; a tint
multiplies a region (the pack's hair is a grey mask for a shader to colour); `--grey`
takes its colour down towards its own grey (0 as painted, 1 grey: an old skin); the image
is scaled into its region. With `--crop` only the part of the image the material's faces
use (the box of their UVs and two texels round it) is stretched over the region, so a
face that was a sixth of a skin's texture can have a quarter of the atlas; a cropped
region no face uses is left grey. A region no face uses is painted all the same. Every other material, image, texture and
sampler goes; COLOR_* and TEXCOORD_1.. attributes go (the ingest reads neither). The output
has one material, one texture, the atlas as a PNG. Needs numpy and Pillow.
"""
import argparse, io, json, re, struct, sys
import numpy as np
from PIL import Image

ap = argparse.ArgumentParser()
ap.add_argument('src'); ap.add_argument('dst')
ap.add_argument('--size', type=int, default=1024)
ap.add_argument('--region', action='append', default=[], metavar='MATERIAL=IMAGE:x,y,w,h')
ap.add_argument('--tint', action='append', default=[], metavar='MATERIAL=r,g,b')
ap.add_argument('--crop', action='append', default=[], metavar='MATERIAL')
ap.add_argument('--grey', action='append', default=[], metavar='MATERIAL=amount')
args = ap.parse_args()

regions = {}
for r in args.region:
    mat, rest = r.split('=', 1)
    img, box = rest.rsplit(':', 1)
    regions[mat] = (img, [int(x) for x in box.split(',')])

data = open(args.src, 'rb').read()
assert data[:4] == b'glTF', 'not a .glb'
jlen = struct.unpack_from('<I', data, 12)[0]
j = json.loads(data[20:20 + jlen])
off = 20 + jlen
blen = struct.unpack_from('<I', data, off)[0]
bin_ = bytearray(data[off + 8:off + 8 + blen])

CT = {5126: np.float32}
def accessor_floats(i):
    a = j['accessors'][i]
    bv = j['bufferViews'][a['bufferView']]
    assert a['componentType'] == 5126, 'UVs must be float'
    n = {'VEC2': 2}[a['type']]
    start = bv.get('byteOffset', 0) + a.get('byteOffset', 0)
    assert bv.get('byteStride', 8) == 8
    return start, np.frombuffer(bin_, dtype=np.float32, count=a['count'] * n, offset=start).reshape(-1, n).copy()

size = args.size
atlas = Image.new('RGB', (size, size), (128, 128, 128))
tints = {t.split('=')[0]: [float(c) for c in t.split('=')[1].split(',')] for t in args.tint}
greys = {t.split('=')[0]: float(t.split('=')[1]) for t in args.grey}


def material_of(p):
    name = j['materials'][p['material']]['name'] if 'material' in p else None
    return re.sub(r'\.\d{3}$', '', name or '')


# The UVs each material's faces use (for --crop), read before anything is moved.
used = {}
for m in j['meshes']:
    for p in m['primitives']:
        name = material_of(p)
        if name not in regions:
            sys.exit(f'primitive of mesh {m.get("name")} has material {name!r}, which has no region')
        _, uv = accessor_floats(p['attributes']['TEXCOORD_0'])
        lo, hi = used.get(name, (uv.min(0), uv.max(0)))
        used[name] = (np.minimum(lo, uv.min(0)), np.maximum(hi, uv.max(0)))

# Each region's picture, and how a UV of its image lands in the atlas: scale and offset.
place = {}
for mat, (img, (x, y, w, h)) in regions.items():
    im = Image.open(img).convert('RGB')
    W, H = im.size
    box = (0.0, 0.0, float(W), float(H))
    if mat in args.crop:
        if mat not in used:
            continue
        (u0, v0), (u1, v1) = used[mat]
        mx, my = 2.0 * (u1 - u0) * W / w, 2.0 * (v1 - v0) * H / h     # two texels of the region
        box = (max(0.0, u0 * W - mx), max(0.0, v0 * H - my), min(float(W), u1 * W + mx), min(float(H), v1 * H + my))
    im = im.resize((w, h), Image.LANCZOS, box=box)
    px = np.asarray(im).astype(np.float32)
    if mat in greys:
        lum = (px * np.array([0.299, 0.587, 0.114])).sum(-1, keepdims=True)
        px = px + (lum - px) * greys[mat]
    if mat in tints:
        px = px * np.array(tints[mat])
    atlas.paste(Image.fromarray(px.clip(0, 255).astype(np.uint8)), (x, y))
    place[mat] = (W, H, box)

done = {}
for m in j['meshes']:
    for p in m['primitives']:
        name = material_of(p)
        x, y, w, h = regions[name][1]
        W, H, (bx0, by0, bx1, by1) = place[name]
        acc = p['attributes']['TEXCOORD_0']
        if acc in done:
            assert done[acc] == name
        else:
            start, uv = accessor_floats(acc)
            uv[:, 0] = (x + (uv[:, 0] * W - bx0) / (bx1 - bx0) * w) / size
            uv[:, 1] = (y + (uv[:, 1] * H - by0) / (by1 - by0) * h) / size
            bin_[start:start + uv.nbytes] = uv.astype(np.float32).tobytes()
            j['accessors'][acc]['min'] = uv.min(0).tolist()
            j['accessors'][acc]['max'] = uv.max(0).tolist()
            done[acc] = name
        p['material'] = 0
        for k in [k for k in p['attributes'] if k.startswith('COLOR_') or (k.startswith('TEXCOORD_') and k != 'TEXCOORD_0')]:
            del p['attributes'][k]

png = io.BytesIO()
atlas.save(png, format='PNG', optimize=True)
png = png.getvalue()
while len(bin_) % 4:
    bin_ += b'\0'
j['bufferViews'].append({'buffer': 0, 'byteOffset': len(bin_), 'byteLength': len(png)})
bin_ += png
while len(bin_) % 4:
    bin_ += b'\0'
j['images'] = [{'bufferView': len(j['bufferViews']) - 1, 'mimeType': 'image/png', 'name': 'atlas'}]
j['samplers'] = [{'magFilter': 9729, 'minFilter': 9987, 'wrapS': 33071, 'wrapT': 33071}]
j['textures'] = [{'sampler': 0, 'source': 0}]
j['materials'] = [{'name': 'atlas', 'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0.0, 'roughnessFactor': 1.0}}]
j['buffers'] = [{'byteLength': len(bin_)}]
js = json.dumps(j, separators=(',', ':')).encode()
while len(js) % 4:
    js += b' '
out = b'glTF' + struct.pack('<II', 2, 12 + 8 + len(js) + 8 + len(bin_))
out += struct.pack('<II', len(js), 0x4E4F534A) + js + struct.pack('<II', len(bin_), 0x004E4942) + bytes(bin_)
open(args.dst, 'wb').write(out)
print(f'{args.dst}: {len(out)} bytes, atlas {size}x{size} ({len(png)} bytes PNG), materials merged: {sorted(set(done.values()))}')
