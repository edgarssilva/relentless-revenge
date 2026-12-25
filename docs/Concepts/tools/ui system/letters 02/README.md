Makes the letter options of UI system 02. Nothing here touches the real letters in `assets/letters`.

1. `bake.py` turns every font into the three letter files, in `~/.cache/rr-ui-system/sets`. The fonts are in `fonts` and `fonts2` beside it.
2. `../sync.sh` makes the copy of the game. In that copy `letters.rs` reads its files from the folder in `SET`, so one build shows them all.
3. `../shot.sh` takes the pictures, `sheets.py <folder>` puts them side by side.
