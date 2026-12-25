[[00 Start here|Home]]  /  [[Run loop]]    #playable

# XP and pickups

Ordinary enemies drop separate XP and coin pickups. They burst apart for 0.28 s, 5 to 7 units wide (it was about half), then fly to a living player within **44 units**, almost a quarter of the screen (it was 23). Uncollected drops disappear on a floor change.

**Jade is the color of XP.** Orbs, the line on top, his level and the words for a new level all use it. Red and blue are the blades, purple is Revenge and bosses, gold is money. All of it follows `rewards: experience` in `assets/colors.yaml`.

- **Three orbs per creature**, five when it gives 100 XP or more. They split the same XP as before.
- **They are pure energy**: a light core in a soft, flickering glow, with no outline. A black edge made them look like solid balls, and the first jade was too vibrant.
- **Gold is a spinning coin** in a soft gold light, without a dark outline. So shape tells them apart too. Other looks are in [[Coins 01]].
- What he just earned shows light on the XP line, then turns jade.

![[Media/XP orbs/Before and after.png|900]]

*Top left is before, the rest is now.*

The range is `MAGNET_RADIUS` in `src/pickup.rs`, the drawing is `src/rendering/orb.rs`.

**Boss reward** · 1,500 XP goes straight to the surviving player along with the [[Boss rotation|stolen power]].

| Reach level | Total XP | Extra XP |
| --- | --- | --- |
| 2 | 80 | 80 |
| 3 | 320 | 240 |
| 4 | 720 | 400 |
| 5 | 1,280 | 560 |
| **6 · [[Flip finisher\|Flip]]** | **2,000** | **720** |
| 7 | 2,880 | 880 |
| 10 | 6,480 | 1,360 |
| 20 | 28,880 | 2,960 |

## On level-up

- **+15 max HP**, and those 15 come full. Once [[Profile#Level healing|level healing]] is unlocked, he heals 35% of the new maximum instead.
- **+1.8 damage**. The fraction carries over, so every level adds 1 or 2.
- **+1 speed**.

**What you see** · Two jade ribbons wind into him for 0.6 seconds and light runs up his body. The top of the screen says the level and what you got. Picked in [[Level up 02]], drawn by `src/rendering/level_up.rs`.

**When the level also heals him** · A small wave of light runs out over the floor. It is only something to see.

![[Media/Level up 02/Calm.png|900]]

Thresholds are cumulative, `80 × level²`. Each level asks for 160 XP more than the last one, which works out to about **one level per floor for the whole run**. The numbers sit in `assets/entities/player/player.yaml`. Why they are like this is in [[Balance]].

The HUD shows the difference within the current level. Large grants can advance multiple levels over successive updates.

[[Enemy stats]] · [[Profile]] · [[Controls and HUD]]
