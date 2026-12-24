#!/bin/bash
# batch.sh <name> <sessions> <runs>
# Plays many games at once. Run it from the copy of the repo that has the bot built in.
# Everything lands in a new folder, $OUT/<name>. The real save is never touched.
# RANK = shop ranks of the "max" save, MIN = minutes per game, PAR = games at once.
[ $# = 3 ] || { sed -n '2,5p' "$0"; exit 1; }
W=$PWD; name=$1; sessions=$2; runs=$3; RANK=${RANK:-10}; S=${OUT:-$HOME/.cache/rr-balance-bot}/$name
mkdir -p "$(dirname "$S")" && mkdir "$S" || { echo "pick a new name"; exit 1; }
mkdir "$S/res" "$S/data"; cp "$W/target/debug/isometric" "$S/game"; cp -r "$W/assets" "$S/assets"
export LD_LIBRARY_PATH=$W/target/debug/deps:$W/target/debug:$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/lib
export BEVY_ASSET_ROOT=$S RUST_LOG=error RR_RUNS=$runs RR_MINUTES=${MIN:-60}
for s in $(seq "$sessions"); do for sk in low mid high; do for m in fresh max; do
  d=$S/data/$sk-$m-$s; mkdir -p "$d/relentless_revenge"
  [ $m = max ] && echo "{\"coins\":0,\"blades\":$RANK,\"hide\":$RANK,\"combat_dashes\":199,\"style\":\"Standard\",\"slime_kills\":5,\"keeper_kills\":3}" > "$d/relentless_revenge/progression.json"
  echo "XDG_DATA_HOME=$d RR_BOT=$sk RR_LOG=$S/res/$name-$sk-$m-$s.log nice -n 15 timeout 3000 $S/game >/dev/null 2> >(head -c 20000 > $d/err)"
done; done; done | xargs -P "${PAR:-11}" -I{} bash -c '{}'
