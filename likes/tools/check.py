"""Check that every entry has a unique id, a level per voice, real sources and real diagrams.

Usage: python3 check.py
"""
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEVELS = {"Loves", "Likes", "Undecided", "Rejects"}
VOICES = {"Asmongold": "T", "Community": "P"}  # voice: letter its sources start with
IMAGES = {".png", ".jpg", ".svg", ".md"}

errors, ids, levels = [], set(), Counter()
times = {
    f"T{path.name[:3]}": (path.name, set(re.findall(r"^\*\*\[([\d:]+)\]\*\*", path.read_text("utf-8"), re.M)))
    for path in (ROOT / "transcripts").glob("*.md")
}

polls = {f"P{path.name[:3]}": path.name for path in (ROOT / "polls").glob("*.md")}

for path in sorted((ROOT / "entries").glob("*.md")):
    for block in re.split(r"^## ", path.read_text("utf-8"), flags=re.M)[1:]:
        entry = block.split(":", 1)[0]
        if not re.fullmatch(rf"{path.stem}-\d\d", entry):
            errors.append(f"{path.name}: bad id '{entry}'")
        if entry in ids:
            errors.append(f"{entry}: id used twice")
        ids.add(entry)

        opinions = re.findall(r"^\*\*(\w+)\*\* · (\w+) · (.+)$", block, re.M)
        if not opinions or len(opinions) != len({voice for _, voice, _ in opinions}):
            errors.append(f"{entry}: needs one line per voice with a level and a source")
        for level, voice, sources in opinions:
            letters = set(re.findall(r"\[([A-Z])\d{3}\b", sources))
            if level not in LEVELS or voice not in VOICES or letters != {VOICES[voice]}:
                errors.append(f"{entry}: wrong level, voice or source in '{level} · {voice}'")
            levels[f"{voice} {level.lower()}"] += 1

        for source, time in re.findall(r"(T\d{3}) ([\d:]+)", block):
            if time not in times.get(source, ("", set()))[1]:
                errors.append(f"{entry}: {source} has no passage at {time}")
        for source, link in re.findall(r"\[(T\d{3}) [\d:]+\]\(\.\./transcripts/([^)]+)\)", block):
            if times.get(source, ("",))[0] != link:
                errors.append(f"{entry}: wrong link for {source}")
        for source, link in re.findall(r"\[(P\d{3})\b[^]]*\]\(\.\./polls/([^)]+)\)", block):
            if polls.get(source) != link:
                errors.append(f"{entry}: poll {source} is missing or has the wrong link")
        for link in re.findall(r"\]\(\.\./diagrams/([^)]+)\)", block):
            if not (ROOT / "diagrams" / link).is_file():
                errors.append(f"{entry}: diagram {link} is missing")

for path in (ROOT / "diagrams").iterdir():
    if path.stem not in ids or path.suffix.lower() not in IMAGES:
        errors.append(f"diagrams/{path.name}: name it after an entry id")

print("\n".join(errors) or f"OK: {len(ids)} entries, {len(times)} transcripts, {len(polls)} polls, {dict(levels)}")
sys.exit(bool(errors))
