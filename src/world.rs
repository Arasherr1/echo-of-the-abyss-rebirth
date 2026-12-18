//! Pure Rust campaign, layout and discovery rules.
use crate::combat::Kind;
use crate::config::COLLISION_MARGIN;
use crate::simulation::{Journey, Realm};
pub const COUNT: usize = 3;
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub x: f32,
    pub z: f32,
    pub width: f32,
    pub depth: f32,
}
impl Wall {
    pub(crate) fn collision_half_extents(&self) -> (f32, f32) {
        (
            self.width / 2. + COLLISION_MARGIN,
            self.depth / 2. + COLLISION_MARGIN,
        )
    }

    pub fn blocks(&self, x: f32, z: f32) -> bool {
        let (half_x, half_z) = self.collision_half_extents();
        (x - self.x).abs() < half_x && (z - self.z).abs() < half_z
    }

    /// Intersect a finite segment with the open, margin-expanded rectangle.
    /// Exact tangency is not blocked, matching the point collision rule.
    pub fn blocks_segment(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let mut enter: f32 = 0.;
        let mut exit: f32 = 1.;
        let (half_x, half_z) = self.collision_half_extents();
        for (a, b, center, half) in [
            (from.0, to.0, self.x, half_x),
            (from.1, to.1, self.z, half_z),
        ] {
            let origin = a - center;
            let delta = b - a;
            if delta == 0. {
                if origin.abs() >= half {
                    return false;
                }
                continue;
            }
            let t0 = (-half - origin) / delta;
            let t1 = (half - origin) / delta;
            enter = enter.max(t0.min(t1));
            exit = exit.min(t0.max(t1));
            if enter >= exit {
                return false;
            }
        }
        true
    }

