[[00 Start here|Home]]  /  [[Base model 02|Round before]]  /  [[Moves 03]]  /  [[Concept book|Path so far]]

# Base model 03 · A new man, moved by game animations

**Dropped.** You said "the legs look awful". The new legs are in [[Base model 04]].

**24 December 2026 · You said** "just muscle the dude a little, and make sure the animations look good stepped".

![[Media/Base model 03/Moves.mp4]]

## Stepped

Every move is now a few held poses, like the game plays them. Each pose was picked by hand.

| Move | Poses | Length | Poses a second |
| --- | --- | --- | --- |
| Idle | 20 | 2.5 s | 8 |
| Run | 8 | 0.67 s | 12 |
| Dash strike | 8 | 1.1 s | up to 16 |
| Two-blade combo | 13 | 1.6 s | up to 16 |
| Cross slash | 9 | 1.1 s | up to 16 |
| Big combo | 22 | 2.3 s | up to 16 |
| Revenge starts | 17 | 2.1 s | up to 16 |

- **Attacks** wait before the hit, strike in one or two quick poses, then hold the hit
- **Hits** go lower and lean in more
- **Run** no longer jumps when it loops

## More muscle

Thicker arms, shoulders, chest, back and neck. The legs only grew a little.

![[Media/Base model 03/Body.png]]

## Your pick

| | Keep | Change, and how |
| --- | --- | --- |
| How strong he looks | | |
| Idle, heavy breathing | | |
| Run | | |
| Dash strike | | |
| Two-blade combo | | |
| Cross slash | | |
| Big combo | | |
| Revenge starts | | |

## Still missing

- The hood, short cape, spiky hair and the two blades
- The flip to the front
- Changes from one move to the next
- A test in the game itself

## The files

> [!note] These files are no longer in the project
> They were replaced by `hero.blend` and `hero.glb` on 24 December. Git still has them, see [[Asset builds#The old heroes]].

| | |
| --- | --- |
| Blender | `assets/models/player/hero_man.blend`. Pick a move in the Action Editor and press play |
| Game | `assets/models/player/hero_man.glb`, 0.9 MB, 62 bones, 7 moves with the holds inside |

**Where it comes from.** The body is from Blender's [Human Base Meshes](https://download.blender.org/demo/asset-bundles/human-base-meshes/). The moves are from [Mesh2Motion](https://github.com/scottpetrovic/mesh2motion-app), changed to fit him. The idle is mine, starting from one of their stances. Both are CC0: free, also in a game you sell, no credit needed.
