//! One combat step shared by Bevy and offline experiments. Coordinates are XZ.
use crate::combat::{Action, AttackPhase, Fighter, Foe, Impact, Phase, Strike};
use crate::config::{ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT, ARENA_X_LIMIT, OPEN_GATE_NORTH_LIMIT};
use crate::navigation::pursuit_step;
use crate::simulation::{walking_delta, Journey, Realm};
use crate::world::Region;

pub type Point = (f32, f32);
pub const FIXED_DT: f32 = 1. / 60.;

#[derive(Debug, PartialEq, Eq)]
pub enum Shift {
    Changed,
    Blocked,
    Unavailable,
    Dashing,
}

#[derive(Default)]
pub struct Events {
    pub started: Option<Action>,
    pub strike: Option<Strike>,
    pub crossed: Option<Realm>,
    pub impact: Option<Impact>,
}

#[derive(Clone)]
pub struct Battle {
    pub fighter: Fighter,
    pub foes: [Foe; 3],
    pub player: Point,
    pub facing: Point,
    pub positions: [Option<Point>; 3],
    pub starved: u32,
    dash_direction: Point,
    attack_aim: Option<(Realm, Point)>,
    strike: Option<(Strike, Realm, Point)>,
    started: Option<Action>,
}

fn distance(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

pub fn in_reach(region: &Region, realm: Realm, from: Point, target: Point, reach: f32) -> bool {
    distance(from, target) < reach && region.clear_between(realm, from, target)
}

pub fn connects(
    region: &Region,
    realm: Realm,
    from: Point,
    facing: Point,
    to: Point,
    heavy: bool,
) -> bool {
    let d = distance(from, to);
    let dot = (to.0 - from.0) * facing.0 + (to.1 - from.1) * facing.1;
    let reach = if heavy {
        crate::tables::HEAVY_REACH
    } else {
        crate::tables::LIGHT_REACH
    };
    d <= reach && (d < 0.25 || dot > 0.15 * d) && region.clear_between(realm, from, to)
}

impl Battle {
    pub fn new(region: &Region) -> Self {
        Self {
            fighter: Fighter::default(),
            foes: region.foes.map(|s| Foe::new(s.realm, s.kind)),
            player: (0., 4.),
            facing: (0., 1.),
            positions: region.foes.map(|s| Some((s.x, s.z))),
            starved: 0,
            dash_direction: (0., 1.),
            attack_aim: None,
            strike: None,
            started: None,
        }
    }

    pub fn remaining(&self) -> usize {
        self.foes.iter().filter(|f| f.alive()).count()
    }
    pub fn cleared(&self) -> bool {
        self.remaining() == 0
    }

    /// Count stamina rejections at execution, including an expiring buffered action.
    pub fn advance(
        &mut self,
        run: &mut Journey,
        region: &Region,
        axis: Point,
        action: Option<Action>,
        dt: f32,
    ) {
        run.tick(dt);
        self.strike = self
            .fighter
            .tick(dt)
            .and_then(|hit| self.attack_aim.map(|(r, a)| (hit, r, a)));
        if self.fighter.attack_phase() == AttackPhase::Idle {
            self.attack_aim = None;
        }
        let length = axis.0.hypot(axis.1);
        let forward = if length > 0. {
            (axis.0 / length, axis.1 / length)
        } else {
            self.facing
        };
        let can_start = self.fighter.recovery == 0. && self.fighter.dash == 0.;
        let requested = action.or(self.fighter.buffered_action());
        self.started = self.fighter.resolve_input(action);
        if can_start && requested.is_some() && self.started.is_none() {
            self.starved += 1;
        }
        match self.started {
            Some(Action::Light | Action::Heavy) => self.attack_aim = Some((run.realm, forward)),
            Some(Action::Dash) => self.dash_direction = forward,
            _ => {}
        }
        self.facing = if matches!(
            self.fighter.attack_phase(),
            AttackPhase::Windup | AttackPhase::Active
        ) {
            self.attack_aim.map_or(forward, |(_, aim)| aim)
        } else {
            forward
        };
        let (dx, dz) = if self.fighter.dash > 0. {
            (
                self.dash_direction.0 * 10. * dt,
                self.dash_direction.1 * 10. * dt,
            )
        } else {
            walking_delta(run.realm, axis, dt)
        };
        let x = (self.player.0 + dx).clamp(-ARENA_X_LIMIT, ARENA_X_LIMIT);
        if !region.blocked(run.realm, x, self.player.1) {
            self.player.0 = x;
        }
        let north = if run.gate_open() && self.cleared() {
            OPEN_GATE_NORTH_LIMIT
        } else {
            ARENA_NORTH_LIMIT
        };
        let z = (self.player.1 + dz).clamp(north, ARENA_SOUTH_LIMIT);
        if !region.blocked(run.realm, self.player.0, z) {
            self.player.1 = z;
        }
    }

    pub fn shift(&mut self, run: &mut Journey, region: &Region) -> Shift {
        if self.fighter.dash > 0. {
            return Shift::Dashing;
        }
        let next = match run.realm {
            Realm::Living => Realm::Hollow,
            Realm::Hollow => Realm::Living,
        };
        if region.blocked(next, self.player.0, self.player.1) {
            return Shift::Blocked;
        }
        if !run.shift(true) {
            return Shift::Unavailable;
        }
        self.fighter.cancel_attack();
        self.fighter.clear_buffer();
        self.attack_aim = None;
        self.strike = None;
        self.started = None;
        Shift::Changed
    }

    /// Apply the player's single strike to all eligible targets before any foe attacks.
    pub fn resolve(&mut self, run: &mut Journey, region: &Region, dt: f32) -> Events {
        let mut events = Events {
            started: self.started.take(),
            ..Events::default()
        };
        if let Some((hit, realm, forward)) = self.strike.take() {
            if realm == run.realm {
                events.strike = Some(hit);
                for (foe, position) in self.foes.iter_mut().zip(self.positions) {
                    let Some(pos) = position else { continue };
                    if foe.alive()
                        && foe.realm == realm
                        && connects(region, realm, self.player, forward, pos, hit.heavy)
                    {
                        foe.hit(hit.damage, hit.heavy);
                    }
                }
            }
        }
        for (foe, pos) in self.foes.iter_mut().zip(&mut self.positions) {
            let Some(pos) = pos else { continue };
            let desired = foe.desired_realm();
            if foe.alive() && foe.realm != desired {
                if region.blocked(desired, pos.0, pos.1) {
                    *pos = (0., -4.8);
                }
                foe.realm = desired;
                foe.phase = Phase::Recover(0.8);
                events.crossed = Some(desired);
            }
            let active = foe.realm == run.realm;
            let nearby = in_reach(region, run.realm, *pos, self.player, foe.reach());
            let impact = foe.advance(dt, active, nearby);
            if !active || !foe.alive() {
                continue;
            }
            if matches!(foe.phase, Phase::Approach) && !nearby {
                *pos = pursuit_step(region, run.realm, *pos, self.player, foe.speed() * dt);
            }
            if impact {
                let result = self.fighter.receive(&mut run.health, foe.damage());
                if result == Impact::Parried {
                    foe.phase = Phase::Recover(1.5);
                }
                events.impact = Some(result);
                if run.health <= 0. {
                    break;
                }
            }
        }
        events
    }

    /// Offline frame order matches the game's movement -> shift -> encounter systems.
    pub fn step(
        &mut self,
        run: &mut Journey,
        region: &Region,
        axis: Point,
        action: Option<Action>,
        shift: bool,
    ) -> Events {
        if run.health <= 0. || self.cleared() {
            return Events::default();
        }
        self.advance(run, region, axis, action, FIXED_DT);
        if shift {
            self.shift(run, region);
        }
        self.resolve(run, region, FIXED_DT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::REGIONS;

    #[test]
    fn reach_facing_and_occlusion_use_the_active_realm() {
        let r = &REGIONS[0];
        let hit = |to, heavy| connects(r, Realm::Living, (0., 0.), (1., 0.), to, heavy);
        assert!(hit((1.55, 0.), false));
        assert!(!hit((1.56, 0.), false));
        assert!(hit((1.95, 0.), true));
        assert!(!hit((-1., 0.), true));
        assert!(hit((-0.2, 0.), false));
        assert!(!in_reach(r, Realm::Living, (0., 0.), (1., 0.), 1.));
        for realm in [Realm::Living, Realm::Hollow] {
            let a = (-3.65, 0.);
            let b = (-2.35, 0.);
            assert_eq!(
                connects(r, realm, a, (1., 0.), b, true),
                realm == Realm::Hollow
            );
            assert_eq!(in_reach(r, realm, a, b, 1.45), realm == Realm::Hollow);
        }
    }

    #[test]
    fn fixed_step_hits_at_active_entry_and_only_once() {
        let r = &REGIONS[0];
        let mut b = Battle::new(r);
        let mut run = Journey::default();
        b.positions[1] = Some((0., 5.));
        b.positions[2] = b.positions[1];
        b.step(&mut run, r, (0., 0.), Some(Action::Light), false);
        for _ in 0..5 {
            b.step(&mut run, r, (0., 0.), None, false);
        }
        assert_eq!(b.foes[1].hp, 52.);
        for _ in 0..6 {
            b.step(&mut run, r, (0., 0.), None, false);
        }
        assert_eq!(b.foes[1].hp, 32.);
        assert_eq!(b.foes[2].hp, 52.);
    }

    #[test]
    fn boss_crossing_relocates_out_of_destination_wall() {
        let r = &REGIONS[2];
        let mut b = Battle::new(r);
        b.foes[0].hit(80., true);
        b.positions[0] = Some((2.5, 1.));
        let e = b.resolve(&mut Journey::default(), r, FIXED_DT);
        assert_eq!(e.crossed, Some(Realm::Hollow));
        assert_eq!(b.positions[0], Some((0., -4.8)));
    }
}
