# Things Asmongold and the community really like

The design background for the game. Each entry says what is liked, why, by whom, and where that comes from.

| Folder | What is in it |
| --- | --- |
| `entries/` | The database, one file per theme |
| `diagrams/` | Your diagrams, one file per entry |
| `transcripts/` | Clear text of each video |
| `polls/` | Results of community flashcard polls. Created with the first poll |
| `board/` | The interactive board: areas, themes, and a diagram for each topic |
| `tools/` | Small scripts for adding, checking and filling the board |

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

Under its title, each entry has one line per voice, **Asmongold** or **Community**, with a level and the sources. The two can disagree:

```
**Loves** · Asmongold · [T002 4:19](../transcripts/002-great-sword-loot-and-world.md)

**Rejects** · Community · [P001](../polls/001-example.md)
```

The levels are:

- **Loves**: strong praise, or the game is built around it.
- **Likes**: wanted or approved.
- **Undecided**: no clear opinion yet.
- **Rejects**: disliked or decided against.

Below the text, each entry lists its cards. **Yes** says what to do and **No** says what not to do. Cards start as Claude's suggestions, based on the transcripts, until Ondrej keeps or changes them on the board.

## Update the board

Run `python3 tools/board.py`, then publish `board/index.html` and `board/likes.json` together. Changes made on the board are saved with the board itself, not here. Copy accepted cards back into `entries/`. The copy button on the board copies only decisions that are new or changed since the last press, as text for any thread. Copied ones turn grey and stay saved.

## Add a diagram file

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

## Add a poll

1. Save the result as `polls/NNN-short-title.md`: the date, the number of voters, and the keep, drop and comment counts per card. Leave out names and other personal details.
2. Add a Community line to each matching entry, on its own line with a blank line before it. If nothing matches, make a new entry with only a Community line.
3. Run `python3 tools/check.py`.

## Rules for using it

- In transcripts, only his own opinions count. He reads chat aloud and talks to AI voices. Those are not his views unless he agrees, and they are not Community votes either.
- An entry is a preference, not something to copy. Make original characters, names and art.
- Raw transcripts stay out of this repository, because it is public.
- His secret boss is modeled on a real streamer. Keep the greedy boss idea and leave out the person and the sexualized design.
- In his story the player and the townspeople died by suicide, children included. Decide how to handle that before any of it reaches players.
