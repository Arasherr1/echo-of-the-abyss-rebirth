//! Original procedural blockout art, not imported or final assets.
use crate::expedition::{RegionDecor, SealBase, Secret, Shrine, WallTrim};
use crate::immersion::{HeroPart, Immersion, Mote};
use crate::{Gate, RealmWall, Seal, Wanderer};
use bevy::prelude::*;
use echo_rebirth::config::MAX_FRAME_DT;
use echo_rebirth::simulation::Realm;
use echo_rebirth::world::{realm_index, REGIONS};

#[derive(Component)]
pub struct RealmDecor(pub Realm);
#[derive(Component)]
pub struct RealmLight(pub Realm);
#[derive(Component)]
pub(crate) struct Orbit {
    origin: Vec3,
    phase: f32,
}

fn mat(
    m: &mut Assets<StandardMaterial>,
    rgb: (f32, f32, f32),
    metallic: f32,
) -> Handle<StandardMaterial> {
    m.add(StandardMaterial {
        base_color: Color::srgb(rgb.0, rgb.1, rgb.2),
        metallic,
        perceptual_roughness: 0.78,
        ..default()
    })
}
fn glow(m: &mut Assets<StandardMaterial>, rgb: (f32, f32, f32)) -> Handle<StandardMaterial> {
    m.add(StandardMaterial {
        base_color: Color::srgb(rgb.0, rgb.1, rgb.2),
        emissive: LinearRgba::rgb(rgb.0 * 2.0, rgb.1 * 2.0, rgb.2 * 2.0),
        ..default()
    })
}
fn piece(
    c: &mut Commands,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: Vec3,
) -> Entity {
    c.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(pos).with_scale(scale),
    ))
    .id()
}

