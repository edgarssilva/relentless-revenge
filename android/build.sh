#!/usr/bin/env bash
# Builds the game for a phone: android/relentless-revenge.apk
#   ./build.sh            only build
#   ./build.sh install    also put it on the phone at the USB cable and start it
#   ./build.sh logs       show what the game on the phone says
set -euo pipefail
cd "$(dirname "$0")"

export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
if [[ -z "${JAVA_HOME:-}" ]]; then
    JAVA_HOME="$(mise where java@temurin-21.0.13.1+2.0.LTS)"
    export JAVA_HOME
fi
adb="$ANDROID_HOME/platform-tools/adb"
app=com.relentlessrevenge.game

if [[ "${1:-}" == logs ]]; then
    exec "$adb" logcat --pid="$("$adb" shell pidof "$app:game")"
fi

# arm64-v8a is every phone of today, x86_64 is the emulator on a PC.
abi="${ABI:-arm64-v8a}"
libs=app/src/main/jniLibs
rm -rf "$libs"
cargo ndk -t "$abi" -P 26 -o "$libs" build --release -p relentless-revenge-android
./gradlew --quiet assembleDebug
cp app/build/outputs/apk/debug/app-debug.apk relentless-revenge.apk
echo "Ready: $PWD/relentless-revenge.apk"

if [[ "${1:-}" == install ]]; then
    "$adb" install -r relentless-revenge.apk
    "$adb" shell am start -n "$app/.StartActivity"
fi
