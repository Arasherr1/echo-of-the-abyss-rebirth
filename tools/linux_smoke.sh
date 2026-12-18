#!/usr/bin/env bash
# Run the native, packaged game under an existing X display (CI uses Xvfb).
# Drive real keyboard events; the observer only reads the game and UI state.
set -euo pipefail

binary=$(realpath "${1:?path to echo-rebirth}")
mkdir -p "${2:?evidence directory}"
evidence=$(realpath "$2")
profile_dir=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/echo-smoke.XXXXXX")
export ECHO_DATA_DIR="$profile_dir"
export XDG_DATA_HOME="$profile_dir/xdg"
export ECHO_LOW_GRAPHICS=1 ECHO_QA_TRACE=1 NO_COLOR=1
export WGPU_BACKEND=vulkan RUST_BACKTRACE=1 RUST_LOG=info
profile="$profile_dir/profile-v1.txt"
pid=""
window=""
log=""

stop() {
    if [[ -n $pid ]]; then
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
        pid=""
    fi
}
cleanup() {
    local result=$?
    stop
    if (( result != 0 )); then
        echo "Smoke assertion failed; recent log:" >&2
        [[ -z $log ]] || tail -100 "$log" >&2
    fi
    rm -rf -- "$profile_dir"
    exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT TERM

latest() {
    awk 'index($0, "ECHO_QA ") { line=substr($0,index($0,"ECHO_QA ")+8) }
         END { print line }' "$log"
}
ensure_alive() {
    kill -0 "$pid"
    if grep -q 'panicked at' "$log"; then
        echo "Game panicked" >&2
        return 1
    fi
}
await_match() {
    local expected=$1 snapshot
    for _ in $(seq 1 160); do
        ensure_alive
        snapshot=$(latest)
        if [[ $snapshot == *"$expected"* ]]; then
            return
        fi
        sleep .25
    done
    echo "Expected: $expected" >&2
    echo "Latest: $(latest)" >&2
    return 1
}
screen() {
    case "$1" in
        Title|Paused) await_match "state=$1 menu=1 story=0 map=0 outcome=0" ;;
        Intro|Journal) await_match "state=$1 menu=0 story=1 map=0 outcome=0" ;;
        Playing) await_match "state=Playing menu=0 story=0 map=0 outcome=0" ;;
        Map) await_match "state=Map menu=0 story=0 map=1 outcome=0" ;;
        *) echo "Unexpected smoke screen $1" >&2; return 1 ;;
    esac
}
launch() {
    log="$evidence/$1.log"
    "$binary" >"$log" 2>&1 &
    pid=$!
    window=""
    for _ in $(seq 1 160); do
        ensure_alive
        window=$(xdotool search --onlyvisible --name "Echo of the Abyss: Rebirth" 2>/dev/null | head -1 || true)
        [[ -n $window ]] && break
        sleep .25
    done
    test -n "$window"
    xdotool windowfocus --sync "$window"
    screen Title
}
press() {
    ensure_alive
    xdotool keydown "$1"
    sleep .12
    xdotool keyup "$1"
}
has_visible_content() {
    local deviation
    deviation=$(convert "$1" -colorspace gray -format '%[fx:standard_deviation]' info:) || return 1
    awk -v deviation="$deviation" 'BEGIN { exit !(deviation > 0.005) }'
}
capture() {
    local file="$evidence/$1.png"
    await_match 'meters=1 ui_fit=1 '
    # Visibility is reported by the ECS before the render thread presents.
    # On a cold software renderer the window can still contain a blank frame.
    # Allow it to present, but never pass on a uniform screenshot.
    for _ in $(seq 1 60); do
        sleep .45
        ensure_alive
        rm -f -- "$file"
        if import -window "$window" "$file" && has_visible_content "$file"; then
            latest >> "$evidence/assertions.txt"
            return
        fi
    done
    echo "No nonblank rendered frame captured for $1" >&2
    return 1
}
expect_profile() {
    local expected=$1
    await_match "profile=$expected "
    for _ in $(seq 1 80); do
        ensure_alive
        if [[ -f $profile && $(cat "$profile") == "$expected" ]]; then
            return
        fi
        sleep .25
    done
    echo "Checkpoint file did not match the observed profile" >&2
    return 1
}
gameplay() {
    # Capture only gameplay fields, independent of menu messages and settings.
    latest | awk '{for(i=1;i<=NF;i++) if($i ~ /^(region|realm|x|z|hp|energy|stamina|foes|foe_state|recovery|dash|parry|attack|lesson)=/) printf "%s ", $i}'
}
freeze() {
    local before after
    before=$(gameplay)
    test -n "$before"
    xdotool keydown d j
    sleep 1
    xdotool keyup j d
    after=$(gameplay)
    if [[ $before != "$after" ]]; then
        echo "Gameplay changed beneath overlay: $before -> $after" >&2
        return 1
    fi
}
default="REBIRTH1|1|1|0|70|80|0,0,0"
custom="REBIRTH1|0|0|1|80|90|0,0,0"

