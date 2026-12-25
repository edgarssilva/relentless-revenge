[[00 Start here|Home]]  /  [[Items and evolutions]]  /  [[The two blades]]  /  [[UI system 01]]    #open

# Icons 01 · How powers and items look

> [!note] Parked
> Names and pictures wait until the story is settled. The game uses simple placeholders until then.

**25 December 2026.** Three picks: how a power looks, how an item looks, and how you see that something is rare. Nothing here is in the game yet.

![[Media/Icons-01/Effects.mp4]]

*Left, the three kinds of items. Right, a red and a blue power become a purple one.*

## Should they follow the blade colors?

**Powers yes, items no.**

| | Color | Shape | Moves like |
| --- | --- | --- | --- |
| **Red power** | Red and black | Diamond | Smoke rises |
| **Blue power** | Blue and white | Diamond | Lightning jumps |
| **Evolution** | Purple | Diamond with a second, open edge | Both |
| **Item** | Its own, like a real candle or jar | The thing itself | Floats, with a small glint |

- **A power comes from a blade**, so its color tells you what you are building.
- **An item belongs to nobody.** If a red item meant nothing, red would stop meaning "the red blade".
- **The shape says it too**, so it works without seeing colors.

## The first fifteen

![[Media/Icons-01/All.png|1200]]

Left is the drawing, right is how it looks in the game, 24 pixels big. Nine more powers and two evolutions still need one.

## 1 · Power

![[Media/Icons-01/Powers.png|1200]]

| | Good | Bad |
| --- | --- | --- |
| **Power 1 · Mark** | Calm, and already there | Some marks need the name to make sense |
| **Power 2 · Painted in the diamond** | You see what it does, and still which blade | More to draw |
| **Power 3 · Only the picture** | The most natural in the world | Looks too much like an item |

**My advice is Power 2.** The white marks stay for the pause list and the HUD, where a picture is only 10 pixels big.

### Steps of a power

![[Media/Icons-01/Power-tiers.png|900]]

- **Power** · a plain edge.
- **Stolen from a boss** · a small crown on top, the same crown that marks a boss floor. *Live Smoke is only an example here, the real ones are [[Damaging Dash]] and [[Chain Hook]].*
- **Evolution** · purple, with a second edge that moves.

## 2 · Item

![[Media/Icons-01/Items.png|1200]]

| | Good | Bad |
| --- | --- | --- |
| **Item 1 · The real thing** | Part of the world | Black ones get lost on dark floors |
| **Item 2 · With a pale edge** | Easy to see everywhere, and says "you can take this" | A bit less natural |
| **Item 3 · In a ring** | Very clear | Looks like a button, and the thing gets small |

**My advice is Item 2.**

## 3 · Rare

![[Media/Icons-01/Rarity.png|1200]]

| | Good | Bad |
| --- | --- | --- |
| **Rare 1 · More light** | You see it from far away, and no color is used twice | Two kinds side by side are closer than with colors |
| **Rare 2 · Colors** | Everyone knows it from other games | Blue, purple and gold already mean something here |
| **Rare 3 · Gems** | Exact | Small, and you have to count |

**My advice is Rare 1.**

| | What you see |
| --- | --- |
| **Common** | A small glint now and then |
| **Rare** | Light on the floor and a short ray |
| **Very rare** | A tall ray, with dust rising in it |

## On other floors

![[Media/Icons-01/Floors.png|1200]]

## Rules that come with it

Mine, so say if one is wrong.

1. **One clear shape each.** You should know it with all the color gone.
2. **Three sizes.** 24 pixels on the floor, about 20 in a diamond, and a 10 pixel white mark in lists.
3. **Only colors from the game.** Items never get a red, blue or purple edge.
4. **Calm by default.** Only an evolution makes a ring on the floor, and nothing makes the screen flash.
5. **When you take it**, a power flies into its blade. An item goes into his cloak.
6. **A downside is written out** in the line under the name, like "Double damage, half health".

## Your picks

| | Options | My advice | You |
| --- | --- | --- | --- |
| Power | 1, 2, 3 | 2 | |
| Item | 1, 2, 3 | 2 | |
| Rare | 1, 2, 3 | 1 | |
| Drawings you don't like | Any of the fifteen | | |

> [!note]- How it was made
> Krea 2 on this computer drew each thing big (`draw.py`), `pixels.py` turned it into game pixels, and `sheets.py` and `film.py` put them over real screenshots of the game. All four are in `Concepts/tools/icons`. The tries sit in `~/.cache/rr-icons`, the finished drawings in `Media/Icons-01/Drawn`. The effects in the film are drawn over a screenshot, they are not the game itself.
