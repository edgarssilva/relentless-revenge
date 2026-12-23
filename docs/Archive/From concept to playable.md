> [!info] Archived · set aside, not current. See [[00 Start here|the current player]].

[[00 Start here|Home]]  /  [[Concept book|Decision history]]  /  [[Art review log|Lessons]]    #reference

# From concept to playable

**Now** · [[Style 01]] is open. The next step is a choice from the project owner. The [[First playable study|gate prototype]] and previous model plans are parked.

## One question per round

1. **Name the choice.** Start with the [[Original pitch|README]], the current game and the last feedback. State what stays fixed. Pick a question small enough to answer from one sheet.
2. **Spread out.** Make several genuinely different answers. Label each one. Show them at the same size, with the same subject or play situation. Use quick black-and-white drawings, maps or short rules.
3. **Stop for review.** The project owner picks parts, discards others or asks for another spread. Save the words and reasons. Keep artist observations separate. A favorite, a finished image or a lack of feedback never counts as approval.
4. **Combine and compare.** Keep the originals. In the next numbered note, name the exact parent and detail for every new option. Show several combinations beside the source. Ask what survived and what still feels wrong. Repeat as needed.
5. **Confirm one choice at a time.** Record what the owner accepts and what that unlocks. A silhouette choice lets us explore poses. It leaves color, effects, models, balance and production open.

If the choice changes later, link the earlier decision, the new evidence and the reason for the reversal. A rejected drawing may still contribute one good idea.

## What to compare

| Subject | First spread | After a pick |
| --- | --- | --- |
| Cast | [[Style 01\|Same roles in different styles]] | Combine the chosen contours. Try poses in the selected style, then repeat common bodies at small size. |
| Floor or prop | Routes through one room, or several ways to operate one object | Keep the chosen path fixed. Try the warning and consequence in a few black-and-white frames. |
| Skill | [[Return 01\|Different responses to one shot]] | Combine the chosen trigger, aim and outcome. Draw a success and a miss before tuning numbers or effects. |
| Story or motion | Several silent strips for one beat | Vary the timing or viewpoint around the chosen gesture. |
| Color | Start **after the drawing and light–dark shapes are accepted**. Use the same approved frame for every palette. | Choose separate parts such as ground, player and warning. Recombine and compare on dry stone and water. |
| Effects, HUD or sound | Show one event through several marks, placements or rough sounds | Keep the event fixed. Compare what the player notices during a busy fight. |

## Keep the path in Obsidian

Use one note per round in `Concepts` and one matching folder under `Media` if needed. Keep the letter local to its round. Copy this short block, then append one row to [[Concept book#How we got here|the history]] when a choice is made. Link the next round in both directions. Put recurring lessons in [[Art review log]].

```markdown
# Subject 01 · Question
**Date** · Open / Chosen / Parked / Superseded

**Starting point** · Previous round or source · What stays fixed

- **A** · Idea or image · Parent round, letter and borrowed detail
- **B** · Idea or image · Parent round, letter and borrowed detail

**Observations** · What the examples actually show

**Owner feedback** · Date, keep, drop, reason, open questions

**Decision** · What is agreed, what remains open

**Next** · Link to combinations, a new spread or the verified result
```

## After the choices

Only the chosen parts move into the next test. For a playable trial, identify the smallest uncertainty, compare against the existing game, and save a success and a failure. Link the result to the original idea and its latest revision. Update the relevant game note only after verifying the build. The [[First playable study|gate plan]] is an example of a later test.

## Handoff for one asset

**Example · Maw Crawler** · Design owner supplies [[Maw Crawler|current numbers]], a 4.5-unit body radius, the original 0.55 s crouch and the lane to dodge. Art supplies the [[Keep study|open jaw]], a closed jaw and a side view at contact. Animation supplies the jaw pivot, compression and unwinding recovery. Tech art checks glTF primitive order against `src/enemy.rs`, the Y-up conversion, silhouette bounds and outline on wet stone. Sound supplies a breath drawn through teeth, one crack of stone and a rasp on recovery.

Put a prototype in a separate study folder. The [[Asset builds|current builders]] can overwrite their outputs. Tag a new study `#study`. Change its note to `#playable` only with a game capture and verified rule. Keep the existing source IDs so the roster, visits, saves and encounter tests remain traceable.

## Record each playtest

First show a silent frame. Ask the observer to point to the player, predict the next attack and choose a safe step. Then let them try the room twice. Ask what changed after the boss. Record what they did before what they said.

> - Build / seed / depth / style / theft / resolution
> - Prediction and first input
> - Where the player took damage or hesitated
> - One change to isolate next
> - Evidence link and decision · keep / change / drop

[[Source map]] · [[Practice rooms]] · [[Combat tests]] · [[Concept prompts]]

## Studio examples

| Production account | Practice to borrow | What goes into this vault |
| --- | --- | --- |
| [Riot · Sett’s early designs](https://www.leagueoflegends.com/en-us/news/dev/champion-insights-sett/) | Four different character concepts explored the same combat role. Changing the moves weakened the case for the original silhouette. | Explore broadly. Reopen a shape when its gameplay reason changes. |
| [Riot · Briar’s development](https://www.leagueoflegends.com/en-us/news/dev/champion-insights-briar/) | The team developed a detail from an early sketch and tried different ways to deliver a single ability. | Keep useful parts of a drawing. Compare skill triggers separately. |
| [Guerrilla · Designing the machines of Horizon Forbidden West](https://blog.playstation.com/2021/11/08/rebuilding-the-awe-inspiring-machines-of-horizon-forbidden-west/) | Design specifies the job, interactive parts and attacks. Concept, animation and technical art check a moving model before detailing. | [[Marked beasts]] starts with a hunting behavior and a moving part. Prototype the jaw opening before sculpting scales. |
| [Riot · Clarity in League](https://www.leagueoflegends.com/en-us/news/dev/clarity-in-league/) | Protect a defining contour, facing direction and relative importance of effects even as appearance changes. | In the [[Colour script]] the jaw, muzzle and ring survive the loss of hue. Test hostile tells during Revenge. |
| [Yacht Club Games · The Art of the Game](https://www.yachtclubgames.com/blog/the-art-of-the-game/) | The team assembled, iterated and grouped its own restricted colors to give artists common choices. | Use the game's first 48 swatches for the material studies. Compare alternatives on the same stone. Keep lighting colors separate. |
| [Sébastien Bénard of Motion Twin · Dead Cells production interview, Ars Technica](https://arstechnica.com/gaming/2019/07/war-stories-designing-dead-cells-was-a-marriage-of-man-and-machine/) | Hand-designed encounters can carry intent while software varies the route between them. | Reserve a small optional mechanism in an eligible generated room. Give the plot a separate guaranteed place. |
| [First Contact · Hangar map from blockout to final](https://blog.playstation.com/?p=213009) | Play a crude space early, replace geometry in passes, then finish the periphery, light and audio. | Block out a pier, collision and warning first. Test the reflected ruins and distant throne after the lane works. |
| [Supergiant · The Blood Price update](https://www.supergiantgames.com/blog/hades-the-blood-price-update-patch-notes/) and [Greg Kasavin on story after death](https://www.gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death) | Hades uses events from a run to choose responses after a loss. Its team revised event conditions alongside new content. | Let the first successful run show the whole [[Story route\|descent]]. On a retry replay only the throw, and allow a skip. Check both cases. |

These are examples from different teams. The review sequence above is how we chose to work on this game.
