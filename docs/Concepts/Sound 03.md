[[00 Start here|Home]]  /  [[Sound 02|Round before]]  /  [[Sound references.canvas|Board]]  /  [[Sound references]]  /  [[Sound direction]]  /  [[Sound 04|Next round]]    #dropped

# Sound 03 · Sounding like pixel art

**23 December 2026 · You said** the sounds "need to sound pixel art like", and to look at pixel art games and roguelikes.

> **Dropped.** You said they "sound awful" and don't need to be 8 bitty. [[Sound 04]] starts again from real recordings.

The [[Sound references.canvas|board]] has 23 references with clips, what is known about each, and what we can take.

## What was wrong with ours

Six blade and body hits from Shattered Pixel Dungeon, a real pixel roguelike with open sounds, next to ours.

| | Real pixel hits | Ours before, [[Sound 02]] | Ours now |
| --- | --- | --- | --- |
| **How long** | 0.15 to 0.42 s | 0.39 s | 0.09 to 0.19 s, with the aftermath about 0.25 s |
| **Middle of the sound** | About 1000 Hz | 170 Hz | 740 to 980 Hz |
| **Deep bass** | About 15% | 38% | 2 to 7%, more in the kill |

Ours was too deep and too long. That is how a film sounds. This is only one game, so take it as a hint.

## Four tries

Same fight, same layers: woosh, hit, aftermath, kill. All four have the same loudness.

**Pixel 1 · Short and bright** · Only shorter, higher and without echo.

![[Media/Sound 03/Pixel 1.mp4]]

**Pixel 2 · Small samples** · Real sounds made small, with soft edges and a short echo, like a Super Nintendo.

![[Media/Sound 03/Pixel 2.mp4]]

**Pixel 3 · Crushed** · Pushed too loud and cut into rough steps, like Nuclear Throne.

![[Media/Sound 03/Pixel 3.mp4]]

**Pixel 4 · Little notes** · Grainy noise and short notes that change once per game frame. Each hit of the combo is a step higher.

![[Media/Sound 03/Pixel 4.mp4]]

**Before**, to compare

![[Media/Sound 02/3 Everything.mp4]]

## Only three hits

| | |
| --- | --- |
| **Pixel 1** | ![[Media/Sound 03/Pixel 1, three hits.ogg]] |
| **Pixel 2** | ![[Media/Sound 03/Pixel 2, three hits.ogg]] |
| **Pixel 3** | ![[Media/Sound 03/Pixel 3, three hits.ogg]] |
| **Pixel 4** | ![[Media/Sound 03/Pixel 4, three hits.ogg]] |

## My advice

Not decided, only what I would try.

- **Pixel 2 for the world and the fight.** It is your "pixel arty but not 8 bitty": real sounds, made small.
- **A bit of Pixel 4 in the combo.** Each hit slightly higher makes the third one feel earned. Too much of it turns into 8-bit.
- **Pixel 3 only for Revenge.** Then the whole sound changes when he does.

## Your pick

| | Keep | Drop, and why |
| --- | --- | --- |
| Pixel 1 to 4, or a mix | | |
| Hits that climb during the combo | | |
| References on the board, by code | | |

## Not done yet

- Still made by code. With real recordings underneath, the same treatment goes on top.
- Dash, hurt, landing and Revenge are not redone in this style.
- Nothing plays in the real game.
- I can't hear them, I only measured them.

Tools: `sound_03.py` and `sound_references.py` in `Concepts/tools`.
