[[00 Start here|Home]]  /  [[The two blades]]  /  [[Dagger combo]]  /  [[Weapon 08|The blades in 3D]]    #answered

# Swing 01 · One trail instead of two

**25 December 2026 · You said** you like the trail of the dagger, the whoosh does not fit it, but without it you lose the sense of what you hit.

![[Media/Swing-01/swings.mp4]]

![[Media/Swing-01/swings.png|1000]]

## Why they don't fit today

- **The whoosh has fat pixels.** Four fixed drawings are stretched over the hit area, so its pixels are about twice as big as all the others.
- **It is late.** The dagger's trail flies past first, the whoosh comes about 4 frames later.
- **It does not follow the blade.** It only knows where the hit area is.

## The choices

| | Idea | Good | Bad |
| --- | --- | --- | --- |
| **Swing 1 · The trail reaches out** | The dagger's own trail grows wide in front of him, up to where it hits | One effect, and it follows the blade | The inside is open |
| **Swing 2 · With a soft fill** | The same, with a faint color inside | You feel the area more | Almost no difference on red |
| **Swing 3 · Floor mark** | Small trail, and the area lights up on the floor | Shows the exact place | Still two effects, and enemies cover it |
| **Swing 4 · Full disc** | Strands fill the whole area | Clearest | Covers him, and hides the blades |

**My pick is Swing 1.** In all of them a longer reach, like Long Blades, makes the trail longer too.

**The third cut is made up.** His blades only drop down there, so red and blue cross in front of him to show the hit.

**Your pick** · Swing 4, but the trail and the disc have to match, and no more weird steps in the trails.

## In the game since 25 December 2026

![[Media/Swing-01/now.mp4]]

![[Media/Swing-01/now.png|1000]]

- **One shape.** It starts thin where the blade was, opens into the disc over what he can hit, and ends at the point of the blade. The old whoosh is gone.
- **No more steps.** His poses jump, and the trail used to go from pose to pose. A cut is now one smooth curve, and the flip's trail is rounded.
- **Third cut.** Red comes from one side, blue from the other, and they run past each other in front of him.
- **Echoing Steel** draws the same disc in red a moment later, and **Long Blades** makes the disc bigger.
- **The dash** has no blade trail anymore, only its smoke. It left a small broken line where he started.

> [!note]- How this was made
> The game: `src/rendering/cut.rs` is the shape, `daggers.rs` moves it, `shaders/smear.wesl` paints it.
> The four choices: a test copy of the real game: `~/.cache/rr-blade-levels`, `swing.py` holds the changes, `swings.sh` films them (`LOOK` 2, 5, 3 and 1 are Swing 1 to 4, `HULL=1` draws the real hit area).
