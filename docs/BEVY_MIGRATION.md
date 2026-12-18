# Bevy migration: checkpoint 1 of 4
Base: runtime fix 92108c18b79772d57a012e78a8c27fddd2a2239a, not yet a verified playable baseline.
Target for this branch: exact Bevy 0.17.3. Change window resolution to integer tuple, enable the separated UI rendering feature and input focus, select zstd_rust and explicit std/async_executor, enable Bevy logs, configure getrandom wasm_js in the wasm target only. Keep game rules and storage format. The dependency resolver updates the existing tracked lock in a branch-scoped temporary job. Remove the write-enabled job once its lock commit is verified and trigger normal CI again. No handwritten lock.
Sources: https://bevy.org/learn/migration-guides/0-16-to-0-17/ and https://github.com/bevyengine/bevy/blob/v0.17.3/Cargo.toml
Acceptance: fmt, Clippy, locked Cargo tests and 32 independent simulation tests, locked native and WASM checks, Linux build and launch evidence. Compare with baseline; review title, intro, route, journal, realm switch and pause, input and persistence; no merging on compile alone.
Next checkpoints: 0.18, 0.19, 0.20 only after the previous checkpoint is validated. Inspect official guides and exact dependency features. Preserve independent simulation and profile compatibility. Device tests and profiling remain separate gates. No claim that this branch currently compiles or runs until CI returns.

Resolver succeeded (run 50199079699). Cargo.lock verified at 17417896b0f8924b9210e9fd6863d5876b3b87c6, with Bevy 0.17.3. The temporary write-enabled resolver has been removed. Normal locked CI is required on this final head.
