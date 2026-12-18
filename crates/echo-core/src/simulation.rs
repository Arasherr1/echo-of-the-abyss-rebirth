use crate::config::{MAX_ENERGY, MAX_HEALTH};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Realm {
    Living,
    Hollow,
}

/// Planar walk displacement for a normalized or raw movement axis.
/// Preserve sub-unit input magnitude and cap the total speed at the realm maximum.
/// The caller owns time-step policy, collision and fixed-speed dash behavior.
pub fn walking_delta(realm: Realm, input: (f32, f32), dt: f32) -> (f32, f32) {
    let speed = match realm {
        Realm::Living => 4.0,
        Realm::Hollow => 4.4,
    };
    let (x, z) = input;
    let scale = speed * dt / x.hypot(z).max(1.0);
    (x * scale, z * scale)
}

#[derive(Clone, Debug)]
pub struct Journey {
    pub realm: Realm,
    pub energy: f32,
    pub health: f32,
    pub seals: [bool; 2],
    cooldown: f32,
}

impl Default for Journey {
    fn default() -> Self {
        Self {
            realm: Realm::Living,
            energy: MAX_ENERGY,
            health: MAX_HEALTH,
            seals: [false; 2],
            cooldown: 0.0,
        }
    }
}

impl Journey {
    pub fn tick(&mut self, dt: f32) {
        let dt = dt.max(0.0);
        self.cooldown = (self.cooldown - dt).max(0.0);
        let rate = match self.realm {
            Realm::Living => 15.0,
            Realm::Hollow => 10.0,
        };
        self.energy = (self.energy + rate * dt).min(MAX_ENERGY);
    }

    pub fn shift(&mut self, destination_clear: bool) -> bool {
        if !destination_clear || self.energy < 24.0 || self.cooldown > 0.0 {
            return false;
        }
        self.realm = match self.realm {
            Realm::Living => Realm::Hollow,
            Realm::Hollow => Realm::Living,
        };
        self.energy -= 24.0;
        self.cooldown = 0.55;
        true
    }

    pub fn activate_seal(&mut self, realm: Realm) -> bool {
        if self.realm != realm {
            return false;
        }
        self.seals[match realm {
            Realm::Living => 0,
            Realm::Hollow => 1,
        }] = true;
        true
    }

    /// Gate completion requires both seals and reaching the central threshold.
    pub fn can_finish(&self, x: f32, z: f32) -> bool {
        self.gate_open() && z < -5.8 && x.abs() < 1.15
    }

    pub fn gate_open(&self) -> bool {
        self.seals.iter().all(|seal| *seal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
    }

    #[test]
    fn walking_zero_input_does_not_move() {
        assert_eq!(walking_delta(Realm::Living, (0.0, 0.0), 0.05), (0.0, 0.0));
        assert_eq!(walking_delta(Realm::Hollow, (0.0, 0.0), 0.05), (0.0, 0.0));
    }

    #[test]
    fn walking_half_input_preserves_half_speed() {
        let half = walking_delta(Realm::Living, (0.5, 0.0), 0.05);
        let full = walking_delta(Realm::Living, (1.0, 0.0), 0.05);
        assert_close(half.0, full.0 * 0.5);
        assert_close(full.0, 0.2);
        assert_close(half.1, 0.0);
        let diagonal = walking_delta(Realm::Living, (0.3, -0.4), 0.05);
        assert_close(diagonal.0, 0.06);
        assert_close(diagonal.1, -0.08);
    }

    #[test]
    fn walking_full_diagonal_does_not_exceed_cardinal_speed() {
        let (x, z) = walking_delta(Realm::Living, (1.0, -1.0), 0.05);
        assert_close(x.hypot(z), 0.2);
        assert_close(x, -z);
    }

    #[test]
    fn walking_oversized_input_is_capped_without_changing_direction() {
        let (x, z) = walking_delta(Realm::Living, (3.0, 4.0), 0.05);
        assert_close(x, 0.12);
        assert_close(z, 0.16);
        assert_close(x.hypot(z), 0.2);
    }

    #[test]
    fn walking_preserves_realm_speed_difference() {
        let living = walking_delta(Realm::Living, (1.0, 0.0), 0.05);
        let hollow = walking_delta(Realm::Hollow, (1.0, 0.0), 0.05);
        assert_close(living.0, 0.2);
        assert_close(hollow.0, 0.22);
        assert_close(walking_delta(Realm::Hollow, (0.5, 0.0), 0.05).0, 0.11);
    }

    #[test]
    fn shift_cost_and_cooldown() {
        let mut run = Journey::default();
        assert!(run.shift(true));
        assert_eq!(run.realm, Realm::Hollow);
        assert_eq!(run.energy, 76.0);
        assert!(!run.shift(true));
        run.tick(1.0);
        assert!(run.shift(true));
    }

    #[test]
    fn blocked_shift_is_free() {
        let mut run = Journey::default();
        assert!(!run.shift(false));
        assert_eq!(run.energy, 100.0);
        assert_eq!(run.realm, Realm::Living);
    }

    #[test]
    fn two_distinct_seals_unlock_gate() {
        let mut run = Journey::default();
        assert!(!run.activate_seal(Realm::Hollow));
        assert!(run.activate_seal(Realm::Living));
        assert!(!run.gate_open());
        assert!(run.shift(true));
        assert!(run.activate_seal(Realm::Hollow));
        assert!(run.gate_open());
    }

    #[test]
    fn gate_requires_both_seals_and_centered_crossing() {
        let mut run = Journey::default();
        assert!(!run.can_finish(0.0, -6.0));
        assert!(run.activate_seal(Realm::Living));
        assert!(run.shift(true));
        assert!(run.activate_seal(Realm::Hollow));
        assert!(!run.can_finish(2.0, -6.0));
        assert!(!run.can_finish(0.0, -5.0));
        assert!(run.can_finish(0.0, -6.0));
    }

    #[test]
    fn realm_regeneration_differs() {
        let mut run = Journey::default();
        run.energy = 40.0;
        run.tick(1.0);
        assert_eq!(run.energy, 55.0);
        assert!(run.shift(true));
        run.tick(1.0);
        assert_eq!(run.energy, 41.0);
    }

    #[test]
    fn energy_is_bounded() {
        let mut run = Journey::default();
        run.energy = 23.0;
        assert!(!run.shift(true));
        run.tick(100.0);
        assert_eq!(run.energy, 100.0);
    }
}
