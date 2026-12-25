# What survives a run

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Profile]] · [[Relics]] · [[Boss rotation]] · [[Progression ideas]]

## Playable now

Start a normal game with `cargo run`. The fixed `--combat-playtest` room skips all profile changes and relic offers.

- **Clearing floors 1, 3, 6, 8, 11 and 15** brings three unowned relics out of the portal. Walk into one, or press **1**, **2** or **3**. The portal waits until one is taken. Hold **Tab** to inspect your build. Long Blades extends reach, Quick Hands shortens windup and recovery, Cleave widens strike three, Ambush doubles the first swing after a dash and Blood Price boosts dagger damage below half health.
- **Loose Spring** gives you two dash charges that refill one at a time. Press Space again after the first dash ends to change direction or escape.
- **Echoing Steel** repeats the third cut in place after 0.32 seconds for half damage, rounded up. Long Blades and Cleave also enlarge the ice-blue phantom cut.
- **Heavy Landing** pulls ordinary enemies within 50 units toward the fourth strike during windup. Bosses stay put. Normal runs only offer this relic once the flip is unlocked.
- **Backblast** hits enemies within 24 units of your starting position for 75% of dagger damage, including active Revenge. Let enemies crowd around you before dashing away.
- **Split Bell** makes dagger and flip kills burst for one base dagger hit within 32 units. Target the weakest enemy in a group first.
- **Bell Choir** comes from the next elite once he has both relics. Backblast and bell kills also burst. Each enemy can ring once. The movement damage from Demon Slime stays separate.
- **Floors 3 and 4** reveal the floor 5 boss on the HUD. Demon Slime always appears until its first defeat. After that, each new run has an equal chance of either boss. Demon Slime grants damaging dash. The ice-colored Bell Keeper uses the slime model and replaces the projectile spread with a pull. Its Chain Hook pulls the closest enemy in front of you on the first swing after dashing. Against bosses it pulls you instead. A miss spends the hook.
- **Esc** pauses the game. Review permanent upgrades, resume with Esc or click Resume. Quitting to desktop asks for confirmation and ends the current run.
- **After defeat or victory**, click an upgrade or press **1** for damage or **2** for health. Each stat has ten ranks, from 100 to 2,070 coins. At 50 combat dashes, **3** cycles between Standard, Sidestep and Long Stride. Both styles unlock together in this prototype. Dashes count once at startup within a living enemy’s notice range.
- **New run** or **F5** starts over from the results screen with your purchases, style and unspent coins. Relics and stolen powers expire. The game stores the profile in `relentless_revenge/progression.json` in the OS data directory, beside the legacy statistics file. The current final encounter is Demon Slime on floor 35.

### Power Lab

Run `cargo run -- --combat-playtest` and press **P** to pause and open the panel. Click any combination of powers. Heavy Landing selects Flip Finisher automatically. Press **Enter** or click **Restart with selection** to retry the same encounter. Press **P** again to cancel. **F5** replays the last applied selection. Use **Clear all** and **Enter** for an unmodified run.

Try Heavy Landing with Split Bell. Pull a pack together on the fourth swing and let the first kill damage the rest. Add Backblast and Bell Choir and dash out.

### Quick shortcuts

In the fixed room, press **1** for Backblast, **2** for Split Bell, then **3** for Bell Choir. Press **F5** to discard shortcut additions. Try wounding the front of a pack, drawing the others close and dashing out. Amber rings show each burst. Compare the same pull with just one relic.

## Design proposals

The sections below describe the wider plan for [Relentless Revenge](gameplay-progression.md). All numbers are starting points for playtesting.

On the death screen, show three things the player cares about. For example, **84 coins banked**, **997 / 1,000 combat dashes**, and **Lost this run · Bell Choir rang 36 times**. Let them buy a rank, change their fighting style and retry from there.

## 1. Spend coins between runs

Bank collected coins immediately. Keep unspent coins and purchased ranks through death and victory. Use the existing coin drops so even a short first attempt pays for something. The first rank costs about one early floor of pickups and each next one 35 to 45% more. See [[Profile]] for the real prices. Allow a full refund between runs while tuning.

| Purchase | Per rank | Maximum |
| --- | --- | --- |
| Honed Daggers · **in the game** | +4% dagger damage, including the flip | 10 ranks, +40% |
| Tough Hide · **in the game** | +5% starting and maximum health | 10 ranks, +50% |
| Light Feet | +2% walking speed | 3 ranks, +6% |
| Keen Eye | +1 percentage point of critical chance | 5 ranks, +5 points |
| Long Reach | +15% pickup radius for coins and XP | 4 ranks, +60% |
| Second Thoughts | Reroll all three temporary reward choices once per run | 2 ranks, 2 rerolls |

Add ranks against base values. Check that a fresh profile can beat Demon Slime and a fully upgraded one still needs to dodge. Keep extra dashes, revives and effects that spread between enemies for individual runs.

## 2. Earn fighting styles through missions

Track missions across normal runs, including failed attempts. Count successful actions while enemies are engaged. Ignore practice, empty rooms and rejected inputs. Show progress after each floor. Give an early choice so players learn the system well before dash 1,000.

At each milestone, permanently learn one of the two styles. Learn the other by completing the follow-up with the first equipped. Offer free swaps between runs, including the original move. Equip one style per row. Each works from the start of the next run.

