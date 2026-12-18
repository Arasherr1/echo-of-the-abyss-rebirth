//! Trusted JSON arrays are also valid Rust array expressions. The compiler
//! enforces shape and types. tools/data.py validates the source and parity.
pub const TEXT: [[&str; 2]; 3] = include!("../data/text.json");
pub const WALLS: [[[f32; 4]; 2]; 3] = include!("../data/walls.json");
pub const SITES: [[[f32; 2]; 4]; 3] = include!("../data/sites.json");
pub const ROSTER: [[u8; 4]; 3] = include!("../data/roster.json");
pub const SPAWNS: [[[f32; 2]; 3]; 3] = include!("../data/spawns.json");
// Rows follow Kind's explicit index. Columns are hp, speed, reach, damage, tell, recover.
pub const ENEMIES: [[f32; 6]; 3] = include!("../data/enemies.json");
pub const KING_DELTA: [f32; 5] = include!("../data/king_delta.json");
const VALUES: [f32; 17] = include!("../data/balance.json");
pub const BUFFER: f32 = VALUES[0];
pub const REGEN: f32 = VALUES[1];
pub const LIGHT_COST: f32 = VALUES[2];
pub const HEAVY_COST: f32 = VALUES[3];
pub const DASH_COST: f32 = VALUES[4];
pub const PARRY_COST: f32 = VALUES[5];
pub const LIGHT_DAMAGE: f32 = VALUES[6];
pub const FINISHER_DAMAGE: f32 = VALUES[7];
pub const HEAVY_DAMAGE: f32 = VALUES[8];
pub const LIGHT_REACH: f32 = VALUES[9];
pub const HEAVY_REACH: f32 = VALUES[10];
pub const LIGHT_WINDUP: f32 = VALUES[11];
pub const LIGHT_ACTIVE: f32 = VALUES[12];
pub const LIGHT_RECOVERY: f32 = VALUES[13];
pub const HEAVY_WINDUP: f32 = VALUES[14];
pub const HEAVY_ACTIVE: f32 = VALUES[15];
pub const HEAVY_RECOVERY: f32 = VALUES[16];
