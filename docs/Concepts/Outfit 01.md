[[00 Start here|Home]]  /  [[Parts 01|Next round]]  /  [[Revenge 03]]  /  [[Hood 01]]  /  [[How studios do it]]  /  [[Concept book|Path so far]]    #open

# Outfit 01 · Hood, cloth and first colors

**22 December 2026 · You asked for** the same clothes with the hood on and off, different cloth details, first colors, and simple things that work as pixel art. The ribbons wait for their own round.

**How** · The studio steps. One body stays frozen, one thing changes at a time, and everything is checked small on the real floors. The pixel pictures are quick conversions at his size on a 1280 × 720 screen, not final sprites.

## 1 · Hood on or off

![[Media/Outfit 01/Hood side by side.png|1100]]

- **J1** · Hood off. You see the face and the eyes
- **J2** · Hood on, same clothes. Quieter, and the eyes stay hidden
- **J3** · Hood on, with the older sash and wraps

Small, the gray hood and gray cloak melt into one shape. The hood needs its own shade.

## 2 · Cloth details, one change each

![[Media/Outfit 01/Cloth.png|1100]]

![[Media/Outfit 01/Cloth in pixels.png|1100]]

| | Small, on the floor |
| --- | --- |
| **L1** Plain | Clear, but a bit empty |
| **L2** Pale sash | Reads well. The tails are as pale as the blade next to them, so the sash wants its own color |
| **L3** Pale wraps, black shoe | The lines vanish, the pale arm stays. The black shoe grounds him |
| **L4** Torn half coat | Weakest. Dark on dark, and it hides the legs |
| **L5** One wide sleeve | Sleeve and blade become one pale lump |
| **L6** Dark cloak, pale inside | Reads well. The pale flash would show when he turns |
| **L7** Strips of many banners | Reads, and tells the story. Busy |
| **L8** Pale hood, dark cloak | Clearest. You find his head at once |

**What works small** · big blocks of light next to dark. **What doesn't** · thin lines, stitches, dark on dark.

## 3 · First colors

All on **J3**, so only the color changes. Every color is already in the game's palette.

![[Media/Outfit 01/Colors.png|1100]]

![[Media/Outfit 01/Colors on floors.png|1100]]

| | For | Against |
| --- | --- | --- |
| **B1** Ink and ice | Closest to the ink drawings | The gray cloak fades into pale stone |
| **B2** Ice cloak | Easy to see on every floor | Uses up the Revenge color all the time |
| **B3** Midnight blue | Calm, a classic thief | Fades on the dark and the blue floors |
| **B4** Storm violet | Feels like stolen power | Fades on the darkest floor |
| **B5** Sea green | Bright hood, dark cloak | The cloak fades on some stone |
| **B6** Blood red | Strongest color | Red is the enemy warning color, and the hood fades |
| **B7** Bone white | Easy to see on every floor. Light head, dark feet | Bright for a thief |
| **B8** Stolen banners | Tells his story | Busy. Two colors would be better than five |

"Fades" was measured on all seven floors, by how much of the floor around him has nearly the same color.

## My advice

- **Hood on for normal play, off for Revenge**, with the same clothes in both.
- **L8's pale hood, L3's wraps and black shoe, and a colored sash.**
- **B7.** It is the easiest to see, stays close to the ink look, and leaves ice blue free for Revenge.

## Your pick

| | Keep | Drop, and why |
| --- | --- | --- |
| Hood, J1 to J3 | | |
| Cloth, L1 to L8, you can mix | | |
| Colors, B1 to B8 | | |

## How these were made

`Concepts/tools/outfit_12.py` lays each cloth over the finished hooded drawing and Krea 2 inks it lightly. `color_12.py` lays flat colors under the ink and builds the sheets. `floor_colors_12.py` measures the colors against the floors.
