# Reads only the JSON chunk of a .glb and prints its animation names and durations.
import sys, json, struct
p = sys.argv[1]
with open(p, 'rb') as f:
    magic, ver, length = struct.unpack('<4sII', f.read(12))
    assert magic == b'glTF', magic
    clen, ctype = struct.unpack('<I4s', f.read(8))
    assert ctype == b'JSON'
    j = json.loads(f.read(clen))
names = []
for a in j.get('animations', []):
    # duration: max of input accessor max
    dur = 0.0
    for s in a.get('samplers', []):
        acc = j['accessors'][s['input']]
        if 'max' in acc:
            dur = max(dur, acc['max'][0])
    names.append((a.get('name'), round(dur, 2)))
print(len(names), 'animations')
for n, d in names:
    print(f'{n}\t{d}')
