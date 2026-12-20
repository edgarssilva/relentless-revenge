# The Descent

> [!info] [[00 Start here|Game Bible]] · Short guides
> [[Floor atlas|Playable floors]] · [[Story route|Story draft]] · [[World map.canvas|World map]]

A proposed 20-floor run for Relentless Revenge. Keep the Entrance and its floor 5 reward. Split the current Dungeon into three more domains, each ending in a boss. The floor numbers below refer to depth, independent of the player's XP level.

The jailer keeps dropping you through the foundations of his prison. At first you see where the bricks fell. Then you find the reservoir that flooded the cells, the furnace that fired the bricks, and finally the thing holding the whole prison in the air. By the end he's throwing entire floors at you.

These are encounter and art briefs for procedural floors. Each row describes a signature room worth guaranteeing within a generated layout. **Room interactions and later rewards are proposals.** The current Entrance includes the Belfry Gargoyle on floors 3–4 and the bell-crowned Demon Slime on floor 5. The current roster and floor ranges stay in [the domain manifest](../assets/domains.yaml). See [Gameplay and progression](gameplay-progression.md) for existing combat and upgrades.

## Biome art roadmap

Give each region a material, a kind of motion and a recognizable change in the paving. Floors 21–50 are ideas for extending the run. The table does not change the playable floor count.

| Floors | Region | Signature effect |
| --- | --- | --- |
| 1–5 | The Fallen Keep | Crumbling masonry and moss creeping into mortar beneath the bell |
| 6–10 | The Drowned Choir | Rising pools, reflected ruins and ripples over submerged bricks |
| 11–15 | The Kiln | Dark basalt split by molten channels and drifting embers |
| 16–20 | The Inverted Crown | Violet rifts revealing drifting stars and suspended stone |
| 21–25 | The Bleeding Cathedral | Pulsing veins beneath pale marble and shifting stained-glass light |
| 26–30 | The Frozen Crypt | Translucent ice over trapped skeletons, with spreading frost |
| 31–35 | The Rotten Garden | Roots prying bricks apart, poisonous blooms and drifting spores |
| 36–40 | The Golden Prison | White marble split by streams of liquid gold |
| 41–45 | The Bone Abyss | Fossil paving and immense ribs moving beneath it |
| 46–50 | The Heart of Hell | Living architecture that breathes around the player |

For the Cathedral, start with traces of crimson on pale marble on 21. Grow vessels along the joints on 22. Introduce broken stained-glass light on 23, synchronize the channels with a heartbeat on 24 and let the whole nave pulse on 25. Keep the distant windows, hanging chains and candles dim enough to read attacks.

## Playable enemy variants

Each species shares one Blender model and animation set. In [the domain manifest](../assets/domains.yaml), each `enemy_regions` entry sets a starting floor, palette and weighted roster. The highest applicable start wins. An `elites` entry pairs an exact floor with the species to promote. It replaces one distant spawn and leaves the post-boss dash pack alone.

Each ordinary spawn rolls for its home region before selecting a monster. Visitors keep their own colors and species weights. Shared species can stay in the local roster after the old variants disappear. These rolls replace existing slots, so the floor's population stays the same.

- `previous_region_percent` counts forward from arrival. On floors 6, 7 and 8 each ordinary spawn has a 40%, 20% and 8% chance respectively of coming from the Keep. From floor 9 onward the Keep variants are gone.
- `next_region_percent` counts backward from the last regular floor. A Choir visitor has a 2% chance per slot on floor 3 and 5% on floor 4. Floor 5 stays a boss encounter. The same preview odds apply on floors 9–10 and 14–15.
- `max_previews` limits visitors from ahead to two per floor. A floor can have none. Elites, boss fights and the guaranteed post-boss dash pack skip these rolls.

| Floors | Regular enemy surfaces | Mini-boss encounter |
| --- | --- | --- |
| 1–5 | Keep retains the original stone, moss and rust. | On 4 the Gargoyle Warden marks three eruptions in succession. Each locks onto a fresh position. |
| 6–10 | Choir adds moving glints to teal bodies. | On 9 the elite Flying Eye fires a fan of three shots. |
| 11–15 | Kiln adds glowing seams to charcoal bodies. | On 14 the elite Maw Crawler has a wider lunge and commits from farther away. |
| 16–20 | Crown adds pulsing veins to violet bodies. | On 19 the Warden returns with the Crown palette. |

Regular enemies have no health bars. An elite has a larger body and matching collider, pulsing gold markings, an amber outline and a small overhead bar. Attack warnings take priority over the amber outline. The initial tuning gives elites triple health, a 25% shorter cooldown and double XP and coins. Major bosses have a named bar at the bottom of the screen.

