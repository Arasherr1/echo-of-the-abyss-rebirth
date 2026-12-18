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
Verify full native and wasm checks, start/restart, both realms, wall collisions, defeat, victory, three-hit combo and defensive timing in an actual rendered run. Enemy pursuit uses the current realm's rectangular wall. Gamepad, touch, real audio and final balance still require device playtesting.

## Phase 2B.2 — Buffered inputs and committed attacks
Combat uses a single latest-command slot for light, heavy, dash or parry. A press while action-locked is valid for 180 ms of **simulated gameplay time**; a new press replaces the old one. Simultaneous edges resolve Dash > Parry > Heavy > Light. A ready action starts once and pays its existing stamina cost; expired or unaffordable commands are discarded (no automatic retry or stamina reservation). Held movement remains independent. Leaving Playing clears the pending command; the current action freezes during an overlay and resumes with gameplay. Region reset clears all attack state.

| Attack | Windup | Active | Recovery | Total | Cost | Damage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Light | 100 ms | 70 ms | 120 ms | 290 ms | 8 | 20 / 20 / 32 |
| Heavy | 260 ms | 100 ms | 340 ms | 700 ms | 22 | 42 |

The first crossing into Active emits exactly one strike event, even when a step skips across the whole window. It is a discrete strike, not continuous contact damage: each eligible foe is checked once using current positions, committed facing, matching realm, existing reach and wall line-of-sight. Direction is chosen at action start and held through windup/active; walking remains possible. A successful realm shift cancels the unresolved strike and buffered command without refunding stamina or shortening the lock. A blocked shift does not cancel the attack. Dash and parry retain their prior costs and durations. The procedural arms anticipate and strike in their respective windows; the pulse, tutorial and attack audio continue to follow the existing effect signal.

The timings are provisional design targets, advanced by bounded gameplay substeps (up to 50 ms). Impact and buffered starts are applied at step boundaries rather than sample-exact wall-clock instants. No cancel chains, hit-stop, stagger, continuous swept hitboxes, motion-captured animations or event-driven audio are introduced here. Validate feel and audio/visual synchronization on an actual rendered build before final tuning.

## Phase 2C — Enemy pursuit around realm walls

Only living enemies in the player's realm and in Approach can pursue. An unobstructed enemy moves directly toward the player. When a wall blocks that line, the enemy considers routes through one or two corners and heads for the first corner of the shortest clear route. Corner order breaks equal-distance ties. Each gameplay step recomputes the route from current positions, so changing direction or reality does not leave a stale waypoint.

The solver uses the same collision margin and segment test as attacks. A 0.01 world-unit offset keeps waypoints clear of floating-point boundary errors. Movement stops at turns and never exceeds the current foe's speed times the gameplay step. Distance and line of sight still gate both warning and impact. Attack damage, stamina, timings, spawns, boss stages, and save data are unchanged.

This approach assumes one axis-aligned wall per realm, as defined by Region. It does not solve crowd separation or multi-wall mazes. In a rendered run, lure each enemy type across a wall, reverse course near a corner, then shift realms during a warning. Check the telegraph, impact, retry, and the Hollow King's phase changes.
