//! Bevy adapter for the engine-independent combat model.
use crate::expedition::WorldState;
use crate::hud::HudStatus;
use crate::{blocked, features::GameplayDt, game_state::GameState, RealmWall, Run, Wanderer};
use bevy::prelude::*;
use echo_rebirth::{
    combat::{Action, AttackPhase, Fighter, Foe, Impact, Kind, Phase, Strike},
    navigation::pursuit_step,
    simulation::Realm,
    world::{Region, REGIONS},
};

#[derive(Resource)]
pub(crate) struct Encounter {
    pub fighter: Fighter,
    pub foes: [Foe; 3],
    pub dash_direction: Vec3,
    attack_aim: Option<(Realm, Vec3)>,
    strike: Option<(Strike, Realm, Vec3)>,
    started: Option<Action>,
}
impl Default for Encounter {
    fn default() -> Self {
        Self::for_region(&REGIONS[0])
    }
}
impl Encounter {
    fn for_region(region: &Region) -> Self {
        Self {
            fighter: Fighter::default(),
            foes: region.foes.map(|spawn| Foe::new(spawn.realm, spawn.kind)),
            dash_direction: Vec3::Z,
            attack_aim: None,
            strike: None,
            started: None,
        }
    }

    // Capture the old aim before a buffered command can start a new attack.
    pub(crate) fn advance_fighter(&mut self, dt: f32) {
        self.strike = self.fighter.tick(dt).and_then(|strike| {
            self.attack_aim
                .map(|(realm, forward)| (strike, realm, forward))
        });
        self.started = None;
        if self.fighter.attack_phase() == AttackPhase::Idle {
            self.attack_aim = None;
        }
    }

    pub(crate) fn route_action(&mut self, fresh: Option<Action>, realm: Realm, forward: Vec3) {
        self.started = self.fighter.resolve_input(fresh);
        match self.started {
            Some(Action::Light | Action::Heavy) => self.attack_aim = Some((realm, forward)),
            Some(Action::Dash) => self.dash_direction = forward,
            _ => {}
        }
    }

    pub(crate) fn committed_forward(&self) -> Option<Vec3> {
        if matches!(
            self.fighter.attack_phase(),
            AttackPhase::Windup | AttackPhase::Active
        ) {
            self.attack_aim.map(|(_, forward)| forward)
        } else {
            None
        }
    }

    pub(crate) fn cancel_for_shift(&mut self) {
        self.fighter.cancel_attack();
        self.fighter.clear_buffer();
        self.attack_aim = None;
        self.strike = None;
        self.started = None;
    }

    pub fn remaining(&self) -> usize {
        self.foes.iter().filter(|f| f.alive()).count()
    }
    pub fn cleared(&self) -> bool {
        self.remaining() == 0
    }
}
pub(crate) fn clear_buffer(mut arena: ResMut<Encounter>) {
    arena.fighter.clear_buffer();
}

#[derive(Component)]
pub(crate) struct Enemy(pub(crate) usize);
#[derive(Component)]
pub(crate) struct Warning(usize);
#[derive(Component)]
pub(crate) struct Pulse;
#[derive(Component)]
pub(crate) struct Crown(usize);
#[derive(Component)]
pub(crate) struct FoeVisual(usize, bool);