| Mission | Pick one | Follow-up for the other |
| --- | --- | --- |
| **Footwork** · Dash 50 times | **Sidestep** travels 25% less distance and recharges 20% faster. **Long Stride** travels 30% farther and recharges 15% slower. | Clear 5 combat floors with the style equipped. |
| **Knife Work** · Land the third strike 100 times | **Fan Cut** widens the third swing but shortens its reach. **Skewer** turns it into a narrow thrust that reaches through a line of enemies. | Hit two enemies with one third strike 20 times. |
| **Crowd Control** · Hit three enemies in one swing 30 times | **Gather** pulls enemies slightly inward on the first hit. **Make Room** pushes them farther away on the third. Neither moves bosses. | Defeat 100 enemies with dagger strikes. |
| **Thousand Steps** · Dash 1,000 times | **Recall** lets you tap dash again within 0.6 seconds to retrace your path. **Crosscut** lets you steer one sharp turn halfway through a dash, splitting its distance between both legs. | Pass through two enemies in one dash 25 times. |

For Recall, show the return point and stop at blocked terrain. For Crosscut, keep going straight without new input. Both count as one dash, including for damage and mission credit. Holding for flight takes priority and disables the return or turn for that move. Keep flight range independent of Footwork so every style can cross required gaps.

## 3. Build something worth losing

Keep the guaranteed moves in [The Descent](the-descent.md). The flip arrives at **XP level 6**, damaging dash after **floor 5**, then proposed flight after **10** and damaging trail after **15**. Lose all four on reset. Give each boss move its showcase encounter before offering modifiers for it.

After floors 1, 3, 6, 8, 11, 13, 16 and 18, pick one of three different relics. Keep them until death or victory. Skip owned relics and anything the player cannot trigger yet. When possible, offer one that works with an earlier pick and one that opens another direction. Show the next evolution on each ingredient.

| Relic | What it does this run |
| --- | --- |
| Split Bell variant | The third strike marks each enemy hit for 4 seconds. A marked enemy rings on death, damaging nearby enemies. |
| Red Thread | Pass through an enemy to mark it for 3 seconds. Your next dagger hit on it consumes the mark for a guaranteed critical hit. |
| Blood Price | Gain 40% dagger damage below half health. |
| Last Breath | Once per floor, survive a lethal hit at 1 HP and push nearby enemies back. |
| Fault Line | Damaging dash leaves a delayed burst at its endpoint. |
| Stolen Wings | Landing from flight triggers the fourth-hit shockwave. Requires both moves. |
| Hot Coals | Enemies killed on the damaging trail leave a burning patch for 2 seconds. |

### Evolutions to chase

Grant these automatically when both relics are held. Show the combined effect as part of the second pick. Each should change what the player tries to do in the next room.

- **Alternate Bell Choir recipe · Split Bell variant + Echoing Steel.** Bell kills ring again, even on unmarked victims. Each body rings once. Tag the weakest Sporeling, kill it near the crowd and watch the sound travel down the hall.
- **Needle Dance · Loose Spring + Red Thread.** Killing a threaded enemy with the guaranteed crit restores one dash charge, at most once per swing. Weave through a pack, turn and cut back through it. A missed kill leaves you stranded.
- **Borrowed Time · Blood Price + Last Breath.** When Last Breath triggers, get 5 seconds to land six dagger strikes on any target and recover to half health. It works against a lone boss. Running away keeps you at 1 HP.
- **Meteor · Heavy Landing + Stolen Wings.** The longer you fly, the wider the landing pull and shockwave, up to double radius. Fly past the front line and drag the pack onto the Flying Eye.

A player who dies on floor 9 with Needle Dance keeps their dash style and coins. On the next attempt they can still turn mid-dash, but they have one charge and kills no longer refill it. Finding Red Thread again gives them a reason to hunt for Loose Spring.

## Could the bosses change each run?

**Earlier rotation study** · See [[Stolen powers]] for the current seven-platform proposal and [[Boss rotation]] for playable encounters.

Try a rotating boss on floor 5 first. Keep Demon Slime until the player beats it once. On later attempts, reveal the boss on floor 3, before the next relic pick. A bell sinking into green slime means Demon Slime. A bell hanging sideways from a taut chain means the Bell Keeper. Give each boss a signature move the player can recognize when they steal it for the rest of the run.

| Floor | Original fight and theft | Alternate fight and theft |
| --- | --- | --- |
| 5 | **Demon Slime** flattens into a rushing wave. Steal damaging dash and cut straight through a line of enemies. | **Bell Keeper** hooks the farthest target and reels it in. Steal the hook. The first dagger swing after a dash pulls the first distant enemy in your aim into melee range. Against a boss, pull yourself toward it instead. |
| 10 | **The Cantor** banks over the water jets. Steal flight and steer over a pack. | **The Diver** disappears under the nave and bursts out beneath you. Hold dash to burrow under enemies and knock them up on release. Stay on connected ground. |
| 15 | **The Brickmaker** stamps burning lanes into the arena. Steal damaging trail and draw traps behind you. | **The Kiln Hound** plants a molten paw print that erupts when crossed. Leave one such trap at your dash origin. Placing another replaces it. |

Keep floor 20 for the Jailer. Let his copy trigger either the trail or the paw print to stun him. On floor 16, show the Hound player how to bait the horde across a single print. On floor 11, keep the brick ramp open for the Diver. Offer Fault Line only with damaging dash, Stolen Wings only with flight and Hot Coals only with trail. Give each alternate its own relic before expanding the rotation beyond floor 5.

**Test the same floor 6 pack twice.** With Slime, line up the Sporelings and dash through to the Eye. With Keeper, dash sideways for a clear angle and yank the Eye out from behind them. If both fights feel different and players can name the boss they hope to see next time, try the second rotation. If players keep restarting to get a favorite, offer a fork before the arena so they can choose who to hunt.

## First playtest

Start with Honed Daggers and Tough Hide, Footwork, and the first six relics with their three evolutions. Use the first four reward floors through floor 8. Force a pair once to test the payoff, then restore random offers. After a death, ask which power the player wants back and what they would do differently to get it. If the answer is always more damage, revisit the relic effects before adding more ranks.
