use bevy::prelude::*;
mod art;
mod hud;
use art::{RealmDecor, RealmLight};
use hud::HudStatus;
use echo_rebirth::simulation::{Journey, Realm};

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
        .init_resource::<Run>()
        .init_resource::<HudStatus>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Echo of the Abyss: Rebirth — Genesis".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (restart, movement, shift, seals, finish, presentation, art::animate, hud::refresh).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    art::build(&mut commands, &mut meshes, &mut materials);
    hud::build(&mut commands);
}

fn blocked(p: Vec3, realm: Realm, walls: &Query<(&RealmWall, &Transform), Without<Wanderer>>) -> bool {
    walls.iter().any(|(wall, t)| {
        wall.0 == realm
            && (p.x - t.translation.x).abs() < t.scale.x / 2.0 + 0.32
            && (p.z - t.translation.z).abs() < t.scale.z / 2.0 + 0.32
    })
}

fn movement(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut run: ResMut<Run>,
    status: Res<HudStatus>,
    mut player: Query<&mut Transform, With<Wanderer>>,
    walls: Query<(&RealmWall, &Transform), Without<Wanderer>>,
) {
    if status.finished { return; }
    let dt = time.delta_secs().min(0.05);
    run.0.tick(dt);
    let Ok(mut t) = player.single_mut() else { return };
    let mut d = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { d.z -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { d.z += 1.0; }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { d.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { d.x += 1.0; }
    let speed = if run.0.realm == Realm::Hollow { 4.4 } else { 4.0 };
    let step = d.normalize_or_zero() * speed * dt;
    if d.length_squared() > 0.0 {
        t.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
    }
    let mut p = t.translation;
    p.x = (p.x + step.x).clamp(-7.6, 7.6);
    if !blocked(p, run.0.realm, &walls) { t.translation.x = p.x; }
    p = t.translation;
    p.z = (p.z + step.z).clamp(if run.0.gate_open() { -6.4 } else { -5.4 }, 6.4);
    if !blocked(p, run.0.realm, &walls) { t.translation.z = p.z; }
}

fn shift(
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
    mut status: ResMut<HudStatus>,
    player: Query<&Transform, With<Wanderer>>,
    walls: Query<(&RealmWall, &Transform), Without<Wanderer>>,
) {
    if status.finished || !keys.just_pressed(KeyCode::Space) { return; }
    let Ok(t) = player.single() else { return };
    let next = if run.0.realm == Realm::Living { Realm::Hollow } else { Realm::Living };
    let clear = !blocked(t.translation, next, &walls);
    status.notice = if run.0.shift(clear) { "Reality changed" } else if !clear { "Path obstructed in other realm" } else { "Soul not ready" };
    status.notice_left = 2.0;
}

fn seals(
    player: Query<&Transform, With<Wanderer>>,
    seals: Query<(&Seal, &Transform)>,
    mut run: ResMut<Run>,
) {
    let Ok(t) = player.single() else { return };
    for (seal, pos) in &seals {
        if Vec2::new(t.translation.x-pos.translation.x,t.translation.z-pos.translation.z).length() < 0.95 {
            run.0.activate_seal(seal.0);
        }
    }
}

fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut run: ResMut<Run>,
    mut status: ResMut<HudStatus>,
    mut player: Query<&mut Transform, With<Wanderer>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        run.0 = Journey::default();
        *status = HudStatus::default();
        if let Ok(mut t) = player.single_mut() {
            *t = Transform::from_xyz(0.0, 0.0, 4.0);
        }
    }
}

fn finish(
    run: Res<Run>,
    player: Query<&Transform, With<Wanderer>>,
    mut status: ResMut<HudStatus>,
) {
    if let Ok(t) = player.single() {
        if run.0.gate_open() && t.translation.z < -5.8 && t.translation.x.abs() < 1.15 {
            status.finished = true;
        }
    }
}

fn presentation(
    run: Res<Run>,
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
        *vis = if wall.0 == run.0.realm { Visibility::Visible } else { Visibility::Hidden };
    }
    for (seal, mut vis) in &mut sets.p1() {
        let i = if seal.0 == Realm::Living { 0 } else { 1 };
        *vis = if run.0.seals[i] { Visibility::Hidden } else { Visibility::Visible };
    }
    for mut vis in &mut sets.p2() {
        *vis = if run.0.gate_open() { Visibility::Hidden } else { Visibility::Visible };
    }
    for (decor, mut vis) in &mut sets.p3() {
        *vis = if decor.0 == run.0.realm { Visibility::Visible } else { Visibility::Hidden };
    }
    for (light, mut point) in &mut lights {
        point.intensity = if light.0 == run.0.realm { 4500.0 } else { 0.0 };
    }
    clear.0 = match run.0.realm {
        Realm::Living => Color::srgb(0.035, 0.07, 0.08),
        Realm::Hollow => Color::srgb(0.07, 0.035, 0.10),
    };
}
