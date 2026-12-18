//! Bevy world orchestration; layout changes reuse arena entities.
use crate::controls::{Command as Input, Controls};
use crate::{encounter::Encounter, hud::HudStatus, RealmWall, Run, Seal, Wanderer};
use bevy::prelude::*;
use echo_rebirth::{
    config::{MAX_ENERGY, MAX_HEALTH},
    simulation::{Journey, Realm},
    world::{realm_index, Expedition, Progress},
};
#[derive(Resource)]
pub(crate) struct WorldState {
    pub route: Expedition,
    pub dirty: bool,
    pub map_open: bool,
}
impl Default for WorldState {
    fn default() -> Self {
        Self {
            route: Expedition::default(),
            dirty: true,
            map_open: false,
        }
    }
}
#[derive(Component)]
pub(crate) struct WallTrim(pub Realm, pub f32);
#[derive(Component)]
pub(crate) struct SealBase(pub Realm);
#[derive(Component)]
pub(crate) struct RegionDecor(pub usize);
#[derive(Component)]
pub(crate) struct Shrine;
#[derive(Component)]
pub(crate) struct Secret;
pub(crate) fn flow(
    keys: Res<Controls>,
    mut world: ResMut<WorldState>,
    mut run: ResMut<Run>,
    arena: Res<Encounter>,
    mut status: ResMut<HudStatus>,
    mut front: ResMut<crate::front::Front>,
    mut player: Query<&mut Transform, With<Wanderer>>,
) {
    let Ok(mut hero) = player.single_mut() else {
        return;
    };
    let mut reset = false;
    if let Some(request) = front.request.take() {
        *world = WorldState::default();
        if request == crate::front::Request::Continue {
            if let Some(route) = &front.profile.checkpoint {
                world.route = route.clone();
            }
        }
        reset = true;
    } else if keys.just_pressed(Input::Retry) && !(status.finished && run.0.health > 0.) {
        reset = true;
    } else if (keys.just_pressed(Input::Map) || world.map_open && keys.just_pressed(Input::Back))
        && !status.finished
    {
        world.map_open = !world.map_open;
        return;
    } else if !status.finished && !world.map_open {
        match world.route.advance(
            &run.0,
            arena.cleared(),
            hero.translation.x,
            hero.translation.z,
        ) {
            Progress::Next => reset = true,
            Progress::Complete => {
                status.finished = true;
                return;
            }
            Progress::Locked => {}
        }
    }
    if reset {
        run.0 = Journey::default();
        *status = HudStatus::default();
        status.notice = world.route.region().lore;
        status.notice_left = 5.;
        *hero = Transform::from_xyz(0., 0., 4.);
        world.map_open = false;
        world.dirty = true;
    }
}
pub(crate) fn layout(
    mut world: ResMut<WorldState>,
    mut pieces: Query<
        (
            &mut Transform,
            Option<&RealmWall>,
            Option<&Seal>,
            Option<&WallTrim>,
            Option<&SealBase>,
            Option<&Shrine>,
            Option<&Secret>,
        ),
        Or<(
            With<RealmWall>,
            With<Seal>,
            With<WallTrim>,
            With<SealBase>,
            With<Shrine>,
            With<Secret>,
        )>,
    >,
) {
    if !world.dirty {
        return;
    }
    let r = world.route.region();
    for (mut t, wall, seal, trim, base, shrine, secret) in &mut pieces {
        if let Some(w) = wall {
            let a = r.walls[realm_index(w.0)];
            t.translation.x = a.x;
            t.translation.z = a.z;
            t.scale.x = a.width;
            t.scale.z = a.depth;
        } else if let Some(s) = seal {
            let p = r.seals[realm_index(s.0)];
            t.translation.x = p.0;
            t.translation.z = p.1;
        } else if let Some(w) = trim {
            let a = r.walls[realm_index(w.0)];
            t.translation.x = a.x
                + if a.width > a.depth {
                    w.1 * a.width * 0.4
                } else {
                    0.
                };
            t.translation.z = a.z
                + if a.depth >= a.width {
                    w.1 * a.depth * 0.4
                } else {
                    0.
                };
        } else if let Some(b) = base {
            let p = r.seals[realm_index(b.0)];
            t.translation.x = p.0;
            t.translation.z = p.1;
        } else if shrine.is_some() {
            t.translation.x = r.shrine.0;
            t.translation.z = r.shrine.1;
        } else if secret.is_some() {
            t.translation.x = r.secret.0;
            t.translation.z = r.secret.1;
        }
    }
    world.dirty = false;
}
pub(crate) fn interact(
    keys: Res<Controls>,
    mut world: ResMut<WorldState>,
    mut run: ResMut<Run>,
    mut status: ResMut<HudStatus>,
    player: Query<&Transform, With<Wanderer>>,
) {
    if status.finished || world.map_open || !keys.just_pressed(Input::Interact) {
        return;
    }
    let Ok(t) = player.single() else {
        return;
    };
    let (x, z) = (t.translation.x, t.translation.z);
    if world.route.claim_secret(run.0.realm, x, z) {
        run.0.health = (run.0.health + 20.).min(MAX_HEALTH);
        run.0.energy = (run.0.energy + 30.).min(MAX_ENERGY);
        status.notice = "Hidden memory recovered";
    } else if world.route.use_shrine(x, z) {
        run.0.health = (run.0.health + 35.).min(MAX_HEALTH);
        status.notice = "Sanctuary restored vitality";
    } else {
        status.notice = "No unused memory or sanctuary nearby";
    }
    status.notice_left = 2.5;
}
pub(crate) fn visibility(
    world: Res<WorldState>,
    run: Res<Run>,
    mut pieces: Query<
        (
            &mut Visibility,
            Option<&RegionDecor>,
            Option<&Shrine>,
            Option<&Secret>,
        ),
        Or<(With<RegionDecor>, With<Shrine>, With<Secret>)>,
    >,
) {
    for (mut v, decor, shrine, secret) in &mut pieces {
        let visible = if let Some(d) = decor {
            d.0 == world.route.current
        } else if shrine.is_some() {
            !world.route.shrines[world.route.current]
        } else if secret.is_some() {
            run.0.realm == Realm::Hollow && !world.route.secrets[world.route.current]
        } else {
            false
        };
        *v = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
