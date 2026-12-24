# OUT=x FLOOR=2 KEYS=400:Esc bash shot.sh
cd "$(dirname "$0")"; mkdir -p shots/$OUT; export OUT=$PWD/shots/$OUT; T=/home/edgarssilva/repos/relentless-revenge/target/debug
export BEVY_ASSET_ROOT=$PWD/game XDG_DATA_HOME=$PWD/testdata WINIT_UNIX_BACKEND=x11 RUST_LOG=error
export LD_LIBRARY_PATH=$T/deps:$(cd game; rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/lib; unset WAYLAND_DISPLAY
timeout ${MAX:-60} $T/rruisystem > $OUT/log.txt 2>&1; echo "exit $?" >> $OUT/log.txt
