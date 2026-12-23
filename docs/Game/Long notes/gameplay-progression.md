# Gameplay and progression

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Run loop]] · [[Dagger combo]] · [[Bestiary]]

Relentless Revenge is a roguelike about becoming powerful enough to tear through crowds. The opening should already feel fast. The player runs, dashes, and chains three dagger strikes against small packs. Later, the same inputs hit more enemies and create new ways to move through a fight.

See [Floor generation](floor-generation.md) for playable layout profiles and encounter budgets. The [concept book](../../Concept%20book.md) develops the story, player, creatures and interactions across 35 floors. [The Descent](the-descent.md) preserves the earlier 20-floor pitch.

## First playable progression

| Beat | What the player gets | What to look for |
| --- | --- | --- |
| Opening encounter | A quick three-hit combo, responsive input buffering, and a movement dash. | A player can chain attacks at speed and tell which swings connected. |
| First upgrade | A fourth attack that flips and lands with a circular hit around the player. | The player sometimes stays in range to finish a pack with the fourth swing. |
| First boss reward | The dash hits enemies along the route it actually travels. The boss demonstrates a related move. | The player starts lining up several targets before dashing. |
| Payoff | Replay the opening encounter and then fight a denser pack. | The player can feel how much faster they clear familiar enemies, and hits are still readable in a crowd. |

Use a fixed encounter and quick retry for this slice. Procedural floors can vary geometry and enemy groups while run structure controls when major rewards arrive. Give the player a suitable encounter immediately after each boss reward, and let them experience the power gain before raising enemy durability. A lingering damaging trail is a later variant that rewards placing a hazard where enemies will move.

See [What survives a run](unlocks.md) for playable upgrades, controls and further proposals. The proposal reserves damaging trail for the Brickmaker on floor 15 and gives lifetime dash milestones their own movement variants.

## Upgrades and evolutions

| Upgrade | Status | How it changes play |
| --- | --- | --- |
| **Flip finisher** | Playable. Unlocks at level 6. | Adds a fourth combo hit. The player flips in place and lands with a circular strike that hits enemies around them. |
| **Damaging dash** | Playable. Defeat Demon Slime on floor 5. | Damages each enemy once when the dash passes through or over them. Line up a pack to hit several enemies in one move. |
| **Chain Hook** | Playable. Defeat Bell Keeper on floor 5. | Dash, then attack toward a distant target to pull it into dagger range. Against a boss, pull yourself toward it. |
| **Flight** | Planned. Candidate for a later boss reward that evolves the dash. | Tap Space for the quick dash. Hold Space to flip into brief, steerable flight. The damaging dash upgrade carries over, so enemies you fly over also take damage. |
| **Damaging trail** | Later idea. | Leaves a short-lived hazard along the route, rewarding the player for leading enemies through the trail. It could also work with flight. |

### Flight prototype

The run starts with the normal dash. After the flight upgrade, holding Space extends that dash into flight with a takeoff flip based on the existing fourth-hit animation. Use the movement keys to steer and release Space to commit to landing. With the damaging dash upgrade, both the initial dash and the flight hit enemies along the route, once per enemy for the entire move. The grounded fourth-hit flip keeps its circular landing strike.

Test the upgrade on a wider gap and an encounter with a Flying Eye behind a melee pack. Look for routes the player could not take with a ground dash, while checking that a tap still feels right for a quick dodge. Exact flight time, turning speed, landing rules, and pass-over damage are open tuning decisions.

## How to represent the player

The player has an action state, combo timer, attack phases and a separate dash cooldown. Swing geometry and timings live in Rust. The model reads the attack phase for its pose. Combat dashes now count toward Footwork in the persistent profile. The table below describes the design plan.

