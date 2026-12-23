[[00 Start here|Home]]  /  [[Hair 02]]  /  [[Player 07]]  /  [[Concept book|Path so far]]    #open

# Resolution 01 · More pixels for him

**22 December 2026 · Answered.** "Drop the pixel art pipeline for the character I think we will need to make a custom one for him." Continues in [[Ink hero 01]]. The resolution of the world is still open.

This round came from "The pixel pipeline doesn't seem to make it great. We might need some custom shader for it. For now let's look at higher resolution."

![[Media/Resolution 01/Now and proposed.png|1100]]

The floors are real pictures from the game at each resolution. **He is not.** He is the ink drawing turned into pixels, so this shows the goal, not a finished shader.

## Normal and Revenge at four resolutions

![[Media/Resolution 01/U1 resolutions.png|1100]]

![[Media/Resolution 01/U2 resolutions.png|1100]]

- **Flat tones** · three tones per material, close to how the game shades today
- **Ink look** · solid black shapes, thin lines kept, more steps of gray. What a custom shader would aim for

## What fits a screen

The game only enlarges by whole numbers, so some sizes leave black borders.

| Resolution | He is about | On your 2560 × 1440 screen | On 1920 × 1080 | On 4K |
| --- | --- | --- | --- | --- |
| 640 × 360, today | 56 pixels | fills it, 4 times | fills it, 3 times | fills it, 6 times |
| 960 × 540 | 84 pixels | black borders | fills it, 2 times | fills it, 4 times |
| **1280 × 720** | **112 pixels** | **fills it, 2 times** | black borders | fills it, 3 times |
| 1920 × 1080 | 168 pixels | black borders | fills it, 1 time | fills it, 2 times |

## My advice · 1280 × 720

- Hair spikes, face, folds and the sash all read. At 640 × 360 they turn into blobs.
- You still see that it is pixel art. At 1920 × 1080 it starts to look like a small drawing.
- It is not in the F3 list yet. On 1920 × 1080 screens the game should switch to 960 × 540 by itself.
- It draws four times as many pixels as today. The speed is not measured yet.

## On every floor, at 1280 × 720

![[Media/Resolution 01/Every floor.png|1000]]

## What the custom shader has to do

1. Cut shadows into **solid black shapes** in place of a soft middle tone.
2. Add a **gray wash** with a slightly uneven edge, using only palette colors.
3. Keep **ice blue and white** out of the shadows, so the cloak and blades always shine.

A shader cannot invent the pen lines. Those have to be painted on the model.

## Your pick

| | Keep | Drop, and why |
| --- | --- | --- |
| Resolution of the world | | |
| How he is drawn | His own pipeline | The pixel pipeline |

## How these were made

`Concepts/tools/resolution_08.py`. The floors come from a temporary copy of the game in `~/.cache/rr-resolution-shots`, folder `shots3`. Your game files were not changed. Cleaned up by hand: fatter flame tips and lit strands in the Revenge hair, lighter blades, and a torn edge where the drawing ran off its page. The small blue mark on the floor is left over from hiding today's hero.
