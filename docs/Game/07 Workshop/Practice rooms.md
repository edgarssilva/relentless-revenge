[[00 Start here|Home]]  /  [[Combat tests]]    #playable

# Practice rooms

From the repository root, use `cargo run` for a normal run. Both practice modes skip random crits, relic offers, profile changes and lifetime statistics.

## Fixed encounter

`cargo run -- --combat-playtest`

A [[Maw Crawler]] with 135 HP, a [[Sporeling]] with 75 and a [[Flying Eye]] with 85. Press **F5** for the same fight, even after defeat.

## Playground

`cargo run -- --playground`

Automatic healing. Start on the Maw Crawler. **Q** once opens a full floor. **Q** twice from the start opens an empty practice room.

| Keys | Action |
| --- | --- |
| Q / E | Cycle 22 solo species, pack, empty room and full floor |
| [ / ] | Change depth. Hold Shift to step by five |
| R / F5 | Reroll a regular full floor / replay |
| C / T | Loop combo / cycle 1×, 0.5×, 0.25×, 0.1× |
| V / B / L | Select effect / replay / loop |
| H | Toggle guide |

## Power panel · both modes

- **P** pauses to edit powers. Heavy Landing selects Flip. **Enter** restarts with the selection. **P** again cancels.
- **F6** adds Flip. **1 / 2** add Backblast / Split Bell. **F5** discards temporary shortcuts and restores the applied selection.
- **Clear all → Enter** returns to the base build.

[[Visual controls]] · [[Controls and HUD]] · [[Bell Choir]]
