# Runtime stabilization — Phase 1

## Scope and baseline

The stabilization branch starts from main at `72bf862ba1061a269948971e02e662bdf3a13b21` (Bevy 0.17.3 / Vertical Slice 0.2.0). Keep the engine, lockfile, save format and game rules unchanged while restoring the validation baseline. Do not merge migrations or new content on the strength of a compile-only check.

### Observed CI evidence

- [Main run 50205691721](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50205691721): 36 independent simulation tests passed. `cargo fmt --all -- --check` failed on the Frame set tuple in src/features.rs; subsequent Clippy, Cargo tests, native/WASM checks, Linux package and launch smoke were skipped. This patch applies the exact formatting emitted by that job.
- [Previous main run 50202860976](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50202860976) (`6e68cc37`): simulation, check, package and launch-smoke jobs passed. Title, prologue and arena images were captured. The logs report llvmpipe CPU rendering and no audio device; the screenshots are not a full playthrough or proof of GPU performance/audio.
- Earlier launch smoke 50195545964 failed before screenshots because libxkbcommon-x11.so could not be loaded. Keep libxkbcommon-x11-0, libxkbcommon0 and libxcb-xkb1 in the Linux smoke job, check ldconfig, and retain logs/backtraces.

- [Phase 1 candidate push 50274293594](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50274293594) and [PR 50274350486](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50274350486) passed their intended gates for `56e02f2e`: independent simulation, fmt, Clippy, all-target tests, native/WASM checks, and Linux package/launch smoke on push. The launch evidence ZIP digest matched the published SHA-256; title, prologue and arena images were inspected. The log again reports llvmpipe software rendering and no audio device. PR #23 was merged as `e4757c145ba6675f0d49c1b326ed02d299a8428a`. The full playthrough, audio/device and performance gates remain open.

## Acceptance gates for the Phase 1 candidate commit

- [x] Independent simulation suite.
- [x] Formatting, Clippy, all-target Cargo tests (including Bevy adapter/state tests), locked native check and locked WASM check.
- [x] Linux release package and launch smoke on the exact candidate commit; inspect title/prologue/arena images and log.
- [ ] Rendered playthrough covering all three regions, both realms, blocked shifts, seal order, attack/dash/parry, memories, sanctuaries, pause/journal/map, retry, boss phases, victory and checkpoint clearing.
- [ ] Save/load across process restart, new-journey confirmation, malformed storage, storage failure/retry, and settings.
- [ ] Actual keyboard/gamepad/touch and audio on supported devices, WASM first-gesture playback, and performance/frame-pacing measurement.

The first three gates are the minimum for a verified technical baseline. The remaining gates are required before claiming alpha readiness; not all are automatable in the existing CI. Record failures independently and keep them visible. No native build, runtime, or device pass is claimed for the new candidate before the corresponding evidence exists.

## Next isolated work after a green baseline

1. Strengthen rendered smoke assertions: verify actual screen transitions and checkpoint behavior, not only process survival and screenshots. Preserve the existing smoke gate.
2. Address simulation time-step/input weaknesses and regression-test them separately.
3. Introduce action timing and enemy navigation improvements in independently validated gameplay changes.
4. Build one representative finished art/HUD slice and playtest it before expanding regions or upgrading the engine.

## Phase 2A — Analog movement

The input adapter already collects keyboard, gamepad and touch movement as a vector capped at unit length. The previous walk path normalized it again in `src/main.rs`, turning any accepted analog magnitude into full speed. Move the planar walking displacement rule into the independent simulation module: retain magnitudes from zero to one, cap larger vectors, retain Living 4.0 / Hollow 4.4 movement speed and preserve direction. A diagonal keyboard input must not exceed cardinal speed. Dash direction normalization, dash speed/timers, realm shift, collisions, input dead zones, save format, and engine dependencies are unchanged.

Regression coverage: stationary input, partial cardinal and diagonal input, maximum diagonal speed, oversized input and both realm speed caps. The new candidate must pass the independent suite, fmt/Clippy, all-target tests, locked native/WASM checks, Linux package and rendered launch. On supported devices, verify a graded stick/touch drag, diagonal keyboard movement and fixed-speed directional dash. No new candidate/device validation is claimed before evidence exists.

