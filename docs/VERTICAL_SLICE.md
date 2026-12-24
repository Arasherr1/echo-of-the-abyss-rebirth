# Vertical Slice / 0.2.0
Goal: one complete representative journey from launch, prologue, practice, three regions, final boss, ending and retry. Not final art or a public release.
## UX
Title/pause uses a centered dark panel with 36px ivory title, 15px gold subtitle, 17px actions and minimum 40px rows. New requires confirmation when replacing a run. Continue is disabled in meaning when no checkpoint exists; keyboard shortcuts and click actions share behavior. Esc pauses/resumes; settings stay on the same menu. Five optional prompts progress only after observed player actions (not keypress alone); HUD stays visible and the arena remains unobstructed.
## Hollow King
Final region replaces Sentinel with a larger crowned procedural model and 220 vitality. Three health phases, Living / Hollow / Living, with different movement, warning and recovery timing. Realm label and numeric health communicate changes. Uses the existing fantasy combat rules; not a finished bespoke boss animation. Safe position fallback on a blocked realm change. Victory still requires both seals and all foes.
## Persistence
Versioned REBIRTH1 profile validates flags, bounds and discovered region. Native per-user file with temp+rename; WASM localStorage. Continue resumes region entry, not exact HP/position/combat. Preferences persist; invalid data ignored and storage failures surfaced. Completion clears checkpoint; discoveries stay during retries. No cloud sync. Audio volumes cycle 0–100 in 10-point steps.
## Validation
Six additional pure Rust tests. Native and WASM check in CI; native Linux build artifact when checks pass. Acceptance: launch, no input leakage in menu, new/continue, invalid storage, restart process, five tutorial actions, final boss phase changes, defeat/victory, mute/volume/reduced motion, both realms, actual rendered playthrough and audio. No claim of runtime validation until evidence exists.

CI also defines a Linux Xvfb/software Vulkan launch smoke, captures title/prologue/arena screenshots and checks process survival and panic log. This is not an assertion of visual correctness or a full playthrough; screenshots must be reviewed. Native artifact runs before launch smoke and must not be described as validated if smoke fails.
