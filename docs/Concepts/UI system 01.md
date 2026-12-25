[[00 Start here|Home]]  /  [[UI 03|The HUD, done]]  /  [[UI 01|HUD references]]  /  [[The two blades]]  /  [[Controls and HUD]]    #open

# UI system 01 · Four choices

**24 December 2026.** The HUD is done. Everything else is not: pause, end of a run, picking a power, messages. This round picks the four things all of those screens will share.

> [!warning] Still your pick
> You said to build my suggestion for now, so **Frame 3, Mark 1, Letters 2 and Pick 1 are in the game**. That is a stand-in to play with, not a decision. Frame, Mark and Pick below are still open. The letters are decided in [[UI system 02]].

## 0 · In the game for now

![[Media/UI system 01/In game, paused.png|1200]]

![[Media/UI system 01/In game, a power.png|1200]]

![[Media/UI system 01/In game, defeated.png|1200]]

![[Media/UI system 01/In game, a boss.png|1200]]

- **Pause** · mist from both sides, he stays visible. Left is what you can do, right is your run.
- **The end of a run** · the same screen, with the upgrades you can buy. It ignores your keys for the first 0.8 seconds, so you can't buy something by accident while still fighting.
- **Taking a power** · on floors 1, 3, 6, 8, 11 and 15 three pieces fly out of the portal once it opens. Walk into one. **The portal stays shut until you take one**, so you can't miss it. You get as many as before.
- **Names in old script** · floors, bosses, levels and powers.
- **Small text** is now twice as big, and **t** and **k** are fixed.
- **Each blade has its own shape too** · red smokes and cuts down, blue sparks and cuts up. Which blade owns which power is my guess, see the list on [[Relics]].

**Not built yet** · a settings screen, a title screen and playing with a controller.

**Look at this while you play** · Is walking into a piece clear without being told? Is the mist too dark at the sides?

**How to answer** · One code per part, for example *"Frame 3, Mark 1, Letters 2, Pick 1"*. Mixing is fine.

## 1 · How it was

![[Media/UI system 01/Today.png|1100]]

- **It was tiny.** The menu was 22% of your screen's width. The small lines are about 12 pixels tall on your screen, and Microsoft's minimum works out to 24 there.
- **Two letters are broken.** The small **t** looks like a **c**, and the **k** like an **x**.
- **The colors mean nothing.** Teal and lilac are only used here, and neither belongs to a blade.
- **It shows things you can't use.** Pause lists upgrades you can only buy after a run.

## 2 · What other games do

![[Media/References/UI/Menus, picking a power.jpg|1100]]

![[Media/References/UI/Menus, lists and shops.jpg|1100]]

| What | Who | For us |
| --- | --- | --- |
| **The one you are on gets the color**, the rest go dark or gray | UI 53, UI 54, UI 55 | Yes, on every screen |
| **Color says what kind it is** | UI 53, UI 56, UI 59 | Red, blue or purple, by blade |
| **Keys always in the same place**, at the bottom | UI 55, UI 59, UI 61, UI 63 | Yes |
| **One slanted line does all the styling** | UI 62 Dead Estate, also a pixel roguelike seen from this angle | Frame 2 |
| **A brush behind a new power's name** | UI 58 Neon Abyss | Mark 4 |
| **Boxes in boxes in boxes** | UI 64 | A warning. Clear, but heavy |

The makers of Beastieball picked **one shape and one angle for the whole UI and never broke it**. That is what these four choices are for.

## 3 · Frame · What a menu is made of

![[Media/UI system 01/Frames.png|1200]]

| | Idea | Good | Bad |
| --- | --- | --- | --- |
| **Frame 1 · Nothing** | The game goes dark, words on top | Closest to the HUD | Little character. Busy floors show through |
| **Frame 2 · Cut in two** | One black slab, sliced by both blades | Strong, easy to read, opens with a cut | Hides him. A box, after a HUD with none |
| **Frame 3 · Mist** | Your screen border grows inward, red from the left, blue from the right | Same thing as the border you loved. He stays visible | Little room for long lists |
| **Frame 4 · War banner** | Two torn cloths hang down | The same cloth as his cape | Has to be drawn by hand to look good. This is a rough one |

## 4 · Mark · Where you are

![[Media/UI system 01/Marks.png|1000]]

