//! Linux CI observer. Opt in via ECHO_QA_TRACE=1. Never drives input, the
//! renderer, storage, time or gameplay. Recording is disabled in normal runs.
use crate::{
    encounter::Encounter, expedition::WorldState, front, game_state::GameState, hud, immersion,
    Run, Wanderer,
};
use bevy::{prelude::*, window::PrimaryWindow};
use echo_rebirth::config::{MAX_ENERGY, MAX_HEALTH, MAX_STAMINA};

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
    ui: (
        Query<(&ComputedNode, &UiGlobalTransform), (With<front::Choice>, With<Button>)>,
        Query<(&hud::Panel, &Visibility, &ComputedNode, &UiGlobalTransform)>,
        Query<(&hud::Meter, &Node)>,
        Query<&Window, With<PrimaryWindow>>,
    ),
    mut prior: Local<String>,
) {
    let (buttons, hud_panels, meters, window) = ui;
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
    let Ok(window) = window.single() else {
        return;
    };
    let size = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    let fits = |node: &ComputedNode, transform: &UiGlobalTransform| {
        let half = node.size() / 2.;
        let lo = transform.translation - half;
        let hi = transform.translation + half;
        !node.is_empty() && lo.x >= -1. && lo.y >= -1. && hi.x <= size.x + 1. && hi.y <= size.y + 1.
    };
    let ui_fit = if screen.get().menu_open() {
        buttons.iter().count() == 7
            && buttons.iter().all(|(node, transform)| {
                fits(node, transform) && node.size().y >= 44. * window.scale_factor() - 1.
            })
    } else if *screen.get() == GameState::Playing {
        hud_panels.iter().any(|(panel, vis, node, transform)| {
            matches!(panel, hud::Panel::Main)
                && *vis == Visibility::Visible
                && fits(node, transform)
        })
    } else {
        true
    };
    let meters_ok = meters.iter().count() == 3
        && meters.iter().all(|(meter, node)| {
            let (value, max) = match meter {
                hud::Meter::Vitality => (run.0.health, MAX_HEALTH),
                hud::Meter::Soul => (run.0.energy, MAX_ENERGY),
                hud::Meter::Stamina => (battle.fighter.stamina, MAX_STAMINA),
            };
            matches!(node.width,Val::Percent(p) if (p-(value/max).clamp(0.,1.)*100.).abs()<0.001)
        });
    let snapshot=format!(
        "state={:?} menu={} story={} map={} outcome={} page={} region={} realm={:?} x={:.3} z={:.3} hp={:.3} energy={:.3} stamina={:.3} foes={} foe_state={} recovery={:.3} dash={:.3} parry={:.3} seals={:?} lesson={} new_confirm={} profile={} attack={:?} meters={} ui_fit={} viewport={}x{} message={:?}",
        screen.get(),shown(menu.single()),shown(story.single()),shown(map.single()),shown(outcome.single()),
        i.page,world.route.current,run.0.realm,p.x,p.z,run.0.health,run.0.energy,battle.fighter.stamina,
        battle.remaining(),foes,battle.fighter.recovery,battle.fighter.dash,battle.fighter.parry,run.0.seals,front.lesson.step,confirming,front.profile.encode(),battle.fighter.attack_phase(),u8::from(meters_ok),u8::from(ui_fit),window.physical_width(),window.physical_height(),front.message
    );
    if *prior != snapshot {
        info!("ECHO_QA {snapshot}");
        *prior = snapshot;
    }
}
