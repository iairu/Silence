"""Takes the finished tunes into the web page and lists where each one repeats.

    python3 scripts/music.py <project files>/music web

Writes music/ and music-list.js. A tune is named after its town or its kind of road.
"""

import json
import shutil
import sys
from pathlib import Path

given, web = Path(sys.argv[1]), Path(sys.argv[2])
(web / "music").mkdir(exist_ok=True)
shutil.copy(given / "Lanterns_Left_On.mp3", web / "music/menu.mp3")
rows = {"menu": [0, 0]}
for t in json.loads((given / "soundtrack.json").read_text())["tracks"]:
    shutil.copy(given / t["file"], web / f"music/{t['id']}.mp3")
    rows[t["id"]] = [t["loopStart"], t["loopEnd"]]
lines = "".join(f"  {json.dumps(k)}: {json.dumps(v)},\n" for k, v in rows.items())
(web / "music-list.js").write_text(
    "// Written by scripts/music.py. Each tune in music/, with the seconds between which it\n"
    "// repeats without a gap. Two zeros repeat all of it.\n"
    f"export const TUNES = {{\n{lines}}};\n")