    pub fn trim_position(&self, fraction: f32) -> (f32, f32) {
        if self.width > self.depth {
            (self.x + fraction * self.width * 0.4, self.z)
        } else {
            (self.x, self.z + fraction * self.depth * 0.4)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoeSpawn {
    pub realm: Realm,
    pub kind: Kind,
    pub x: f32,
    pub z: f32,
}

impl FoeSpawn {
    pub const fn new(realm: Realm, kind: Kind, x: f32, z: f32) -> Self {
        Self { realm, kind, x, z }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub name: &'static str,
    pub lore: &'static str,
    pub walls: [Wall; 2],
    pub seals: [(f32, f32); 2],
    pub foes: [FoeSpawn; 3],
    pub first: Option<Realm>,
    pub secret: (f32, f32),
    pub shrine: (f32, f32),
}
impl Region {
    pub fn blocked(&self, realm: Realm, x: f32, z: f32) -> bool {
        self.walls[realm_index(realm)].blocks(x, z)
    }

    pub fn clear_between(&self, realm: Realm, from: (f32, f32), to: (f32, f32)) -> bool {
        !self.walls[realm_index(realm)].blocks_segment(from, to)
    }
}

pub const REGIONS: [Region; COUNT] = [
    Region {
        name: "Mossbound Court",
        lore: "Roots remember the names that stone forgot.",
        walls: [
            Wall {
                x: -3.,
                z: 0.,
                width: 0.5,
                depth: 4.,
            },
            Wall {
                x: 3.,
                z: 0.,
                width: 0.5,
                depth: 4.,
            },
        ],
        seals: [(-6., -3.), (6., -3.)],
        foes: [
            FoeSpawn::new(Realm::Living, Kind::Sentinel, -5., 1.),
            FoeSpawn::new(Realm::Living, Kind::Wraith, 5., -1.),
            FoeSpawn::new(Realm::Hollow, Kind::Wraith, 5., 2.5),
        ],
        first: None,
        secret: (-3., 0.),
        shrine: (0., 5.4),
    },
    Region {
        name: "Drowned Cloister",
        lore: "The tide left a chapel beneath the silence.",
        walls: [
            Wall {
                x: 0.,
                z: 0.,
                width: 5.0,
                depth: 0.55,
            },
            Wall {
                x: 2.8,
                z: -2.5,
                width: 0.5,
                depth: 3.5,
            },
        ],
        seals: [(-5., -3.5), (5.6, -3.5)],
        foes: [
            FoeSpawn::new(Realm::Living, Kind::Sentinel, -5., 1.),
            FoeSpawn::new(Realm::Living, Kind::Wraith, 5., 1.),
            FoeSpawn::new(Realm::Hollow, Kind::Wraith, -5., -2.),
        ],
        first: Some(Realm::Hollow),
        secret: (0., 0.),
        shrine: (-1.8, 5.4),
    },
    Region {
        name: "Veil Observatory",
        lore: "The stars are holes in a world that once was whole.",
        walls: [
            Wall {
                x: -3.8,
                z: -1.5,
                width: 0.55,
                depth: 4.5,
            },
            Wall {
                x: 2.5,
                z: 1.0,
                width: 4.5,
                depth: 0.55,
            },
        ],
        seals: [(5.6, -3.5), (-6., -3.5)],
        foes: [
            FoeSpawn::new(Realm::Living, Kind::HollowKing, -5., 2.),
            FoeSpawn::new(Realm::Living, Kind::Wraith, 5., -1.),
            FoeSpawn::new(Realm::Hollow, Kind::Wraith, 5., -2.8),
        ],
        first: Some(Realm::Living),
        secret: (-3.8, -1.5),
        shrine: (1.8, 5.4),
    },
];
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct Expedition {
    pub current: usize,
    pub completed: [bool; COUNT],
    pub secrets: [bool; COUNT],
    pub shrines: [bool; COUNT],
}
#[derive(PartialEq, Eq, Debug)]
pub enum Progress {
    Locked,
    Next,
    Complete,
}
pub fn realm_index(r: Realm) -> usize {
    if r == Realm::Living {
        0
    } else {
        1
    }
}
fn near(x: f32, z: f32, p: (f32, f32)) -> bool {
    (x - p.0).powi(2) + (z - p.1).powi(2) < 1.0
}
impl Expedition {
    pub fn region(&self) -> &'static Region {
        &REGIONS[self.current]
    }
    pub fn seal_allowed(&self, run: &Journey, realm: Realm) -> bool {
        self.region().first.map_or(true, |first| {
            realm == first || run.seals[realm_index(first)]
        })
    }
    pub fn claim_secret(&mut self, realm: Realm, x: f32, z: f32) -> bool {
        if realm != Realm::Hollow || self.secrets[self.current] || !near(x, z, self.region().secret)
        {
            return false;
        }
        self.secrets[self.current] = true;
        true
    }
    pub fn use_shrine(&mut self, x: f32, z: f32) -> bool {
        if self.shrines[self.current] || !near(x, z, self.region().shrine) {
            return false;
        }
        self.shrines[self.current] = true;
        true
    }
    pub fn advance(&mut self, run: &Journey, foes_clear: bool, x: f32, z: f32) -> Progress {
        if !foes_clear || !run.can_finish(x, z) {
            return Progress::Locked;
        }
        self.completed[self.current] = true;
        if self.current + 1 == COUNT {
            Progress::Complete
        } else {
            self.current += 1;
            Progress::Next
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT, ARENA_X_LIMIT};
    fn ready() -> Journey {
        let mut j = Journey::default();
        j.seals = [true, true];
        j
    }
    #[test]
    fn gate_requires_all_conditions() {
        let mut e = Expedition::default();
        let j = ready();
        assert_eq!(e.advance(&j, false, 0., -6.), Progress::Locked);
        assert_eq!(e.advance(&j, true, 4., -6.), Progress::Locked);
        assert_eq!(
            e.advance(&Journey::default(), true, 0., -6.),
            Progress::Locked
        );
        assert_eq!(e.current, 0);
    }
    #[test]
    fn campaign_ends_only_at_third_gate() {
        let mut e = Expedition::default();
        let j = ready();
        assert_eq!(e.advance(&j, true, 0., -6.), Progress::Next);
        assert_eq!(e.advance(&j, true, 0., -6.), Progress::Next);
        assert_eq!(e.advance(&j, true, 0., -6.), Progress::Complete);
        assert_eq!(e.completed, [true; COUNT]);
        assert_eq!(e.current, 2);
    }
    #[test]
    fn seal_order_is_local() {
        let mut e = Expedition {
            current: 1,
            ..Default::default()
        };
        let mut j = Journey::default();
        assert!(!e.seal_allowed(&j, Realm::Living));
        assert!(e.seal_allowed(&j, Realm::Hollow));
        j.seals[1] = true;
        assert!(e.seal_allowed(&j, Realm::Living));
        e.current = 2;
        j.seals = [false; 2];
        assert!(!e.seal_allowed(&j, Realm::Hollow));
    }
    #[test]
    fn secret_is_realm_and_range_gated() {
        let mut e = Expedition::default();
        let p = e.region().secret;
        assert!(!e.claim_secret(Realm::Living, p.0, p.1));
        assert!(!e.claim_secret(Realm::Hollow, 7., 6.));
        assert!(e.claim_secret(Realm::Hollow, p.0, p.1));
        assert!(!e.claim_secret(Realm::Hollow, p.0, p.1));
    }
    #[test]
    fn shrine_once_per_region() {
        let mut e = Expedition::default();
        let p = e.region().shrine;
        assert!(!e.use_shrine(6., 0.));
        assert!(e.use_shrine(p.0, p.1));
        assert!(!e.use_shrine(p.0, p.1));
        e.current = 1;
        let p = e.region().shrine;
        assert!(e.use_shrine(p.0, p.1));
    }
    #[test]
    fn secret_inside_living_wall_but_clear_in_hollow() {
        for r in REGIONS {
            let (x, z) = r.secret;
            let a = r.walls[0];
            let b = r.walls[1];
            assert!((x - a.x).abs() < a.width / 2. && (z - a.z).abs() < a.depth / 2.);
            assert!(!b.blocks(x, z));
        }
    }

    #[test]
    fn region_spawns_are_valid_and_only_final_region_has_a_king() {
        for (index, region) in REGIONS.iter().enumerate() {
            let kings = region
                .foes
                .iter()
                .filter(|spawn| spawn.kind == Kind::HollowKing)
                .count();
            assert_eq!(kings, usize::from(index == COUNT - 1));
            for spawn in region.foes {
                assert!(spawn.x.abs() <= ARENA_X_LIMIT);
                assert!((ARENA_NORTH_LIMIT..=ARENA_SOUTH_LIMIT).contains(&spawn.z));
                assert!(!region.blocked(spawn.realm, spawn.x, spawn.z));
            }
            for (realm, (x, z)) in [Realm::Living, Realm::Hollow].into_iter().zip(region.seals) {
                assert!(!region.blocked(realm, x, z));
            }
            for realm in [Realm::Living, Realm::Hollow] {
                assert!(!region.blocked(realm, 0., 4.));
                assert!(!region.blocked(realm, region.shrine.0, region.shrine.1));
            }
        }
    }

    #[test]
    fn segment_collision_detects_thin_walls_and_ignores_other_realm() {
        let wall = Wall {
            x: 0.,
            z: 0.,
            width: 0.02,
            depth: 2.,
        };
        assert!(wall.blocks_segment((-2., 0.), (2., 0.)));
        assert!(wall.blocks_segment((2., 0.), (-2., 0.)));
        let mut region = REGIONS[0];
        region.walls[0] = wall;
        assert!(!region.clear_between(Realm::Living, (-2., 0.), (2., 0.)));
        assert!(region.clear_between(Realm::Hollow, (-2., 0.), (2., 0.)));
    }

    #[test]
    fn segment_collision_matches_point_rule_at_boundaries() {
        let wall = Wall {
            x: 0.,
            z: 0.,
            width: 2.,
            depth: 2.,
        };
        let edge = 1. + COLLISION_MARGIN;
        assert!(!wall.blocks_segment((-2., edge), (2., edge)));
        assert!(wall.blocks_segment((-2., edge - 0.01), (2., edge - 0.01)));
        assert!(!wall.blocks_segment((-2., 0.), (-edge, 0.)));
        assert!(wall.blocks_segment((0., 0.), (0., 0.)));
        assert!(!wall.blocks_segment((edge, 0.), (edge, 0.)));
        assert!(!wall.blocks_segment((2., 2.), (3., 3.)));
    }
}