| Data | Lifetime and owner | What it contains |
| --- | --- | --- |
| Run build | Player component, created at run start and carried across floors | Stable upgrade IDs and ranks where stacking is supported. |
| Resolved combat settings | Player component, rebuilt on spawn or when an upgrade is granted | Ordered combo steps, dash settings, and effect references. Resolve from the base definitions and the run build in a consistent order. |
| Action in progress | Player component, cleared on action end or run reset | Active action and phase, phase timer, combo position, buffered input and expiry, locked aim, and action-specific timing such as dash recharge. |
| Lifetime progress | Existing persistent statistics, plus an unlock record when needed | Lifetime counters and earned unlock IDs. Award each unlock once and persist it when granted. |

An attack or dash takes a snapshot of its resolved parameters at startup. An upgrade earned during a swing applies from the next action. A new run starts with an empty run build. The profile applies purchased ranks and the equipped dash style to the base settings before resolving run rewards.

Keep Bevy's app states for loading, menus, and gameplay. Use a typed ECS enum for the player action and its phase, moving phase timers into that runtime as the slice is implemented. Write explicit transitions for windup, active frames, recovery, dash, and return to movement. Give one system ownership of the action transition, including priority when dash and attack are pressed together. Keep the existing enemy state machines. The slice needs no new state-machine dependency.

Use separate attack and dash timings. Buffer one upcoming attack during the combo, consume it once at the next legal window, and expire it if unused. Tune recovery and dash cancellation in the fixed encounter. Keep movement and aim latched consistently for the active swing or dash.

## How to load and add abilities

1. Define the first powers in Rust with stable IDs and typed effects. The fourth swing appends a combo step. The dash reward adds a damage payload to the existing dash. Both are passive changes to familiar inputs.
2. Build each combo step from the same fields, including windup, active time, recovery, hit shape, damage scaling, and visual or sound cues. An attack spawns its hitbox using the resolved step. Track targets separately per swing so the same enemy can take damage from successive swings.
3. Sweep the upgraded dash over its actual movement after terrain clipping. Send hits through the existing damage path or a shared hit resolver extracted from it. Track targets for the whole dash so a dash can hit multiple enemies and each enemy takes damage once per dash. A lingering trail would need its own lifetime and repeat-hit rules.
4. Once tuning benefits from editing data separately, add ability definitions to the existing YAML manifest loading flow. Use tagged, typed effect definitions with stable reward IDs and validate referenced combo steps, effects, and asset IDs on load. YAML can configure damage, timing, swing shape, trail lifetime, and other supported behavior. A mechanic such as projectile reflection requires a new typed behavior and gameplay code.

A grant should go through one path whether it comes from XP, a boss, or a test room. That path checks eligibility and stacking, updates the run build, and rebuilds the resolved settings. Boss defeat has a separate completion path that grants the stolen power and XP once, then unlocks the exit.

## What to track and what the visuals read

- **Action started** records the accepted action, its execution ID, and its visual cue. Increment lifetime dashes once here, after the dash starts successfully. Input presses and cooldown failures do not count.
- **Damage applied** carries the attacker, target, attack kind or execution ID, amount actually removed from health, and critical flag. Use the existing hit flash, and drive hit sound and shake from confirmed damage. Group loud audio and camera shake per swing or dash when it hits a crowd, while flashing individual targets.
- **Enemy defeated** records the enemy and its source when available. Resolve the defeat once for rewards and counters. Handle bosses before despawn so their reward identity and position are available.
- **Upgrade granted** records the upgrade ID and resulting rank. Refresh persistent player accents from the resolved build. On action start, play the resolved sweep, trail, or sound for that move. Use the actual dash path for the trail.
- **Run ended** resets action state and run-owned powers when a new run starts. Count a death once when the run ends by death. Keep profile milestones and unlocks across runs.

Keep effect cues separate from damage rules. The fourth attack uses the attack pose system for the flip and draws a ring at the edge of its hit area on landing. A dash cue can choose its color and intensity from the build. For effects such as a damaging trail, use the same path and lifetime to drive gameplay and visuals so the visible effect communicates where damage can occur.

## Implementation order

