# Extending the descent

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Room generation]] · [[Floor atlas]]

Edit [domains.yaml](../../../assets/domains.yaml) to add floors. A domain owns a range of depths and reserves its last floor for a boss. Its generation stages choose the layout and encounter budget. Enemy regions set the roster and palette independently.

## Add a domain

Append this example to the `domains` list after the Rotten Garden to add floors 36–45. It reuses two existing profiles and keeps the Garden roster unless you add another enemy region.

```yaml
  - name: "The Forgotten Citadel"
    floors: [36, 45]
    boss: "Demon Slime"
    boss_health: 4.8
    boss_damage: 2.5
    generation:
      - start: 36
        profile: galleries
        overrides:
          rooms: [5, 6]
          bridge_width: [3, 5]
          enemies_per_room: [7, 8]
      - start: 41
        profile: ramparts
        curve: EaseOut
        overrides:
          enemies_per_room: [8, 9]
```

Use a unique domain name and start immediately after the previous boss. The portal only opens onto a configured next floor. The first stage starts at the domain's first floor. Each following start is an absolute depth and ends the previous stage. In this example the stages cover 36–40 and 41–44, with a boss on 45. To add a phase without a boss, extend an existing domain and add a stage before its new end.

`boss_health` and `boss_damage` are required. They multiply the boss numbers in `assets/entities/enemies/bosses.yaml`. Every enemy region needs `health` and `damage` too, which multiply all creatures of that region. The shipped values are on [[Enemy stats#Deeper regions|Enemy stats]] and the reasons on [[Balance]].

## Tune a profile

Any field under `generation_profiles` can be overridden for a single stage. Define a new named profile when several stages share the same tuning.

| Field | How the generator uses it |
| --- | --- |
| `rooms` | First and last room-count targets, including the entrance and exit. Each must be at least two. |
| `enemies_per_room` | First and last targets for each room beyond the entrance. The cap is one enemy per three eligible spawn tiles. |
| `room_radius` | Inclusive random range per room, minimum two. Radius four makes a 9 × 9 room with clipped corners. |
| `bridge_width` | Inclusive random width in tiles. The widest crossing must fit on the smallest room's face, at most twice its radius minus one. |
| `bridge_length` | Inclusive random number of exposed rows between the room edges. |
| `turn_percent` | Chance to try a right-angle turn after the first crossing. Blocked routes try another direction. A trapped route regenerates straight. |
| `narrow_percent` | Chance per bridge to use a one-tile crossing regardless of the normal width range. Set to zero and keep minimum width above one to prevent these. |

The default `Linear` curve interpolates evenly between the targets. `EaseIn` changes slowly at first and `EaseOut` changes quickly at first. A single-floor stage uses its first target. Fractional targets use seeded rounding, so a target of 4.25 yields five about a quarter of the time. Individual runs can vary around the curve.

The entrance has at most one ordinary enemy, at least 38 world units from spawn. After a boss, a clear dash lane can instead host up to two Sporelings. Scheduled elites replace an existing spawn. Bridges and the centre paths leading onto them stay free of spawns.

## Verify changes

Run `cargo test --locked`. The layout test checks 64 seeds on every configured regular floor for connected tiles, reachable exits, bridge dimensions and overlaps. The game logs the depth and seed at generation. Use those with `floor_plan` and `generate_map` in a regression test to reproduce a layout with the same configuration.
