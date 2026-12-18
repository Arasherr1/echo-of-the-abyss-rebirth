//! Pure Rust campaign, layout and discovery rules.
use crate::simulation::{Journey, Realm};
pub const COUNT: usize = 3;
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub x: f32,
    pub z: f32,
    pub width: f32,
    pub depth: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub name: &'static str,
    pub lore: &'static str,
    pub walls: [Wall; 2],
    pub seals: [(f32, f32); 2],
    pub foes: [(f32, f32); 3],
    pub first: Option<Realm>,
    pub secret: (f32, f32),
    pub shrine: (f32, f32),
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
        foes: [(-5., 1.), (5., -1.), (5., 2.5)],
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
        foes: [(-5., 1.), (5., 1.), (-5., -2.)],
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
        foes: [(-5., 2.0), (5., -1.), (5., -2.8)],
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
    use crate::config::COLLISION_MARGIN;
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
            assert!(
                (x - b.x).abs() > b.width / 2. + COLLISION_MARGIN
                    || (z - b.z).abs() > b.depth / 2. + COLLISION_MARGIN
            );
        }
    }
}
