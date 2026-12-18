//! Bevy adapter for the engine-independent combat model.
use crate::art::{glow, mat, visual};
use crate::expedition::WorldState;
use crate::hud::HudStatus;
use crate::{features::GameplayDt, game_state::GameState, RealmWall, Run, Wanderer};
use bevy::prelude::*;
use echo_rebirth::{
    battle::Battle,
    combat::{Action, Impact, Kind, Phase},
    simulation::Realm,
    world::REGIONS,
};

#[derive(Resource, Deref, DerefMut)]
pub(crate) struct Encounter(pub Battle);
impl Default for Encounter {
    fn default() -> Self {
        Self(Battle::new(&REGIONS[0]))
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
#[derive(Component)]
pub(crate) struct FoePose(usize);

pub(crate) fn spawn(c: &mut Commands, meshes: &mut Assets<Mesh>, m: &mut Assets<StandardMaterial>) {
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let sphere = meshes.add(Sphere::new(1.).mesh().ico(0).expect("icosahedron"));
    let column = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(8));
    let robe = meshes.add(
        ConicalFrustum {
            radius_top: 0.14,
            radius_bottom: 0.50,
            height: 1.,
        }
        .mesh()
        .resolution(6),
    );
    let ring = meshes.add(
        Torus::new(0.92, 1.)
            .mesh()
            .minor_resolution(6)
            .major_resolution(40),
    );
    let stone = mat(m, (0.28, 0.34, 0.33), 0.1);
    let dark = mat(m, (0.10, 0.12, 0.14), 0.);
    let void = mat(m, (0.27, 0.13, 0.38), 0.);
    let ivory = mat(m, (0.92, 0.85, 0.67), 0.15);
    let bronze = mat(m, (0.65, 0.43, 0.22), 0.25);
    let amber = glow(m, (0.99, 0.47, 0.09));
    let pulse = glow(m, (0.32, 0.89, 0.68));
    let violet = glow(m, (0.72, 0.34, 0.94));
    for (i, spawn) in REGIONS[0].foes.into_iter().enumerate() {
        let (x, z) = (spawn.x, spawn.z);
        c.spawn((Enemy(i), Transform::from_xyz(x, 0., z), Visibility::Hidden))
            .with_children(|p| {
                p.spawn(visual(
                    &ring,
                    &amber,
                    Vec3::new(0., 0.072, 0.),
                    Vec3::new(0.48, 0.16, 0.48),
                ));
                p.spawn((FoePose(i), Transform::default(), Visibility::Inherited))
                    .with_children(|p| {
                        // Sentinel/king: wide stone armor, carved mask and asymmetrical shield.
                        p.spawn((FoeVisual(i, true), Transform::default(), Visibility::Hidden))
                            .with_children(|sentinel| {
                                sentinel.spawn(visual(
                                    &robe,
                                    &dark,
                                    Vec3::new(0., 0.56, 0.),
                                    Vec3::new(0.9, 0.92, 0.74),
                                ));
                                sentinel.spawn(visual(
                                    &sphere,
                                    &stone,
                                    Vec3::new(0., 1.09, 0.),
                                    Vec3::new(0.43, 0.41, 0.29),
                                ));
                                sentinel.spawn(visual(
                                    &column,
                                    &bronze,
                                    Vec3::new(0., 0.78, 0.),
                                    Vec3::new(0.83, 0.1, 0.57),
                                ));
                                for side in [-1., 1.] {
                                    sentinel.spawn(visual(
                                        &sphere,
                                        &stone,
                                        Vec3::new(side * 0.43, 1.10, 0.),
                                        Vec3::new(0.27, 0.25, 0.28),
                                    ));
                                    sentinel.spawn(visual(
                                        &cube,
                                        &stone,
                                        Vec3::new(side * 0.23, 0.22, 0.),
                                        Vec3::new(0.28, 0.39, 0.39),
                                    ));
                                }
                                sentinel.spawn(visual(
                                    &sphere,
                                    &dark,
                                    Vec3::new(0., 1.49, 0.),
                                    Vec3::new(0.29, 0.25, 0.27),
                                ));
                                sentinel.spawn(visual(
                                    &cube,
                                    &ivory,
                                    Vec3::new(0., 1.49, 0.23),
                                    Vec3::new(0.31, 0.20, 0.12),
                                ));
                                sentinel.spawn(visual(
                                    &cube,
                                    &amber,
                                    Vec3::new(0., 1.52, 0.31),
                                    Vec3::new(0.19, 0.045, 0.03),
                                ));
                                sentinel.spawn(visual(
                                    &sphere,
                                    &bronze,
                                    Vec3::new(-0.57, 0.77, 0.28),
                                    Vec3::new(0.33, 0.51, 0.12),
                                ));
                                sentinel.spawn(visual(
                                    &sphere,
                                    &stone,
                                    Vec3::new(-0.57, 0.77, 0.37),
                                    Vec3::new(0.22, 0.41, 0.07),
                                ));
                                sentinel.spawn(visual(
                                    &cube,
                                    &ivory,
                                    Vec3::new(0.58, 0.65, 0.26),
                                    Vec3::new(0.16, 0.68, 0.16),
                                ));
                                sentinel.spawn(visual(
                                    &sphere,
                                    &bronze,
                                    Vec3::new(0.58, 0.97, 0.26),
                                    Vec3::new(0.23, 0.22, 0.23),
                                ));
                            });
                        // Wraith: inverted taper, hovering face and faceted energy appendages.
                        p.spawn((
                            FoeVisual(i, false),
                            Transform::default(),
                            Visibility::Hidden,
                        ))
                        .with_children(|wraith| {
                            wraith.spawn((
                                Mesh3d(robe.clone()),
                                MeshMaterial3d(void.clone()),
                                Transform::from_xyz(0., 0.75, 0.)
                                    .with_rotation(Quat::from_rotation_z(std::f32::consts::PI))
                                    .with_scale(Vec3::new(0.66, 1.05, 0.60)),
                            ));
                            wraith.spawn(visual(
                                &sphere,
                                &dark,
                                Vec3::new(0., 1.23, 0.0),
                                Vec3::new(0.28, 0.28, 0.23),
                            ));
                            wraith.spawn(visual(
                                &sphere,
                                &ivory,
                                Vec3::new(0., 1.24, 0.19),
                                Vec3::new(0.18, 0.21, 0.11),
                            ));
                            wraith.spawn(visual(
                                &cube,
                                &violet,
                                Vec3::new(0., 1.27, 0.27),
                                Vec3::new(0.16, 0.04, 0.04),
                            ));
                            for side in [-1., 1.] {
                                wraith.spawn((
                                    Mesh3d(sphere.clone()),
                                    MeshMaterial3d(void.clone()),
                                    Transform::from_xyz(side * 0.31, 0.95, 0.04)
                                        .with_rotation(Quat::from_rotation_z(side * 0.55))
                                        .with_scale(Vec3::new(0.13, 0.43, 0.13)),
                                ));
                                wraith.spawn(visual(
                                    &sphere,
                                    &violet,
                                    Vec3::new(side * 0.47, 0.72, 0.19),
                                    Vec3::new(0.10, 0.19, 0.10),
                                ));
                            }
                        });
                        p.spawn((
                            Crown(i),
                            Transform::from_xyz(0., 1.8, 0.),
                            Visibility::Hidden,
                        ))
                        .with_children(|p| {
                            p.spawn(visual(
                                &column,
                                &bronze,
                                Vec3::ZERO,
                                Vec3::new(0.58, 0.13, 0.58),
                            ));
                            for j in 0..5 {
                                let a = j as f32 * std::f32::consts::TAU / 5.;
                                p.spawn(visual(
                                    &sphere,
                                    &amber,
                                    Vec3::new(a.cos() * 0.22, 0.17, a.sin() * 0.22),
                                    Vec3::new(0.11, 0.24, 0.11),
                                ));
                            }
                        });
                    });
            });
        c.spawn((
            Warning(i),
            Mesh3d(ring.clone()),
            MeshMaterial3d(amber.clone()),
            Transform::from_xyz(x, 0.085, z).with_scale(Vec3::new(1.35, 0.38, 1.35)),
            Visibility::Hidden,
        ));
    }
    c.spawn((
        Pulse,
        Mesh3d(ring),
        MeshMaterial3d(pulse),
        Transform::from_xyz(0., 0.095, 0.).with_scale(Vec3::new(0.9, 0.35, 0.9)),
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
    *arena = Encounter(Battle::new(region));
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
#[cfg(test)]
fn clear_between(a: Vec3, b: Vec3, realm: Realm, region: &echo_rebirth::world::Region) -> bool {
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
    arena.player = (hero.translation.x, hero.translation.z);
    arena.positions = [None; 3];
    for (enemy, t) in &enemies {
        arena.positions[enemy.0] = Some((t.translation.x, t.translation.z));
    }
    let events = arena.resolve(&mut run.0, world.route.region(), time.0);
    for (enemy, mut t) in &mut enemies {
        if let Some((x, z)) = arena.positions[enemy.0] {
            t.translation.x = x;
            t.translation.z = z;
        }
    }
    if let Some(action) = events.started {
        status.notice = match action {
            Action::Light => "Light windup",
            Action::Heavy => "Heavy windup",
            Action::Dash => "Dash",
            Action::Parry => "Parry ready",
        };
        status.notice_left = 0.9;
    }
    if let Some(strike) = events.strike {
        status.notice = if strike.heavy {
            "Heavy echo"
        } else {
            "Light echo"
        };
        status.notice_left = 0.9;
    }
    if let Some(desired) = events.crossed {
        status.notice = if desired == Realm::Hollow {
            "The Hollow King crosses into the Hollow"
        } else {
            "The Hollow King returns to the Living"
        };
        status.notice_left = 2.5;
    }
    if let Some(impact) = events.impact {
        status.notice = match impact {
            Impact::Parried => "Perfect parry",
            Impact::Dodged => "Evaded",
            Impact::Hurt => "Soul wounded",
        };
        status.notice_left = 1.;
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
        t.translation = positions[warning.0] + Vec3::Y * 0.115;
        t.scale = Vec3::new(f.reach(), 0.38, f.reach());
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
            t.translation = hero.translation + Vec3::Y * 0.11;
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

/// Aim only the visual child; gameplay coordinates and enemy movement are
/// untouched. Static telegraph poses remain available with reduced motion.
pub(crate) fn poses(
    arena: Res<Encounter>,
    run: Res<Run>,
    hero: Query<&Transform, With<Wanderer>>,
    screen: Res<State<GameState>>,
    immersion: Res<crate::immersion::Immersion>,
    time: Res<Time>,
    mut poses: Query<(&FoePose, &mut Transform), Without<Wanderer>>,
    mut clock: Local<f32>,
) {
    let Ok(hero) = hero.single() else {
        return;
    };
    if *screen.get() != GameState::Playing {
        return;
    }
    if !immersion.reduced {
        *clock += time.delta_secs().min(echo_rebirth::config::MAX_FRAME_DT);
    }
    for (pose, mut transform) in &mut poses {
        let foe = &arena.foes[pose.0];
        let Some((x, z)) = arena.positions[pose.0] else {
            continue;
        };
        let aim = hero.translation - Vec3::new(x, 0., z);
        if !foe.alive() || foe.realm != run.0.realm {
            continue;
        }
        let lean = match foe.phase {
            Phase::Tell(_) => -0.23,
            Phase::Recover(_) => 0.19,
            Phase::Approach => 0.,
        };
        transform.rotation =
            Quat::from_rotation_y(aim.x.atan2(aim.z)) * Quat::from_rotation_x(lean);
        transform.translation.y = if foe.kind == Kind::Wraith && !immersion.reduced {
            0.08 + (*clock * 3.0 + pose.0 as f32).sin() * 0.055
        } else {
            0.
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use echo_rebirth::combat::AttackPhase;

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
                arena.advance(
                    &mut Run::default().0,
                    region,
                    (0., 1.),
                    Some(Action::Heavy),
                    0.,
                );
                arena.advance(
                    &mut Run::default().0,
                    region,
                    (0., 1.),
                    Some(Action::Light),
                    0.,
                );
            }
            app.update();
            let arena = app.world().resource::<Encounter>();
            assert_eq!(arena.fighter.attack_phase(), AttackPhase::Idle);
            assert_eq!(arena.fighter.buffered_action(), None);
            assert_eq!(arena.facing, (0., 1.));
            assert_eq!(arena.starved, 0);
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
