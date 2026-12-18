//! Bevy adapter for the engine-independent combat model.
use crate::controls::{Command as Input, Controls};
use crate::expedition::WorldState;
use crate::hud::HudStatus;
use crate::{blocked, RealmWall, Run, Wanderer};
use bevy::prelude::*;
use echo_rebirth::{
    combat::{Action, Fighter, Foe, Impact, Kind, Phase},
    config::{ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT, ARENA_X_LIMIT, MAX_FRAME_DT},
    simulation::Realm,
};

const STARTS: [(Realm, Kind, f32, f32); 3] = [
    (Realm::Living, Kind::Sentinel, -5., 1.),
    (Realm::Living, Kind::Wraith, 5., -1.),
    (Realm::Hollow, Kind::Wraith, 5., 2.5),
];
#[derive(Resource)]
pub(crate) struct Encounter {
    pub fighter: Fighter,
    pub foes: [Foe; 3],
    pub dash_direction: Vec3,
}
impl Default for Encounter {
    fn default() -> Self {
        Self {
            fighter: Fighter::default(),
            foes: STARTS.map(|(r, k, _, _)| Foe::new(r, k)),
            dash_direction: Vec3::Z,
        }
    }
}
impl Encounter {
    pub fn remaining(&self) -> usize {
        self.foes.iter().filter(|f| f.alive()).count()
    }
    pub fn cleared(&self) -> bool {
        self.remaining() == 0
    }
}
#[derive(Component)]
pub(crate) struct Enemy(pub(crate) usize);
#[derive(Component)]
pub(crate) struct Warning(usize);
#[derive(Component)]
pub(crate) struct Pulse;
#[derive(Component)]
pub(crate) struct Crown;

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
    for (i, (_, kind, x, z)) in STARTS.into_iter().enumerate() {
        c.spawn((Enemy(i), Transform::from_xyz(x, 0., z), Visibility::Hidden))
            .with_children(|p| {
                let (mesh, mat, scale) = if kind == Kind::Sentinel {
                    (&cube, &stone, Vec3::new(0.75, 1.25, 0.55))
                } else {
                    (&sphere, &void, Vec3::new(0.37, 0.53, 0.35))
                };
                p.spawn((
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_xyz(0., 0.7, 0.).with_scale(scale),
                ));
                p.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(ivory.clone()),
                    Transform::from_xyz(0., 1.35, 0.18).with_scale(Vec3::new(0.32, 0.22, 0.2)),
                ));
                if kind == Kind::Sentinel {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(ivory.clone()),
                        Transform::from_xyz(0.44, 0.65, 0.).with_scale(Vec3::new(0.19, 0.84, 0.57)),
                    ));
                    p.spawn((
                        Crown,
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(amber.clone()),
                        Transform::from_xyz(0., 1.65, 0.).with_scale(Vec3::new(0.42, 0.16, 0.34)),
                        Visibility::Hidden,
                    ));
                }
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
    *arena = Encounter::default();
    if world.route.current == 2 {
        arena.foes[0] = Foe::new(Realm::Living, Kind::HollowKing);
    }
    for (enemy, mut t) in &mut enemies {
        let (x, z) = world.route.region().foes[enemy.0];
        t.translation = Vec3::new(x, 0., z);
        t.scale = if world.route.current == 2 && enemy.0 == 0 {
            Vec3::splat(1.5)
        } else {
            Vec3::ONE
        };
    }
}
fn planar(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}
fn clear_between(
    a: Vec3,
    b: Vec3,
    realm: Realm,
    walls: &Query<(&RealmWall, &Transform), Without<Wanderer>>,
) -> bool {
    (1..=8).all(|i| !blocked(a.lerp(b, i as f32 / 8.), realm, walls))
}
pub(crate) fn update(
    keys: Res<Controls>,
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut arena: ResMut<Encounter>,
    mut status: ResMut<HudStatus>,
    world: Res<WorldState>,
    player: Query<&Transform, With<Wanderer>>,
    walls: Query<(&RealmWall, &Transform), Without<Wanderer>>,
    mut enemies: Query<(&Enemy, &mut Transform), (Without<Wanderer>, Without<RealmWall>)>,
) {
    if status.finished || world.map_open {
        return;
    }
    let Ok(hero) = player.single() else {
        return;
    };
    let dt = time.delta_secs().min(MAX_FRAME_DT);
    let realm = run.0.realm;
    let forward = hero.rotation * Vec3::Z;
    let action = if keys.just_pressed(Input::Parry) {
        Some(Action::Parry)
    } else if keys.just_pressed(Input::Heavy) {
        Some(Action::Heavy)
    } else if keys.just_pressed(Input::Light) {
        Some(Action::Light)
    } else {
        None
    };
    if let Some(action) = action {
        if let Some(damage) = arena.fighter.begin(action) {
            if damage > 0. {
                let reach = if action == Action::Heavy { 1.95 } else { 1.55 };
                for (enemy, t) in &enemies {
                    let delta = planar(t.translation - hero.translation);
                    let foe = &mut arena.foes[enemy.0];
                    if foe.alive()
                        && foe.realm == realm
                        && delta.length() <= reach
                        && (delta.length() < 0.25 || delta.normalize_or_zero().dot(forward) > 0.15)
                        && clear_between(hero.translation, t.translation, realm, &walls)
                    {
                        foe.hit(damage, action == Action::Heavy);
                    }
                }
            }
            status.notice = match action {
                Action::Light => "Light echo",
                Action::Heavy => "Heavy echo",
                _ => "Parry ready",
            };
            status.notice_left = 0.9;
        }
    }
    for (enemy, mut t) in &mut enemies {
        let i = enemy.0;
        let desired = arena.foes[i].desired_realm();
        if arena.foes[i].alive() && arena.foes[i].realm != desired {
            // A deterministic safe fallback prevents an invisible boss trapped in the other wall.
            if blocked(t.translation, desired, &walls) {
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
            && clear_between(t.translation, hero.translation, realm, &walls);
        let impact = arena.foes[i].advance(dt, active, nearby);
        if !active || !arena.foes[i].alive() {
            continue;
        }
        if matches!(arena.foes[i].phase, Phase::Approach) && !nearby {
            let step = delta.normalize_or_zero() * arena.foes[i].speed() * dt;
            let mut p = t.translation;
            p.x = (p.x + step.x).clamp(-ARENA_X_LIMIT, ARENA_X_LIMIT);
            if !blocked(p, realm, &walls) {
                t.translation.x = p.x;
            }
            p = t.translation;
            p.z = (p.z + step.z).clamp(ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT);
            if !blocked(p, realm, &walls) {
                t.translation.z = p.z;
            }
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
                status.finished = true;
                break;
            }
        }
    }
}
pub(crate) fn visuals(
    run: Res<Run>,
    arena: Res<Encounter>,
    status: Res<HudStatus>,
    world: Res<WorldState>,
    player: Query<&Transform, With<Wanderer>>,
    mut set: ParamSet<(
        Query<(&Enemy, &Transform, &mut Visibility)>,
        Query<(&Warning, &mut Transform, &mut Visibility), Without<Wanderer>>,
        Query<(&mut Transform, &mut Visibility), (With<Pulse>, Without<Wanderer>)>,
        Query<&mut Visibility, With<Crown>>,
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
        *v = if !status.finished
            && f.alive()
            && f.realm == run.0.realm
            && matches!(f.phase, Phase::Tell(_))
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in &mut set.p3() {
        *v = if world.route.current == 2 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(hero) = player.single() {
        for (mut t, mut v) in &mut set.p2() {
            t.translation = hero.translation + Vec3::Y * 0.09;
            *v = if !status.finished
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
