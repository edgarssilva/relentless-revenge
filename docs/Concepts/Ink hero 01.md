[[00 Start here|Home]]  /  [[Resolution 01]]  /  [[Hood 01]]  /  [[Concept book|Path so far]]    #open

# Ink hero 01 · His own pipeline

**22 December 2026 · First test, running in a copy of the game.** "Drop the pixel art pipeline for the character I think we will need to make a custom one for him."

![[Media/Ink hero 01/Today and own pipeline.png|1100]]

![[Media/Ink hero 01/Moving.mp4]]

**This is still today's model with the scarf.** The new hood, cloak and body are not built. Look at the lines and shading, not the design.

## How it works

1. The world is drawn as pixels, like today, here at 1280 × 720.
2. He gets **his own camera** that draws at the full size of your screen.
3. An **ink shader** lights him from one side. The dark side is solid black, the lit side is brushed gray. Ice blue, blades and skin stay light.
4. A **brush outline** goes around him. It gets thicker and thinner, with a pale line on the lit side.
5. Pillars and walls still cover him when he walks behind them.

## Other floors

![[Media/Ink hero 01/Other floors.png|1000]]

## Not done yet

- Slashes and lightning are still pixels, and the lightning always passes behind him.
- The Revenge look on his body is not made.
- Falling into the next floor and enemies walking in front of him are not checked.
- Speed is not measured.

## Try it

```
~/.cache/rr-ink-hero/play.sh
```

It opens the playground. F3 changes only the world's pixels. Your saves and game files are not touched.

## Your pick

| | Keep | Drop, and why |
| --- | --- | --- |
| Smooth hero on a pixel world | | |
| How black he is | | |
| Outline, thinner or thicker | | |
| Enemies: stay pixels, or ink too | | |

## Where the code is

`Concepts/tools/ink hero/`. Three new files and `game changes.patch`, which lists the changes to the existing game files.
