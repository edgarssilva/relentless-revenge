[[00 Start here|Home]]  /  [[Combat tests]]    #reference

# Balance bot

A small player that plays the real game by itself, with real key presses and no window, about 15 times faster than normal. The numbers on [[Balance]] come from it.

It is **not part of the game**. It lives in `docs/Concepts/tools/balance` and only goes into a separate copy.

## Run it

```bash
git worktree add ../rr-balance && cd ../rr-balance
B=docs/Concepts/tools/balance
cp $B/bot.rs src/ && git apply $B/main.rs.patch
cargo build
$B/batch.sh test 3 4          # 3 sessions of 4 runs, for 6 kinds of player
python3 $B/sum.py ~/.cache/rr-balance-bot/test test full
python3 $B/why.py ~/.cache/rr-balance-bot/test test
```

The copy starts from the last commit, so commit your changes first, or copy them over. Pick a new name for every test. Each one keeps its own game, assets and logs in `~/.cache/rr-balance-bot/<name>`. When you are done, `git worktree remove --force` the copy, it gets big.

| File | Job |
| --- | --- |
| `bot.rs` | The player. Three skills: `low`, `mid` and `high` change how fast it reacts and how often it dodges |
| `batch.sh` | Plays many games at once. Each skill plays with a new save and with a full shop |
| `sum.py` | Floors reached. With `full`, one line per floor: time, hits per kill, damage taken, level |
| `why.py` | What hurt him, and what he was doing |

## Rules

- **Never your save.** Every game gets its own `XDG_DATA_HOME`.
- **Same bot for old and new.** After changing the bot, play the old numbers again before comparing.
- **A new save keeps its gold.** Run 2 has already been to the shop, so look at `by run nr` too.
- It picks relics at random and shows no fear. It finds walls and boring floors, not fun.

[[Balance]] · [[Combat tests]] · [[Practice rooms]]