pub(crate) fn spawn(c: &mut Commands, meshes: &mut Assets<Mesh>, m: &mut Assets<StandardMaterial>) {
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let sphere = meshes.add(Sphere::new(1.));
    let ring = meshes.add(Cylinder::new(1., 0.035));
    let stone = m.add(Color::srgb(0.19, 0.25, 0.27));
    let void = m.add(Color::srgb(0.36, 0.17, 0.49));
    let ivory = m.add(Color::srgb(0.89, 0.84, 0.70));
    let amber = m.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.54, 0.16),
        emissive: LinearRgba::rgb(1.6, 0.6, 0.12),
        ..default()
    });
    let pulse = m.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.9, 0.78),
        emissive: LinearRgba::rgb(0.3, 1.4, 1.1),
        ..default()
    });
    for (i, spawn) in REGIONS[0].foes.into_iter().enumerate() {
        let (x, z) = (spawn.x, spawn.z);
        c.spawn((Enemy(i), Transform::from_xyz(x, 0., z), Visibility::Hidden))
            .with_children(|p| {
                for (heavy, mesh, mat, scale) in [
                    (true, &cube, &stone, Vec3::new(0.75, 1.25, 0.55)),
                    (false, &sphere, &void, Vec3::new(0.37, 0.53, 0.35)),
                ] {
                    p.spawn((
                        FoeVisual(i, heavy),
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz(0., 0.7, 0.).with_scale(scale),
                        Visibility::Hidden,
                    ));
                }
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(ivory.clone()),
                    Transform::from_xyz(0., 1.35, 0.18).with_scale(Vec3::new(0.32, 0.22, 0.2)),
                ));
                p.spawn((
                    FoeVisual(i, true),
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(ivory.clone()),
                    Transform::from_xyz(0.44, 0.65, 0.).with_scale(Vec3::new(0.19, 0.84, 0.57)),
                    Visibility::Hidden,
                ));
                p.spawn((
                    Crown(i),
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(amber.clone()),
                    Transform::from_xyz(0., 1.65, 0.).with_scale(Vec3::new(0.42, 0.16, 0.34)),
                    Visibility::Hidden,
                ));
            });
        c.spawn((
            Warning(i),
            Mesh3d(ring.clone()),
            MeshMaterial3d(amber.clone()),
            Transform::from_xyz(x, 0.075, z).with_scale(Vec3::new(1.35, 1., 1.35)),
            Visibility::Hidden,
        ));
    }
    c.spawn((
        Pulse,
        Mesh3d(ring),
        MeshMaterial3d(pulse),
        Transform::from_xyz(0., 0.09, 0.).with_scale(Vec3::new(0.9, 1., 0.9)),
        Visibility::Hidden,
    ));
}

