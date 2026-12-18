#!/usr/bin/env bash
set -euo pipefail
# Run within Xvfb on Linux; use an isolated profile. Never access the player's save.
mkdir -p evidence
export ECHO_DATA_DIR="${RUNNER_TEMP:?}/echo-smoke-$GITHUB_RUN_ID-$GITHUB_RUN_ATTEMPT"
mkdir -p "$ECHO_DATA_DIR"
export ECHO_SMOKE_TRACE=1 ECHO_LOW_GRAPHICS=1 WGPU_BACKEND=vulkan RUST_BACKTRACE=1 RUST_LOG=info
pid=""
cleanup() {
    if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
}
trap cleanup EXIT
start_game() {
    log="$1"
    ./dist/echo-rebirth >"$log" 2>&1 &
    pid=$!
    window=""
    for _ in $(seq 1 90); do
        kill -0 "$pid"
        window=$(xdotool search --pid "$pid" --name "Echo of the Abyss: Rebirth" 2>/dev/null | head -1 || true)
        if [ -n "$window" ]; then break; fi
        sleep 1
    done
    test -n "$window"
    xdotool windowfocus --sync "$window"
}
wait_state() {
    local expected="$1" last=""
    for _ in $(seq 1 60); do
        kill -0 "$pid"
        last=$(grep 'ECHO_SMOKE screen=' "$log" | tail -1 || true)
        if [[ "$last" == *"$expected"* ]]; then return 0; fi
        sleep 1
    done
    echo "Expected: $expected; last state: $last" >&2
    return 1
}
capture() {
    kill -0 "$pid"
    sleep 1
    import -window "$window" "evidence/$1.png"
    test -s "evidence/$1.png"
}
key() { xdotool key --clearmodifiers "$1"; }
start_game evidence/game.log
wait_state 'screen=title realm=Living region=1 checkpoint=false'
capture title
key 1
wait_state 'screen=prologue'
capture prologue
key Escape
wait_state 'screen=arena realm=Living region=1 checkpoint=true'
capture arena
key space
wait_state 'screen=arena realm=Hollow'
capture hollow
key m
wait_state 'screen=map realm=Hollow'
capture map
key Escape
wait_state 'screen=arena realm=Hollow'
key c
wait_state 'screen=journal realm=Hollow'
capture journal
key Escape
wait_state 'screen=arena realm=Hollow'
key Escape
wait_state 'screen=pause realm=Hollow'
capture pause
key F7
wait_state 'screen=pause realm=Hollow region=1 checkpoint=true music=false'
test -s "$ECHO_DATA_DIR/profile-v1.txt"
grep -Eq '^REBIRTH1\|0\|' "$ECHO_DATA_DIR/profile-v1.txt"
cp "$ECHO_DATA_DIR/profile-v1.txt" evidence/saved-profile.txt
cleanup
pid=""
start_game evidence/relaunch.log
wait_state 'screen=title realm=Living region=1 checkpoint=true music=false'
capture continue
key 2
wait_state 'screen=arena realm=Living region=1 checkpoint=true music=false pending=false'
capture resumed
! grep -qi 'panicked at' evidence/game.log evidence/relaunch.log
echo "PASS: title, prologue, arena, realm, map, journal, pause, persisted setting, continue after relaunch" | tee evidence/result.txt
