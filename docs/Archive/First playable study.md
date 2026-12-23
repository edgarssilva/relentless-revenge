> [!info] Archived · set aside, not current. See [[00 Start here|the current player]].

[[Concept book]]  /  [[From concept to playable]]  /  [[Practice rooms|Current tools]]    #history

# First playable study · the same gate twice

**Parked prototype plan** · Keep these measurements for later. The [[From concept to playable|current process]] starts with alternatives and owner feedback. No build is queued from this study.

**Can someone recognize a fight on 06, then use what nearly killed them on 05 to solve it differently?** Test the Keep, one falling platform and the flooded version of the same gate. Hold the layout, camera and enemy positions steady.

![[Game/Media/The Pit/Gate test.svg|1008]]

*Top view, local world coordinates.* The solid arrow uses Standard. The ticks show the three possible endpoints. The shaded wedge is a portion of the hook cone. Panel three is a separate setup. This diagram checks distances with stationary targets. It cannot establish how the fight feels.

## First record the working game

1. Start `cargo run -- --playground`. Use the pack for a quick comparison. **P** opens powers, **Enter** applies a selection and restarts. Begin with none, then repeat with just [[Damaging Dash]], then just [[Chain Hook]]. Use **F5** for the same setup. Record the first input, target and damage on each pass.
2. **Q** once from the starting Maw opens Full floor. Step with **[** and **]**. **Shift + ]** jumps five. Check 04, 05 and 06. Keep the floor-6 entrance lane intact. It can contain up to two Sporelings when the generator finds a clear line. A particular three-enemy formation is never guaranteed.
3. **F2** shows bounds. **F3** cycles resolutions. Capture at 640 × 360 and 480 × 270. Use **F4** to switch lightning off and **T** to slow the first hit. A run with a pillar blocking the line makes a useful control.

## Then build the comparison room

These placements require a new test fixture. Use a second room of [[Room generation|radius 4]], nine tiles across with the four corners clipped. One tile spans 10 units. Enter from the west and leave to the east along Y = 0. Keep that strip, the center and both approaches free of props. Disable visitors and extra pillars for these trials.

| Floor | Encounter | Question |
| --- | --- | --- |
| [[Keep study\|04 · Before]] | Kest at (−20, −20). Sporelings at (0, −20) and (10, −20). A Flying Eye at (30, 20). Start with three cuts and a movement dash. | Can the player see both caps and the distant line of fire while retreating? |
| [[Marked beasts\|05 · Theft]] | Force Breakjaw for one run and Hooktail for another. Show one clean charge or pull, expose the boss and let Kest take the same shape. | Can a player predict the new action before a tutorial appears? |
| [[Choir study\|06 · After]] | Duplicate 04 exactly. Change only the power. Then add water, then replace the Eye with a Conch and finally try the sluice. | Can they hit the pair or take the shooter, and can they still read both Conch shots? |

**Charge route** · Face +X with **D + S**, dash, turn back. Each cap center lies on the traveled segment at 20 or 30 units. At 30 starting damage the power deals 24 per target. A 75 HP Sporeling should survive with 51. A second hit on the same target during one dash fails the test.

**Hook route** · Face +Y with **D + W** and dash. Turn +X with **D + S** before attacking. The nearest eligible target must be over 13 and at most 75 units away with a clear line and a forward dot product of at least 0.9. The angle limit is about 25.84°. Once targets move, the two near bodies can spoil a late turn.

| Style | Cross endpoint | Turn endpoint | Shooter range | Off axis |
| --- | --- | --- | --- | --- |
| Sidestep | (13, −20) | (−20, 13) | 50.49 | 7.97° |
| Standard | (24, −20) | (−20, 24) | 50.16 | 4.57° |
| Long Stride | (37.2, −20) | (−20, 37.2) | 52.88 | 18.98° |

All six straight paths fit the clipped footprint. At those frozen positions only the shooter qualifies after the turn. Use **√(50² + (40 − distance)²)** for its range. Recheck with the chasers released and with a blocked sightline. The first swing spends the hook even if it misses.

## Four poses to block

![[Game/Media/The Pit/Gate poses.png|930]]

| Subject | Rest | Commit | Contact | Recovery |
| --- | --- | --- | --- | --- |
| Kest | Head down. Two clear tips. | Lower the shoulder into the first motion. | Let the red tails trail the leading blade. Keep both curved edges free of the body. | Brake on the front foot. Let the player turn immediately. |
| Crawler | Jaw closed, belly high. | Flatten for 0.55 s, fix direction, show the lower tusk. | Open the mouth and travel for up to 0.24 s. | Plant both front paws for 0.55 s. |
| Conch | Tubes dipped. | Both tubes level during the same 0.53 s windup. | Both fire together. Their different speeds separate the shots. | Tubes sag. Make sure the second shot stays visible past the recoil. |

Pose columns describe order. The different actions keep their own clocks. Test the transitions on the moving model in eight directions. Use this first drawing for motion only. Follow [[Kest]] for the current costume and [[Bloodthorn and Ashen]] for weapon shape and hand placement.

## Separate interaction test

Start a [[Maw Crawler]] at (4, 20) facing Kest at (16, 20). A side pier sits at (30, 20) with an exposed, nonblocking tooth centered at (20, 20). Give the tooth a trial hit radius of 3 units. Move Kest to (16, 8) during the 0.55 s crouch.

The lunge travels at most 44 × 0.24 = **10.56 units**. Its center ends at X = 14.56, leaving **5.44** to the tooth. That is inside the proposed 4.5 + 3 contact distance. Kest is at least 12 units off the line, outside the 4.5 + 3.5 hit distance. Put the trigger on the exposed point. A trigger at the pier center would be missed.

Once working, replace the pier with the [[Objects of the Pit|sluice]] in a separate wet pass. Keep the lever accessible. A single cut sends the wave across the side bay and stops grounded bodies before the far grate. An ignored, spent or absent mechanism must leave a route to the exit.

## Decide whether to proceed

- [ ] With no prompts, a fresh player recognizes the repeated gate and deliberately uses each stolen move on the intended target. Record the first wrong turn.
- [ ] All three styles work in motion. A failed hook, missed pier or spent sluice leaves a normal clear route. Retest a floor with no optional prop.
- [ ] At both resolutions, the jaw, first bolt, second bolt and both dagger tips stay visible through the wake and a hit flash. Repeat with color removed.
- [ ] Last hit grants the power and XP once. Skipping the fall, dying on the next floor and restarting preserve the correct profile and run state.

**Checked so far** · The coordinate and range calculations above, plus the existing Rust test suite. Live placement, new bosses, new assets, the mechanism and player observations remain open. Record them in [[From concept to playable#Record each playtest|the playtest log format]].

**Implementation references** · `src/floor.rs` for entrance packs, `src/map/map.rs` for tiles, `src/controller.rs` and `src/movement/mod.rs` for input, `src/player/dash.rs` for segment hits, `src/boss.rs` for hook eligibility and `src/enemy/state_machine.rs` for the lunge.
