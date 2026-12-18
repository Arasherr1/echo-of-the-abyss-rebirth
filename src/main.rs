use crate::controls::{Command as Input, Controls};
use bevy::prelude::*;
mod art;
mod controls;
mod encounter;
mod expedition;
mod features;
mod front;
mod game_state;
mod hud;
mod immersion;
mod soundscape;
use art::{RealmDecor, RealmLight};
use echo_rebirth::combat::Action;
use echo_rebirth::config::{
    ARENA_NORTH_LIMIT, ARENA_SOUTH_LIMIT, ARENA_X_LIMIT, OPEN_GATE_NORTH_LIMIT,
};
use echo_rebirth::simulation::{walking_delta, Journey, Realm};
use echo_rebirth::world::Region;
use encounter::Encounter;
use expedition::WorldState;
use features::GameplayDt;
use game_state::GameStatePlugin;
use hud::HudStatus;

#[derive(Resource, Default)]
struct Run(Journey);

#[derive(Component)]
struct Wanderer;

#[derive(Component)]
struct RealmWall(Realm);

#[derive(Component)]
struct Seal(Realm);

#[derive(Component)]
struct Gate;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.035, 0.047, 0.071)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Echo of the Abyss: Rebirth — Vertical Slice".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            GameStatePlugin,
            features::FramePlugin,
            features::WorldPlugin,
            features::CombatPlugin,
            features::HudPlugin,
            features::AudioPlugin,
            features::FrontPlugin,
            features::InputPlugin,
        ))
        .run();
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    art::build(&mut commands, &mut meshes, &mut materials);
}

fn setup_combat(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    encounter::spawn(&mut commands, &mut meshes, &mut materials);
}

fn setup_hud(mut commands: Commands) {
    hud::build(&mut commands);
    immersion::build(&mut commands);
}

fn setup_front(mut commands: Commands) {
    front::build(&mut commands);
}

fn setup_controls(mut commands: Commands) {
    controls::build(&mut commands);
}

fn blocked(p: Vec3, realm: Realm, region: &Region) -> bool {
    region.blocked(realm, p.x, p.z)
}

fn movement(
    keys: Res<Controls>,
    time: Res<GameplayDt>,
    mut run: ResMut<Run>,
    mut arena: ResMut<Encounter>,
    mut player: Query<&mut Transform, With<Wanderer>>,
    world: Res<WorldState>,
) {
    let dt = time.0;
    run.0.tick(dt);
    arena.advance_fighter(dt);
    let Ok(mut t) = player.single_mut() else {
        return;
    };
    let d = Vec3::new(keys.movement.x, 0., keys.movement.y);
    let forward = if d.length_squared() > 0. {
        d.normalize_or_zero()
    } else {
        t.rotation * Vec3::Z
    };
    // All combat edges share one slot. Simultaneous edges use a stable order.
    let fresh = [
        (Input::Dash, Action::Dash),
        (Input::Parry, Action::Parry),
        (Input::Heavy, Action::Heavy),
        (Input::Light, Action::Light),
    ]
    .into_iter()
    .find_map(|(input, action)| keys.just_pressed(input).then_some(action));
    arena.route_action(fresh, run.0.realm, forward);
    let step = if arena.fighter.dash > 0. {
        arena.dash_direction * 10.0 * dt
    } else {
        let (x, z) = walking_delta(run.0.realm, (d.x, d.z), dt);
        Vec3::new(x, 0., z)
    };
    if let Some(aim) = arena.committed_forward() {
        t.rotation = Quat::from_rotation_y(aim.x.atan2(aim.z));
    } else if d.length_squared() > 0.0 {
        t.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
    }
    let mut p = t.translation;
    p.x = (p.x + step.x).clamp(-ARENA_X_LIMIT, ARENA_X_LIMIT);
    if !blocked(p, run.0.realm, world.route.region()) {
        t.translation.x = p.x;
    }
    p = t.translation;
    p.z = (p.z + step.z).clamp(
        if run.0.gate_open() && arena.cleared() {
            OPEN_GATE_NORTH_LIMIT
        } else {
            ARENA_NORTH_LIMIT
        },
        ARENA_SOUTH_LIMIT,
    );
    if !blocked(p, run.0.realm, world.route.region()) {
        t.translation.z = p.z;
    }
}

