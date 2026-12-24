[[00 Start here|Home]]  /  [[Base model 01|Round before]]  /  [[Moves 03]]  /  [[Concept book|Path so far]]    #open

# Base model 02 · Real people as the reference

**24 December 2026 · You said** "the poses they look very weird to be honest".

**Dropped.** You said "the guy looks weird as hell". The new one is in [[Base model 03]].

They did. Two things were wrong: the body had odd proportions, and he looked alert instead of tired. Both are fixed, and there is now a library of real recorded people to move him with.

## Real people moving our body

These are not made up. Each one is a real person recorded in a studio, put on our body. Normal speed first, then half speed.

![[Media/Base model 02/Real people on our body.mp4]]

**Which ones feel like him?** They are a start for the real animations. He still stands too upright in some, so they would be pushed lower and more tired.

## The six poses, weird and now

Each pose twice: from the drawing's side, then from the side.

![[Media/Base model 02/Weird and now.png|1200]]

![[Media/Base model 02/All poses turning.mp4]]

| What was weird | What changed |
| --- | --- |
| Arms about 10% too long, thin shins, neck poking out | Measured against a real man and corrected |
| Head up and chest out, so he looked confident | The head hangs and he bends from the hips |
| The same claw hand everywhere | Fists when he fights, loose hands when he is worn out |
| Back foot flat with the shin leaning too far | The heel lifts like a real foot |

## How good is it?

A new agent compared the version you called weird with this one, from all sides, without knowing which was which. **The new one won all six.**

| | Weird one | Now |
| --- | --- | --- |
| Could a real person stand like this? | 72 | **76** |
| Same pose and feeling as the drawing | 61 | **79** |

So he fits the drawings much better. As a real person he is only a little better, and that is where the recordings can help.

## Still off

- **The free arm** · it lifts or folds behind him instead of hanging. Worst in the run
- **Run** · it reads as a long low step, not a run
- **Worn out** · the head tips too far to one side, and the wrists hook in
- **Ready to dash** · both feet are on one line
- **Body** · the chest is heavy for his narrow hips and lower legs
- **Not tested in the game itself**

## From every side

![[Media/Base model 02/All sides.png|1000]]

## Does it bend?

Poses he was never fitted to, from the game file loaded into an empty scene.

![[Media/Base model 02/Bend test.png|1100]]

![[Media/Base model 02/Four sides.png|900]]

## Your pick

| | Keep | Change, and how |
| --- | --- | --- |
| Low strike (moving) | | |
| Sword swing (moving) | | |
| Run (moving) | | |
| Reach (moving) | | |
| Drop low (moving) | | |
| Worn out walk (moving) | | |
| The six still poses | | |
| The body itself | | |

## The files

> [!note] These files are no longer in the project
> They were replaced by `hero.blend` and `hero.glb` on 24 December. Git still has them, see [[Asset builds#The old heroes]].

| | |
| --- | --- |
| Blender file | `assets/models/player/base_body.blend`. Frame 0 is the building stance, 1 to 6 the poses |
| Game file | `assets/models/player/base_body.glb`, 1.3 MB, 62 bones, 7 poses. The moving clips are not in it yet |
| How it was made | `Concepts/tools/base body/`. `build.sh some_folder` makes both files again and tests them, `moves.py` puts recorded people on the body |

The body starts from [MakeHuman](https://github.com/makehumancommunity/makehuman) (CC0, free for anything). The recordings come from the [CMU motion library](http://mocap.cs.cmu.edu), [free to use in commercial projects too](https://github.com/una-dinosauria/cmu-mocap). They ask for this credit: "The data used in this project was obtained from mocap.cs.cmu.edu. The database was created with funding from NSF EIA-0196217."