Time-step scheduling and action-edge buffering remain separate changes. Do not move this update path to FixedUpdate without defining input consumption, pause/realm transitions and collision-step policy.

## Phase 2B.1 — Bounded gameplay substeps (stacked candidate)

The old Update path truncated movement, fighter timers and enemy timers to 50 ms once per frame; a 120 ms frame therefore advanced gameplay only 50 ms. The engine-independent FramePlan splits accepted virtual frame time into at most four equal substeps no longer than 50 ms. A 120 ms frame now runs three 40 ms steps. Time beyond 200 ms is deliberately discarded (no accumulating debt, no unbounded catch-up after a hitch). Zero elapsed time still routes one step with dt=0. This is bounded variable-step subdivision, not a globally fixed physics timestep.

The GameplayStep schedule owns Flow -> Reset -> Layout -> Act -> Interact, including collision, realm shift, encounters, and discovery. The outer Update schedule runs the substep driver first, then presentation, combat visuals, HUD, audio, persistence, menus and touch UI once. State transitions from pre-update still preempt gameplay; outcomes are resolved after each substep and stop remaining steps on defeat/victory. Command edges from the collected frame are available in the first step only; held movement continues unless flow/reset clears it. Paused/intro/map/journal/terminal frames create no simulation backlog. A zero-time frame respects the same input/state policy.

Regression tests: frame partition/catch-up bounds, normal/zero/invalid time, one-shot Light/Dash edges, retained movement, real walking and fixed-speed dash displacement, single presentation per frame, pause/resume without debt, and immediate terminal-state stop. Realm speeds, analog walking, attack tuning, storage, engine and assets otherwise unchanged. Frame-derived audio and tutorial cues may still miss short transients; event-based cues and recovery-window command buffering are separate future work. Hardware feel, real frame pacing and rendered full-playthrough tests are not yet certified.

This candidate is stacked on Phase 2A PR #24. Do not merge it into the parent branch or main until the parent passes its full gates and is merged; then retarget to main and validate the exact candidate with independent simulation, fmt/Clippy/all-target tests, native/WASM, Linux package and rendered launch. Test a deliberately induced 80–200 ms hitch, pause/map/journal, retry/reset, gate completion, and both terminal outcomes on a rendered build. Do not claim a fixed timestep or a full combat redesign.

## Phase 2B.2 — Action input buffer and discrete attack timing (stacked candidate)

Stacked on Phase 2B.1 PR #25. The engine-independent Fighter now owns an expiring 180 ms single-command buffer and light/heavy windup, active and recovery windows; the Bevy adapter routes all four combat commands once per step and applies a single impact at active entry, with committed direction and realm. Keep the existing stamina, attack damage, reach, enemy telegraph tuning and total locks. Clear pending commands on leaving Playing, cancel the swing and buffer on successful realm shift, and reset all transient state when resetting the encounter. See SOUL_COMBAT.md for exact values and limitations.

Regression coverage includes timed windows, large-step crossing, combo damage, expiry, replacement, stamina, one-time execution, cancellation, real gameplay substeps and enemy HP, simultaneous input priority, pause and reset. Run the same exact-head CI and rendered smoke gates as the parent; after PR #25 is green and merged, retarget and revalidate this candidate before merging. Rendered playtest: confirm J/L/K/Shift on keyboard and gamepad/touch, early vs late buffer presses, attacks missing outside reach/behind walls, realm changes, retry and pause/resume, and synchronization during 80–200 ms hitches. Hardware/device validation remains outstanding.

## Phase 2C — Realm-aware enemy navigation

Stacked on PR #26. Enemies previously attempted to slide along each axis and could stall indefinitely when the player stood across the middle of a wall. The independent navigation module selects a visible waypoint around the current realm's wall. The encounter adapter supplies the existing substep movement budget only during Approach. No persistent route state or dependencies are added.

