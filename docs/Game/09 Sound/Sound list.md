[[00 Start here|Home]]  /  [[Sound direction]]    #concept

# Sound list

Checked against the code on 23 December 2026. **Nothing plays in the game yet.** Bevy already comes with sound and reads `.ogg`, so no new library is needed to start.

## Layers of one attack

Each one is its own file, started on its own, so they overlap. More in [[Sound 02]].

| Layer | Trigger in the code | Changes with |
| --- | --- | --- |
| Before | The windup starts, `ChargePhase` | |
| Swing | About 0.09 s before the windup ends | Hand, Revenge |
| Contact | `HitFlash` added to an enemy | What the enemy is made of, critical |
| Aftermath | Same moment, 0.02 to 0.07 s later | What the enemy is made of |
| Kill | `EnemyKilledMessage` | What the enemy is made of |

**Kinds of body** · shell, soft, stone, metal, ghost. Only shell and soft have drafts.

## First · him

| Sound | Takes | When | Trigger in the code | Draft |
| --- | --- | --- | --- | --- |
| Slash, right, left, both | 3 each | Just before the cut | End of `ChargePhase`, the combo step says which hit | [[Sound 02]] |
| Flip in the air | 2 | He leaps | `charge_phase_system`, flip step | [[Sound 01]] |
| Flip landing | 2 | He lands | `CircularStrike` added | [[Sound 01]] |
| Hit on a creature | 4 | Damage lands | `HitFlash` added to an enemy | [[Sound 02]] |
| Critical hit | 2 | Same, stronger | `HitFlash.critical` | |
| Dash | 3 | Space | `src/controller.rs`, where the state turns to `Dashing` | [[Sound 01]] |
| Hurt | 3 | He loses health | `PlayerHit` | [[Sound 01]] |
| Death | 1 | Run ends | To be found | |
| Tired breath | 4 | Standing still | Idle state, slow timer | |

## Then · Revenge

| Sound | When | Trigger in the code | Draft |
| --- | --- | --- | --- |
| Nearly full | Just before it starts | `NEAR_REVENGE`, already used by the screen border | |
| Start | Time stops for 0.12 s | `Revenge.active` turns on | [[Sound 01]] |
| While active | Loop | Same | |
| End | Power runs out | `Revenge.active` turns off | |

## After · the Pit

| Sound | Trigger in the code |
| --- | --- |
| Enemy warning, one per kind of attack | Each enemy's windup |
| Enemy death | `EnemyKilledMessage` |
| Boss beaten | `BossDefeated` |
| Pickup | `src/pickup.rs` |
| Level up | `PlayerLevelUp` |
| Portal and fall | `BeginDescent` |
| Landing on a new floor | `Landing`, has a `heavy` flag |
| Air of each region, seven loops | The floor's region |
| Menu move and confirm | `src/progression/menu.rs` |

[[Combat feedback|What you see at the same moments]] · [[Dagger combo|Combo timing]]
