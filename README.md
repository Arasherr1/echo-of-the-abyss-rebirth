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
- Procedural cathedral scenery, masked Wanderer, realm-specific lamps and shapes, original synthesized ambient layers and spatial cues, skippable prologue, memory journal, and discovery-dependent ending.
- Title and pause screens, an optional action tutorial, New Journey replacement confirmation, Continue, reduced motion, and independent audio settings.
- Versioned REBIRTH1 profile in native per-user storage (or browser localStorage when run on WASM). Continue restores the saved region entry and discoveries/sanctuary flags, not exact combat state or position. New Journey replaces the checkpoint after the prologue. Victory clears the checkpoint.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets
cargo test --locked --all-targets
cargo check --locked --all-targets
rustup target add wasm32-unknown-unknown
cargo check --locked --target wasm32-unknown-unknown
```

The [Genesis CI workflow](.github/workflows/ci.yml) also runs the independent simulation tests, packages a Linux release build after checks on pushes, and captures launch screenshots. A successful compile or launch smoke does not certify a full playthrough, hardware performance, audible sound, browser execution, mobile packaging, or device input.

Keep Bevy pinned while stabilizing the current slice. Review the [runtime gates and evidence](docs/RUNTIME_STABILIZATION.md), [design brief](docs/DESIGN.md), [visual system](docs/VISUAL_SYSTEM.md), and [feature plugins](docs/FEATURE_PLUGINS.md). Engine migration, browser deployment, mobile packaging, final art and localization are separate validation milestones.
