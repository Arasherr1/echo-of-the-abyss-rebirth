//! Engine-independent fantasy combat rules. All times are in game seconds.
use crate::config::MAX_STAMINA;
use crate::simulation::Realm;

const BUFFER_SECONDS: f32 = 0.18;
const TIME_EPSILON: f32 = 0.000_001;

fn decay(timer: f32, dt: f32) -> f32 {
    let left = timer - dt;
    if left <= TIME_EPSILON {
        0.
    } else {
        left
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Light,
    Heavy,
    Dash,
    Parry,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttackTiming {
    pub windup: f32,
    pub active: f32,
    pub recovery: f32,
}
impl AttackTiming {
    pub const LIGHT: Self = Self {
        windup: 0.10,
        active: 0.07,
        recovery: 0.12,
    };
    pub const HEAVY: Self = Self {
        windup: 0.26,
        active: 0.10,
        recovery: 0.34,
    };

    pub fn total(self) -> f32 {
        self.windup + self.active + self.recovery
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackPhase {
    Idle,
    Windup,
    Active,
    Recovery,
}

/// One impact event at the opening of the active window, not one per tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strike {
    pub damage: f32,
    pub heavy: bool,
}

#[derive(Debug, Clone, Copy)]
struct Attack {
    timing: AttackTiming,
    strike: Strike,
    elapsed: f32,
    fired: bool,
}

#[derive(Debug, Clone, Copy)]
struct BufferedAction {
    action: Action,
    remaining: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Impact {
    Dodged,
    Parried,
    Hurt,
}
#[derive(Debug, Clone)]
pub struct Fighter {
    pub stamina: f32,
    pub combo: u8,
    pub dash: f32,
    pub parry: f32,
    pub recovery: f32,
    pub effect: f32,
    pub invulnerable: f32,
    combo_left: f32,
    attack: Option<Attack>,
    buffer: Option<BufferedAction>,
}
impl Default for Fighter {
    fn default() -> Self {
        Self {
            stamina: MAX_STAMINA,
            combo: 0,
            dash: 0.,
            parry: 0.,
            recovery: 0.,
            effect: 0.,
            invulnerable: 0.,
            combo_left: 0.,
            attack: None,
            buffer: None,
        }
    }
}
impl Fighter {
    pub fn attack_phase(&self) -> AttackPhase {
        match self.attack {
            Some(a) if !a.fired => AttackPhase::Windup,
            Some(a) if a.elapsed + TIME_EPSILON < a.timing.windup + a.timing.active => {
                AttackPhase::Active
            }
            Some(_) => AttackPhase::Recovery,
            None => AttackPhase::Idle,
        }
    }

    pub fn buffered_action(&self) -> Option<Action> {
        self.buffer.map(|b| b.action)
    }

    pub fn clear_buffer(&mut self) {
        self.buffer = None;
    }

    /// A successful realm shift cancels this swing without refunding stamina
    /// or bypassing the remaining action lock.
    pub fn cancel_attack(&mut self) {
        self.attack = None;
        self.effect = 0.;
    }

    /// Advance simulated time, then poll resolve_input once per gameplay step.
    pub fn tick(&mut self, dt: f32) -> Option<Strike> {
        let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
        let unlock_in = self.recovery.max(self.dash);
        if let Some(b) = &mut self.buffer {
            // A command valid at the unlock instant survives even if a bounded
            // step crosses both the unlock and its deadline before we poll.
            if b.remaining + TIME_EPSILON < unlock_in.min(dt) || b.remaining == 0. {
                self.buffer = None;
            } else {
                b.remaining = decay(b.remaining, dt);
            }
        }
        self.stamina = (self.stamina + 22. * dt).min(MAX_STAMINA);
        for timer in [
            &mut self.dash,
            &mut self.parry,
            &mut self.recovery,
            &mut self.effect,
            &mut self.invulnerable,
            &mut self.combo_left,
        ] {
            *timer = decay(*timer, dt);
        }
        if self.combo_left == 0. {
            self.combo = 0;
        }

        let mut strike = None;
        if let Some(a) = &mut self.attack {
            a.elapsed = (a.elapsed + dt).min(a.timing.total());
            if !a.fired && a.elapsed + TIME_EPSILON >= a.timing.windup {
                a.fired = true;
                self.effect = if a.strike.heavy { 0.25 } else { 0.17 };
                strike = Some(a.strike);
            }
        }
        if self.recovery == 0. {
            self.attack = None;
        }
        strike
    }

    /// Keep only the latest command while locked. Charge stamina at execution,
    /// not on enqueue. An unaffordable action at unlock is discarded.
    pub fn resolve_input(&mut self, fresh: Option<Action>) -> Option<Action> {
        if let Some(action) = fresh {
            self.buffer = Some(BufferedAction {
                action,
                remaining: BUFFER_SECONDS,
            });
        }
        if self.recovery > 0. || self.dash > 0. {
            return None;
        }
        let action = self.buffer.take()?.action;
        self.start(action).then_some(action)
    }

    fn start(&mut self, action: Action) -> bool {
        let (cost, recovery) = match action {
            Action::Light => (8., AttackTiming::LIGHT.total()),
            Action::Heavy => (22., AttackTiming::HEAVY.total()),
            Action::Dash => (20., 0.38),
            Action::Parry => (12., 0.52),
        };
        if self.stamina < cost {
            return false;
        }
        self.stamina -= cost;
        self.recovery = recovery;
        match action {
            Action::Light => {
                self.combo = self.combo % 3 + 1;
                self.combo_left = 0.85;
                self.attack = Some(Attack {
                    timing: AttackTiming::LIGHT,
                    strike: Strike {
                        damage: if self.combo == 3 { 32. } else { 20. },
                        heavy: false,
                    },
                    elapsed: 0.,
                    fired: false,
                });
            }
            Action::Heavy => {
                self.combo = 0;
                self.attack = Some(Attack {
                    timing: AttackTiming::HEAVY,
                    strike: Strike {
                        damage: 42.,
                        heavy: true,
                    },
                    elapsed: 0.,
                    fired: false,
                });
            }
            Action::Dash => {
                self.dash = 0.18;
                self.invulnerable = 0.22;
            }
            Action::Parry => {
                self.parry = 0.19;
            }
        }
        true
    }
    pub fn receive(&mut self, health: &mut f32, damage: f32) -> Impact {
        if self.invulnerable > 0. {
            return Impact::Dodged;
        }
        if self.parry > 0. {
            self.parry = 0.;
            self.stamina = (self.stamina + 16.).min(MAX_STAMINA);
            return Impact::Parried;
        }
        *health = (*health - damage.max(0.)).max(0.);
        self.invulnerable = 0.55;
        Impact::Hurt
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Sentinel,
    Wraith,
    HollowKing,
}
impl Kind {
    pub const fn max_hp(self) -> f32 {
        match self {
            Self::Sentinel => 85.,
            Self::Wraith => 52.,
            Self::HollowKing => 220.,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Approach,
    Tell(f32),
    Recover(f32),
}
#[derive(Clone, Debug)]
pub struct Foe {
    pub realm: Realm,
    pub kind: Kind,
    pub hp: f32,
    pub phase: Phase,
}
impl Foe {
    pub fn new(realm: Realm, kind: Kind) -> Self {
        Self {
            realm,
            kind,
            hp: kind.max_hp(),
            phase: Phase::Approach,
        }
    }
    pub fn alive(&self) -> bool {
        self.hp > 0.
    }
    pub fn max_hp(&self) -> f32 {
        self.kind.max_hp()
    }
    pub fn stage(&self) -> u8 {
        if self.kind != Kind::HollowKing || self.hp > self.max_hp() * (2.0 / 3.0) {
            1
        } else if self.hp > self.max_hp() / 3.0 {
            2
        } else {
            3
        }
    }
    pub fn desired_realm(&self) -> Realm {
        if self.kind == Kind::HollowKing && self.stage() == 2 {
            Realm::Hollow
        } else if self.kind == Kind::HollowKing {
            Realm::Living
        } else {
            self.realm
        }
    }
    pub fn speed(&self) -> f32 {
        match self.kind {
            Kind::Sentinel => 1.65,
            Kind::Wraith => 2.55,
            Kind::HollowKing => 1.5 + 0.35 * self.stage() as f32,
        }
    }
    pub fn reach(&self) -> f32 {
        if self.kind == Kind::HollowKing {
            1.75 + 0.15 * self.stage() as f32
        } else {
            1.45
        }
    }
    pub fn damage(&self) -> f32 {
        match self.kind {
            Kind::Sentinel => 18.,
            Kind::Wraith => 11.,
            Kind::HollowKing => 15. + 4. * self.stage() as f32,
        }
    }
    pub fn hit(&mut self, damage: f32, heavy: bool) {
        let guarded =
            self.kind == Kind::Sentinel && matches!(self.phase, Phase::Approach) && !heavy;
        self.hp = (self.hp - damage.max(0.) * if guarded { 0.5 } else { 1. }).max(0.);
    }
    /// Returns an impact event only on completion of a telegraphed move.
    pub fn advance(&mut self, dt: f32, active: bool, nearby: bool) -> bool {
        if !active || !self.alive() {
            self.phase = Phase::Approach;
            return false;
        }
        let dt = dt.max(0.);
        self.phase = match self.phase {
            Phase::Approach if nearby => Phase::Tell(match self.kind {
                Kind::Sentinel => 0.78,
                Kind::Wraith => 0.52,
                Kind::HollowKing => 1.05 - 0.15 * self.stage() as f32,
            }),
            Phase::Tell(t) if t <= dt => {
                self.phase = Phase::Recover(if self.kind == Kind::HollowKing {
                    1.35 - 0.15 * self.stage() as f32
                } else {
                    0.9
                });
                return nearby;
            }
            Phase::Tell(t) => Phase::Tell(t - dt),
            Phase::Recover(t) if t <= dt => Phase::Approach,
            Phase::Recover(t) => Phase::Recover(t - dt),
            other => other,
        };
        false
    }
}
#[cfg(test)]
mod boss_tests {
    use super::*;
    #[test]
    fn king_has_three_realm_phases() {
        let mut b = Foe::new(Realm::Living, Kind::HollowKing);
        assert_eq!(b.stage(), 1);
        b.hit(80., true);
        assert_eq!(b.stage(), 2);
        assert_eq!(b.desired_realm(), Realm::Hollow);
        b.hit(80., true);
        assert_eq!(b.stage(), 3);
        assert_eq!(b.desired_realm(), Realm::Living);
    }
    #[test]
    fn foe_health_and_phase_boundaries_share_one_maximum() {
        for kind in [Kind::Sentinel, Kind::Wraith, Kind::HollowKing] {
            let foe = Foe::new(Realm::Living, kind);
            assert_eq!(foe.hp, foe.max_hp());
        }
        let mut king = Foe::new(Realm::Living, Kind::HollowKing);
        king.hp = king.max_hp() * (2.0 / 3.0) + 0.01;
        assert_eq!(king.stage(), 1);
        king.hp = king.max_hp() * (2.0 / 3.0);
        assert_eq!(king.stage(), 2);
        king.hp = king.max_hp() / 3.0 + 0.01;
        assert_eq!(king.stage(), 2);
        king.hp = king.max_hp() / 3.0;
        assert_eq!(king.stage(), 3);
    }
    #[test]
    fn king_accelerates_and_has_warning() {
        let mut b = Foe::new(Realm::Living, Kind::HollowKing);
        let speed = b.speed();
        assert!(!b.advance(0.1, true, true));
        assert!(matches!(b.phase, Phase::Tell(_)));
        b.hit(160., true);
        assert!(b.speed() > speed);
        assert!(b.reach() > 1.75);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn third_combo_is_stronger() {
        let mut f = Fighter::default();
        for damage in [20., 20., 32.] {
            assert_eq!(f.resolve_input(Some(Action::Light)), Some(Action::Light));
            assert_eq!(
                f.tick(0.1),
                Some(Strike {
                    damage,
                    heavy: false
                })
            );
            assert_eq!(f.tick(0.2), None);
        }
        f.tick(1.);
        assert_eq!(f.combo, 0);
    }

    #[test]
    fn light_and_heavy_have_explicit_windows_and_one_impact() {
        for (action, timing, damage) in [
            (Action::Light, AttackTiming::LIGHT, 20.),
            (Action::Heavy, AttackTiming::HEAVY, 42.),
        ] {
            let mut f = Fighter::default();
            assert_eq!(f.resolve_input(Some(action)), Some(action));
            assert_eq!(f.effect, 0.);
            assert_eq!(f.attack_phase(), AttackPhase::Windup);
            assert_eq!(f.tick(timing.windup - 0.01), None);
            assert_eq!(f.tick(0.01).unwrap().damage, damage);
            assert_eq!(f.attack_phase(), AttackPhase::Active);
            assert_eq!(f.tick(timing.active), None);
            assert_eq!(f.attack_phase(), AttackPhase::Recovery);
            assert_eq!(f.tick(timing.recovery), None);
            assert_eq!(f.attack_phase(), AttackPhase::Idle);
        }
    }

    #[test]
    fn large_step_crosses_impact_once_even_if_attack_finishes() {
        let mut f = Fighter::default();
        f.resolve_input(Some(Action::Heavy));
        assert_eq!(
            f.tick(1.),
            Some(Strike {
                damage: 42.,
                heavy: true,
            })
        );
        assert_eq!(f.attack_phase(), AttackPhase::Idle);
        assert_eq!(f.tick(1.), None);
    }

    #[test]
    fn latest_buffered_action_executes_once_at_unlock() {
        let mut f = Fighter::default();
        f.resolve_input(Some(Action::Light));
        f.tick(0.15);
        let stamina = f.stamina;
        assert_eq!(f.resolve_input(Some(Action::Heavy)), None);
        assert_eq!(f.resolve_input(Some(Action::Dash)), None);
        assert_eq!(f.buffered_action(), Some(Action::Dash));
        assert_eq!(f.stamina, stamina);
        f.tick(0.19);
        assert_eq!(f.resolve_input(None), Some(Action::Dash));
        assert_eq!(f.buffered_action(), None);
        assert_eq!(f.resolve_input(None), None);
        assert!(f.dash > 0.);
        f.tick(0.5);
        assert_eq!(f.resolve_input(None), None);
    }

    #[test]
    fn expired_or_unaffordable_buffer_is_discarded() {
        let mut f = Fighter::default();
        f.resolve_input(Some(Action::Heavy));
        f.resolve_input(Some(Action::Light));
        f.tick(0.2);
        assert_eq!(f.buffered_action(), None);
        f.tick(0.5);
        assert_eq!(f.resolve_input(None), None);

        f.resolve_input(Some(Action::Light));
        f.tick(0.15);
        f.resolve_input(Some(Action::Heavy));
        f.stamina = 0.;
        f.tick(0.14);
        assert_eq!(f.resolve_input(None), None);
        assert_eq!(f.buffered_action(), None);
        assert_eq!(f.attack_phase(), AttackPhase::Idle);
    }

    #[test]
    fn fresh_edge_wins_and_clear_prevents_replay() {
        let mut f = Fighter::default();
        f.resolve_input(Some(Action::Light));
        f.tick(0.15);
        f.resolve_input(Some(Action::Heavy));
        f.tick(0.14);
        assert_eq!(f.resolve_input(Some(Action::Parry)), Some(Action::Parry));
        f.tick(0.4);
        f.resolve_input(Some(Action::Dash));
        f.clear_buffer();
        f.tick(0.12);
        assert_eq!(f.resolve_input(None), None);
        assert_eq!(f.dash, 0.);
    }

    #[test]
    fn canceled_windup_never_strikes_or_bypasses_recovery() {
        let mut f = Fighter::default();
        f.resolve_input(Some(Action::Heavy));
        f.tick(0.1);
        f.cancel_attack();
        assert_eq!(f.attack_phase(), AttackPhase::Idle);
        assert!(f.recovery > 0.);
        assert_eq!(f.tick(0.6), None);
    }

    #[test]
    fn cooldown_and_stamina_gate_actions() {
        let mut f = Fighter::default();
        assert_eq!(f.resolve_input(Some(Action::Heavy)), Some(Action::Heavy));
        assert_eq!(f.resolve_input(Some(Action::Light)), None);
        f.tick(1.);
        f.stamina = 1.;
        assert_eq!(f.resolve_input(Some(Action::Dash)), None);
        assert_eq!(f.stamina, 1.);
    }

    #[test]
    fn dodge_and_parry_prevent_damage() {
        let mut f = Fighter::default();
        let mut hp = 100.;
        f.resolve_input(Some(Action::Dash));
        assert_eq!(f.receive(&mut hp, 15.), Impact::Dodged);
        f.tick(0.5);
        f.resolve_input(Some(Action::Parry));
        assert_eq!(f.receive(&mut hp, 15.), Impact::Parried);
        assert_eq!(hp, 100.);
        assert_eq!(f.receive(&mut hp, 15.), Impact::Hurt);
        assert_eq!(hp, 85.);
    }
    #[test]
    fn repeated_damage_is_gated_and_bounded() {
        let mut f = Fighter::default();
        let mut hp = 10.;
        assert_eq!(f.receive(&mut hp, 20.), Impact::Hurt);
        assert_eq!(hp, 0.);
        assert_eq!(f.receive(&mut hp, 20.), Impact::Dodged);
    }
    #[test]
    fn sentinel_guard_and_heavy() {
        let mut foe = Foe::new(Realm::Living, Kind::Sentinel);
        foe.hit(20., false);
        assert_eq!(foe.hp, 75.);
        foe.hit(42., true);
        assert_eq!(foe.hp, 33.);
    }
    #[test]
    fn telegraph_precedes_impact_and_recovery() {
        let mut foe = Foe::new(Realm::Hollow, Kind::Wraith);
        assert!(!foe.advance(0.1, true, true));
        assert!(matches!(foe.phase, Phase::Tell(_)));
        assert!(foe.advance(0.6, true, true));
        assert!(matches!(foe.phase, Phase::Recover(_)));
        assert!(!foe.advance(0.1, true, true));
    }
    #[test]
    fn inactive_foe_cancels_telegraph() {
        let mut foe = Foe::new(Realm::Hollow, Kind::Wraith);
        foe.advance(0.1, true, true);
        assert!(!foe.advance(1., false, true));
        assert_eq!(foe.phase, Phase::Approach);
    }
    #[test]
    fn leaving_range_avoids_impact() {
        let mut foe = Foe::new(Realm::Living, Kind::Sentinel);
        foe.advance(0.1, true, true);
        assert!(!foe.advance(1., true, false));
        assert!(matches!(foe.phase, Phase::Recover(_)));
    }
}
