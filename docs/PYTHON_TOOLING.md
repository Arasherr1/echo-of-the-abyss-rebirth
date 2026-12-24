# PY-01: dependency-free core

The six existing pure modules move unchanged to `crates/echo-core`. The application library re-exports their public modules; Bevy adapters remain in the root package. No Python dependency, runtime change, or save migration is introduced.

Validate with `cargo test --locked -p echo-core`, `cargo test --locked --workspace --all-targets`, and the existing native/WASM gates. The independent rustc CI job now targets the core directly. Future Python bindings must remain separate from the runtime dependency graph.

Risk: workspace/package boundaries and visibility; CI must pass before merge. Device and visual parity require separate playtesting.
