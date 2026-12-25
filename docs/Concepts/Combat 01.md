[[00 Start here|Home]]  /  [[Combat references|What other games do]]  /  [[The two blades]]  /  [[Controls and HUD]]    #reference

# Combat 01 · Controls, dash and defense

> [!note] Answered · the open round is [[Combat 02]]
> Changed since then: the flip is the only heavy move, there is a defense button, and nothing you take is ever replaced. The dash now breaks a cut.

**25 December 2026 · first round, only ideas.** You started it with: more than spamming attack, a real place for the flip, a better dash, maybe something defensive, and one hero or several.

**In short, my advice:**

1. **Tap attack to cut, hold it for a heavy move.** The flip becomes one of the heavy moves, always yours.
2. **One special slot** for moves stolen from bosses. This is the part that changes.
3. **The dash is the defense.** First make it fast and safe. No block button.
4. **Dash upgrades have a color.** One red and one blue at a time, and they mix.
5. **One hero.** Variety comes from his blades and stolen moves.

## What was wrong

![[Media/Combat 01/Timeline.png|1100]]

I read the code for this, it is not a feeling:

- **The dash does not protect him.** Every hit still counts while he is smoke. He also stands still for 0.19 seconds before he leaves.
- **Buttons get lost.** Dash during a cut does nothing. Attack during a dash does nothing. You have to press again.
- **The flip is a bad deal against one enemy.** It does 42 damage in 0.80 s, a cut does 30 in about 0.48 s. And you can't choose it, it is simply the fourth press.
- **So one button is the whole fight.** Every press gives the next cut, nothing asks you to think.
- **[[Chain Hook]] is hidden.** Dash, turn, attack, and a miss wastes it.