fn shift(
    keys: Res<Controls>,
    mut run: ResMut<Run>,
    mut status: ResMut<HudStatus>,
    mut arena: ResMut<Encounter>,
    player: Query<&Transform, With<Wanderer>>,
    world: Res<WorldState>,
) {
    if arena.fighter.dash > 0. || !keys.just_pressed(Input::ShiftRealm) {
        return;
    }
    let Ok(t) = player.single() else { return };
    let next = if run.0.realm == Realm::Living {
        Realm::Hollow
    } else {
        Realm::Living
    };
    let clear = !blocked(t.translation, next, world.route.region());
    status.notice = if run.0.shift(clear) {
        arena.cancel_for_shift();
        "Reality changed"
    } else if !clear {
        "Path obstructed in other realm"
    } else {
        "Soul not ready"
    };
    status.notice_left = 2.0;
}

fn seals(
    player: Query<&Transform, With<Wanderer>>,
    mut run: ResMut<Run>,
    world: Res<WorldState>,
    mut status: ResMut<HudStatus>,
) {
    let Ok(t) = player.single() else { return };
    for (realm, (x, z)) in [Realm::Living, Realm::Hollow]
        .into_iter()
        .zip(world.route.region().seals)
    {
        if Vec2::new(t.translation.x - x, t.translation.z - z).length() < 0.95 {
            if run.0.realm == realm && world.route.seal_allowed(&run.0, realm) {
                run.0.activate_seal(realm);
            } else if run.0.realm == realm {
                status.notice = "The other seal must awaken first";
                status.notice_left = 1.0;
            }
        }
    }
}

fn presentation(
    run: Res<Run>,
    time: Res<Time>,
    immersion: Res<immersion::Immersion>,
    arena: Res<Encounter>,
    mut sets: ParamSet<(
        Query<(&RealmWall, &mut Visibility)>,
        Query<(&Seal, &mut Visibility)>,
        Query<&mut Visibility, With<Gate>>,
        Query<(&RealmDecor, &mut Visibility)>,
    )>,
    mut lights: Query<(&RealmLight, &mut PointLight)>,
    mut clear: ResMut<ClearColor>,
) {
    for (wall, mut vis) in &mut sets.p0() {
        *vis = if wall.0 == run.0.realm {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (seal, mut vis) in &mut sets.p1() {
        let i = if seal.0 == Realm::Living { 0 } else { 1 };
        *vis = if run.0.seals[i] {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for mut vis in &mut sets.p2() {
        *vis = if run.0.gate_open() && arena.cleared() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    for (decor, mut vis) in &mut sets.p3() {
        *vis = if decor.0 == run.0.realm {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (light, mut point) in &mut lights {
        let target = if light.0 == run.0.realm { 4500.0 } else { 0.0 };
        let k = if immersion.reduced {
            1.0
        } else {
            (time.delta_secs() * 5.0).min(1.0)
        };
        point.intensity += (target - point.intensity) * k;
    }
    clear.0 = match run.0.realm {
        Realm::Living => Color::srgb(0.035, 0.07, 0.08),
        Realm::Hollow => Color::srgb(0.07, 0.035, 0.10),
    };
}

#[cfg(test)]
mod adapter_tests {
    use super::*;

    #[test]
    fn collision_respects_shared_margin_and_realm() {
        use echo_rebirth::config::COLLISION_MARGIN;
        let mut app = App::new();
        app.init_resource::<WorldState>();
        app.world_mut().spawn((
            RealmWall(Realm::Living),
            Transform::from_scale(Vec3::splat(100.)),
        ));
        app.add_systems(Update, |world: Res<WorldState>| {
            let region = world.route.region();
            let wall = region.walls[0];
            let edge = wall.x + wall.width / 2. + COLLISION_MARGIN;
            assert!(blocked(
                Vec3::new(edge - 0.01, 0., wall.z),
                Realm::Living,
                region
            ));
            assert!(!blocked(
                Vec3::new(edge + 0.01, 0., wall.z),
                Realm::Living,
                region
            ));
            assert!(!blocked(
                Vec3::new(wall.x, 0., wall.z),
                Realm::Hollow,
                region
            ));
        });
        app.update();
    }
}
