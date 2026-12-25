[[00 Start here|Home]]  /  [[Run loop]]    #playable

# Balance

**Rule** · A number only matters when it changes how many hits something takes. Enemies jump in strength when a region starts, then the player catches up inside it.

Changed on 24 December 2026. The [[Balance bot]] played about 580 runs in all. The last 144 compare old and new.

| 36 runs per box, same bot | Before | Now |
| --- | --- | --- |
| Middle run, new save | floor 14 | floor 20 |
| Middle run, full shop | floor 17 | floor 25 |
| Best run, full shop | floor 22 | beat floor 35, 2 of 36 |
| Most runs ending on one floor, new save | 12 on floor 14 | 7 on floor 20, a boss |
| Length of a middle run, new save | 6 min | 12 min |

*"New save" is four runs in a row, spending gold in between. "Full shop" was five ranks before and is ten now.*

## What was wrong

- **Levels ran out.** Each one cost 1.5 times the last, and levels were almost the only healing. Around floor 12 both stopped, so most runs died at 14 or 18.
- **Damage did not grow.** The 3% per level rounded down to zero until 34 damage, and he starts at 30.
- **Deep floors were not harder.** Every species and boss kept the same HP and damage at any depth.
- **Three relics by floor 7**, then nothing new for 28 floors.
- **The shop was empty after two or three runs.**

## How it works now

| Part | Rule | Where to change it |
| --- | --- | --- |
| [[XP and pickups\|Levels]] | About one per floor, all run long. +15 HP, +1.8 damage, +1 speed, heal 35% once [[Profile#Level healing\|unlocked]] | `player.yaml` · `xp_curve`, `level_…` |
| [[Enemy stats#Deeper regions\|Enemies]] | Stronger per region. About 2 hits to kill at the end of the Choir, 2.5 when the Kiln starts | `domains.yaml` · `health`, `damage` |
| [[Demon Slime\|Bosses]] | About 10 seconds of fighting each. Stronger each time | `bosses.yaml`, then `boss_health`, `boss_damage` in `domains.yaml` |
| [[Boss rotation\|Healing at bosses]] | 30% on arrival, everything after the win | `floor.rs` · `BOSS_REST` |
| [[Relics]] | End of floors 1, 3, 6, 8, 11, 15, then one per repeated boss | `floor.rs` · `RELIC_FLOORS` |
| [[Profile\|Shop]] | Ten ranks per track, 13,960 gold in total | `progression.rs` · `PRICES`, `BLADES`, `HIDE` |
| [[Revenge\|Rage]] and screen shake | Count full hits, not damage, so they feel the same at every level | `stats.rs` · `helper.rs` |
| [[Room generation\|Bridges]] | About a third shorter, so the next platform is usually on screen | `domains.yaml` · `bridge_length` |

The YAML files are in `assets/`, the Rust files in `src/`.

**Fixed on the way** · Enemies could be knocked off the stone, out of reach, and the exit never opened. Now they stop at the edge. A whole fan of bolts at point-blank range hurts once, not five times.

## Where the ideas come from

- [Risk of Rain 2](https://riskofrain2.wiki.gg/wiki/Difficulty) · Player and enemy grow by the same kind of steps. The items break the tie.
- [Vampire Survivors](https://vampire.survivors.wiki/w/Level_up) · Every level asks for a fixed bit more XP, so levels keep coming.
- [Dead Cells](https://deadcells.wiki.gg/wiki/Stats) · Damage upgrades multiply each other, health gives less and less.
- [Numbers and hits to kill](https://www.escapistmagazine.com/roguelites-items-power-scale-game-development-vampire-survivors/) · Growth means nothing if enemies grow exactly with you.
- [Slay the Spire](https://gamedeveloper.com/design/how-i-slay-the-spire-i-s-devs-use-data-to-balance-their-roguelike-deck-builder) · Use data from real runs, but data alone is not enough.

## Still open

- **Smoke makes it far too easy.** A dash breaks any cut now, and [[Smoke]] is in. The bot won **20 of 29** games with both, before it was 9 of 72. The test was stopped early at its time limit, and it ran on the version before the flip on letting go. **Being easy is fine for now** (decided on 25 December 2026). The smoke felt too short, so it lasts 3 s now and recharges in 18 s, before it was 1.5 s and 10 s. Look at it again when the other numbers are done.
- **Healing on a level is a mission now**, see [[Profile#Level healing]]. The bot played 15 new saves each way on 25 December 2026. Without the healing the middle first run ends on floor 12, with it on floor 35. Nearly everyone unlocks it during run two, and then 12 of 15 reach floor 35 in that run. So the start is a real fight now, but after the unlock it is still as easy as before, because of the smoke. The bot was stopped before its last runs.
- **Is "closer" the platforms?** Bridges are shorter. The fall between floors still takes 3 to 5 seconds, see [[Portal and descent]].
- **The bot is not a person.** Your own runs decide.

[[Balance bot]] · [[Progression ideas]] · [[Encounter rules]] · [[Floor atlas]]
