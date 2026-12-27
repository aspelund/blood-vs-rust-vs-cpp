"""Small independent boundary stress test for four-way scan."""
import random
import struct
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

rng = random.Random(1351)
with TemporaryDirectory() as work:
    path = Path(work) / 'fixture'
    for n in range(130):
        hay = bytes(rng.choices([0, 1, 2, 255], k=n))
        pats = []
        for j in range(1, min(32, n + 1)):
            for boundary in (n // 4, n // 2, n * 3 // 4):
                at = max(0, min(n - j, boundary - rng.randrange(j)))
                pats.append(hay[at:at+j])
        data = struct.pack('<I', len(pats))
        data += b''.join(bytes([len(p)]) + p for p in pats)
        data += struct.pack('<I', n) + hay + struct.pack('<5I', 3, 0, 0, 0, 0)
        path.write_bytes(data)
        expected = []
        for end in range(1, n + 1):
            for i, p in sorted(enumerate(pats), key=lambda entry: -len(entry[1])):
                if hay[:end].endswith(p):
                    expected.append(f'm {i} {end-len(p)} {end}')
        lines = subprocess.check_output(['./bench', path, 'trace'], text=True).splitlines()
        assert [x for x in lines if x.startswith('m ')] == expected, n
print('130 cross-boundary traces passed')
