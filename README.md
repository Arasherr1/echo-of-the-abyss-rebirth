# Echo of the Abyss: Rebirth
Genesis 0.1 — Rust / Bevy 0.16.1. Original dual-realm prototype remains separate.

This is an initial greybox foundation, not a finished game. It contains a 3D arena viewed from above, realm-dependent barriers, two seals and a gate. Soul Combat adds an initial encounter with three realm-bound foes, light/heavy echoes, a three-hit combo, dash, parry, stamina and defeat/restart. The art pass adds procedural cathedral scenery, a masked Wanderer, realm-specific ornaments, a backed HUD, gate completion and restart.

## Run locally
Install stable Rust and Linux native dependencies if applicable (libasound2-dev, libudev-dev, pkg-config, libx11-dev, libxi-dev, libxcursor-dev, libxrandr-dev).
```sh
cargo run
cargo test
rustup target add wasm32-unknown-unknown
cargo check --target wasm32-unknown-unknown
```
WASD/arrows move; Space switches realms; Shift dashes; J light echo; L heavy echo; K parry; R restarts. Activate both seals by walking near them in the matching reality and clear the encounter to open the gate.

The engine is deliberately pinned to a known API baseline. Upgrade only with validation. Browser deployment, mobile controls and localization are separate milestones. See docs/DESIGN.md and docs/VISUAL_SYSTEM.md. Graphics remain procedural prototype assets pending actual render review.

## Living Worlds
Three sequential regions, distinct realm-wall layouts, ordered seals, optional hidden memories, one-use sanctuaries, and a paused route panel (M). E interacts; R retries the current region from its entry with restored resources; N starts a new expedition. Checkpoints are in-memory only; exiting the process loses progress. Art remains procedural.

## Immersion
Original procedural ambient score (Living, Hollow, tension layers), spatial cues and footsteps, skippable three-panel prologue, unlocked memory journal, discovery-dependent ending text, character motion and motes. Enter advances prologue; Esc skips; C opens journal; F7 music, F8 effects, F9 reduced motion. Journal and intro pause gameplay. Audio is synthesized in Rust at startup, no external samples. Native audio and WASM autoplay must be tested on devices; no recorded voice or final cinematic assets.
