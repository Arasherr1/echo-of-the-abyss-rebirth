//! Linux CI observer. Opt in via ECHO_QA_TRACE=1. Never drives input, the
//! renderer, storage, time or gameplay. Recording is disabled in normal runs.
use crate::{
    encounter::Encounter, expedition::WorldState, front, game_state::GameState, hud, immersion,
    Run, Wanderer,
};
use bevy::prelude::*;

pub(crate) fn enable(app: &mut App) {
    if std::env::var("ECHO_QA_TRACE").as_deref() == Ok("1") {
        app.add_systems(Last, observe);
    }
}

// Distinguish a missing or duplicated panel from a correctly hidden panel.
fn shown(value: Result<&Visibility, bevy::ecs::query::QuerySingleError>) -> &'static str {
    match value {
        Ok(Visibility::Visible | Visibility::Inherited) => "1",
        Ok(Visibility::Hidden) => "0",
        Err(_) => "?",
    }
}

#[allow(clippy::too_many_arguments)]
fn observe(
    screen: Res<State<GameState>>,
    front: Res<front::Front>,
    i: Res<immersion::Immersion>,
    run: Res<Run>,
    battle: Res<Encounter>,
    world: Res<WorldState>,
    hero: Query<&Transform, With<Wanderer>>,
    menu: Query<&Visibility, With<front::Menu>>,
    story: Query<&Visibility, With<immersion::StoryPanel>>,
    map: Query<&Visibility, With<hud::RoutePanel>>,
    outcome: Query<&Visibility, With<hud::Outcome>>,
    labels: Query<(&front::Choice, &Text)>,
    mut prior: Local<String>,
) {
    let Ok(t) = hero.single() else { return };
    let p = t.translation;
    let confirming = labels
        .iter()
        .find(|(c, _)| **c == front::Choice::New)
        .map_or("?", |(_, label)| {
            if label.0 == "1  Confirm New Journey" {
                "1"
            } else {
                "0"
            }
        });
    let foes = battle
        .foes
        .iter()
        .zip(battle.positions)
        .map(|(foe, point)| {
            let (x, z) = point.unwrap_or_default();
            format!(
                "{:.3},{:?},{:?},{x:.3},{z:.3}",
                foe.hp, foe.realm, foe.phase
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    let snapshot=format!(
        "state={:?} menu={} story={} map={} outcome={} page={} region={} realm={:?} x={:.3} z={:.3} hp={:.3} energy={:.3} stamina={:.3} foes={} foe_state={} recovery={:.3} dash={:.3} parry={:.3} seals={:?} lesson={} new_confirm={} profile={} message={:?}",
        screen.get(),shown(menu.single()),shown(story.single()),shown(map.single()),shown(outcome.single()),
        i.page,world.route.current,run.0.realm,p.x,p.z,run.0.health,run.0.energy,battle.fighter.stamina,
        battle.remaining(),foes,battle.fighter.recovery,battle.fighter.dash,battle.fighter.parry,run.0.seals,front.lesson.step,confirming,front.profile.encode(),front.message
    );
    if *prior != snapshot {
        info!("ECHO_QA {snapshot}");
        *prior = snapshot;
    }
}
