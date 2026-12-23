[[00 Start here|Home]]  /  [[Source map]]    #reference

# Combat implementation

![[Game/Media/Combat/First.png|180]] ![[Game/Media/Combat/Third.png|180]] ![[Game/Media/Combat/Landing.png|180]]

## Follow a dagger hit

| Moment | What the game decides | File under `src/` |
| --- | --- | --- |
| Press | Choose the next [[Dagger combo\|cut]], lock facing and apply Ambush or Blood Price | `controller.rs` |
| Windup ends | Roll one critical for the whole swing. Apply [[Revenge]] and round damage once | `attack.rs` |
| Strike | Sweep a forward shape for cuts 1–3 or a circle for the [[Flip finisher\|flip]] | `attack.rs` |
| Contact | Skip repeat targets, subtract HP and credit actual damage. Check kills for [[Bell Choir\|bursts]] | `collision.rs` |
| Recovery | Allow walking. When recovery ends, consume a queued attack if available | `controller.rs` · `attack.rs` |

**Example** · A 30-damage critical at ×1.75 rounds to 53. If the target has 12 HP, only 12 count toward Rage.

## Follow a dash

[[Damaging Dash]] checks each segment the rogue actually travels. It includes the enemy’s body radius, checks the path for walls and remembers targets already hit. See `player/dash.rs`.

[[Combat tests]] · [[Combat feedback]] · [[Relics]] · [[XP and pickups]]