| | Good | Bad |
| --- | --- | --- |
| **Mark 1 · Two cuts** | His blades in every menu. Can slash when you press | Needs room on both sides |
| **Mark 2 · The Rage line** | Quiet, already yours | Could look like a bar that fills |
| **Mark 3 · Floor gem** | Same as the floors on the right | The plainest |
| **Mark 4 · Brush** | Impossible to miss | The loudest. White pulls the eye |

## 5 · Letters

**25 December** · You called the old script titles weird. You picked new letters in [[UI system 02]], and those are in the game.

![[Media/UI system 01/Letters.png|1000]]

| | Good | Bad |
| --- | --- | --- |
| **Letters 1 · Yours, repaired** | Nothing new to learn, only **t** and **k** redrawn | Thin, no character in titles |
| **Letters 2 · Old script titles** | A king, a prison and a curse in one word. Small text stays easy | Only works for short, big names |
| **Letters 3 · Heavy** | The easiest pixel letters to read | Feels sporty. Takes the most room |
| **Letters 4 · Smooth** | Sharpest, best for long text | Not pixels, next to a world that is |

All new letters are free to use in a game you sell (Open Font License).

## 6 · Pick · Taking a power

This is the question still open from [[UI 02#4 · Should the fight stop?|UI 02]], now with the blade colors.

![[Media/UI system 01/Picks.png|1200]]

| | Good | Bad |
| --- | --- | --- |
| **Pick 1 · Pieces at the portal** | No menu. You walk into one, the fight is already over | Only room for one short line |
| **Pick 2 · Three cards** | The clearest, everyone knows it | Every other roguelike has it |
| **Pick 3 · Three rows** | Room for longer text, you still see the game | Feels like a menu |
| **Pick 4 · Red side or blue side** | The core idea as a choice: which blade do you feed? | Two options instead of three. Needs enough powers on both sides |

## My advice

Not decided. **Frame 3, Mark 1, Letters 2, Pick 1**, together:

![[Media/UI system 01/My mix.png|1200]]

The mist is already yours, the two cuts carry the blades into every menu, and the script gives the big names a voice.

## Rules that come with it

Mine, so say if one is wrong. They hold for any mix.

1. **One pixel size.** Menus are drawn on the same 640 × 360 grid as the world, so they grow with the screen.
2. **Black and white do the work.** Red, blue and purple only say which blade. Gold is only money and finished floors. Teal and lilac go.
3. **Never color alone.** Each blade also needs its own shape, so color-blind players can tell them apart.
4. **Works without a mouse.** Arrows or a stick reach everything, and Esc always goes back.
5. **Quiet by default.** Only the thing you are on is bright.

## Your picks

| | You said |
| --- | --- |
| Frame | |
| Mark | |
| Letters | Decided in [[UI system 02]] |
| Pick | |

**Next** · When you pick something else, only that part changes in the game. After that come settings and a title screen.

## Should we use Bevy's own UI parts?

**Decided 25 December: not now.** Bevy 0.20 has sliders, checkboxes, tabs and scrolling without a look of their own, which we could paint our way. Our menus are only short lists, so it would be a rewrite you never see.

- **When** · with the settings screen. Try its slider there first, and use more only if that goes well. It can also help with a controller and the mobile version.
- **Not Feathers** · that is Bevy's ready-made style, meant for editors and tools, not for games.
- **Switching stays easy** · what a menu says is in `src/progression/menu.rs`, how it looks is in `src/rendering/hud/menu.rs`.

## Sources

[Beastieball's UI](https://gamedeveloper.com/art/deep-dive-developing-a-clear-and-consistent-visual-language-in-the-ui-of-beastieball) · [Sunless Skies' redesign](https://gamedeveloper.com/design/reading-by-gaslight-a-look-inside-sunless-skies-ui-redesign) · Microsoft on [text size](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/101), [contrast](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/102) and [moving through menus](https://learn.microsoft.com/en-us/gaming/accessibility/xbox-accessibility-guidelines/112)

> [!note]- How it was made
> The options are drawn by `Concepts/tools/ui system/options.py` over real screenshots, taken with `shot.sh` from a copy of the game in `~/.cache/rr-ui-system`. The powers, stats and menu rows in the drawings are examples. The pictures under 0 are the real game. "Settings", "Powers" and "Give up" do not exist yet. The letters sit in `assets/letters` as text files, where one can be fixed by hand. Which blade owns which power comes from [[The two blades#Which blade does what]], and Heavy Landing is purple because the flip is. The screenshots of other games stay on this machine, `references.py` in the same folder fetches them again.