1. Make a repeatable opening encounter with a quick reset. Record how often the combo drops, whether hits read clearly, and how long the pack takes to clear.
2. Make the existing three swings use shared combo-step data. Add input buffering, separate dash timing, and a way to grant the fourth swing in the test encounter. Verify chaining, expiry, and one hit per target per swing.
3. Add the damage dash through the same grant path. Verify that walls clip the dash and its hit area, that several enemies can be hit, and that each is hit once per dash. Add a matching trail cue and replay the opening pack.
4. Wire the boss-defeat reward and play the full sequence. Then connect lifetime counters and unlock eligibility once a second run can reliably start with the correct build and profile.

## Playing the first slice

Run `cargo run -- --combat-playtest` for the fixed Maw Crawler, Flying Eye, and Sporeling encounter. Use WASD to move, J or left click to attack, and Space to dash. F5 retries with the base loadout, even after defeat. F6 grants the fourth attack for the current attempt. In a normal run, the finisher unlocks at level 6. For a comparison, play one attempt with the three-hit combo, then retry and press F6 before engaging. The practice room uses fixed spawns and disables random crits and lifetime statistics. The Flying Eye aims and fires a straight shot, the Sporeling closes for body contact, and the Maw Crawler commits to a lunge.

The first slice implements the fixed encounter, buffered combo, independent dash timing, and fourth swing. For the persistent profile, rotating floor 5 boss and relic choices, play a normal run using the [progression controls](unlocks.md#playable-now).

## Enemy catalog

### Contact damage

Every monster deals some damage when its body touches the player, including ranged and support enemies. Contact damage is low for most enemies and moderate for enemies built to chase or body-block. Give the player a short recovery window after a contact hit so overlapping a pack cannot drain health every frame. When a lunge lands, use its attack damage for that impact and skip a separate body-contact hit. Every damaging touch should trigger the same player hit feedback as a projectile or a lunge.

Idle enemies walk short routes around their spawn points and pause between them. Once they notice the player, they switch to their combat role.

Start with these three roles and introduce them alone before mixing them. Tune exact damage, speed, and timing in the practice room.

| Enemy | Behavior | What the player can do |
| --- | --- | --- |
| **Flying Eye · Shooter** | Keeps some distance, briefly aims, then fires one straight, non-homing projectile. Pauses between shots. Body contact does low damage. | Step sideways past the shot, then close in during the pause. Decide whether to break off from a melee pack to take the Eye out first. |
| **Sporeling · Chaser** | Takes a direct route toward the player and tries to keep touching them. Small and quick to kill, especially in groups. Body contact is its main attack. | Keep moving, funnel a group into the same swing, or clear a path through before the pack closes in. |
| **Maw Crawler · Lunger** | Crouches, commits to a direction, then launches down that line. A missed lunge leaves it exposed. Normal body contact does light damage, and the lunge is a heavier hit. | Watch the crouch, step out of its line, then punish the recovery or use that opening to reach another enemy. |

### Later additions

| Role | Behavior | What it adds |
| --- | --- | --- |
| **Guard** | Moves slowly and braces against frontal hits. A clear windup opens into a short shove, then recovery. Moderate body contact. | Rewards getting around an enemy, using a clear opening, or crossing behind it with a dash. Introduce one at a time so packs still clear quickly. |
| **Ground controller** | Marks a small patch of floor before it erupts. Weak body contact and a long pause between casts. | Forces a change of position while leaving open routes. Pair with a few Chasers so the player has to decide where to lead them. |

### First encounter mixes

- **Two Chasers and one Shooter.** A compact pack that lets the player choose between clearing space and shutting down the next shot.
- **One Lunger and two Chasers.** The player learns to sidestep the launch while keeping a route through the pack.
- **Rematch after a power upgrade.** Reuse one of the first packs, then add more Chasers. Look for a noticeable increase in clear speed while the shot or lunge stays easy to read.

Keep the early roster small. Each enemy should create a different decision, and late-run power should come through in how quickly the player can deal with those same threats.
