[[00 Start here|Home]]  /  [[Sound direction]]  /  [[Sound list]]  /  [[Making sounds]]  /  [[Sound 02|Next round]]    #open

# Sound 01 · What do his blades sound like?

**23 December 2026 · You asked** to start on sound, with some effects first.

**One question this round** · which slash? The dash, flip and landing are the same in every clip.

The clip is from [[Moves 03]]: a dash, right arm, left arm, both arms, then the flip.

## The four

**Slash 1 · Wind** · Only air. This is your own note from the README: swift, faded, wind as a base.

![[Media/Sound 01/Slash 1.mp4]]

**Slash 2 · Wind and steel** · The same air, with a thin blade ringing under it.

![[Media/Sound 01/Slash 2.mp4]]

**Slash 3 · Torn cloth** · A dry rip, like his banner cloak or a brush on rough paper.

![[Media/Sound 01/Slash 3.mp4]]

**Slash 4 · One wind, one red** · Right hand is wind. Left hand is lower, hot and crackling. The third hit plays both.

![[Media/Sound 01/Slash 4.mp4]]

| | Good | Weak spot |
| --- | --- | --- |
| **Slash 1** | Calm, will not tire you after a thousand swings | Could be any game |
| **Slash 2** | You hear that they are blades | Ringing gets annoying fast with quick attacks |
| **Slash 3** | Fits the ink and the torn cloak | May sound like paper, not danger |
| **Slash 4** | You can hear which hand hit. Matches one red slash and one wind slash | Two sounds to get right instead of one |

## Clean or a bit pixelated?

You wrote "pixel arty but not 8 bitty". This is Slash 4 again with fewer sound steps, the way a small picture is blown up.

![[Media/Sound 01/Slash 4, pixel.mp4]]

## The rest, first drafts

Three takes in a row, because the game should never play the exact same hit twice. Revenge has one.

| | |
| --- | --- |
| **Dash** · gather, crack, gone | ![[Media/Sound 01/Dash.ogg]] |
| **Landing** · heavy stone, small chips | ![[Media/Sound 01/Landing.ogg]] |
| **He hits something** · click, shell, body | ![[Media/Sound 01/Hit.ogg]] |
| **He gets hit** · duller, then lost breath | ![[Media/Sound 01/Hurt.ogg]] |
| **Revenge starts** · air sucked in, then lightning | ![[Media/Sound 01/Revenge.ogg]] |

## My advice

Not decided, only what I would try.

- **Slash 4.** You already want one red slash and one wind slash, and sound can tell them apart even when the screen is full.
- **Treat these as sketches.** They show the idea and the timing. The final ones should have real recordings under them, see [[Making sounds]].

## Your pick

| | Keep | Drop, and why |
| --- | --- | --- |
| Slash 1 to 4 | | |
| Clean or pixel | | |
| Dash, landing, hit, hurt, Revenge | | |

## Not done yet

- Nothing plays in the game.
- No hits in the clips, he swings at air. Hits on top of the slash are in [[Sound 02]].
- No creatures, footsteps, menus or music.

## How these were made

Only math: shaped noise for air, the overtones of a metal bar for steel, tiny clicks for tearing and sparks. No recordings and no AI sound model. All slash clips are set to the same loudness, so the loud one does not win. Each swing peaks about 0.05 s after its frame. **I can't hear them**, I only checked timing, loudness and pitch, so your ears decide.

Tool: `sound_01.py` in `Concepts/tools`, runs in a few seconds.
