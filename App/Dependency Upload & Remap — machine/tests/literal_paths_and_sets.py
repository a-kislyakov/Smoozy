# Runs Smoozy's generated material against made-up data, never Blender.
import contextlib
import io
import json
import os
import sys
import tempfile
import types
from types import SimpleNamespace as NS

bpy = types.ModuleType('bpy')
sys.modules['bpy'] = bpy
bpy.path = NS(abspath=lambda path, **_: path)
bpy.data = NS(images=[], objects=[], scenes=[], node_groups=[])
head, body = script.split('PAIRS = ', 1)
_, body = body.split('\n', 1)
ns = {}
exec(head, ns)
with tempfile.TemporaryDirectory() as root:
    cases = [
        ('50%/wood.png', False), ('take#2/wood.png', False),
        ('<UDIM>/wood.png', False), ('<UVTILE>/wood.png', False),
        ('wood#2.png', False), ('wood%.png', False),
        ('wood.<UDIM>.png', False), ('wood.<UVTILE>.png', False),
        ('frames/frame_####.png', True), ('views/eye_%.png', True),
        ('tiles/wood.<UDIM>.png', True), ('tiles/wood.<UVTILE>.png', True),
        ('frames/frame_0001.png', True),
    ]
    for relative, is_set in cases:
        destination = os.path.join(root, relative)
        os.makedirs(os.path.dirname(destination), exist_ok=True)
        for present in (False, True):
            if present:
                with open(destination, 'wb') as file:
                    file.write(b'made-up asset')
            ns['PAIRS'] = [{
                'kind': 'Image', 'setting': 'filepath',
                'match_text': list(b'//old.png'),
                'new_location': list(os.fsencode(destination)),
                'is_set': is_set,
            }]
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                exec(body, ns)
            lines = [json.loads(line.split(' ', 1)[1]) for line in out.getvalue().splitlines()]
            assert len(lines) == 1
            line = lines[0]
            expected = False if present else None if is_set else True
            assert line['missing'] is expected, (relative, is_set, present, line)
            assert not line['applied']
            if present:
                os.unlink(destination)