The [[Balance#Still open|balance bot]] agrees: over 90% of the damage it takes lands in the middle of a swing.

## 1 · Attack

| | Idea | Good | Bad |
| --- | --- | --- | --- |
| **Attack 1 · Tap and hold** | Tap is the three cuts. Hold does a heavy move | One button, works on a phone, easy to learn | You can't also hold to keep cutting |
| **Attack 2 · A button per blade** | Left is red, right is blue, both together is the flip | Fits [[The two blades]] best. You choose which side of the Rage bar fills | Can turn into left, right, left, right. One more button on a phone. The cuts you have now need new rules |
| **Attack 3 · Attack and flip** | The flip gets its own button | The simplest to build | Nothing new on the attack button, and that button can't hold a stolen move |

**My pick is Attack 1.** The heavy move belongs to **the blade whose turn it is**, so the same hold gives three different moves:

| You do | Blade | Heavy move | Good against |
| --- | --- | --- | --- |
| Hold | **Red** | A wide, low sweep. Smoke drags everyone in front one step closer | A loose group |
| Tap, hold | **Blue** | A long thrust. Lightning runs in a line through everyone | A shooter, or a row |
| Tap, tap, hold | **Both** | **The flip and slam** | Being surrounded |

- **You still get the flip**, now when you want it. Tap three times and you never flip by accident.
- **Heavy moves are slower and hit harder.** Against one enemy they must beat a normal cut, or nobody uses them.
- **They grow during a run.** The flip from the first floor, red and blue come with levels. [[XP and pickups|Level 6]] then needs a new gift.
- **Taps stay as quick as now.** A cut already takes 0.14 to 0.18 s to start. If the button is still down by then, it becomes heavy.

**Extra, to stop spam** · a move you did not just use gives a bit more Rage. Mixing gets you to [[Revenge]] faster, mashing still works.

## 2 · The special slot

**You asked** if the flip is always there or sits in a slot that changes. **I would do both: the flip is always yours, the slot is for stolen moves.** If the flip sat in the slot, taking a boss move would mean losing it, and Heavy Landing would stop working.

- **Empty until the first boss.** On floor 5 he steals a move and a new button wakes up. That makes the theft something you feel in your hands.
- **One slot.** The next boss asks: keep yours, or swap?
- **A short recharge**, about 6 seconds as a first try. It has a place in the HUD already, next to the dash.

| Stolen move | Blade | What the button does |
| --- | --- | --- |
| [[Chain Hook]] | Red | Pulls a far enemy to you, or you to a boss. No dash needed first |
| Aftercut | Red | Leaves a smoke copy that repeats your next cut |
| Storm throw, new | Blue | Throws the blue blade. Press again to jump to it |
| Pin | Blue | A shock holds the nearest enemy |

The other powers in [[Stolen powers]] change the dash, so they stay with the dash.

> [!note]- The other way to pay for it
> Spend Rage instead of waiting. Small power now, or Revenge later. It is a nice choice, but it makes Revenge come less often. Better to try after the slot itself feels good.

## 3 · Dash

### First, the plain dash

| | Now | Proposed |
| --- | --- | --- |
| Start | Waits 0.19 s | Leaves almost at once |
| While he is smoke | Can be hit | **Nothing can hit him** |
| During a cut | Ignored | Ends the cut once the blade has hit |
| Attack during a dash | Ignored | Remembered, and he comes out cutting |

The landing pose you like can stay. A new press just has to be able to cut it short.

### Then, the upgrades

**One red and one blue at a time.** Taking a second red one replaces the first. So the dash never becomes a mess, and you always know what it does.

| | Upgrade | What it does | From |
| --- | --- | --- | --- |
| **Red** | **Drag** | Everyone on the path lands with you, dazed for a moment. Bosses stay | Your idea, close to Yone's ult |
| **Red** | Backblast | A burst where you left | In the game |
| **Red** | Cinder trail | The smoke stays and burns | [[Stolen powers]] |
| **Blue** | **Bolts** | Lightning hits everyone you passed | Your idea, it is [[Damaging Dash]] today |
| **Blue** | Landing shock | Holds the first enemy where you land | Pin, as a dash upgrade |
| **Blue** | Return | A shot you dash through flies back | [[Return 01]] |

**Red and blue together turn purple.** Drag with Bolts: everyone lands in one pile and one big bolt hits the pile. Then tap, tap, hold, and the flip slams them. That is a combo the player builds himself.

### Hold for a bigger dash

- **Tap** is the normal dash, with no delay.
- **Still holding near the end** · he keeps flying, up to about half as far again.
- **More damage with distance**, up to 1.5 times, but only if an upgrade gives the dash damage.
- **The price** · a longer recharge, and only the normal part is safe. Otherwise you would always hold.

This is the same move as **Glide** in [[Stolen powers]], so I would make them one upgrade. It changes the size, not the effect, so it does not count as your red or blue one.

## 4 · Defense

**Should we have something? Yes, but as part of attacking.** His whole idea is relentless, and a man with two huge blades does not hide behind them.

| | Idea | Good | Bad |
| --- | --- | --- | --- |
| **Defense 1 · Smoke dash** | Safe while he is smoke | Fits what you already see. No new button | Too safe if the recharge gets very short |
| **Defense 2 · Clash** | A heavy move that lands as an enemy strikes breaks their attack | Brave and loud. No new button. Pushes and the flip already break some attacks | Needs a clear flash, or it feels like luck |
| **Defense 3 · Take it back** | Hit back within 2 seconds and part of the lost health returns | The game is called Relentless Revenge. The red border can shrink as you do it | Changes the balance, he heals mostly from levels and bosses today |
| **Defense 4 · Parry button** | Press just before a hit | Feels great in games built around it | All enemies must be designed for it. Another button. Hard to time with small pixel enemies and many shots |
| **Defense 5 · Block** | Hold to take less damage | Easy to understand | Slow, and rewards waiting |

**My pick** · Defense 1 now, Defense 2 with the heavy moves, then test Defense 3. Leave out 4 and 5.

## 5 · One hero or more

**One hero, for now.** The story is about him, and he took ten steps and many rounds to design. A second one needs a body, moves, cape, blades, effects and sounds again.

**Cheaper variety, later** · another **pair of blades** for the same man. Same buttons, other heavy moves. [[Combat references#One hero or many|Hades]] does this: one hero, six weapons, four versions of each.

**Money**

| | Works for | For us |
| --- | --- | --- |
| **Money 1 · Buy once, bigger add-ons later** | Dead Cells: over 10 million copies, small paid add-ons, many free updates | **My pick.** An add-on could be a new kingdom, its boss and its stolen moves |
| **Money 2 · Paid characters** | Ravenswatch sells heroes for $7.99, but it was built around many heroes | Possible much later. The best one is already in the story: play as [[The Jailer\|the king]] |
| **Money 3 · Free with purchases** | Big phone games with new content all the time | No. Too much work for a small team, and paying for power breaks a game about skill |

The phone version can be bought once too, like Dead Cells. Don't decide combat by what we could sell. If fighting is not great with one hero, more heroes won't help.

## 6 · What you did not ask

- **Controller** · none works today, only keyboard and mouse. Valve says up to half the players use one in third-person action games. All of this fits on four buttons.
- **Aiming** · left click attacks where he **walks**, not where the mouse points. I would aim at the mouse when you click, and help a little toward the nearest enemy on J, a controller or a phone.
- **Enemies must ask for it** · if mashing kills everything, the new moves are decoration. We need one that must be broken with a heavy move, one far away behind a wall of bodies, and groups worth dragging together.
- **Revenge by hand** · it starts alone when the bar is full, sometimes on the last enemy of a floor. Pressing attack and special together could start it, so you can save it for a boss.

## All the buttons

| | Keyboard and mouse | Controller | Phone |
| --- | --- | --- | --- |
| Move | WASD | Left stick | Left thumb |
| Attack, hold for heavy | Left click or J | X | Big button |
| Dash, hold for longer | Space | A | Button next to it |
| Special | Right click or K | Y | Small button above |
| Revenge, if by hand | Left and right click together | X and Y together | Tap the full bar |

The [[UI 03#5 · Phone version, later|phone plan]] says "hold to keep attacking". With Attack 1 that changes to tapping.

## Your picks

| | Options | My advice | You |
| --- | --- | --- | --- |
| Attack | 1, 2, 3 | 1 | |
| Flip | Always yours, or in the slot | Always yours | |
| Special slot | One, two, none | One | |
| Dash upgrades | One red and one blue, or all at once | One of each | |
| Defense | 1 to 5, more than one is fine | 1, 2, test 3 | |
| Revenge | Alone, or by hand | By hand, if it feels good | |
| Money | 1, 2, 3 | 1 | |

## What to build first

Each step can be played alone in the [[Practice rooms|practice room]] before the next one.

1. **The plain dash** · fast, safe, cuts a swing short, no lost buttons. Then let the [[Balance bot|bot]] play old against new, because the game gets easier
2. **The flip on hold**
3. **Drag**, then Drag with Bolts
4. **The special slot**, with Chain Hook in it
5. **The red and blue heavy moves**, with Clash
6. **Controller** and aiming

**Start with 1 whatever you pick.** Everything else stands on it.

[[Combat references]] · [[Stolen powers]] · [[Relics]] · [[Open questions]]

> [!note]- Where the numbers come from
> Cuts and flip `src/player/combat.rs`, dash `src/controller.rs` and `src/movement/easing.rs`, at the starting speed and with no relics. The damage code in `collision.rs`, `enemy.rs`, `enemy/` and `boss.rs` never checks if he is dashing. The picture is made by `Concepts/tools/combat_timeline_01.py`.
