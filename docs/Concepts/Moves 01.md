[[00 Start here|Home]]  /  [[Moves 02|Next round]]  /  [[Build 01|Round before]]  /  [[Ink hero 01]]  /  [[Concept book|Path so far]]    #reference

# Moves 01 · Half-animated, in the game

**Your answer** · less confident, not standing tall, more effort, leg back before the dash and falling out of it. Done in [[Moves 02]].

**23 December 2026 · You said** you like the bodies and the hood, "specially since his legs are bent", and "if we could do half animations on this guy he would be a great placeholder".

![[Media/Moves 01/Moves.mp4]]

**Running in a copy of the game.** The real game is not changed.

## What you asked for

| | You said | What he does |
| --- | --- | --- |
| **Idle** | Heavy breathing, kinda tired, bent legs moving up and down slowly | Hunched and low. Shoulders rise on a quick gasp, then he slowly sinks into his knees |
| **Dash** | Strike a pose, then only an after image, then off balance | Crouches and freezes, becomes an ink stroke with blue after images, comes out tipping over his toes |
| **Combo** | Right arm, left arm, both arms, and fling to the front | Exactly that. The fourth hit is a forward flip that now carries him ahead, and he slams down |

![[Media/Moves 01/Dash.png|1100]]

![[Media/Moves 01/Combo.png|1100]]

## How it works

- **A few drawings, no model.** One or two per move, drawn from Build 3. Studios call this limited animation.
- **Code does the rest** · breathing, bending knees, stretch, bounce, swaying cloak, and a slight wobble in the ink lines.
- **The game's own timers pick the drawing**, so hits land exactly when they did before.

![[Media/Moves 01/Drawings.png|1100]]

## Try it

```
~/.cache/rr-drawn-hero/play.sh
```

It opens the playground. WASD moves, Space dashes, J or left click attacks. Your saves and game files are not touched.

## Your pick

| | Keep | Change, and how |
| --- | --- | --- |
| Idle breathing | | |
| Run | | |
| Dash | | |
| Combo and flip | | |
| Size on screen | | |
| Put him in the real game as placeholder? | | |

## Not done yet

- **The run has only three drawings**, and the same leg leads each time.
- **Arms swap sides** when he turns around, because the drawing is mirrored. Right arm first is only true when he faces left toward us.
- **Revenge** still has the hood up and no ice blue.
- **Falling to the next floor and the portal kneel** are drawn and wired in, but not tried yet.
- **Slashes and lightning** are still the old pixel effects.
- Speed is not measured, and nobody has played it by hand yet. It was only filmed.
- He still stands on the old model's shadow.

## Where the code is

Drawings `Concepts/tools/moves_16.py`, cutting them out `moves_sheet_16.py` with the points in `moves_16.json`. The game side is in `Concepts/tools/drawn hero/`.
