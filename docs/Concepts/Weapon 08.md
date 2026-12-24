[[00 Start here|Home]]  /  [[Weapon 07|Round before]]  /  [[Base model 04|The man who holds them]]  /  [[The two blades|What the two blades do]]  /  [[Concept book|Path so far]]    #open

# Weapon 08 · The two blades in 3D, and alive

**24 December 2026 · You said** "start working on the weapon models and how it will fit with the new model", then "work on the shaders for the effects of the blades while moving", and "color emitting".

**Then you said** "mostly yes", and later "weapon is mostly ready, get both versions in the game and drop the old ones". So these are the blades. **They are in the real game since 24 December**, and only small changes are left.

**So this round** · Red 6 in Dark 1 and Blue 17 in Deep 1, as real models in his hands. You had not picked the blue yet, so I took my advice.

![[Media/Weapon 08/In the game.mp4]]

*Cuts, dash, a fight, then Revenge. Filmed in a test copy, before he had his hood. How it looks now is in [[The two blades]].*

## The models

Every line is traced from the two drawings, so they are the same shapes.

![[Media/Weapon 08/The models.png|1400]]

## In his hands

He holds them in all his moves, points up. The hands, wrists and handles were checked from every side.

![[Media/Weapon 08/Moves in the game.png|1400]]

![[Media/Weapon 08/Whole screen.png|1280]]

## What they do

![[Media/Weapon 08/Glow up close.png|1400]]

| | Red | Blue |
| --- | --- | --- |
| **Always** | Black smoke hangs on the point, red ash falls off | A charge runs up the bolt, small lightning jumps out |
| **Moving** | The smoke is dragged behind him | More sparks |
| **Cutting** | A thin red and black line follows the point | A thin white and blue line follows the point |
| **Light** | A red glow around the blade, on his clothes and on the stone | The same in ice blue, with a small flicker |
| **More Rage** | More smoke, fire shows in the black claw | A faster charge, more lightning |

In Revenge both turn purple. The black claw and the white flames stay.

![[Media/Weapon 08/Revenge.png|1400]]

All their colors are in `assets/colors.yaml`, by name, and change live. See [[Visual controls#Change a color]].

## What is not right yet?

"Mostly" means something still bothers you. Write it here or tell me.

| | Keep | Change, and how |
| --- | --- | --- |
| Red model | | |
| Blue model | | |
| Smoke and lightning | | |
| Glow | | |
| Lines behind the cuts | | |

## Good to know

- The models are in `assets/models/player/blades.blend`. The hero file `hero.blend` already has them in his hands.
- Smoke, lightning, lines and light are in `src/rendering/daggers.rs`.
- The big slashes on the floor are the ones already in the game.
- The blue blade gets small details when he is far away. If it looks busy, the bolt can be wider.
- The rules for these blades are in [[The two blades#The blades themselves|The two blades]].
- Tools: `Concepts/tools/blades` for the models, `Concepts/tools/man` for how he holds them.