# Fresh process: lack of checkpoint, actual prologue and skip, real gameplay.
launch fresh
capture title
xdotool windowsize --sync "$window" 960 540
await_match 'viewport=960x540 '
capture compact-title
xdotool windowsize --sync "$window" 1280 720
await_match 'viewport=1280x720 '
press 2
await_match 'message="No checkpoint yet. Choose New Journey."'
screen Title
press 1
screen Intro
await_match "page=0"
test ! -e "$profile"
press Return
await_match "page=1"
screen Intro
capture prologue
press Escape
screen Playing
expect_profile "$default"
capture arena

# Tutorial movement and realm change; neither writes a new checkpoint.
xdotool keydown d
sleep .55
xdotool keyup d
await_match "lesson=1"
press space
await_match "region=0 realm=Hollow"
await_match "lesson=2"
capture hollow
# Actual heavy attack input. Read the semantic attack phase from the
# observer rather than requiring a screenshot at a sub-frame timing.
start_line=$(wc -l < "$log")
press l
for _ in $(seq 1 80); do
    ensure_alive
    if tail -n "+$((start_line+1))" "$log" | grep -E 'ECHO_QA .*attack=(Windup|Active|Recovery) ' >/dev/null; then
        break
    fi
    sleep .05
done
tail -n "+$((start_line+1))" "$log" | grep -E 'ECHO_QA .*attack=(Windup|Active|Recovery) ' > "$evidence/combat-trace.txt"
test -s "$evidence/combat-trace.txt"
capture combat
press Escape
screen Paused
freeze
capture pause
press Escape
screen Playing
press c
screen Journal
freeze
capture journal
press c
screen Playing
press m
screen Map
freeze
capture map
press m
screen Playing
press r
await_match "region=0 realm=Living x=0.000 z=4.000 hp=100.000"
press Escape
screen Paused
# Confirm every settings event before sending the next one.  Software Vulkan
# can leave the main thread busy long enough for back-to-back synthetic key
# events to be coalesced by X11, which made this assertion runner-dependent.
press F7
await_match 'profile=REBIRTH1|0|1|0|70|80|0,0,0 '
press F8
await_match 'profile=REBIRTH1|0|0|0|70|80|0,0,0 '
press F9
await_match 'profile=REBIRTH1|0|0|1|70|80|0,0,0 '
press 3
await_match 'profile=REBIRTH1|0|0|1|80|80|0,0,0 '
press 4
expect_profile "$custom"
capture preferences
cp "$profile" "$evidence/saved-profile.txt"
stop

# A real restart reads the file produced by the first process.
launch restart
expect_profile "$custom"
capture restart-title
press 2
screen Playing
await_match "region=0 realm=Living"
await_match "lesson=5"
capture continue
xdotool windowsize --sync "$window" 960 540
await_match 'viewport=960x540 '
capture compact-arena
stop

# Documented test fixture for a checkpoint in the second region, with a
# recovered memory and used sanctuary. Verify Continue and New confirmation.
fixture="REBIRTH1|0|0|1|80|90|1,1,1"
printf '%s' "$fixture" >"$profile"
launch fixture
expect_profile "$fixture"
press 1
screen Title
await_match "new_confirm=1"
await_match 'message="Choose New Journey again to replace the checkpoint"'
expect_profile "$fixture"
capture confirm-new
# From the confirmation screen Continue must still restore the old checkpoint.
press 2
screen Playing
await_match "region=1 realm=Living"
await_match "new_confirm=0"
expect_profile "$fixture"
capture second-region
press Escape
screen Paused
press 1
await_match "new_confirm=1"
await_match 'message="Choose New Journey again to replace the checkpoint"'
screen Paused
press 1
screen Intro
expect_profile "$fixture"
press Escape
screen Playing
expect_profile "$custom"
await_match "region=0 realm=Living"
capture new-journey
stop

# Malformed profile must not create a false Continue path or be silently
# rewritten until the player chooses a new journey.
invalid="REBIRTH1|1|1|0|70|80|3,0,0"
printf '%s' "$invalid" >"$profile"
launch invalid
await_match 'message="Invalid checkpoint ignored"'
capture invalid-checkpoint
press 2
await_match 'message="No checkpoint yet. Choose New Journey."'
screen Title
test "$(cat "$profile")" = "$invalid"
press 1
screen Intro
press Escape
screen Playing
expect_profile "$default"
capture recovery
ensure_alive
echo "PASS: native screen, overlay, input, settings and process-restart assertions"
