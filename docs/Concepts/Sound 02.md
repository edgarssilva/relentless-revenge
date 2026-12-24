[[00 Start here|Home]]  /  [[Sound 01|Round before]]  /  [[Sound direction]]  /  [[Sound list]]  /  [[Sound 03|Next round]]    #open

# Sound 02 · One attack, many sounds

**23 December 2026 · You said** things should overlap: "attacking should have a sound for the woosh, the sound of the hit, and the sound aftermath of the hit".

**One question this round** · does the stack feel right, and which layer is too much or too little?

He hits a Maw Crawler three times and it dies. Then the flip kills two Sporelings at once.

**Everything together**

![[Media/Sound 02/3 Everything.mp4]]

**Only the swing**

![[Media/Sound 02/1 Swing.mp4]]

**Swing and hit, no aftermath**

![[Media/Sound 02/2 Swing and hit.mp4]]

The volume is the same in all three, so you hear exactly what each layer adds.

## One killing hit, taken apart

![[Media/Sound 02/Layers.svg|1100]]

| Layer | What it is | |
| --- | --- | --- |
| **Before** | Cloth pulled back with the arm | ![[Media/Sound 02/Layer, before.ogg]] |
| **Swing** | The woosh. Right hand wind, left hand red, third hit both | ![[Media/Sound 02/Layer, swing.ogg]] |
| **Contact** | A bright click, the shell cracking, a short low push | ![[Media/Sound 02/Layer, contact.ogg]] |
| **Aftermath** | The blade scraping out, bits of shell bouncing on stone, a low rumble | ![[Media/Sound 02/Layer, aftermath.ogg]] |
| **Kill** | A burst, then the body dropping 0.3 s later | ![[Media/Sound 02/Layer, kill.ogg]] |
| **All five** | | ![[Media/Sound 02/Layer, all.ogg]] |

## Why it doesn't turn into mud

- **The swing steps back.** It drops to half volume the moment the blade lands, then returns.
- **A miss is only a swing.** Contact and aftermath come from the hit, so you hear whether you touched something.
- **The body decides the hit.** The crawler cracks and drops shell. A Sporeling slaps and puffs out spores.
- **Crowds are thinned.** The first enemy gets the full sound, the next ones are later and quieter, and after four they are silent.

**Found while testing** · in the game a hit lands one frame after the cut begins. The woosh has to start about 0.09 s earlier, while the arm is still coming forward, or the hit covers it.

## The same idea for everything else

Not made yet.

| | Before | Main | Aftermath |
| --- | --- | --- | --- |
| **Dash** | Cloth gathers | Crack and rush | Foot scraping, cape settling |
| **Flip** | Jump, cloth | Two turns in the air | Stone slam, chips rolling |
| **He gets hurt** | The enemy's own warning | Dull blow | Lost breath, other sounds muffled for a moment |
| **Revenge starts** | Air sucked in | Lightning | Low roar that stays until it ends |
| **Pickup** | It pulls towards him | Small tick | Soft shimmer |

## Your pick

| | More | Less | Good |
| --- | --- | --- | --- |
| Before | | | |
| Swing | | | |
| Contact | | | |
| Aftermath | | | |
| Kill | | | |

Slash 4 is used here because it was my advice. If you prefer another one from [[Sound 01]], only the swing layer changes.

## Not done yet

- The real game is still silent. This was filmed in a private copy where the creatures stand still.
- Still code sketches. The contact and the aftermath gain the most from real recordings, see [[Making sounds]].
- I can't hear it. I checked timing and volume of every layer.

## How this was made

The test copy wrote down the frame of every swing, hit and kill, and the script put each layer on that list. The game would work the same way. Tools: `sound_02.py` in `Concepts/tools`, and `~/.cache/rr-sound-film/run.sh` for filming.
