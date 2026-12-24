[[00 Start here|Home]]  /  [[Moves 03|Round before]]  /  [[Build 01]]  /  [[Concept book|Path so far]]    #open

# Base model 01 · The man under the clothes

**23 December 2026 · You said** "it only matches because of the angles some poses do not make sense".

**Newer version:** [[Base model 02]]. The model files now hold that one.

You were right. The poses are redone. He now stands on a real floor and makes sense from every side.

![[Media/Base model 01/All poses turning.mp4]]

**Not in the real game.** It is a new file next to the other player models.

## What was wrong

Same poses, seen from the side. The line is the floor.

![[Media/Base model 01/Before and after.png|1100]]

| | Before | Now |
| --- | --- | --- |
| His weight | Up to 39 cm outside his feet, so he would fall | Over his feet in all six |
| His feet | Up to 14 cm in the air | On the floor |
| The camera | Tilted up to 14° to hide it | Level |

## From every side

![[Media/Base model 01/All sides.png|1100]]

## Against the drawings

Top: the drawing. Middle: the body in the same pose. Bottom: the body laid under the drawing.

![[Media/Base model 01/Drawings and body.png|1100]]

## How good is it?

A new agent each round compared two versions from all sides, without knowing which was newer. Only the winner was kept.

| Round | New | Best before | Kept |
| --- | --- | --- | --- |
| 1 | 78 | 66, the one you saw | New |
| 2 | 82 | 79 | New |
| 3 | 80 | 82 | Old |
| 4 | 83 | 78 | New |
| 5 | 82 | 84 | Old |
| 6 | 83 | 82 | **New. This is the one** |

| | The one you saw | Now |
| --- | --- | --- |
| Makes sense from every side | 58 | **83** |
| Fits the drawing | 83 | 83 |

85 means good with small problems. The last rounds gained only a point or two, so your eye is worth more now than another round.

## Still off

- **Worn out** · the right fist hangs against the knee, and the head could hang lower
- **Run** · the right fist is too high, a bit like a boxer
- **Landing** · the front leg is too straight up and down, and the foot misses the drawn boot
- **Landing, from behind** · the neck does all the turning, the chest should help
- **Ready to dash** · the back foot stops short of the drawn boot
- **Fists** · small and round. Better fixed when he holds the blades
- **Not tested in the game itself**

## Does it bend?

These six poses were never used to fit him. This is the game file, loaded back into an empty scene. They only test the bending, so he is not standing on a floor here.

![[Media/Base model 01/Bend test.png|1100]]

## Building stance

![[Media/Base model 01/Four sides.png|900]]

## Your pick

| | Keep | Change, and how |
| --- | --- | --- |
| First strike | | |
| Landing | | |
| Run | | |
| Ready to dash | | |
| Worn out | | |
| The body itself | | |
| Go on to clothes and hood? | | |

## The files

> [!note] These files are no longer in the project
> They were replaced by `hero.blend` and `hero.glb` on 24 December. Git still has them, see [[Asset builds#The old heroes]].

| | |
| --- | --- |
| Blender file | `assets/models/player/base_body.blend`. Frame 0 is the building stance, 1 to 6 the poses |
| Game file | `assets/models/player/base_body.glb`, 1.3 MB, 62 bones, 7 poses, about 28,500 triangles |
| How it was made | `Concepts/tools/base body/`. `build.sh some_folder` makes both files again and tests them |

**The knee** has an extra bone that takes half of the bend. Turn `knee` and `shin` by the same amount.

The starting body, its sliders and skeleton come from [MakeHuman](https://github.com/makehumancommunity/makehuman), free to use for anything (CC0). The license is in the tools folder. The program itself was not used.