pub fn build(c: &mut Commands, meshes: &mut Assets<Mesh>, m: &mut Assets<StandardMaterial>) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let ball = meshes.add(Sphere::new(1.0));
    let stone = mat(m, (0.11, 0.17, 0.20), 0.0);
    let tile = [
        mat(m, (0.16, 0.21, 0.23), 0.0),
        mat(m, (0.21, 0.25, 0.26), 0.0),
        mat(m, (0.13, 0.18, 0.20), 0.0),
    ];
    let gold = mat(m, (0.67, 0.49, 0.25), 0.65);
    let ivory = mat(m, (0.91, 0.86, 0.72), 0.05);
    let cloth = mat(m, (0.065, 0.12, 0.16), 0.0);
    let root = mat(m, (0.14, 0.29, 0.22), 0.0);
    let teal = glow(m, (0.23, 0.78, 0.64));
    let violet = glow(m, (0.58, 0.24, 0.84));

    piece(
        c,
        &cube,
        &stone,
        Vec3::new(0.0, -0.4, 0.0),
        Vec3::new(18.4, 0.7, 14.4),
    );
    for x in -8i32..=8 {
        for z in -6i32..=6 {
            let i = (x * 13 + z * 7).rem_euclid(3) as usize;
            piece(
                c,
                &cube,
                &tile[i],
                Vec3::new(x as f32, 0.0, z as f32),
                Vec3::new(0.95, 0.09, 0.95),
            );
        }
    }
    // A thin processional aisle and a monumental gate frame, outside collision paths.
    for x in [-1.4, 1.4] {
        piece(
            c,
            &cube,
            &gold,
            Vec3::new(x, 0.06, 0.0),
            Vec3::new(0.05, 0.035, 12.6),
        );
    }
    for x in [-8.45, 8.45] {
        for z in [-5.0, 0.0, 5.0] {
            piece(
                c,
                &cube,
                &stone,
                Vec3::new(x, 0.22, z),
                Vec3::new(1.05, 0.4, 1.05),
            );
            piece(
                c,
                &cube,
                &stone,
                Vec3::new(x, 1.8, z),
                Vec3::new(0.65, 3.1, 0.65),
            );
            piece(
                c,
                &cube,
                &gold,
                Vec3::new(x, 3.3, z),
                Vec3::new(0.95, 0.22, 0.95),
            );
            piece(
                c,
                &cube,
                &stone,
                Vec3::new(x, 3.55, z),
                Vec3::new(0.8, 0.28, 0.8),
            );
            let lamp = if x < 0.0 { &teal } else { &violet };
            piece(c, &ball, lamp, Vec3::new(x, 3.9, z), Vec3::splat(0.16));
        }
    }
    for x in [-1.65, 1.65] {
        piece(
            c,
            &cube,
            &stone,
            Vec3::new(x, 1.65, -6.4),
            Vec3::new(0.65, 3.3, 0.8),
        );
        piece(
            c,
            &cube,
            &gold,
            Vec3::new(x, 3.25, -6.4),
            Vec3::new(0.85, 0.25, 0.9),
        );
    }
    piece(
        c,
        &cube,
        &stone,
        Vec3::new(0.0, 3.45, -6.4),
        Vec3::new(4.0, 0.4, 0.8),
    );
    piece(
        c,
        &cube,
        &gold,
        Vec3::new(0.0, 3.75, -6.4),
        Vec3::new(1.0, 0.38, 0.85),
    );
    let door = piece(
        c,
        &cube,
        &stone,
        Vec3::new(0.0, 1.45, -6.0),
        Vec3::new(2.4, 2.9, 0.35),
    );
    c.entity(door).insert(Gate);
    // Region data owns gameplay geometry; visuals are only a projection of it.
    let region = &REGIONS[0];
    for (realm, light) in [(Realm::Living, &teal), (Realm::Hollow, &violet)] {
        let wall_data = region.walls[realm_index(realm)];
        let wall = piece(
            c,
            &cube,
            &stone,
            Vec3::new(wall_data.x, 0.8, wall_data.z),
            Vec3::new(wall_data.width, 1.6, wall_data.depth),
        );
        c.entity(wall).insert(RealmWall(realm));
        for fraction in [-1., -0.5, 0., 0.5, 1.] {
            let (x, z) = wall_data.trim_position(fraction);
            let e = piece(
                c,
                &cube,
                light,
                Vec3::new(x, 1.64, z),
                Vec3::new(0.46, 0.08, 0.45),
            );
            c.entity(e)
                .insert((RealmDecor(realm), WallTrim(realm, fraction)));
        }
        let (x, z) = region.seals[realm_index(realm)];
        let seal_pos = Vec3::new(x, 0.48, z);
        let base = piece(
            c,
            &cube,
            &gold,
            Vec3::new(seal_pos.x, 0.11, seal_pos.z),
            Vec3::new(1.15, 0.15, 1.15),
        );
        c.entity(base).insert(SealBase(realm));
        let mesh = if realm == Realm::Living { &ball } else { &cube };
        let e = piece(c, mesh, light, seal_pos, Vec3::splat(0.35));
        c.entity(e).insert((
            Seal(realm),
            Orbit {
                origin: seal_pos,
                phase: 0.0,
            },
        ));
    }
    // Outside playable bounds: rooted buttresses vs suspended broken masonry.
    for i in 0..8 {
        let x = -7.0 + i as f32 * 2.0;
        let e = piece(
            c,
            &cube,
            &root,
            Vec3::new(x, 0.35, -7.0),
            Vec3::new(0.65, 0.7 + (i % 3) as f32 * 0.25, 0.48),
        );
        c.entity(e).insert(RealmDecor(Realm::Living));
        let origin = Vec3::new(x, 1.2 + (i % 3) as f32 * 0.5, -7.0);
        let e = piece(c, &cube, &violet, origin, Vec3::new(0.23, 0.34, 0.3));
        c.entity(e).insert((
            RealmDecor(Realm::Hollow),
            Orbit {
                origin,
                phase: i as f32,
            },
        ));
    }
    // Regional silhouettes stay outside the collision arena.
    let water = mat(m, (0.10, 0.26, 0.31), 0.3);
    for i in 0..9 {
        let x = -8. + i as f32 * 2.;
        let e = piece(
            c,
            &ball,
            &root,
            Vec3::new(x, 0.4, -7.0),
            Vec3::new(0.8, 1.0, 0.55),
        );
        c.entity(e).insert(RegionDecor(0));
        let e = piece(
            c,
            &cube,
            &water,
            Vec3::new(x, -0.12, -7.1),
            Vec3::new(1.85, 0.10, 1.3),
        );
        c.entity(e).insert((RegionDecor(1), Visibility::Hidden));
        let e = piece(
            c,
            &cube,
            &gold,
            Vec3::new(x, 0.6 + (i % 3) as f32 * 0.4, -7.15),
            Vec3::new(0.28, 1.8, 0.28),
        );
        c.entity(e).insert((RegionDecor(2), Visibility::Hidden));
    }
    let shrine = piece(
        c,
        &cube,
        &teal,
        Vec3::new(region.shrine.0, 0.22, region.shrine.1),
        Vec3::new(0.85, 0.35, 0.85),
    );
    c.entity(shrine).insert(Shrine);
    let secret = piece(
        c,
        &ball,
        &violet,
        Vec3::new(region.secret.0, 0.3, region.secret.1),
        Vec3::splat(0.25),
    );
    c.entity(secret).insert((Secret, Visibility::Hidden));
    // Hero: independent visual children; root is the collision point at floor height.
    c.spawn((
        Wanderer,
        Transform::from_xyz(0.0, 0.0, 4.0),
        Visibility::Visible,
    ))
    .with_children(|p| {
        for (index, (mesh, material, pos, scale)) in [
            (
                &ball,
                &cloth,
                Vec3::new(0.0, 0.66, 0.0),
                Vec3::new(0.34, 0.49, 0.23),
            ),
            (
                &cube,
                &gold,
                Vec3::new(0.0, 0.48, 0.0),
                Vec3::new(0.52, 0.09, 0.38),
            ),
            (
                &ball,
                &cloth,
                Vec3::new(0.0, 1.14, 0.0),
                Vec3::new(0.29, 0.32, 0.27),
            ),
            (
                &ball,
                &ivory,
                Vec3::new(0.0, 1.13, 0.18),
                Vec3::new(0.19, 0.23, 0.12),
            ),
            (
                &cube,
                &teal,
                Vec3::new(0.0, 1.16, 0.29),
                Vec3::new(0.17, 0.045, 0.025),
            ),
            (
                &cube,
                &cloth,
                Vec3::new(0.0, 0.46, -0.23),
                Vec3::new(0.54, 0.86, 0.11),
            ),
            (
                &cube,
                &gold,
                Vec3::new(0.32, 0.78, 0.0),
                Vec3::new(0.18, 0.21, 0.3),
            ),
            (
                &cube,
                &gold,
                Vec3::new(-0.32, 0.78, 0.0),
                Vec3::new(0.18, 0.21, 0.3),
            ),
            (
                &cube,
                &cloth,
                Vec3::new(-0.14, 0.22, 0.0),
                Vec3::new(0.18, 0.35, 0.23),
            ),
            (
                &cube,
                &cloth,
                Vec3::new(0.14, 0.22, 0.0),
                Vec3::new(0.18, 0.35, 0.23),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            p.spawn((
                HeroPart { base: pos, index },
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(pos).with_scale(scale),
            ));
        }
    });

    for n in 0..24 {
        let origin = Vec3::new(
            -7.5 + (n * 17 % 31) as f32 * 0.48,
            0.45 + (n % 5) as f32 * 0.36,
            -5.5 + (n * 11 % 23) as f32 * 0.48,
        );
        let e = piece(c, &ball, &teal, origin, Vec3::splat(0.045));
        c.entity(e).insert(Mote {
            origin,
            phase: n as f32 * 1.71,
        });
    }
    c.spawn((
        DirectionalLight {
            illuminance: 5500.0,
            shadows_enabled: !cfg!(any(
                target_os = "android",
                target_os = "ios",
                target_arch = "wasm32"
            )) && std::env::var_os("ECHO_LOW_GRAPHICS").is_none(),
            ..default()
        },
        Transform::from_xyz(5.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for (realm, color, x) in [
        (Realm::Living, Color::srgb(0.3, 1.0, 0.78), -4.0),
        (Realm::Hollow, Color::srgb(0.65, 0.28, 1.0), 4.0),
    ] {
        c.spawn((
            RealmLight(realm),
            PointLight {
                color,
                intensity: 4500.0,
                range: 18.0,
                ..default()
            },
            Transform::from_xyz(x, 5.0, -2.0),
        ));
    }
    // Camera aligned with world X/Z to make WASD directions intuitive.
    c.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 19.5, 17.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub(crate) fn animate(
    time: Res<Time>,
    i: Res<Immersion>,
    screen: Res<State<crate::game_state::GameState>>,
    mut clock: Local<f32>,
    mut q: Query<(&Orbit, &mut Transform)>,
) {
    if i.reduced {
        for (orbit, mut tr) in &mut q {
            tr.translation.y = orbit.origin.y;
            tr.rotation = Quat::IDENTITY;
        }
        return;
    }
    if *screen.get() != crate::game_state::GameState::Playing {
        return;
    }
    *clock += time.delta_secs().min(MAX_FRAME_DT);
    let t = *clock;
    for (orbit, mut tr) in &mut q {
        tr.translation.y = orbit.origin.y + 0.13 * (t * 1.7 + orbit.phase).sin();
        tr.rotation = Quat::from_rotation_y(t * 0.65 + orbit.phase);
    }
}
