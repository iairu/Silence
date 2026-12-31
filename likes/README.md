# Things Asmongold really likes

The design background for the game. Each entry says what he likes, why, and where he said it.

| Folder | What is in it |
| --- | --- |
| `entries/` | The database, one file per theme |
| `diagrams/` | Your diagrams, one file per entry |
| `transcripts/` | Clear text of each video |
| `tools/` | Two small scripts for adding and checking |

## Themes

[Combat](entries/combat.md) ·
[Bosses](entries/bosses.md) ·
[Loot and crafting](entries/loot.md) ·
[Progression](entries/progression.md) ·
[World](entries/world.md) ·
[Story](entries/story.md) ·
[Look, sound and interface](entries/style.md) ·
[Avoid](entries/avoid.md) ·
[Undecided](entries/undecided.md)

Each entry has one level:

- **Loves**: he praises it strongly, or built the game around it.
- **Likes**: he wants it or approves of it.
- **Undecided**: he has not made up his mind.
- **Rejects**: he dislikes it or decided against it.

## Add a diagram

1. Pick an entry and note its id, such as `combat-04`.
2. Save the diagram in `diagrams/` under that id: `combat-04.png`, `.jpg`, `.svg`, or a `.md` file with a Mermaid chart.
3. Add a line under the entry: `Diagram: [combat-04.png](../diagrams/combat-04.png)`.

[story-01](diagrams/story-01.md) is an example. These entries would gain the most from a diagram:

| Entry | What to draw |
| --- | --- |
| `combat-04` | What happens from the parry to the counterattack |
| `combat-05` | Which great sword moves lead into which |
| `bosses-04` | The phases of the tree boss and its arena |
| `loot-03` | The chances at each salvage step |
| `world-01` | One temple, its puzzles, and the weapon each needs |

## Add a transcript

1. Run `python3 tools/strip.py raw.txt` to remove the timestamps and join the lines.
2. Edit the result into clear text as `transcripts/NNN-short-title.md`. Keep his opinions and reasons. Drop filler, chat noise and technical trouble. Start each passage with its time, such as `**[12:10]**`.
3. Update the entries. If he repeats something, add the source to the entry. If he changes his mind, move the entry and say so. Never reuse an id.
4. Run `python3 tools/check.py`.

## Rules for using it

- Only his own opinions count. He reads chat aloud and talks to AI voices, and those are not his views unless he agrees.
- An entry is a preference, not something to copy. Make original characters, names and art.
- Raw transcripts stay out of this repository, because it is public.
- His secret boss is modeled on a real streamer. Keep the greedy boss idea and leave out the person and the sexualized design.
- In his story the player and the townspeople died by suicide, children included. Decide how to handle that before any of it reaches players.
