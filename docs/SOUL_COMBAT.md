# Soul Combat prototype
## Player experience
Three initial opponents in two realities. The sentinel resists ordinary echoes while approaching; wraiths move faster. Enemies have an explicit approach / warning / recovery cycle. Orange ground discs indicate a pending fantasy impact; inactive-realm entities are hidden and reset their warning. An energy effect disc communicates the player's active ability. These are procedural placeholders, not final animations.
## Controls
WASD/arrows move; Space switches reality; Shift dash; J light echo; L heavy echo; K parry; R restart.
## HUD
Keep the dark backed left panel. Ivory vitality and stamina values, combo count, remaining foes and seals, short notice text. Realm names and seal shapes are independent of hue. End screen distinguishes defeat and completion.
## Architecture
combat.rs contains engine-independent resource rules and enemy phase transitions; encounter.rs adapts them to Bevy; main.rs gates exit on both seals and defeated foes. Unit tests run through rustc --test src/lib.rs without graphics dependencies.
## Acceptance and limits
Verify full native and wasm checks, start/restart, both realms, wall collisions, defeat, victory, three-hit combo and defensive timing in an actual rendered run. Prototype pursuit uses axis sliding, not a full navigation mesh. Desktop keyboard only. No final animations, audio, balancing, accessibility settings or mobile UI. All tuning is provisional. No actual rendered playtest evidence yet.
