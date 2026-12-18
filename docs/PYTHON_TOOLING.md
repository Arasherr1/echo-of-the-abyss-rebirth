# Python integration decision

## Decision for the vertical slice

| Path | Decision | Effort and risk estimate | Platform effect |
|---|---|---|---|
| 1 · Offline tools | Go | Medium initial refactor, low shipping risk. Maintain one simulation and rebuild the wheel after changes. | Desktop tools only. Rust game stays independent on every target. |
| 2 · Embed CPython | No-go | A desktop proof of concept could take days. Packaging, isolation and compatibility testing would take weeks. High ongoing risk. | Each desktop needs an interpreter distribution. Mobile and browser require separate integration work. |
| 3 · Rewrite | No-go | Months for one engineer to approach feature and test parity, with high regression risk. | New exporters, storage and input validation on every target. |

Estimates assume one engineer familiar with the slice. They are planning judgments without performance or package-size benchmarks. Only Path 1 is implemented.

## Shared simulation and data

At the reviewed base (PR #27, 52d49c1) the game had 72 tests, including 56 engine-free tests. This is a later revision than the 32-test inventory. The game re-exports the dependency-free core. The optional PyO3 0.27.2 wheel links to that core directly, avoiding the game's Bevy dependency. Check the boundary with `cargo tree --locked -p echo-core` and `cargo tree --locked -p echo-py --features bindings`.

The shared battle handles XZ movement, wall occlusion, attack commitment, reach, facing, shifts, pursuit, foe phases and damage. Bevy still owns input edges, frame subdivision, world interactions, presentation and save handling. A trial calls the same movement, optional shift and encounter logic at **1/60 s**. Game frames use bounded variable substeps, so this is not a recording of a rendered playthrough. REBIRTH1 is unchanged.

```python
import echo_py as game

fight = game.Trial(2, boss_only=True)
print(game.region(2)["name"], fight.foes[0].kind)
result = fight.step((0.0, -1.0), "light")
print(fight.journey.health, fight.fighter.stamina, fight.starved)
```

Journey, Fighter and Foe are read-only snapshots. Movement is an XZ axis. Supply one of light, heavy, parry, dash or None, with optional `shift=True`. The result is 1 for a clear, -1 for death and 0 while active. Subsequent valid steps freeze terminal state.

The named design file is the editable source. The generator validates exact keys, duplicate keys, finite numbers, fixed counts, encounter types, boss location and geometry. It writes compact JSON arrays in a restricted subset that also forms typed Rust expressions. The core includes **trusted repository files only** via `include!`. There is no runtime parser, hot reload or untrusted mod loader. The schema assumes three regions, two realms, one rectangular wall per realm and three enemy slots. Regeneration and the Python parity check protect against stale arrays. Rust tests retain baseline timing and geometry expectations that may need review for deliberate retuning.

## Interpreting the baseline

The [notebook](../analysis/balance.ipynb) uses a fresh Python Random instance per seed, paired across all policies and scenarios. Seeds 271828 through 273827 vary initial delay (0–60 ticks), input spacing (4–24 ticks), defensive timing (70–230 ms) and approach speed (55–100%). The bots steer directly at the nearest active foe and shift when none remains in that realm. All know exact enemy telegraphs. Mash-light attacks early. Parry-timer and dash-dodge pause near impact and attempt defense. The isolated boss uses its real spawn and realm phases. No random source enters the game.

A clear defeats all enemies before the 45-second cap. Timeouts count against win rate. TTK is a wins-only mean. Damage and insufficient-stamina rejections include all trials. The model starts each fight at full resources and omits shrines, objectives, route progression, perception errors and hardware latency. Equal seeds target repeatability with the same wheel, interpreter and platform. Cross-platform bit equality is untested.

The saved results show a time versus damage tradeoff and saturated win rates. Try heavy combos and human reaction traces before changing balance. A sustained dash test exercises stamina rejection independently.

The log helper accepts local UTF-8 JSONL, one record per fight. Human playtests can be entered manually using elapsed gameplay time converted to 60 Hz ticks. Keep human and simulated policy names distinct. No data is collected or transmitted by the game.

```json
{"scenario":"Mossbound Court","policy":"human","outcome":"win","ticks":600,"damage":18,"starved":1}
```

Use win, loss or timeout. The optional seed identifies a simulated trial. The analyzer groups by scenario and policy. Use the [README commands](../README.md#optional-python-development-tools) to regenerate the reports.

The WAV tool renders the original Rust motifs, applies a 20 Hz high-pass, 5 ms edge fades and -3 dBFS sample-peak normalization. Check levels by ear before adopting masters. Blender exports a self-contained glTF 2.0 binary in metres, Y-up, with six meshes and three materials. The optional loader uses the [Bevy 0.17.3 bevy_gltf feature](https://docs.rs/bevy/0.17.3/bevy/#features). The working output directory assets/generated is ignored. The bundled audio masters under assets/audio are tracked and embedded in the game; optional generated GLB models remain outside the default package. See assets/audio/README.md for the regeneration and audition procedure.

## Path 2 · Embedded scripting assessment

[PyO3 can call Python from Rust](https://pyo3.rs/main/python-from-rust). A desktop host would need to initialize CPython, control module paths, handle exceptions and ship or require matching libraries. Bundling the interpreter, standard library and extensions increases distribution size. The pinned standard CPython build has a [GIL](https://pyo3.rs/main/performance.html). Per-entity callbacks add conversion, dispatch and synchronization costs. Batch coarse events if that requirement ever changes. Arbitrary script state, wall clocks, I/O and unordered side effects complicate independent replay tests. Determinism would need an explicit command boundary, resource limits and controlled inputs.

CPython documents [Emscripten and WASI](https://docs.python.org/3/library/intro.html#webassembly-platforms), which require host services outside this project's wasm32-unknown-unknown target. A browser Python runtime would be a separate deployment architecture. [Android](https://docs.python.org/3/using/android.html) and [iOS](https://docs.python.org/3/using/ios.html) support embedding with platform-specific interpreter, library and application packaging. These costs conflict with the no-runtime-Python constraint.

If modding becomes a product requirement, start with validated data. For more behavior, consider a small command API with script budgets outside the simulation.

- [Rhai](https://github.com/rhaiscript/rhai/releases) has an active upstream release history and a Rust-native interpreter. It avoids a separate C runtime. Evaluate it first for restricted authored rules.
- [Lua via mlua](https://github.com/mlua-rs/mlua/releases) also has active releases and a familiar modding ecosystem. It adds VM selection, native integration and sandboxing work. Neither standalone library depends on Bevy, so a custom adapter owns compatibility.
- [bevy_mod_scripting](https://github.com/makspll/bevy_mod_scripting#bevy-compatibility) is active, but its version numbers differ from Bevy's. The [published crate index](https://index.crates.io/be/vy/bevy_mod_scripting) lists 0.17.0 for Bevy 0.16 and 0.18.0 for Bevy ^0.17. The latter range admits 0.17.3, including the Lua and Rhai adapters' Bevy subcrates. The upstream table lists 0.17.0 for that line and warns about generated bindings. Newer releases target newer Bevy. Maintenance of the older line and patch-level binding correctness are unconfirmed. Do not adopt it without a pinned integration test.

This was a manifest and documentation review. No scripting adapter was added or benchmarked.

## Path 3 · Rewrite assessment

The reviewed base has about 5,695 lines across Rust source files, including tests. A full replacement would retire most of that implementation and require porting all 72 executable tests, including the original baseline. The behavior specifications, art direction, design tables, melodies and REBIRTH1 layout remain useful. A replacement must reproduce parsing, corruption handling, checkpoints and browser storage, replace the WASM checks and Linux packaging, and recreate CI launch and regression tests.

| Candidate | Performance, 3D and UI | Persian text | Distribution |
|---|---|---|---|
| Pygame | Python game loops with SDL drawing. Good for 2D. A 3D renderer, scene tools and much of the UI would need additional libraries. | [Font shaping](https://www.pygame.org/docs/ref/font.html#pygame.font.Font.set_script) depends on the build. Plan for bidi ordering and mirrored layout separately. | Desktop is simplest. [pygbag](https://github.com/pygame-web/pygbag) uses a separate web stack with pygame-ce. Mobile needs port-specific work. |
| Panda3D | [C++ engine with Python gameplay](https://docs.panda3d.org/1.10/python/programming/gui/directgui/index) supports real 3D and DirectGUI. Profile Python-heavy update loops. | Verify shaping, mixed-direction labels, caret behavior and mirrored widgets on the chosen build. | Desktop packaging and [Android in 1.11](https://docs.panda3d.org/1.11/python/distribution/building-for-android). Web and iOS parity are unverified. |
| Godot with GDScript | Integrated 3D editor, UI controls and native engine systems. GDScript resembles Python syntactically and has a separate runtime. Profile script hot paths. | Strongest starting point for [RTL mirroring and bidi](https://docs.godotengine.org/en/stable/tutorials/i18n/internationalizing_games.html). Supply a Persian font and test mixed digits and Latin text. | Desktop, Android and iOS export tooling. [Web export](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html) requires the Compatibility renderer and WebGL 2. |

Retain Rust and Bevy. Revisit Godot only if an editor-first workflow or localization requirements independently justify migration. No alternative engine was implemented or timed.
