[[00 Start here|Home]]  /  [[Player 04]]  /  [[Revenge 01]]  /  [[Concept book|Path so far]]    #reference

# Cloak 01 · Banners that move with him

**22 December 2026 · Comes back when we build him.** You liked P47, and want the cloak to move by itself as he moves. Here it is on the hooded, spiky-haired version, in five moments. The strips are torn from the flags of [[The stolen kingdoms]].

![[Media/Cloak 01/Lineup.png|1100]]

| | What the cloth does | What it tells the player |
| --- | --- | --- |
| **K1** Standing | Hangs heavy, ends drag on the floor | He is tired. Matches the slow idle in the [[Original pitch]] |
| **K2** Running | Streams behind in separate waves | Which way he is going |
| **K3** Dash | Pulled straight, like speed lines | How far the dash went |
| **K4** Spinning cut | Swirls around him | The reach of the [[Flip finisher]] |
| **K5** Revenge | Rises like black flames with burning edges | He is stronger right now. See [[Revenge 01]] |

## At game size

![[Media/Cloak 01/Game size.png|1100]]

Each picture is squeezed to 68 pixels tall, cloak included, so his body looks smaller here than it would in the game.

- **Works** · Every pose is easy to tell apart, and you always know which way he is going.
- **Too much cloth** · Six long strips swallow him. He starts to look like a moth, and the daggers vanish. Try three or four strips, no longer than his legs, and let them stretch only on a dash.
- **Glow helps** · In K5 the burning edges separate him from the cloak. His eyes did not come out glowing in this one. See [[Revenge 01]] for that.

## Can the game do it?

Yes. The hero is a real 3D model, so cloth can be moved by code while you play.

- **Today** · The scarf has two joints and plays the same recorded motion every time.
- **New** · Each strip becomes a chain of small pieces. The first piece is fixed to his shoulders. The others follow late, with some weight and wind. Turning, dashing and stopping then look right without animating each one by hand.
- **Moments** · Dash, spin and Revenge only change the wind and the weight for a short time.

## Watch out for

- **Tiny size** · He is about 68 pixels tall. Few wide strips read better than many thin ones. Start with three or four.
- **Hiding danger** · The cloth must never cover the daggers or an enemy's attack warning on the floor.
- **Flags** · Symbols are too small to read in play. They can show in menus and close-ups, and each strip can use its kingdom's [[Colour script|color]] later.

## A way to show progress

He starts with one plain strip. Each kingdom he frees adds its flag. By the last fight he wears all of them. *Only a suggestion.*

## Your picks

| | Keep | Drop, and why |
| --- | --- | --- |
| Number and length of strips | | |
| Flag symbols | | |
| Grows with each kingdom? | | |

**Next** · Try a rough moving cloak in the [[Practice rooms|playground]], or lock the full character first.

## How these were made

Drawn by Krea 2 on this computer from the descriptions in `Concepts/tools/sketch_cloak_01.py`.
