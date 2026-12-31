"""Check that every entry has a unique id, a level, real sources and real diagrams.

Usage: python3 check.py
"""
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEVELS = {"Loves", "Likes", "Undecided", "Rejects"}
IMAGES = {".png", ".jpg", ".svg", ".md"}

errors, ids, levels = [], set(), Counter()
times = {
    f"T{path.name[:3]}": (path.name, set(re.findall(r"^\*\*\[([\d:]+)\]\*\*", path.read_text("utf-8"), re.M)))
    for path in (ROOT / "transcripts").glob("*.md")
}

for path in sorted((ROOT / "entries").glob("*.md")):
    for block in re.split(r"^## ", path.read_text("utf-8"), flags=re.M)[1:]:
        entry = block.split(":", 1)[0]
        if not re.fullmatch(rf"{path.stem}-\d\d", entry):
            errors.append(f"{path.name}: bad id '{entry}'")
        if entry in ids:
            errors.append(f"{entry}: id used twice")
        ids.add(entry)

        level = re.search(r"^\*\*(\w+)\*\* · \[T", block, re.M)
        if level and level[1] in LEVELS:
            levels[level[1]] += 1
        else:
            errors.append(f"{entry}: needs a level and a source")

        for source, time in re.findall(r"(T\d{3}) ([\d:]+)", block):
            if time not in times.get(source, ("", set()))[1]:
                errors.append(f"{entry}: {source} has no passage at {time}")
        for source, link in re.findall(r"\[(T\d{3}) [\d:]+\]\(\.\./transcripts/([^)]+)\)", block):
            if times.get(source, ("",))[0] != link:
                errors.append(f"{entry}: wrong link for {source}")
        for link in re.findall(r"\]\(\.\./diagrams/([^)]+)\)", block):
            if not (ROOT / "diagrams" / link).is_file():
                errors.append(f"{entry}: diagram {link} is missing")

for path in (ROOT / "diagrams").iterdir():
    if path.stem not in ids or path.suffix.lower() not in IMAGES:
        errors.append(f"diagrams/{path.name}: name it after an entry id")

print("\n".join(errors) or f"OK: {len(ids)} entries, {len(times)} transcripts, {dict(levels)}")
sys.exit(bool(errors))
