//! Compact UI with independent labels and a backed energy meter.
use crate::{encounter::Encounter, expedition::WorldState, game_state::GameState, Run};
use bevy::prelude::*;
use echo_rebirth::combat::Kind;
use echo_rebirth::config::{MAX_ENERGY, MAX_HEALTH, MAX_STAMINA};
use echo_rebirth::simulation::Realm;
use echo_rebirth::world::REGIONS;
#[derive(Resource, Default)]
pub struct HudStatus {
    pub notice: &'static str,
    pub notice_left: f32,
}
#[derive(Component)]
pub(crate) struct RealmLabel;
#[derive(Component)]
pub(crate) struct EnergyLabel;
#[derive(Component)]
pub(crate) struct EnergyFill;
#[derive(Component)]
pub(crate) struct Objective;
#[derive(Component)]
pub(crate) struct Notice;
#[derive(Component)]
pub(crate) struct Outcome;
#[derive(Component)]
pub(crate) struct CombatLabel;
#[derive(Component)]
pub(crate) struct OutcomeText;
#[derive(Component)]
pub(crate) struct RegionLabel;
#[derive(Component)]
pub(crate) struct RoutePanel;
#[derive(Component)]
pub(crate) struct RouteText;

pub fn build(c: &mut Commands) {
    let ivory = Color::srgb(0.91, 0.87, 0.77);
    let gold = Color::srgb(0.77, 0.65, 0.45);
    let dark = Color::srgba(0.035, 0.047, 0.071, 0.95);
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(20.0),
            width: Val::Px(248.0),
            padding: UiRect::all(Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        },
        BackgroundColor(dark),
    ))
    .with_children(|p| {
        p.spawn((
            Text::new("ECHO / REBIRTH"),
            TextFont {
                font_size: 13.0,
                ..default()
            },
            TextColor(gold),
        ));
        p.spawn((
            RegionLabel,
            Text::new("MOSSBOUND COURT"),
            TextFont {
                font_size: 15.0,
                ..default()
            },
            TextColor(gold),
        ));
        p.spawn((
            RealmLabel,
            Text::new("LIVING REALM"),
            TextFont {
                font_size: 22.0,
                ..default()
            },
            TextColor(ivory),
        ));
        p.spawn((
            EnergyLabel,
            Text::new("SOUL 100 / 100"),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(ivory),
        ));
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.15, 0.19, 0.23)),
        ))
        .with_children(|p| {
            p.spawn((
                EnergyFill,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.47, 0.87, 0.80)),
            ));
        });
        p.spawn((
            CombatLabel,
            Text::new("VITALITY 100 | STAMINA 100"),
            TextFont {
                font_size: 14.0,
                ..default()
            },
            TextColor(ivory),
        ));
        p.spawn((
            Objective,
            Text::new("SEALS 0 / 2"),
            TextFont {
                font_size: 15.0,
                ..default()
            },
            TextColor(ivory),
        ));
    });
    c.spawn((Node{position_type:PositionType::Absolute,bottom:Val::Px(20.0),left:Val::Px(20.0),padding:UiRect::all(Val::Px(10.0)),flex_direction:FlexDirection::Column,row_gap:Val::Px(4.0),..default()},BackgroundColor(dark)))
      .with_children(|p| {
        p.spawn((Text::new("WASD Move  |  SPACE Realm  |  SHIFT Dash\nJ Light  |  L Heavy  |  K Parry  |  E Interact\nM Route  |  C Journal  |  R Retry  |  ESC Menu"),TextFont{font_size:14.0,..default()},TextColor(ivory)));
        p.spawn((Notice,Text::new("Recover both seals and clear both realities."),TextFont{font_size:14.0,..default()},TextColor(gold)));
      });
    c.spawn((
        Outcome,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(0.0),
            right: Val::Percent(0.0),
            top: Val::Percent(38.0),
            padding: UiRect::all(Val::Px(22.0)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(dark),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn((
            OutcomeText,
            Text::new("THE GATE REMEMBERS\nJourney complete — press N for new journey"),
            TextFont {
                font_size: 26.0,
                ..default()
            },
            TextColor(ivory),
        ));
    });
    c.spawn((
        RoutePanel,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.),
            top: Val::Px(20.),
            width: Val::Px(290.),
            padding: UiRect::all(Val::Px(18.)),
            ..default()
        },
        BackgroundColor(dark),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn((
            RouteText,
            Text::new("ROUTE"),
            TextFont {
                font_size: 16.,
                ..default()
            },
            TextColor(ivory),
        ));
    });
}
pub(crate) fn refresh(
    time: Res<Time>,
    run: Res<Run>,
    arena: Res<Encounter>,
    world: Res<WorldState>,
    mut status: ResMut<HudStatus>,
    screen: Res<State<GameState>>,
    mut texts: Query<(
        &mut Text,
        &mut TextColor,
        Option<&RealmLabel>,
        Option<&EnergyLabel>,
        Option<&Objective>,
        Option<&Notice>,
        Option<&CombatLabel>,
        Option<&OutcomeText>,
        Option<&RegionLabel>,
        Option<&RouteText>,
    )>,
    mut fill: Query<(&mut Node, &mut BackgroundColor), With<EnergyFill>>,
    mut outcome: Query<&mut Visibility, (With<Outcome>, Without<RoutePanel>)>,
    mut route_panel: Query<&mut Visibility, (With<RoutePanel>, Without<Outcome>)>,
) {
    status.notice_left = (status.notice_left - time.delta_secs()).max(0.0);
    let living = run.0.realm == Realm::Living;
    let accent = if living {
        Color::srgb(0.47, 0.87, 0.80)
    } else {
        Color::srgb(0.74, 0.48, 0.94)
    };
    for (
        mut txt,
        mut color,
        realm,
        energy,
        objective,
        notice,
        combat,
        outcome_text,
        region,
        route,
    ) in &mut texts
    {
        let next = if region.is_some() {
            format!(
                "REGION {} / 3\n{}",
                world.route.current + 1,
                world.route.region().name
            )
        } else if route.is_some() {
            let mut map = "EXPEDITION / PAUSED\n".to_owned();
            for (i, r) in REGIONS.iter().enumerate() {
                map.push_str(&format!(
                    "\n{} {}\n",
                    if i == world.route.current {
                        "NOW"
                    } else if world.route.completed[i] {
                        "DONE"
                    } else {
                        "LOCKED"
                    },
                    r.name
                ));
            }
            map.push_str(&format!(
                "\nMEMORIES {} / 3\n{}\n\nM: close route",
                world.route.secrets.iter().filter(|x| **x).count(),
                world.route.region().lore
            ));
            map
        } else if realm.is_some() {
            color.0 = accent;
            if living {
                "LIVING / CIRCLE".to_owned()
            } else {
                "HOLLOW / DIAMOND".to_owned()
            }
        } else if energy.is_some() {
            format!("SOUL {:.0} / {MAX_ENERGY:.0}", run.0.energy)
        } else if combat.is_some() {
            format!(
                "VITALITY {:.0} / {MAX_HEALTH:.0}\nSTAMINA {:.0} / {MAX_STAMINA:.0}  |  COMBO {}",
                run.0.health, arena.fighter.stamina, arena.fighter.combo
            )
        } else if outcome_text.is_some() {
            if run.0.health <= 0. {
                "THE SOUL IS LOST\nR Retry region | ESC Menu".to_owned()
            } else {
                format!(
                    "THE GATE REMEMBERS\n{}\nESC  Main menu",
                    echo_rebirth::narrative::ending(
                        world.route.secrets.iter().filter(|v| **v).count()
                    )
                )
            }
        } else if objective.is_some() {
            {
                let mut s = format!(
                    "SEALS {} / 2  |  FOES {}\n{}",
                    run.0.seals.iter().filter(|s| **s).count(),
                    arena.remaining(),
                    if run.0.gate_open() && arena.cleared() {
                        "Enter the northern gate"
                    } else {
                        "Recover both seals; clear the arena"
                    }
                );
                if let Some(b) = arena
                    .foes
                    .iter()
                    .find(|foe| foe.kind == Kind::HollowKing && foe.alive())
                {
                    s.push_str(&format!(
                        "\nHOLLOW KING — PHASE {} / 3\nVITALITY {:.0} / {:.0} | {}",
                        b.stage(),
                        b.hp,
                        b.max_hp(),
                        match b.realm {
                            Realm::Living => "LIVING",
                            Realm::Hollow => "HOLLOW",
                        }
                    ));
                }
                s
            }
        } else if notice.is_some() {
            if status.notice_left > 0.0 {
                status.notice.to_owned()
            } else {
                world
                    .route
                    .region()
                    .first
                    .map_or("Find both seals; E at sanctuary or hidden memory.", |r| {
                        if r == Realm::Living {
                            "Awaken the Living seal first."
                        } else {
                            "Awaken the Hollow seal first."
                        }
                    })
                    .to_owned()
            }
        } else {
            continue;
        };
        if txt.0 != next {
            txt.0 = next;
        }
    }
    for (mut n, mut bg) in &mut fill {
        n.width = Val::Percent((run.0.energy / MAX_ENERGY).clamp(0.0, 1.0) * 100.0);
        bg.0 = accent;
    }
    for mut v in &mut route_panel {
        *v = if *screen.get() == GameState::Map {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in &mut outcome {
        *v = if screen.get().is_outcome() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