Palette changes apply to regular and elite monsters. The current two domains still place Demon Slime on 5 and 20. The room and boss designs below describe the longer-term route.

## 1–5 · The Fallen Keep

Blue dusk, broken red brick, wet mortar. Grass grows sideways out of the walls. A huge iron bell hangs crooked over the first courtyard. Remember the split down its side.

| Floor | Monsters | Signature room and possible interaction |
| --- | --- | --- |
| 1 · Bell Yard | Sporelings, then a lone Maw Crawler | Fight on a broad patch of flagstones. The Crawler's first missed lunge tears through a low brick wall, opening a shortcut around the bell. |
| 2 · Blind Arcade | Flying Eye, then Eye with Sporelings | Duck behind arch supports to break the Eye's line of fire. Knock the loose bricks out of one arch to drop rubble on the pack following you. |
| 3 · Leaning Hall | Maw Crawlers, Sporelings and the new **Belfry Gargoyle** | Cracked pillars fall away from the last hit. Bait a lunge into one or choose the direction with a dagger strike. Dust traces the landing strip before it falls. |
| 4 · The Breach | All four, led by Crawlers | Two Sporelings and an Eye guard the gate. Flank through a breach or lead a Crawler into the gate to flatten the pack. Save this formation for floor 6. |
| 5 · Under the Bell | **Demon Slime** | Let its marked slam break the bell's remaining supports one by one. The last impact rings the bell and drops the courtyard into the cistern. Defeating it grants **damaging dash**. |

The **Belfry Gargoyle** is a stone sentry perched on a broken plinth. Moss tips its wings. When the wings rise, a red ring marks the player's position for 0.85 seconds. Step out before the stone spikes erupt, or interrupt the cast with knockback or a knockup. The statue stays put, so you can also pull the Crawlers away and double back.

The **Demon Slime** wears the cracked shell of a bell. The bell sinks as the body flattens before a leap. When the Slime inflates in place, expect a spread of shots instead.

## 6–10 · The Drowned Choir

The arches are still here, reflected in black water. Iron grates hum when the sluices open. Pale shells grow over the old guards. Start with ankle-deep water that shows movement through ripples and leaves the player's speed alone.

| Floor | Monsters | Signature room and possible interaction |
| --- | --- | --- |
| 6 · Spillway | Sporelings and Flying Eyes | Repeat the gate pack on a straight causeway, at the same health. One damaging dash can now pass through both chasers and reach the Eye. Open a sluice to sweep a larger second pack into line. |
| 7 · Shell Steps | New **Bell Guard**, then Sporelings | A walking bell braces its open mouth toward you. Dash behind it during the shove and strike the exposed clapper. A missed shove knocks a plug out of the wall and drains a side path. |
| 8 · Organ Pipes | New **Geyser Eel**, then Maw Crawlers | An eel coils above a grate. Bubbles mark where its jet will erupt. Lead a Crawler onto the spot and sidestep so the jet tosses it into the air. |
| 9 · High Water | Bell Guards, Geyser Eels and Flying Eyes | A rising tide floats wooden walkways into place. Cross behind the Guards at high tide or use the exposed channel at low tide to reach the Eels. Keep a dry outer route open throughout. |
| 10 · Choir Loft | **The Cantor**, a ray with pipes for ribs | It skims across the nave, sounding each pipe before a row of jets fires. Follow the silent pipe to a safe gap. When it banks, dash across its wings to hit the exposed ribs. Steal **brief flight** as the roof comes down. |

## 11–15 · The Kiln

Water boils away on contact with the next floor. The red bricks here are fresh, stamped with the jailer's hand. Keep most of the arena dark basalt so a narrow seam of molten gold is enough to signal danger.

| Floor | Monsters | Signature room and possible interaction |
| --- | --- | --- |
| 11 · Cooling Racks | Flying Eyes behind a swarm of Sporelings | Give flight a generous landing pad across a lava channel. Fly over the swarm to hit the Eyes in one pass, or take the longer brick ramp. No incoming shots on the first crossing. |
| 12 · Slag Court | New **Kiln Ram**, then Bell Guards | A wedge-headed beast scrapes twice, then pushes everything in its path. Sidestep to send a Guard into lava. A grounded flip finisher can also shove loose slag blocks into the flow to make stepping stones. |
| 13 · Casting Beds | New **Cinder Widow**, then Sporelings | A spider strings a glowing filament between two posts. Cut an anchor before the line heats up, fly over it, or lure the swarm through the hot wire. The Widow drops to the floor when its line snaps. |
| 14 · Red River | Kiln Rams, Cinder Widows and Maw Crawlers | Tip a suspended water tank to freeze a strip of lava into black glass. A Ram can shatter the strip under a pursuing pack. Cracks spread from the impact before the glass gives way. |
| 15 · The Great Press | **The Brickmaker**, a giant with a furnace in its chest | Its hands stamp whole lanes into molten brick. Bait a palm onto a cooling tank to seize the joint, then run up the arm to the furnace. Steal **damaging trail**. The next batch of bricks comes out bearing your face. |

