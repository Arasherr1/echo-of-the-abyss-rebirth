use bevy::prelude::*;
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

#[derive(Component)]
struct Hud;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.035, 0.047, 0.071)))
        .init_resource::<Run>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Echo of the Abyss: Rebirth — Genesis".into(),
                resolution: (1280.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (movement, shift, seals, presentation).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let stone = materials.add(Color::srgb(0.14, 0.19, 0.22));
    let gold = materials.add(Color::srgb(0.62, 0.48, 0.29));
    let teal = materials.add(Color::srgb(0.25, 0.85, 0.72));
    let violet = materials.add(Color::srgb(0.65, 0.31, 0.88));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    commands.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(stone.clone()),
        Transform::from_xyz(0.0, -0.25, 0.0).with_scale(Vec3::new(18.0, 0.5, 14.0)),
    ));
    for x in -8..=8 {
        for z in -6..=6 {
            let shade = if (x + z) % 2 == 0 { 0.19 } else { 0.16 };
            let mat = materials.add(Color::srgb(shade, shade + 0.035, shade + 0.05));
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(x as f32, 0.01, z as f32)
                    .with_scale(Vec3::new(0.96, 0.06, 0.96)),
            ));
        }
    }
    for x in [-8.0, 8.0] {
        for z in [-5.0, 0.0, 5.0] {
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(x, 1.5, z).with_scale(Vec3::new(0.8, 3.0, 0.8)),
            ));
            commands.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(gold.clone()),
                Transform::from_xyz(x, 3.05, z).with_scale(Vec3::new(1.0, 0.2, 1.0)),
            ));
        }
    }
    for (realm, x, material) in [
        (Realm::Living, -3.0, teal.clone()),
        (Realm::Hollow, 3.0, violet.clone()),
    ] {
        commands.spawn((
            RealmWall(realm),
            Mesh3d(cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, 0.8, 0.0).with_scale(Vec3::new(0.5, 1.6, 4.0)),
        ));
        commands.spawn((
            Seal(realm),
            Mesh3d(meshes.add(Cuboid::new(0.65, 0.65, 0.65))),
            MeshMaterial3d(material),
            Transform::from_xyz(x * 2.0, 0.45, -3.0)
                .with_rotation(Quat::from_rotation_y(0.785)),
        ));
    }
    commands.spawn((
        Gate,
        Mesh3d(cube.clone()),
        MeshMaterial3d(gold.clone()),
        Transform::from_xyz(0.0, 1.3, -6.0).with_scale(Vec3::new(2.4, 2.6, 0.4)),
    ));
    commands.spawn((
        Wanderer,
        Mesh3d(meshes.add(Capsule3d::new(0.32, 0.65))),
        MeshMaterial3d(gold),
        Transform::from_xyz(0.0, 0.68, 4.0),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4200.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.35, 1.0, 0.85),
            intensity: 1400.0,
            range: 16.0,
            ..default()
        },
        Transform::from_xyz(-5.0, 4.0, -2.0),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(12.0, 19.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Hud,
        Text::new("GENESIS"),
        TextFont { font_size: 22.0, ..default() },
        TextColor(Color::srgb(0.91, 0.87, 0.77)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            top: Val::Px(24.0),
            ..default()
        },
    ));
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
    mut player: Query<&mut Transform, With<Wanderer>>,
    walls: Query<(&RealmWall, &Transform), Without<Wanderer>>,
) {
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
    player: Query<&Transform, With<Wanderer>>,
    walls: Query<(&RealmWall, &Transform), Without<Wanderer>>,
) {
    if !keys.just_pressed(KeyCode::Space) { return; }
    let Ok(t) = player.single() else { return };
    let next = if run.0.realm == Realm::Living { Realm::Hollow } else { Realm::Living };
    run.0.shift(!blocked(t.translation, next, &walls));
}

fn seals(
    player: Query<&Transform, With<Wanderer>>,
    seals: Query<(&Seal, &Transform)>,
    mut run: ResMut<Run>,
) {
    let Ok(t) = player.single() else { return };
    for (seal, pos) in &seals {
        if t.translation.distance(pos.translation) < 0.9 {
            run.0.activate_seal(seal.0);
        }
    }
}

fn presentation(
    run: Res<Run>,
    mut walls: Query<(&RealmWall, &mut Visibility), (Without<Seal>, Without<Gate>)>,
    mut seals: Query<(&Seal, &mut Visibility), (Without<RealmWall>, Without<Gate>)>,
    mut gate: Query<&mut Visibility, (With<Gate>, Without<RealmWall>, Without<Seal>)>,
    mut hud: Query<&mut Text, With<Hud>>,
    mut clear: ResMut<ClearColor>,
) {
    for (wall, mut vis) in &mut walls {
        *vis = if wall.0 == run.0.realm { Visibility::Visible } else { Visibility::Hidden };
    }
    for (seal, mut vis) in &mut seals {
        let i = if seal.0 == Realm::Living { 0 } else { 1 };
        *vis = if run.0.seals[i] { Visibility::Hidden } else { Visibility::Visible };
    }
    for mut vis in &mut gate {
        *vis = if run.0.gate_open() { Visibility::Hidden } else { Visibility::Visible };
    }
    clear.0 = match run.0.realm {
        Realm::Living => Color::srgb(0.035, 0.07, 0.08),
        Realm::Hollow => Color::srgb(0.07, 0.035, 0.10),
    };
    if let Ok(mut text) = hud.single_mut() {
        text.0 = format!(
            "ECHO OF THE ABYSS / GENESIS\n{:?}   |   Soul {:.0}/100   |   Seals {}/2\n{}\nWASD / Arrows: Move   SPACE: Shift",
            run.0.realm,
            run.0.energy,
            run.0.seals.iter().filter(|s| **s).count(),
            if run.0.gate_open() { "Gate unlocked" } else { "Find both realm seals" }
        );
    }
}
