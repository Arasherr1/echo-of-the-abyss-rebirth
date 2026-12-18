# Echo of the Abyss: Rebirth

Vertical Slice 0.2.0 — Rust / Bevy 0.17.3

A desktop-first, original 3D dark-fantasy prototype. The Wanderer moves between the Living and Hollow realities, awakens seals, discovers hidden memories, fights realm-bound enemies, and confronts the Hollow King. This is **pre-alpha**, with procedural prototype visuals and provisional combat tuning, not a public release.

## Run locally

Use the toolchain pinned in `rust-toolchain.toml` and the tracked `Cargo.lock`. On Ubuntu/Debian, install native build dependencies (libasound2-dev, libudev-dev, pkg-config, libx11-dev, libxi-dev, libxcursor-dev, libxrandr-dev) and runtime X11 dependencies (libxkbcommon-x11-0, libxkbcommon0, libxcb-xkb1). The Linux launch smoke additionally uses Xvfb and Mesa Vulkan software rendering.

```sh
cargo run --locked
cargo run --locked --release
```

## Controls

| Action | Keyboard |
| --- | --- |
| Move | WASD / arrow keys |
| Change reality | Space |
| Dash | Shift |
| Light / heavy echo | J / L |
| Parry | K |
| Interact | E |
| Journal / route | C / M |
| Retry current region | R |
| Pause / back | Esc |
| New / continue (menu) | 1 / 2 |
| Music / effects volume (menu) | 3 / 4 |
| Toggle music / effects / reduced motion | F7 / F8 / F9 |

Awaken both seals in their matching realities (respect the region-specific seal order), defeat all foes, and enter the northern gate. The journal and route screen pause play. Gamepad and touch mappings exist but remain prototype inputs pending device testing; see [pre-alpha hardening](docs/PRE_ALPHA_HARDENING.md).

## Current vertical slice

- Three sequential regions: Mossbound Court, Drowned Cloister, Veil Observatory; region-specific realm walls, ordered seals, hidden memories, one-use sanctuaries.
- Soul Combat: light/heavy echoes, a three-hit combo, dash, parry, stamina, realm-bound Sentinel and Wraith enemies, defeat/retry, and three health phases of the Hollow King.
- Original sculpted low-poly court, masked Wanderer, realm-specific materials and landmarks, embedded original mastered ambient layers and spatial cues, skippable prologue, memory journal, and discovery-dependent ending.
- Title and pause screens, an optional action tutorial, New Journey replacement confirmation, Continue, reduced motion, and independent audio settings.
- Versioned REBIRTH1 profile in native per-user storage (or browser localStorage when run on WASM). Continue restores the saved region entry and discoveries/sanctuary flags, not exact combat state or position. New Journey replaces the checkpoint after the prologue. Victory clears the checkpoint.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets
cargo test --locked --workspace --all-targets
cargo check --locked --all-targets
rustup target add wasm32-unknown-unknown
cargo check --locked -p echo-rebirth --target wasm32-unknown-unknown
```

The [Genesis CI workflow](.github/workflows/ci.yml) also runs the independent simulation tests, packages a Linux release build after checks on pushes, and captures screenshots and verifies menu screens, movement, overlays and checkpoint restart. A successful compile or launch smoke does not certify a full playthrough, hardware performance, audible sound, browser execution, mobile packaging, or device input.

Keep Bevy pinned while stabilizing the current slice. Review the [runtime gates and evidence](docs/RUNTIME_STABILIZATION.md), [design brief](docs/DESIGN.md), [visual system](docs/VISUAL_SYSTEM.md), and [feature plugins](docs/FEATURE_PLUGINS.md). Engine migration, browser deployment, mobile packaging, final art and localization are separate validation milestones.

## Optional Python development tools

The root game defaults to Rust and Bevy. Cargo builds the game and dependency-free
`crates/echo-core` by default. The desktop extension is opt-in even with
`cargo test --locked --workspace`. No interpreter, wheel, contributor-generated audio or model is
needed to build, run or package the game. Python tooling has a [separate workflow](.github/workflows/python.yml).

From the repository root use Rust 1.100.1 and **CPython 3.12.16** on desktop.
The interpreter pin lives in `crates/echo-py/.python-version`. On Windows use
`.venv\\Scripts\\activate` in place of the POSIX activation line.

```sh
python3.12 -m venv .venv
. .venv/bin/activate
python -m pip install -r tools/requirements.txt
maturin build --release --locked -m crates/echo-py/Cargo.toml -o dist
python -m pip install --force-reinstall dist/echo_py-*.whl
python tools/data.py --check
python -m unittest discover -s tools
python tools/balance.py --count 2000 --seed 271828 --log dist/trials.jsonl > dist/balance.csv
python tools/telemetry.py dist/trials.jsonl
```

Rebuild and reinstall the wheel after Rust or data changes. Open the
[executed notebook](analysis/balance.ipynb) in a notebook editor with this
environment as its kernel, or inspect the [baseline CSV](analysis/balance.csv).
The notebook reruns the simulation in memory. For a quick check use `--count 10`.

- Edit `data/design.json`, run `python tools/data.py` and commit the source and
  regenerated `crates/echo-core/data/*.json` together. Rust reads those tables
  at compile time. Validate with `python tools/data.py --check` and
  `cargo test --locked --workspace`.
- Run `python tools/audio.py` to generate and verify 13 mono 22.05 kHz PCM16
  WAVs. The tracked masters in assets/audio are embedded in the game (no Python at build or play time). To audition replacements on desktop run
  `ECHO_AUDIO_DIR=assets/generated/audio cargo run --locked -p echo-rebirth`.
  Missing or mismatched override files fall back to the bundled masters.
- Optionally run `blender -b --factory-startup --python-exit-code 1 --python tools/shrine.py`
  in Blender 4.3.2 to export `assets/generated/models/shrine.glb`.
  Use `cargo check --locked -p echo-rebirth --features gltf` to check loader support.
  The scene still uses procedural props.
- `python tools/release.py` creates a native release ZIP and SHA-256 sidecar
  in `dist/`. Use `--debug` for a development package. Normal Cargo release
  builds and Genesis CI remain independent.

See the [decision and experiment notes](docs/PYTHON_TOOLING.md) for scope,
file formats, policy assumptions and platform tradeoffs.
