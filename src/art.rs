//! Original low-poly court art, shared by native and web builds. Collision and
//! progression still come exclusively from echo-core's region data.
use crate::expedition::{RegionDecor, SealBase, Secret, Shrine, WallTrim};
use crate::immersion::{HeroMotion, HeroPart, Immersion, Mote};
use crate::{Gate, RealmWall, Run, Seal, Wanderer};
use bevy::{camera::ScalingMode, prelude::*};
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
/// Swap materials rather than duplicate the arena when reality changes.
#[derive(Component)]
pub(crate) struct RealmSurface([Handle<StandardMaterial>; 2]);

pub(crate) fn mat(
    m: &mut Assets<StandardMaterial>,
    rgb: (f32, f32, f32),
    metallic: f32,
) -> Handle<StandardMaterial> {
    m.add(StandardMaterial {
        base_color: Color::srgb(rgb.0, rgb.1, rgb.2),
        metallic,
        perceptual_roughness: 0.82,
        ..default()
    })
}
pub(crate) fn glow(
    m: &mut Assets<StandardMaterial>,
    rgb: (f32, f32, f32),
) -> Handle<StandardMaterial> {
    m.add(StandardMaterial {
        base_color: Color::srgb(rgb.0, rgb.1, rgb.2),
        emissive: LinearRgba::rgb(rgb.0 * 0.7, rgb.1 * 0.7, rgb.2 * 0.7),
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
    c.spawn(visual(mesh, material, pos, scale)).id()
}
pub(crate) fn visual(
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: Vec3,
) -> (Mesh3d, MeshMaterial3d<StandardMaterial>, Transform) {
    (
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(pos).with_scale(scale),
    )
}

pub fn build(c: &mut Commands, meshes: &mut Assets<Mesh>, m: &mut Assets<StandardMaterial>) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let ball = meshes.add(Sphere::new(1.0).mesh().uv(16, 10));
    let oct = meshes.add(Sphere::new(1.).mesh().ico(0).expect("icosahedron"));
    let column = meshes.add(Cylinder::new(0.5, 1.).mesh().resolution(8));
    let cone = meshes.add(Cone::new(0.5, 1.).mesh().resolution(6));
    let robe = meshes.add(
        ConicalFrustum {
            radius_top: 0.20,
            radius_bottom: 0.50,
            height: 1.,
        }
        .mesh()
        .resolution(8),
    );
    let ring = meshes.add(
        Torus::new(0.88, 1.0)
            .mesh()
            .minor_resolution(6)
            .major_resolution(32),
    );

    let stone = mat(m, (0.18, 0.24, 0.23), 0.05);
    let dark = mat(m, (0.075, 0.105, 0.12), 0.0);
    let bevel = mat(m, (0.31, 0.37, 0.33), 0.0);
    let tile = [
        mat(m, (0.23, 0.28, 0.27), 0.0),
        mat(m, (0.29, 0.33, 0.30), 0.0),
        mat(m, (0.19, 0.24, 0.24), 0.0),
        mat(m, (0.26, 0.30, 0.27), 0.0),
    ];
    let ash = [
        mat(m, (0.16, 0.15, 0.22), 0.05),
        mat(m, (0.22, 0.19, 0.29), 0.05),
        mat(m, (0.13, 0.13, 0.19), 0.05),
        mat(m, (0.19, 0.17, 0.25), 0.05),
    ];
    let bronze = mat(m, (0.65, 0.43, 0.22), 0.28);
    let ivory = mat(m, (0.92, 0.86, 0.64), 0.05);
    let cloth = mat(m, (0.10, 0.20, 0.24), 0.0);
    let mantle = mat(m, (0.38, 0.18, 0.13), 0.0);
    let wood = mat(m, (0.17, 0.17, 0.10), 0.0);
    let moss = [
        mat(m, (0.18, 0.32, 0.15), 0.),
        mat(m, (0.30, 0.43, 0.21), 0.),
        mat(m, (0.11, 0.23, 0.13), 0.),
    ];
    let teal = glow(m, (0.16, 0.72, 0.54));
    let violet = glow(m, (0.63, 0.25, 0.90));
    let gold_light = glow(m, (0.90, 0.60, 0.22));

    // Stepped foundation. The dark edge communicates the arena boundary.
    for (y, x, z, height, material) in [
        (-0.65, 18.1, 14.6, 0.38, &dark),
        (-0.37, 18.5, 14.9, 0.22, &bevel),
        (-0.18, 17.7, 14.2, 0.20, &stone),
    ] {
        piece(
            c,
            &cube,
            material,
            Vec3::new(0., y, 0.),
            Vec3::new(x, height, z),
        );
    }
    // Long ashlar slabs with alternating seams, no collision changes.
    for x in -8i32..=8 {
        for z in -6i32..=6 {
            let i = (x * 13 + z * 7 + x * z * 3).rem_euclid(4) as usize;
            let v = piece(
                c,
                &cube,
                &tile[i],
                Vec3::new(x as f32, -0.015, z as f32),
                Vec3::new(0.974, 0.12, 0.974),
            );
            c.entity(v)
                .insert(RealmSurface([tile[i].clone(), ash[i].clone()]));
        }
    }
    // Processional aisle, inlaid rather than raised. Repeating runner
    // borders lead toward the exit without masquerading as walkable obstacles.
    for z in -6..=6 {
        piece(
            c,
            &cube,
            &dark,
            Vec3::new(0., 0.052, z as f32),
            Vec3::new(2.35, 0.016, 0.95),
        );
        for x in [-1.23, 1.23] {
            piece(
                c,
                &cube,
                &bronze,
                Vec3::new(x, 0.066, z as f32),
                Vec3::new(0.035, 0.025, 0.93),
            );
        }
    }
    for z in [-4.25, 0., 4.25] {
        piece(
            c,
            &ring,
            &bronze,
            Vec3::new(0., 0.076, z),
            Vec3::new(0.80, 0.085, 0.80),
        );
    }

    // Fractured cloister pillars. All raised decoration sits beyond the
    // playable X limit. Short plinths at the front keep the hero unobscured.
    for x in [-8.45, 8.45] {
        for (z, height) in [(-5.3, 3.05), (-0.9, 2.45), (4.8, 1.15)] {
            for (y, width, h) in [(0.12, 1.14, 0.24), (0.37, 0.92, 0.26), (height, 0.95, 0.20)] {
                piece(
                    c,
                    &cube,
                    &bevel,
                    Vec3::new(x, y, z),
                    Vec3::new(width, h, width),
                );
            }
            piece(
                c,
                &column,
                &stone,
                Vec3::new(x, (height + 0.45) / 2., z),
                Vec3::new(0.75, height - 0.45, 0.75),
            );
            for dy in [0.58, height - 0.22] {
                piece(
                    c,
                    &column,
                    &bronze,
                    Vec3::new(x, dy, z),
                    Vec3::new(0.84, 0.09, 0.84),
                );
            }
            piece(
                c,
                &column,
                &dark,
                Vec3::new(x, height + 0.14, z),
                Vec3::new(0.8, 0.16, 0.8),
            );
            for (realm, light) in [(Realm::Living, &teal), (Realm::Hollow, &violet)] {
                let gem = piece(
                    c,
                    &oct,
                    light,
                    Vec3::new(x, height + 0.38, z),
                    Vec3::new(0.20, 0.30, 0.20),
                );
                c.entity(gem).insert(RealmDecor(realm));
            }
        }
        // Low parapet segments outside the playable border.
        for z in [-3.1, 1.9] {
            piece(
                c,
                &cube,
                &stone,
                Vec3::new(x, 0.28, z),
                Vec3::new(0.48, 0.56, 2.4),
            );
            piece(
                c,
                &cube,
                &bevel,
                Vec3::new(x, 0.60, z),
                Vec3::new(0.64, 0.12, 2.5),
            );
        }
    }
    // Bell arch: voussoirs follow a true arc in the XY plane. The door
    // is a single visibility root so all of its inlays disappear together.
    for x in [-1.75, 1.75] {
        for row in 0..5 {
            piece(
                c,
                &cube,
                if row % 2 == 0 { &stone } else { &bevel },
                Vec3::new(x, 0.31 + row as f32 * 0.52, -6.65),
                Vec3::new(0.72, 0.49, 0.92),
            );
        }
        piece(
            c,
            &cube,
            &bronze,
            Vec3::new(x, 2.72, -6.65),
            Vec3::new(0.87, 0.16, 1.0),
        );
    }
    for j in 0..=10 {
        let a = std::f32::consts::PI * j as f32 / 10.;
        let pos = Vec3::new(1.75 * a.cos(), 2.73 + 1.75 * a.sin(), -6.65);
        let mesh = if j == 5 {
            &bronze
        } else if j % 2 == 0 {
            &bevel
        } else {
            &stone
        };
        c.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(mesh.clone()),
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_z(a - std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(0.59, 0.70, 0.91)),
        ));
    }
    let bell = piece(
        c,
        &robe,
        &bronze,
        Vec3::new(0., 3.18, -6.63),
        Vec3::new(1.22, 0.92, 1.22),
    );
    c.entity(bell).insert(Orbit {
        origin: Vec3::new(0., 3.18, -6.63),
        phase: 0.,
    });
    c.spawn((
        Gate,
        Transform::from_xyz(0., 0., -6.05),
        Visibility::Visible,
    ))
    .with_children(|door| {
        door.spawn(visual(
            &cube,
            &dark,
            Vec3::new(0., 1.43, 0.),
            Vec3::new(2.7, 2.86, 0.32),
        ));
        for x in [-0.8, 0., 0.8] {
            door.spawn(visual(
                &cube,
                &bronze,
                Vec3::new(x, 1.4, 0.19),
                Vec3::new(0.065, 2.63, 0.08),
            ));
        }
        door.spawn((
            Mesh3d(ring.clone()),
            MeshMaterial3d(bronze.clone()),
            Transform::from_xyz(0., 1.82, 0.24)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(0.58)),
        ));
        door.spawn(visual(
            &oct,
            &gold_light,
            Vec3::new(0., 1.82, 0.29),
            Vec3::splat(0.20),
        ));
    });

    // Region data owns the walls. Their visible width/depth exactly matches
    // the shared rectangle; trim positions are recalculated by layout.
    let region = &REGIONS[0];
    for (realm, light) in [(Realm::Living, &teal), (Realm::Hollow, &violet)] {
        let w = region.walls[realm_index(realm)];
        let wall = piece(
            c,
            &cube,
            &stone,
            Vec3::new(w.x, 0.64, w.z),
            Vec3::new(w.width, 1.28, w.depth),
        );
        c.entity(wall).insert(RealmWall(realm));
        for fraction in [-1., -0.5, 0., 0.5, 1.] {
            let (x, z) = w.trim_position(fraction);
            let e = piece(
                c,
                &oct,
                light,
                Vec3::new(x, 1.36, z),
                Vec3::new(0.22, 0.15, 0.22),
            );
            c.entity(e)
                .insert((RealmDecor(realm), WallTrim(realm, fraction)));
        }
        let (x, z) = region.seals[realm_index(realm)];
        c.spawn((
            SealBase(realm),
            Transform::from_xyz(x, 0., z),
            Visibility::Visible,
        ))
        .with_children(|p| {
            p.spawn(visual(
                &column,
                &stone,
                Vec3::new(0., 0.13, 0.),
                Vec3::new(1.45, 0.22, 1.45),
            ));
            p.spawn(visual(
                &column,
                &bronze,
                Vec3::new(0., 0.25, 0.),
                Vec3::new(1.19, 0.09, 1.19),
            ));
            p.spawn(visual(
                &ring,
                light,
                Vec3::new(0., 0.32, 0.),
                Vec3::new(0.62, 0.24, 0.62),
            ));
        });
        let origin = Vec3::new(x, 0.64, z);
        let mesh = if realm == Realm::Living { &ball } else { &oct };
        let e = piece(c, mesh, light, origin, Vec3::new(0.28, 0.36, 0.28));
        c.entity(e)
            .insert((Seal(realm), Orbit { origin, phase: 0. }));
    }
    // First-region silhouettes: twisted roots and layered chipped foliage
    // in the Living, floating fractured obelisks in the Hollow. Region and
    // realm are independent visibility predicates (see expedition::visibility).
    for n in 0..8 {
        let x = -7.55 + n as f32 * 2.15;
        if x.abs() < 2.4 {
            continue;
        }
        let h = 1.6 + (n % 3) as f32 * 0.4;
        let trunk = c
            .spawn((
                RegionDecor(0),
                RealmDecor(Realm::Living),
                Transform::from_xyz(x, 0., -7.15),
                Visibility::Visible,
            ))
            .id();
        c.entity(trunk).with_children(|p| {
            p.spawn((
                Mesh3d(column.clone()),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz(0., h * 0.43, 0.)
                    .with_rotation(Quat::from_rotation_z(if n % 2 == 0 { 0.29 } else { -0.29 }))
                    .with_scale(Vec3::new(0.25, h, 0.31)),
            ));
            for q in 0..3 {
                p.spawn(visual(
                    &oct,
                    &moss[(n + q) % 3],
                    Vec3::new((q as f32 - 1.) * 0.38, h - 0.08 + (q % 2) as f32 * 0.35, 0.),
                    Vec3::new(0.75, 0.62 + (q % 2) as f32 * 0.24, 0.48),
                ));
            }
            for side in [-1., 1.] {
                p.spawn((
                    Mesh3d(column.clone()),
                    MeshMaterial3d(wood.clone()),
                    Transform::from_xyz(side * 0.22, 0.24, 0.12)
                        .with_rotation(Quat::from_rotation_z(side * 0.95))
                        .with_scale(Vec3::new(0.20, 0.72, 0.23)),
                ));
            }
        });
        let origin = Vec3::new(x, 0.8 + (n % 3) as f32 * 0.45, -7.10);
        c.spawn((
            RegionDecor(0),
            RealmDecor(Realm::Hollow),
            Orbit {
                origin,
                phase: n as f32,
            },
            Transform::from_translation(origin),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn(visual(
                &oct,
                &ash[n % 4],
                Vec3::ZERO,
                Vec3::new(0.54, 0.81, 0.44),
            ));
            p.spawn(visual(
                &oct,
                &violet,
                Vec3::new(0.17, 0.32, 0.08),
                Vec3::new(0.15, 0.32, 0.13),
            ));
            p.spawn(visual(
                &oct,
                &ash[(n + 1) % 4],
                Vec3::new(-0.49, -0.5, 0.10),
                Vec3::splat(0.19),
            ));
        });
    }
    // Flat moss patches at the court's perimeter, never hiding obstacle edges.
    for n in 0..24 {
        let x = if n % 2 == 0 { -7.2 } else { 7.2 };
        let z = -5.7 + (n / 2) as f32 * 0.98;
        let e = piece(
            c,
            &oct,
            &moss[n % 3],
            Vec3::new(x, 0.055, z),
            Vec3::new(0.29 + (n % 3) as f32 * 0.09, 0.032, 0.27),
        );
        c.entity(e)
            .insert((RegionDecor(0), RealmDecor(Realm::Living)));
    }
    let water = mat(m, (0.10, 0.26, 0.31), 0.15);
    for i in 0..9 {
        let x = -8. + i as f32 * 2.;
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
            &cone,
            &bronze,
            Vec3::new(x, 0.9 + (i % 3) as f32 * 0.4, -7.15),
            Vec3::new(0.44, 2.1, 0.44),
        );
        c.entity(e).insert((RegionDecor(2), Visibility::Hidden));
    }
    // Portable shrine & memory assemblies follow the region's authoritative
    // coordinates through their marker roots. Recovered objects vanish as before.
    c.spawn((
        Shrine,
        Transform::from_xyz(region.shrine.0, 0., region.shrine.1),
        Visibility::Visible,
    ))
    .with_children(|p| {
        p.spawn(visual(
            &column,
            &stone,
            Vec3::new(0., 0.14, 0.),
            Vec3::new(1.24, 0.24, 1.24),
        ));
        p.spawn(visual(
            &robe,
            &bronze,
            Vec3::new(0., 0.38, 0.),
            Vec3::new(0.94, 0.34, 0.94),
        ));
        p.spawn(visual(
            &ring,
            &teal,
            Vec3::new(0., 0.59, 0.),
            Vec3::splat(0.35),
        ));
        p.spawn(visual(
            &oct,
            &teal,
            Vec3::new(0., 0.77, 0.),
            Vec3::new(0.19, 0.27, 0.19),
        ));
    });
    c.spawn((
        Secret,
        Transform::from_xyz(region.secret.0, 0., region.secret.1),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn(visual(
            &ring,
            &violet,
            Vec3::new(0., 0.09, 0.),
            Vec3::new(0.4, 0.18, 0.4),
        ));
        p.spawn(visual(
            &oct,
            &violet,
            Vec3::new(0., 0.41, 0.),
            Vec3::new(0.18, 0.30, 0.18),
        ));
    });

    // The mask, rust-red mantle and bronze blade read at the isometric
    // camera distance. Only the marker root participates in gameplay.
    c.spawn((
        Wanderer,
        Transform::from_xyz(0., 0., 4.),
        Visibility::Visible,
    ))
    .with_children(|p| {
        p.spawn(visual(
            &ring,
            &ivory,
            Vec3::new(0., 0.075, 0.),
            Vec3::new(0.50, 0.15, 0.50),
        ));
        p.spawn((
            HeroPart::new(Vec3::new(0., 0.75, 0.), HeroMotion::Body),
            Transform::from_xyz(0., 0.75, 0.),
            Visibility::Inherited,
        ))
        .with_children(|body| {
            body.spawn(visual(
                &robe,
                &cloth,
                Vec3::new(0., -0.22, 0.),
                Vec3::new(0.81, 0.72, 0.65),
            ));
            body.spawn(visual(
                &oct,
                &cloth,
                Vec3::new(0., 0.12, 0.),
                Vec3::new(0.37, 0.36, 0.24),
            ));
            body.spawn(visual(
                &column,
                &bronze,
                Vec3::new(0., -0.13, 0.),
                Vec3::new(0.64, 0.085, 0.5),
            ));
            body.spawn(visual(
                &ball,
                &cloth,
                Vec3::new(0., 0.49, 0.),
                Vec3::new(0.29, 0.31, 0.27),
            ));
            body.spawn(visual(
                &oct,
                &ivory,
                Vec3::new(0., 0.48, 0.18),
                Vec3::new(0.22, 0.25, 0.14),
            ));
            body.spawn(visual(
                &cube,
                &teal,
                Vec3::new(0., 0.51, 0.30),
                Vec3::new(0.20, 0.040, 0.045),
            ));
            body.spawn(visual(
                &cube,
                &bronze,
                Vec3::new(0., 0.61, 0.28),
                Vec3::new(0.048, 0.12, 0.033),
            ));
        });
        p.spawn((
            HeroPart::new(Vec3::new(0., 0.89, -0.16), HeroMotion::Cloak),
            Transform::from_xyz(0., 0.89, -0.16),
            Visibility::Inherited,
        ))
        .with_children(|cloth_p| {
            cloth_p.spawn(visual(
                &robe,
                &mantle,
                Vec3::new(0., -0.40, -0.10),
                Vec3::new(0.95, 0.85, 0.23),
            ));
            cloth_p.spawn(visual(
                &cube,
                &bronze,
                Vec3::new(0., -0.74, -0.14),
                Vec3::new(0.89, 0.065, 0.08),
            ));
        });
        for side in [-1., 1.] {
            let base = Vec3::new(side * 0.34, 0.91, 0.);
            p.spawn((
                HeroPart::new(base, HeroMotion::Arm(side)),
                Transform::from_translation(base),
                Visibility::Inherited,
            ))
            .with_children(|arm| {
                arm.spawn(visual(
                    &oct,
                    &bronze,
                    Vec3::ZERO,
                    Vec3::new(0.19, 0.18, 0.20),
                ));
                arm.spawn(visual(
                    &column,
                    &cloth,
                    Vec3::new(0., -0.22, 0.065),
                    Vec3::new(0.19, 0.40, 0.19),
                ));
                arm.spawn(visual(
                    &ball,
                    &ivory,
                    Vec3::new(0., -0.40, 0.13),
                    Vec3::splat(0.10),
                ));
                if side > 0. {
                    arm.spawn(visual(
                        &cube,
                        &bronze,
                        Vec3::new(0., -0.39, 0.36),
                        Vec3::new(0.36, 0.075, 0.10),
                    ));
                    arm.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(ivory.clone()),
                        Transform::from_xyz(0., -0.36, 0.77)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(0.15, 0.81, 0.055)),
                    ));
                    arm.spawn((
                        Mesh3d(oct.clone()),
                        MeshMaterial3d(teal.clone()),
                        Transform::from_xyz(0., -0.36, 1.20)
                            .with_scale(Vec3::new(0.07, 0.06, 0.17)),
                    ));
                } else {
                    arm.spawn(visual(
                        &oct,
                        &teal,
                        Vec3::new(0., -0.44, 0.23),
                        Vec3::splat(0.14),
                    ));
                }
            });
            let pos = Vec3::new(side * 0.16, 0.28, 0.);
            p.spawn((
                HeroPart::new(pos, HeroMotion::Foot(side)),
                Transform::from_translation(pos),
                Visibility::Inherited,
            ))
            .with_children(|foot| {
                foot.spawn(visual(
                    &column,
                    &cloth,
                    Vec3::new(0., -0.06, 0.),
                    Vec3::new(0.21, 0.34, 0.22),
                ));
                foot.spawn(visual(
                    &cube,
                    &bronze,
                    Vec3::new(0., -0.18, 0.07),
                    Vec3::new(0.25, 0.17, 0.36),
                ));
            });
        }
    });

    for n in 0..20 {
        let origin = Vec3::new(
            -7.5 + (n * 17 % 31) as f32 * 0.48,
            0.45 + (n % 5) as f32 * 0.36,
            -5.5 + (n * 11 % 23) as f32 * 0.48,
        );
        let e = piece(c, &oct, &teal, origin, Vec3::splat(0.034));
        c.entity(e).insert(Mote {
            origin,
            phase: n as f32 * 1.71,
        });
    }
    c.insert_resource(AmbientLight {
        color: Color::srgb(0.47, 0.56, 0.66),
        brightness: 100.,
        ..default()
    });
    c.spawn((
        DirectionalLight {
            color: Color::srgb(1., 0.89, 0.72),
            illuminance: 4800.,
            shadows_enabled: !cfg!(any(
                target_os = "android",
                target_os = "ios",
                target_arch = "wasm32"
            )) && std::env::var_os("ECHO_LOW_GRAPHICS").is_none(),
            ..default()
        },
        Transform::from_xyz(-5., 10., 5.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for (realm, color, x) in [
        (Realm::Living, Color::srgb(0.34, 0.86, 0.62), -4.),
        (Realm::Hollow, Color::srgb(0.64, 0.34, 1.), 4.),
    ] {
        c.spawn((
            RealmLight(realm),
            PointLight {
                color,
                intensity: 0.,
                range: 20.,
                ..default()
            },
            Transform::from_xyz(x, 5., -2.),
        ));
    }
    // AutoMin retains the whole arena on wider and narrower displays.
    c.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 21.5,
                min_height: 16.5,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0., 19.5, 17.).looking_at(Vec3::new(0., 0.3, -0.35), Vec3::Y),
    ));
}
pub(crate) fn surfaces(
    run: Res<Run>,
    mut q: Query<(&RealmSurface, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (surface, mut material) in &mut q {
        let desired = &surface.0[realm_index(run.0.realm)];
        if material.0 != *desired {
            material.0 = desired.clone();
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{encounter::Encounter, expedition::WorldState, immersion::Immersion};
    use bevy::state::app::StatesPlugin;

    #[test]
    fn scene_materials_region_decor_and_layout_use_shared_coordinates() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<crate::game_state::GameState>()
            .init_resource::<Run>()
            .init_resource::<WorldState>()
            .init_resource::<Encounter>()
            .init_resource::<Immersion>()
            .init_resource::<Time>()
            .insert_resource(ClearColor::default())
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Startup, crate::setup_world)
            .add_systems(
                Update,
                (
                    crate::expedition::layout,
                    crate::presentation,
                    crate::expedition::visibility,
                    surfaces,
                )
                    .chain(),
            );
        app.update();
        let world = app.world_mut();
        let mut decor = world.query::<(&RegionDecor, &RealmDecor, &Visibility)>();
        assert!(decor.iter(world).any(|(region, realm, vis)| region.0 == 0
            && realm.0 == Realm::Living
            && *vis == Visibility::Visible));
        assert!(decor
            .iter(world)
            .all(|(_, realm, vis)| realm.0 != Realm::Hollow || *vis == Visibility::Hidden));
        world.resource_mut::<Run>().0.realm = Realm::Hollow;
        app.update();
        let world = app.world_mut();
        assert!(decor.iter(world).any(|(region, realm, vis)| region.0 == 0
            && realm.0 == Realm::Hollow
            && *vis == Visibility::Visible));
        assert!(decor
            .iter(world)
            .all(|(_, realm, vis)| realm.0 != Realm::Living || *vis == Visibility::Hidden));
        let mut tiles = world.query::<(&RealmSurface, &MeshMaterial3d<StandardMaterial>)>();
        assert_eq!(tiles.iter(world).count(), 221);
        assert!(tiles
            .iter(world)
            .all(|(palette, material)| material.0 == palette.0[1]));
        world.resource_mut::<WorldState>().route.current = 1;
        world.resource_mut::<WorldState>().dirty = true;
        app.update();
        let world = app.world_mut();
        assert!(decor
            .iter(world)
            .all(|(region, _, vis)| region.0 != 0 || *vis == Visibility::Hidden));
        let mut walls = world.query::<(&RealmWall, &Transform)>();
        for (wall, t) in walls.iter(world) {
            let w = REGIONS[1].walls[realm_index(wall.0)];
            assert_eq!(
                (t.translation.x, t.translation.z, t.scale.x, t.scale.z),
                (w.x, w.z, w.width, w.depth)
            );
        }
    }
}
