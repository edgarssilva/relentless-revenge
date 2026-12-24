[[00 Start here|Home]]  /  [[Player 07]]  /  [[Base model 05]]    #playable

# Cape 01 · The cape in the game

**24 December 2026 · You said** "Okay just add it to the main game".

![[Media/Cape 01/In game.mp4]]

It is the cape from drawing **R9** in [[Player 07]], laid flat and put on moving cloth. The colors and torn ends come from the drawing.

![[Media/Cape 01/All sides.png|1000]]

## How it moves

| When | The cape |
| --- | --- |
| Standing | Hangs, with a little wind |
| Running | Flies behind him |
| Dash | Streams out flat, then settles |
| Cuts and flip | Swings around with him |
| Revenge | Rises, with ice blue lines |
| Falling into a portal | Lifts up, then drops when he lands |

It is real cloth physics, pulled toward a strong shape for each move. Like him, it is shown in held drawings.

## What you said on the way

- The first moving cape: "Looks awesome", but the bottom should be more cut up.
- Strips cut by code: "Now it just looks like someone used scissors".
- New torn cloth: "a bit more like Player 07, that just looks bad". So now it is the Player 07 cape.
- The hood and cape did not blend well. Now the hood lies over the cape with its own ink line, and the gray runs into the blue in brush strokes.

![[Media/Cape 01/Fades.png|1000]]

The game has the first one, **Fade 1 · Brushed**.

## Your pick

- [ ] In Revenge the cape is ice blue, while the blades and lightning are purple. Keep it, or make the cape purple too?

## The files

| | |
| --- | --- |
| Colors | `cape:` in `assets/colors.yaml`. They change while the game runs |
| Picture | `assets/models/player/cape.png` and `src/player/cape.txt` |
| Movement | `src/player/cape.rs` |
| Drawing | `src/rendering/cape.rs` and `src/rendering/shaders/cape.wesl` |
| Tools | `Concepts/tools/cape`. `unwrap.py` lays the drawing flat, `pack.py` makes the game files |
