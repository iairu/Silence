"""Collect the entries, starter cards and source passages for the board.

Usage: python3 board.py   (writes board/likes.json)
A card's id comes from its text, so edits made on the board stay with the right card.
"""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

passages = {}
for path in (ROOT / "transcripts").glob("*.md"):
    for time, text in re.findall(r"^\*\*\[([\d:]+)\]\*\* (.+)$", path.read_text("utf-8"), re.M):
        passages[f"T{path.name[:3]} {time}"] = text

records = []
for path in sorted((ROOT / "entries").glob("*.md")):
    head, *blocks = re.split(r"^## ", path.read_text("utf-8"), flags=re.M)
    title, about = re.match(r"# (.+)\n\n(.+)", head).groups()
    records.append({"id": path.stem, "level": "theme", "title": title, "about": about})
    for block in blocks:
        entry, title = re.match(r"([\w-]+): (.+)", block).groups()
        opinions = re.findall(r"^\*\*(\w+)\*\* · (\w+) · (.+)$", block, re.M)
        sources = [s for _, _, line in opinions for s in re.findall(r"\[([TP]\d{3}[^]]*)\]", line)]
        about = next(p for p in block.split("\n\n")[1:] if not re.match(r"\*\*|- |Diagram:", p))
        records.append({
            "id": entry, "level": "topic", "theme": path.stem, "title": title, "about": about.strip(),
            "opinions": [{"level": level, "voice": voice} for level, voice, _ in opinions],
            "sources": [{"at": s, "text": passages.get(s, "")} for s in sources],
            "cards": [
                {"id": f"{entry}.{hashlib.sha1((kind + text).encode()).hexdigest()[:8]}", "kind": kind.lower(), "text": text}
                for kind, text in re.findall(r"^- (Yes|No): (.+)$", block, re.M)
            ],
        })

lines = ",\n".join(json.dumps(record, ensure_ascii=False) for record in records)
(ROOT / "board" / "likes.json").write_text(f"[\n{lines}\n]\n", "utf-8")
print(f"{len(records)} records, {sum(len(r.get('cards', [])) for r in records)} cards")
