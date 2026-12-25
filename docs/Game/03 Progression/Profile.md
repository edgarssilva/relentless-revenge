[[00 Start here|Home]]  /  [[Run loop]]    #playable

# Profile

Coins bank as you collect them. Spend them after defeat or victory. Click a row or use its number key. **New run** or **F5** carries your choices forward.

| Key | Upgrade | Per rank | Ten ranks |
| --- | --- | --- | --- |
| 1 | Dagger damage | +4% | +40% |
| 2 | Max health | +5% | +50% |

Each track costs **100 → 140 → 200 → 270 → 380 → 540 → 750 → 1,050 → 1,480 → 2,070** gold. Total per track **6,980**. Reaching floor 5 pays for about four ranks, the last ones take a whole good run. Bonuses use the base stat and round to the nearest whole point.

## Footwork

At **50 combat dashes**, both alternate styles unlock. Press **3** on results to cycle Standard → Sidestep → Long Stride. See [[Dash]] for distances and recharge.

- One accepted dash near a living enemy counts once.
- The check uses **46 units** for ordinary enemies and **85** for bosses.
- Failed inputs, empty rooms and practice modes contribute nothing.

## Level healing

**Mission** · Gain **20 levels**, counted over all runs, also the ones he loses. From then on every new level heals 35% of his max health, and a small wave of light shows it.

- It works from the level that unlocks it. The top of the screen says "Levels heal you now".
- The end of a run shows how far he is, like 9/20.
- Before that a level only fills the 15 HP it adds. Bosses still heal him.
- The 20 is `HEALING_LEVELS` in `progression.rs`, the 35% is `level_heal` in `player.yaml`.

## Save files

The OS data folder contains `relentless_revenge/progression.json` for money, ranks, dashes, levels, style and boss wins. Legacy statistics use `statistic.bin`. Quitting ends the active run.

**Planned** · a shop with fewer, bigger steps and more missions, in [[Items and evolutions]].

[[Balance]] · [[Boss rotation]] · [[Progression ideas]] · [[Source map]]
