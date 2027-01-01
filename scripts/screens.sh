#!/usr/bin/env bash
# Takes the finished character choice and introductions from the folder with the drawn
# interface. They stay as they were made, apart from the letters, which the page has.
# Usage: scripts/screens.sh <ui folder>
set -euo pipefail
cd "$(dirname "$0")/.."
from=$1
for s in character-choice:choice introductions:intro; do
  to=web/ui/${s#*:}
  rm -rf "$to" && mkdir -p "$to"
  for f in "$from/${s%:*}"/*; do
    case $(basename "$f") in
      art | faces | paintings | people | scenes) mkdir "$to/$(basename "$f")" && cp "$f"/*.webp "$to/$(basename "$f")/" ;;
      character-choice.* | characters.js | introduction.* | introductions.json) cp "$f" "$to/" ;;
    esac
  done
  sed -i '/^@font-face/d; s/Gaegu,"Patrick Hand",cursive/"Gaegu as drawn",Gaegu,cursive/' "$to"/*.css
done
rm web/ui/choice/art/{bar-frame,bar-fill,ember}.webp web/ui/intro/art/ember.webp
