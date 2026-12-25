[[00 Start here|Home]]  /  [[Swing 01]]  /  [[The two blades]]  /  [[Dagger combo]]    #answered

# Swing 02 · A cut falls apart into pixels

**25 December 2026 · You said** try to make the fade out more pixelated instead of a fade, just to see it.

**Then you said** it should go around like a clock, and not break in the middle before the start is gone.

![[Media/Swing-02/round.mp4]]

![[Media/Swing-02/round.png|1000]]

Nothing gets thin or see-through at the end anymore. The disc stays solid, then breaks up from where the cut started, around him, to the point of the blade. The third cut does it from both sides at once and ends in front of him.

| | How it breaks | Good | Bad |
| --- | --- | --- | --- |
| **Pixels 1 · Dust** | Single pixels, anywhere | Soft, like ash | A bit like noise |
| **Pixels 2 · Chunks** | Blocks of 3 by 3 pixels | Looks the most like pixel art, and fits the squares in his smoke | The roughest |
| **Pixels 3 · Grid** | Single pixels in a neat pattern | Old game look | The pattern looks like a net over him |

**My pick is Pixels 2.** These three only changed the cuts, not the flip.

**Your pick** · Pixels 1, the dust. And hints of purple in the third cut where both slashes meet.

## In the game since 25 December 2026

![[Media/Swing-02/dust.mp4]]

![[Media/Swing-02/dust.png|1000]]

- **All cuts turn to dust,** from where they started around to the blade. The flip's trail does it too.
- **Purple in the third cut.** Where red and blue cross in front of him, some of the strands and the edge turn purple. Its colors are `meet` in `both_blades` of `assets/colors.yaml`. In [[Revenge]] all of it is purple already.

> [!note]- The first try, all over at once
> ![[Media/Swing-02/pixels.mp4]]

> [!note]- How this was made
> The game: `shaders/smear.wesl`, times in `cut.rs`. The three choices, only in a test copy: `~/.cache/rr-blade-levels`, `pix.py` holds the change to `smear.wesl` and `cut.rs` (`pix1.py` is the first try), `pixs.sh` films it.
