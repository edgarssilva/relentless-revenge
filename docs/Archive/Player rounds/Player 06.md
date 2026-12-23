[[00 Start here|Home]]  /  [[Player 05]]  /  [[Cloak 01]]  /  [[Revenge 01]]  /  [[Concept book|Path so far]]    #reference

# Player 06 · Sturdier body, and his colors

**22 December 2026 · The design was too plain, the color study stays.** Continues in [[Player 07]].

You asked for M2's thicker body with M3's design, and for a study of how pixel art palettes are made.

![[Archive/Media/Player 06/Base.png|560]]

## The new body

![[Archive/Media/Player 06/New body.png|1100]]

Wide shoulders, thick arms and legs, big hands and boots. Black hood, white hair, long split coat, gray boots, and the banner cloak that is black outside and pale inside. **You don't like how heavy this cloak is**, so it continues in [[Cloak 02]]. The first try was thick enough but had a small grown-up head, so these have a bigger one.

## How pixel palettes are made

1. **Few colors.** Every color has to earn its place. This hero uses 13.
2. **Steps, not blends.** Each material gets a dark, a middle and a light step.
3. **The color drifts too.** Shadows lean one way and lights lean another. If a color only gets darker and lighter, it looks dull. Our game palette already does this.
4. **Light and dark come first.** Take the color away. If you can still see the hero, it works.
5. **One loud color.** If everything is bright, nothing stands out.
6. **Danger keeps its own colors.** In our game bright red means an attack is coming.

![[Archive/Media/Player 06/Ramps.png|620]]

Sources · [Slynyrd on palettes](https://www.slynyrd.com/blog/2018/1/10/pixelblog-1-color-palettes) · [light and dark first](https://icewyrmgames.github.io/research/reducing-visual-confusion-in-your-game) · [a Dead Cells artist on danger colors](https://gamedeveloper.com/production/art-design-deep-dive-giving-back-colors-to-cryptic-worlds-in-i-dead-cells-i-) · [lightness matters more than hue](https://lpc.opengameart.org/node/20643) · [Lospec on outlines](https://lospec.com/articles/pixel-art-outlines-part-2-using-color)

## What that means on our floors

![[Archive/Media/Player 06/Light and dark.png|900]]

Gray bars show how light each floor is, without its darkest and lightest tenth. The dot is the middle. All seven floors sit in the same band. So his big shapes should be **darker** than that band and his bright parts **lighter**. Soft gray sits right inside it, which is why it disappears.

## Eight color sets

![[Archive/Media/Player 06/Colors.png|1100]]

One drawing, recolored. Every color is taken from the game's own palette. The small one in the corner is the same drawing at game size.

![[Archive/Media/Player 06/Colors on floors.png|1100]]

- **H1** has the best contrast on average, but only by a little. H1 to H7 all work.
- **H8** is the soft gray. Clearly the worst.
- **H5 and H7** use red, which the game also uses for enemy warnings.
- **H6** has the clearest hood, but the black hood from M3 is gone.
- The light edge around him is the one the game already draws. It is the same pale blue as H1.

The contrast number is the average color difference between him and the floor behind him. It leaves out the room's own lighting, so the real game can look a little different.

## My advice · H1

Black, white and gray never change. They do the work of keeping him visible. **The inside of the cloak is the only loud color.**

And that color could change. Each time he steals a power, the inside of the cloak takes the color of that kingdom. In Revenge it turns almost white.

![[Archive/Media/Player 06/Stolen powers.png|1100]]

*An idea, not a decision. The Fallen Keep is gray stone, so it still needs its own color. Red after the Cathedral has the same problem as H5.*

## Checklist

| Part | Where it stands |
| --- | --- |
| Hood, drawing look, moving cloak | **Picked** |
| Cloak shape | **Too heavy** here. Five lighter ones in [[Cloak 02]] |
| Body | **You asked for** M2's thickness. Is this thick enough? |
| Clothes | **You asked for** M3's design |
| Colors | Pick one of H1 to H8 |
| Cloak that changes color | Yes or no |
| Hair | White and spiky, as in M3 |
| Revenge | Still open in [[Revenge 01]] |
| Daggers | Waits for the weapon question. See [[Open questions]] |
| Front, side and back, then main moves | After your picks |

## Your picks

| | Keep | Drop, and why |
| --- | --- | --- |
| Body | | |
| Colors | | |
| Cloak that changes color | | |

## How these were made

The drawings are by Krea 2 on this computer, from `Concepts/tools/sketch_final_01.py` (N1 to N4). For the colors it drew him once with one loud color per part, [[Archive/Media/Player 06/Color key.png|like this]]. `recolor_06.py` then swaps each part for exact game colors, so a new color set takes about a second.