pub(crate) fn reset(
    world: Res<WorldState>,
    mut arena: ResMut<Encounter>,
    mut enemies: Query<(&Enemy, &mut Transform)>,
) {
    if !world.dirty {
        return;
    }
    let region = world.route.region();
    *arena = Encounter::for_region(region);
    for (enemy, mut t) in &mut enemies {
        let spawn = region.foes[enemy.0];
        t.translation = Vec3::new(spawn.x, 0., spawn.z);
        t.rotation = Quat::IDENTITY;
        t.scale = if spawn.kind == Kind::HollowKing {
            Vec3::splat(1.5)
        } else {
            Vec3::ONE
        };
    }
}
fn planar(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}
fn clear_between(a: Vec3, b: Vec3, realm: Realm, region: &Region) -> bool {
    region.clear_between(realm, (a.x, a.z), (b.x, b.z))
}
pub(crate) fn update(
    time: Res<GameplayDt>,
    mut run: ResMut<Run>,
    mut arena: ResMut<Encounter>,
    mut status: ResMut<HudStatus>,
    player: Query<&Transform, With<Wanderer>>,
    world: Res<WorldState>,
    mut enemies: Query<(&Enemy, &mut Transform), (Without<Wanderer>, Without<RealmWall>)>,
) {
    let Ok(hero) = player.single() else {
        return;
    };
    let dt = time.0;
    let realm = run.0.realm;
    let region = world.route.region();
    if let Some(action) = arena.started.take() {
        status.notice = match action {
            Action::Light => "Light windup",
            Action::Heavy => "Heavy windup",
            Action::Dash => "Dash",
            Action::Parry => "Parry ready",
        };
        status.notice_left = 0.9;
    }
    if let Some((strike, attack_realm, forward)) = arena.strike.take() {
        if attack_realm == realm {
            let reach = if strike.heavy { 1.95 } else { 1.55 };
            for (enemy, t) in &enemies {
                let delta = planar(t.translation - hero.translation);
                let foe = &mut arena.foes[enemy.0];
                if foe.alive()
                    && foe.realm == realm
                    && delta.length() <= reach
                    && (delta.length() < 0.25 || delta.normalize_or_zero().dot(forward) > 0.15)
                    && clear_between(hero.translation, t.translation, realm, region)
                {
                    foe.hit(strike.damage, strike.heavy);
                }
            }
            status.notice = if strike.heavy {
                "Heavy echo"
            } else {
                "Light echo"
            };
            status.notice_left = 0.9;
        }
    }
    for (enemy, mut t) in &mut enemies {
        let i = enemy.0;
        let desired = arena.foes[i].desired_realm();
        if arena.foes[i].alive() && arena.foes[i].realm != desired {
            // A deterministic safe fallback prevents an invisible boss trapped in the other wall.
            if blocked(t.translation, desired, region) {
                t.translation = Vec3::new(0., 0., -4.8);
            }
            arena.foes[i].realm = desired;
            arena.foes[i].phase = Phase::Recover(0.8);
            status.notice = if desired == Realm::Hollow {
                "The Hollow King crosses into the Hollow"
            } else {
                "The Hollow King returns to the Living"
            };
            status.notice_left = 2.5;
        }
        let delta = planar(hero.translation - t.translation);
        let active = arena.foes[i].realm == realm;
        let nearby = delta.length() < arena.foes[i].reach()
            && clear_between(t.translation, hero.translation, realm, region);
        let impact = arena.foes[i].advance(dt, active, nearby);
        if !active || !arena.foes[i].alive() {
            continue;
        }
        if matches!(arena.foes[i].phase, Phase::Approach) && !nearby {
            let (x, z) = pursuit_step(
                region,
                realm,
                (t.translation.x, t.translation.z),
                (hero.translation.x, hero.translation.z),
                arena.foes[i].speed() * dt,
            );
            t.translation.x = x;
            t.translation.z = z;
        }
        if impact {
            let damage = arena.foes[i].damage();
            match arena.fighter.receive(&mut run.0.health, damage) {
                Impact::Parried => {
                    arena.foes[i].phase = Phase::Recover(1.5);
                    status.notice = "Perfect parry";
                }
                Impact::Dodged => status.notice = "Evaded",
                Impact::Hurt => status.notice = "Soul wounded",
            }
            status.notice_left = 1.0;
            if run.0.health <= 0. {
                break;
            }
        }
    }
}
pub(crate) fn visuals(
    run: Res<Run>,
    arena: Res<Encounter>,
    screen: Res<State<GameState>>,
    player: Query<&Transform, With<Wanderer>>,
    mut set: ParamSet<(
        Query<(&Enemy, &Transform, &mut Visibility)>,
        Query<(&Warning, &mut Transform, &mut Visibility), Without<Wanderer>>,
        Query<(&mut Transform, &mut Visibility), (With<Pulse>, Without<Wanderer>)>,
        Query<(&Crown, &mut Visibility)>,
        Query<(&FoeVisual, &mut Visibility)>,
    )>,
) {
    let mut positions = [Vec3::ZERO; 3];
    for (enemy, t, mut v) in &mut set.p0() {
        let f = &arena.foes[enemy.0];
        positions[enemy.0] = t.translation;
        *v = if f.alive() && f.realm == run.0.realm {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (warning, mut t, mut v) in &mut set.p1() {
        let f = &arena.foes[warning.0];
        t.translation = positions[warning.0] + Vec3::Y * 0.075;
        t.scale = Vec3::new(f.reach(), 1., f.reach());
        *v = if !screen.get().is_outcome()
            && f.alive()
            && f.realm == run.0.realm
            && matches!(f.phase, Phase::Tell(_))
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (crown, mut v) in &mut set.p3() {
        *v = if arena.foes[crown.0].kind == Kind::HollowKing {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    for (visual, mut v) in &mut set.p4() {
        let heavy = arena.foes[visual.0].kind != Kind::Wraith;
        *v = if heavy == visual.1 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(hero) = player.single() {
        for (mut t, mut v) in &mut set.p2() {
            t.translation = hero.translation + Vec3::Y * 0.09;
            *v = if !screen.get().is_outcome()
                && (arena.fighter.effect > 0.
                    || arena.fighter.parry > 0.
                    || arena.fighter.dash > 0.)
            {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraith_rounds_a_wall_before_warning_and_striking() {
        let mut app = App::new();
        app.init_resource::<WorldState>()
            .init_resource::<Encounter>()
            .init_resource::<Run>()
            .init_resource::<HudStatus>()
            .insert_resource(GameplayDt(0.05))
            .add_systems(Update, update);
        let hero = Vec3::new(-2.35, 0., 0.);
        let start = Vec3::new(-3.65, 0., 0.);
        app.world_mut()
            .spawn((Wanderer, Transform::from_translation(hero)));
        let enemy = app
            .world_mut()
            .spawn((Enemy(1), Transform::from_translation(start)))
            .id();
        let inactive = app
            .world_mut()
            .spawn((Enemy(2), Transform::from_translation(start)))
            .id();
        let region = &REGIONS[0];
        let health = app.world().resource::<Run>().0.health;
        let foe = &app.world().resource::<Encounter>().foes[1];
        assert!(start.distance(hero) < foe.reach());
        assert!(!clear_between(start, hero, Realm::Living, region));

        let mut previous = start;
        for _ in 0..100 {
            app.update();
            let world = app.world();
            let pos = world.get::<Transform>(enemy).unwrap().translation;
            let foe = &world.resource::<Encounter>().foes[1];
            assert_eq!(world.get::<Transform>(inactive).unwrap().translation, start);
            assert_eq!(world.resource::<Run>().0.health, health);
            assert!(clear_between(previous, pos, Realm::Living, region));
            assert!(previous.distance(pos) <= foe.speed() * 0.05 + 1e-5);
            previous = pos;
            if matches!(foe.phase, Phase::Tell(_)) {
                assert!(pos.distance(hero) < foe.reach());
                assert!(clear_between(pos, hero, Realm::Living, region));
                break;
            }
        }
        let foe = &app.world().resource::<Encounter>().foes[1];
        assert!(matches!(foe.phase, Phase::Tell(_)));
        let damage = foe.damage();
        for _ in 0..11 {
            app.update();
            let pos = app.world().get::<Transform>(enemy).unwrap().translation;
            assert_eq!(pos, previous);
        }
        assert_eq!(app.world().resource::<Run>().0.health, health - damage);
    }

    #[test]
    fn reset_uses_region_foe_descriptors_and_restores_transforms() {
        let mut app = App::new();
        app.init_resource::<WorldState>()
            .init_resource::<Encounter>()
            .add_systems(Update, reset);
        for index in 0..3 {
            app.world_mut().spawn((Enemy(index), Transform::default()));
        }
        for (index, region) in REGIONS.iter().enumerate().rev() {
            app.world_mut().resource_mut::<WorldState>().route.current = index;
            {
                let mut arena = app.world_mut().resource_mut::<Encounter>();
                arena.foes[0].hp = 0.;
                arena.route_action(Some(Action::Heavy), Realm::Living, Vec3::Z);
                arena.route_action(Some(Action::Light), Realm::Living, Vec3::Z);
            }
            app.update();
            let arena = app.world().resource::<Encounter>();
            assert_eq!(arena.fighter.attack_phase(), AttackPhase::Idle);
            assert_eq!(arena.fighter.buffered_action(), None);
            assert!(arena.attack_aim.is_none());
            assert!(arena.strike.is_none());
            for (foe, spawn) in arena.foes.iter().zip(region.foes) {
                assert_eq!(foe.realm, spawn.realm);
                assert_eq!(foe.kind, spawn.kind);
                assert_eq!(foe.hp, foe.max_hp());
            }
            let world = app.world_mut();
            let mut query = world.query::<(&Enemy, &Transform)>();
            for (enemy, transform) in query.iter(world) {
                let spawn = region.foes[enemy.0];
                assert_eq!(transform.translation, Vec3::new(spawn.x, 0., spawn.z));
                assert_eq!(transform.rotation, Quat::IDENTITY);
                let expected = if spawn.kind == Kind::HollowKing {
                    Vec3::splat(1.5)
                } else {
                    Vec3::ONE
                };
                assert_eq!(transform.scale, expected);
            }
        }
    }
}
