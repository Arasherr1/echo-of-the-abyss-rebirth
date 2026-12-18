# Runtime stabilization — Phase 1

## Scope and baseline

The stabilization branch starts from main at `72bf862ba1061a269948971e02e662bdf3a13b21` (Bevy 0.17.3 / Vertical Slice 0.2.0). Keep the engine, lockfile, save format and game rules unchanged while restoring the validation baseline. Do not merge migrations or new content on the strength of a compile-only check.

### Observed CI evidence

- [Main run 50205691721](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50205691721): 36 independent simulation tests passed. `cargo fmt --all -- --check` failed on the Frame set tuple in src/features.rs; subsequent Clippy, Cargo tests, native/WASM checks, Linux package and launch smoke were skipped. This patch applies the exact formatting emitted by that job.
- [Previous main run 50202860976](https://github.com/arasher1200-pixel/echo-of-the-abyss-rebirth/actions/runs/50202860976) (`6e68cc37`): simulation, check, package and launch-smoke jobs passed. Title, prologue and arena images were captured. The logs report llvmpipe CPU rendering and no audio device; the screenshots are not a full playthrough or proof of GPU performance/audio.
- Earlier launch smoke 50195545964 failed before screenshots because libxkbcommon-x11.so could not be loaded. Keep libxkbcommon-x11-0, libxkbcommon0 and libxcb-xkb1 in the Linux smoke job, check ldconfig, and retain logs/backtraces.

## Acceptance gates for the candidate commit

- [ ] Independent simulation suite.
- [ ] Formatting, Clippy, all-target Cargo tests (including Bevy adapter/state tests), locked native check and locked WASM check.
- [ ] Linux release package and launch smoke on the exact candidate commit; inspect title/prologue/arena images and log.
- [ ] Rendered playthrough covering all three regions, both realms, blocked shifts, seal order, attack/dash/parry, memories, sanctuaries, pause/journal/map, retry, boss phases, victory and checkpoint clearing.
- [ ] Save/load across process restart, new-journey confirmation, malformed storage, storage failure/retry, and settings.
- [ ] Actual keyboard/gamepad/touch and audio on supported devices, WASM first-gesture playback, and performance/frame-pacing measurement.

The first three gates are the minimum for a verified technical baseline. The remaining gates are required before claiming alpha readiness; not all are automatable in the existing CI. Record failures independently and keep them visible. No native build, runtime, or device pass is claimed for the new candidate before the corresponding evidence exists.

## Next isolated work after a green baseline

1. Strengthen rendered smoke assertions: verify actual screen transitions and checkpoint behavior, not only process survival and screenshots. Preserve the existing smoke gate.
2. Address simulation time-step/input weaknesses and regression-test them separately.
3. Introduce action timing and enemy navigation improvements in independently validated gameplay changes.
4. Build one representative finished art/HUD slice and playtest it before expanding regions or upgrading the engine.
