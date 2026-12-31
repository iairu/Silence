"""Remove timestamps and line breaks from a raw transcript.

Usage: python3 strip.py raw.txt > draft.txt
Each passage of the draft starts with its time in the video.
"""
import re
import sys

TIME = re.compile(r"\d+(:\d\d){1,2}")
SPOKEN_TIME = re.compile(r"(\d+ (hod|min|sek|hour|sec)\w*(, )?)+")
CHAPTER = re.compile(r"(\d+\.\s*kapitola|Chapter \d+):\s*(.*)")
PASSAGE_LENGTH = 900


def strip(lines):
    time, start, words = "0:00", "0:00", []
    for line in map(str.strip, lines):
        chapter = CHAPTER.fullmatch(line)
        if TIME.fullmatch(line):
            time = line
        elif chapter:
            if words:
                yield f"[{start}] {' '.join(words)}"
                words = []
            yield f"## {chapter[2]}"
        elif line and not SPOKEN_TIME.fullmatch(line):
            if not words:
                start = time
            words.append(line)
            if sum(map(len, words)) > PASSAGE_LENGTH:
                yield f"[{start}] {' '.join(words)}"
                words = []
    if words:
        yield f"[{start}] {' '.join(words)}"


if __name__ == "__main__":
    with open(sys.argv[1], encoding="utf-8-sig") as raw:
        # Chapter titles can be glued to the end of the line before them.
        lines = re.sub(r"(?=(?<!\d)\d+\.\s*kapitola:)", "\n", raw.read()).splitlines()
    print("\n\n".join(strip(lines)))
