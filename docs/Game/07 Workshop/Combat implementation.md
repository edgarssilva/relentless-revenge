[[00 Start here|Home]]  /  [[Source map]]    #reference

# Combat implementation

![[Game/Media/Combat/First.png|180]] ![[Game/Media/Combat/Third.png|180]] ![[Game/Media/Combat/Landing.png|180]]

## Follow a dagger hit

| Moment | What the game decides | File under `src/` |
| --- | --- | --- |
| Press | Choose the next [[Dagger combo\|cut]], lock facing and apply Ambush or Blood Price | `controller.rs` |
| Windup ends | Roll one critical for the whole swing. Apply [[Revenge]] and round damage once | `attack.rs` |
| Strike | Sweep a forward shape for cuts 1–3 or a circle for the [[Flip finisher\|flip]] | `attack.rs` |
| Contact | Skip repeat targets, subtract HP and credit actual damage to the Rage side of the blade that hit. Check kills for [[Bell Choir\|bursts]] | `collision.rs` |
| Recovery | Allow walking. When recovery ends, consume a queued attack if available | `controller.rs` · `attack.rs` |

**Example** · A 30-damage critical at ×1.75 rounds to 53. If the target has 12 HP, only 12 count toward Rage. That is 12 of his 30 basic damage, so 0.9 Rage instead of 2.25.

## Which blade hit

`DaggerSwing::blade()` in `attack.rs` answers it: cut 1 is `Red`, cut 2 is `Blue`, cut 3 and the flip are `Both`. Dash hits are `Blue`. Damage without a swing, such as a relic burst, counts as `Both`.

`Revenge` in `stats.rs` keeps the whole amount and how much of it is red. `Revenge::record` adds a hit. `meet` is the place where the sides touched. The closer that is to the middle, the longer Revenge lasts, up to 35% more. Hits during Revenge fill the bar too. `FRESH` and `TIRING` decide when the drain starts to speed up and how fast. See [[The two blades]].

## Follow a dash

[[Damaging Dash]] checks each segment the rogue actually travels. It includes the enemy’s body radius, checks the path for walls and remembers targets already hit. See `player/dash.rs`.

Every hit sends a `BoltStrike` with a short wait, so the bolts fall one after another. The smoke is separate and follows every dash, see `rendering/smoke.rs`.

[[Combat tests]] · [[Combat feedback]] · [[Relics]] · [[XP and pickups]]