Regression coverage includes both directions around all six region/realm walls at two step sizes, direct movement, deterministic side choice, retargeting, blocked goals, arena boundaries, and a headless Bevy encounter where an enemy must round a wall before telegraphing and dealing damage. Run the existing simulation, formatting, Clippy, all-target tests, native/WASM, Linux packaging and launch checks. Retarget to main and revalidate after #26 merges. A rendered pursuit playtest and full device testing remain outstanding.

## Phase 3A — Campaign regression and state-aware Linux smoke

The post-Path-1 candidate adds a deterministic headless regression using
the real Bevy gameplay schedule and semantic commands. The test starts
at Title, opens and skips the prologue, completes all three regions,
visits each sanctuary, recovers each memory, opens both seals in the
required order, clears all encounters through the King's three realm
phases and enters the final gate. It checks the in-memory checkpoint
after each step, victory clearing, and returning to a title where Continue
is unavailable. A separate trial lets the Wanderer die to real enemy
damage and tests retry from that outcome. The driver reads geometry and
telegraph timings and sends movement and command inputs. It never sets
HP, transforms, progress, realms or screen state.

The Linux package smoke now uses real X11 keyboard events in Xvfb.
An opt-in, read-only observer (ECHO_QA_TRACE=1 on Linux) reports state
and the actual Bevy panel visibility after presentation. The shell
harness requires matching screen and panel states, moves and shifts,
checks that health, position, action timers and enemy state freeze under
pause, journal and map overlays, retries the region, changes settings
and verifies the written REBIRTH1 file. It shuts down the native process,
restarts from the saved profile and continues. A separately authored
second-region checkpoint fixture verifies the Continue and New Journey
confirmation flows. A malformed fixture verifies rejection and recovery.
No normal player storage is touched. Screenshots and assertion traces
are retained by CI. Capture waits for a nonblank rendered frame rather
than just trusting the ECS panel state. This rejects uniform frames;
it does not recognize text or replace visual inspection. Build and run
locally with an X11 display:

```sh
cargo build --locked -p echo-rebirth --release
xvfb-run -a -s "-screen 0 1280x800x24" bash tools/linux_smoke.sh target/release/echo-rebirth evidence
```

The tests use no Python and preserve the existing separate Python
tooling workflow. The headless campaign is not a rendered campaign
playthrough. The rendered smoke covers the menu, opening region and a
checkpoint fixture; hardware frame times, audible cues, visual quality
during boss combat, WASM browser execution and physical gamepad/touch
input still require separate playtests.

## Phase 3B — Mossbound Court presentation slice

Art direction: oxidized bronze and slate, rust-red cloth, pale masks,
green living vegetation and violet fractured stone. The environment
has a stepped foundation, ceremonial aisle, segmented bell arch,
realm-specific perimeter vegetation/ruins, sculpted seal/sanctuary
assemblies, and a fitted orthographic camera. Region geometry still
comes from echo-core (including wall dimensions and seal coordinates).
No decorative prop adds collision or changes progression. This is
original low-poly mesh art, not imported or final authored GLB assets.

The Wanderer, Sentinel/King and Wraith now have distinct mesh silhouettes.
Weapon, cloak, foot, and enemy poses respond to simulation state.
Radial enemy warning rings use the actual enemy reach; they still do
not override wall occlusion checks. Reduced motion suppresses decorative
bobbing and gait but keeps semantic poses and warning markers.

The HUD has separate numeric vitality, soul and stamina meters, a realm
name and shape label, current action/combination state and progress.
The keyboard legend hides under overlays and during touch play.
The menu groups settings in two columns with 44 px minimum targets,
retaining all existing input bindings and checkpoint confirmation.
DejaVu Sans and Serif subsets are embedded with their license to remove
missing English punctuation glyphs. This does not add RTL/localization.
The same master WAVs generated offline now ship embedded; see
assets/audio/README.md. Python remains strictly outside the runtime.

New native smoke coverage measures actual meter fill values, menu button
bounds and the combat HUD bounds in the observer, captures 1280x720
and 960x540 views, and exercises a real heavy attack key. Screenshots
still require manual inspection. This is not a hardware-performance
benchmark, a browser/device test or a listening test. Regions two/three
retain their simpler region-specific scenery even though they benefit
from shared characters, court architecture, lighting and interface.
