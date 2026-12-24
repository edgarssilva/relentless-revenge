# a copy of the game only for taking pictures of its menus. never touches the real game
cd "$(dirname "$0")"; R=/home/edgarssilva/repos/relentless-revenge
rm -rf game/src game/assets; git -C $R archive 20c0f6a src assets Cargo.lock Cargo.toml rust-toolchain.toml | tar x -C game; cp rust-toolchain.toml . 2>/dev/null
sed 's/^name = "isometric"/name = "rruisystem"/' game/Cargo.toml > game/C.tmp; mv game/C.tmp game/Cargo.toml; sed -i 's/^name = "isometric"/name = "rruisystem"/' game/Cargo.lock
grep -rl "embedded://isometric" game/src | xargs -r sed -i 's#embedded://isometric#embedded://rruisystem#'
sed -i 's/&& !portal.is_open() {/\&\& false {/' game/src/floor.rs
cp shot.rs game/src/shot.rs
python3 - <<'P'
f='game/src/main.rs'; s=open(f).read()
s=s.replace("mod state;","mod shot;\nmod state;").replace("DefaultPlugins.set(ImagePlugin::default_nearest())","DefaultPlugins.set(ImagePlugin::default_nearest()).set(shot::window())").replace("        .run();","        .add_plugins(shot::plugin)\n        .run();")
open(f,'w').write(s)
P
cd game && CARGO_TARGET_DIR=$R/target cargo build --locked --offline 2>&1 | grep -E -A8 "^error|Finished"
