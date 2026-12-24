# Relentless Revenge

Open `docs` as a vault in Obsidian. Start with [the player and what is next](docs/00%20Start%20here.md). Everything else about the game is in the [game index](docs/Game/Game%20index.md).

The [path to here](docs/Concept%20book.md) shows how the player got his design, step by step.

See [Gameplay and progression](docs/Game/Long%20notes/gameplay-progression.md) for the current design direction and implementation plan.

## Playground

Run `cargo run -- --playground` for a practice session with automatic healing, no random crits and no profile or statistics changes.

| Keys | Action |
| --- | --- |
| Q / E | Cycle through 22 individual enemies, a pack, an empty room and Full floor |
| [ / ] | Change floor theme and depth. Hold Shift to jump five floors |
| R / F5 | Roll another regular Full floor layout / replay the current scene |
| WASD / J / Space | Move / attack / dash |
| C / F6 | Loop the attack combo / add the flip finisher until reset |
| T / F7 | Cycle 1x, 0.5x, 0.25x and 0.1x speed / switch stepped and smooth poses |
| V / B / L | Select and preview sparks, critical hits or ground waves / replay / loop |
| F1 / F2 / F3 / F4 | Toggle pixel styling / hitboxes / cycle resolution / cycle lightning |
| P / H | Choose powers and restart with Enter / hide or show the playground guide |

Try **Q** once from the starting Maw Crawler to explore a generated floor. Full floor uses the regular encounters, including bosses at domain ends. Use the floor keys to travel. For an animation study, press **Q** twice from the start for an empty room, then **F6**, **C** and **T**.

## A build to share

`cargo run` is set up for quick rebuilds and needs Bevy's own library file next to it. For a build that runs on its own, use `cargo build --release --no-default-features` and ship it with the `assets` folder.

# Theme notes

**Kest** is an agile rooftop thief who leaps between enemies with two daggers. When he kills one of the Storm King's hunting beasts, one of his blades drinks its lightning and the other its shadow. From then on, [every power he has](docs/The%20two%20blades.md) comes from the blue blade, the red one or both.

**Veyr, the Storm King, collects kingdoms the way Kest collects powers.** For centuries he has torn pieces from [the lands he conquered](docs/Game/01%20Story/The%20stolen%20kingdoms.md) and hung them above his throne in **the Pit**. He bound their strongest creatures to his will with fragments of his crown.

Veyr recognizes his own gift in Kest. He throws the thief into the Pit to die before he learns to control the lightning. Every kill makes Kest stronger. Each boss holds a platform in the air. When Kest kills it, he draws its power into himself, steals its signature move and falls through the collapsing stone to the next platform.

By the time Veyr realizes what he's feeding him, Kest is diving into each fall on purpose. He's coming for revenge.

**Art references** · The Keep stone and the Choir water anchor the world. The player's new design is in [Revenge 03](docs/Concepts/Revenge%2003.md).

[Original theme and art notes](docs/Game/01%20Story/Original%20pitch.md) · [Follow the design decisions](docs/Concept%20book.md) · [Follow the 35-floor story](docs/Game/01%20Story/Story%20route.md)

# Name ideas

- *Something* Revenge
    - ✅ Relentless
    - Unstoppable
    - Inescapable

# Mechanics notes

- Combat should be smooth and quick with increasing speed through level
- We have to fight our way through the platforms to reach the boss
- Levels should be procedurally generated with open spaces
- There should be a dash effects that maybe locks on targets (prevent unwanted ones)
- Later on the ability to attack mid dash should be obtained
  ? Figure out wheter to use JKL keys or the mouse (maybe both)
  ? How should health be displayed (healthbars and/or damage counters) or even show at all
- There should be leveling of different stats like hp, speed, dash-speed, etc.
- A skill where you can reflect an incoming projectile (not by attacking it)

# Art Notes

- Assets should be isometric style if possible
- Sprites should be around 16x16
- Enemies should be larger than the player (especially bosses)
- Color scheme should be a bit more to dark and colder colors
- Dash and attack animations should be smooth with trailing effects
  ? Hit effects should be a white overlay (or red)
- There should be parallax particles all around and some always moving
- Main character should have different versions with different lightnigh color and entinsity
- Idle animation should be a tired slow breathing up-and-down, with head and daggers lowered
- The screen should flash when the player is low hp
- Transition each level through a slide up dithering effect

# Sound Notes

- Attack should be swift and faded (should use wind as a base)
- Try to go for a pixel arty style but without sounding 8 bitty

# References

- Player mechanis and feel (Solo leveling)
- Map and enemies (Quadropus Rampage)

# Similar Games Found

## Children of Morta

- Attacks only move the player when pressing a movement key and at the same time as the slash comes out
- Has a skill tree

## Wizard of Legend

- Spells lock the player in space but slashes move the player slightly to follow up combos
- Speed effects could have a trailing after-image of the player
- A lot of impact frames and interesting combos
- Player attack direction is based on mouse (mixed feelings)