## 16–20 · The Inverted Crown

The fall stops halfway. Water runs up. You can see the underside of Bell Yard overhead, every brick hanging separately. The jailer has run out of prison and starts assembling new rooms from the wreckage while you fight.

| Floor | Monsters | Signature room and possible interaction |
| --- | --- | --- |
| 16 · Rainfall in Reverse | Sporelings and Maw Crawlers | A huge, fragile horde pours out of the old gate. Draw a loop of damaging trail around the bell and watch the pack run through it. Upward rain carries the defeated bodies away. |
| 17 · Missing Steps | New **Stitcher**, then Flying Eyes | A many-fingered hand stitches a detached platform to the arena and pulls it in, passengers included. Cut the thread to strand the reinforcements briefly, or let it dock and dash down the entire line. |
| 18 · Hall of Seconds | New **Afterimage**, then Bell Guards | A hollow copy records your last dash. Its empty outline walks the route once before the copy attacks along it. Draw the route through a Guard's exposed back and step clear. The copy can hit its allies. |
| 19 · The Whole Prison | Geyser Eels and Kiln Rams, then Stitchers and Cinder Widows | A cistern slides over a furnace. Bait a jet into lava to build a bridge. On the next wave, let a Stitcher haul a wired post across the bridge and through its own reinforcements. |
| 20 · Bell Yard, Again | **The Jailer**, then one Afterimage at a time | He drops the opening courtyard around you, brick by brick. The split bell lands exactly where it stood on floor 1. This time you're strong enough to ring it. |

### The last fight

1. **Break the yard.** The Jailer aims the same straight rush the first Crawler taught you to dodge. Make him knock down the pillars holding up his throne. Each falling pillar becomes a ramp toward him.
2. **Turn the room against him.** He tears the ramps away and hangs the bell over a lake of lava. Fly through the clapper to ring it. Each toll knocks a plate off his armor and interrupts the falling debris, giving you time to land a full combo.
3. **Make him chase you.** He steals your outline and repeats your dash a beat late. Lead the copy through your trail to stun him. The arena goes quiet for the last exchange, just two figures on the original patch of flagstones. When he falls, the floor finally holds.

## Monster art and reuse

Use three environment swatches per domain. Apply a smaller material change to returning monsters so they look local while keeping their silhouette, windup and attack timing familiar.

| Domain | Stone / midtone / accent | Reuse pass |
| --- | --- | --- |
| Fallen Keep | `#252B3B` / `#766C70` / `#BD6850` | Chalky Maw teeth, mossy Sporeling caps, a fleshy Eye. Establish the base shapes here. |
| Drowned Choir | `#102637` / `#286968` / `#93DFBF` | Shift shadow and midtone bands toward teal. Give caps a pearly rim and Crawlers a wet shell sheen. Keep the Eye's pupil dark against the water. |
| Kiln | `#211C2B` / `#784044` / `#FFB343` | Char the caps and glaze the Guard's bell black. Use pale ceramic teeth and shell edges against basalt. Reserve the brightest gold for hot surfaces. |
| Inverted Crown | `#160F2C` / `#684399` / `#F38CCB` | Invert the light and dark bands on familiar bodies. Let small fragments orbit them, snapping back into place before an attack. Keep the original poses readable. |

Start with a per-domain tint on the toon shader's shadow and midtone bands. Keep hit flashes, player lightning and attack warnings independent. A palette swap always means the same move. Give different behavior a different outline, especially the low, broad Ram beside a crouching Crawler.

## Keeping the chaos playable

- Introduce each new enemy alone with room to miss. Later, mix it with familiar prey. Increase the number of bodies the player can tear through before increasing their health.
- Give forced movement a visible destination. Show a pillar's fall line, a Ram's shove lane or a platform's docking edge. Leave at least one reachable landing spot outside overlapping warnings.
- Make the wildest combinations happen in sequence. On floor 19 the player gets to use the bridge before a wire crosses it. On floor 20 the scenery stops moving when the copy starts moving.
- Prototype floors **3, 6 and 12** first. They test whether players can aim a falling object, feel a boss reward immediately and deliberately turn an enemy's shove against its allies.
