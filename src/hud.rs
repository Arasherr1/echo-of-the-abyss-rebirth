//! Compact combat HUD. The three meters and their numeric labels read
//! authoritative simulation state; overlays and touch controls own their space.
use crate::{
    controls::Controls, encounter::Encounter, expedition::WorldState, game_state::GameState, theme,
    Run,
};
use bevy::prelude::*;
use echo_rebirth::{
    combat::{AttackPhase, Kind},
    config::{MAX_ENERGY, MAX_HEALTH, MAX_STAMINA},
    simulation::Realm,
    world::REGIONS,
};

#[derive(Resource, Default)]
pub struct HudStatus {
    pub notice: &'static str,
    pub notice_left: f32,
}
#[derive(Component, Clone, Copy)]
pub(crate) enum HudText {
    Region,
    Realm,
    Meter(Meter),
    Objective,
    Combat,
    Notice,
    Outcome,
    Route,
}
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Meter {
    Vitality,
    Soul,
    Stamina,
}
impl Meter {
    fn style(self, run: &Run, arena: &Encounter) -> (&'static str, f32, f32, Color) {
        match self {
            Self::Vitality => ("Vitality", run.0.health, MAX_HEALTH, theme::VITALITY),
            Self::Soul => ("Soul", run.0.energy, MAX_ENERGY, accent(run.0.realm)),
            Self::Stamina => (
                "Stamina",
                arena.fighter.stamina,
                MAX_STAMINA,
                theme::STAMINA,
            ),
        }
    }
}
#[derive(Component)]
pub(crate) struct Outcome;
#[derive(Component)]
pub(crate) struct RoutePanel;
#[derive(Component, Clone, Copy)]
pub(crate) enum Panel {
    Main,
    Controls,
    Notice,
    Outcome,
    Route,
}
fn accent(realm: Realm) -> Color {
    if realm == Realm::Living {
        theme::LIVING
    } else {
        theme::HOLLOW
    }
}
fn text(
    kind: HudText,
    value: &str,
    size: f32,
    color: Color,
) -> (HudText, Text, TextFont, TextColor) {
    (
        kind,
        Text::new(value),
        TextFont {
            font_size: size,
            ..default()
        },
        TextColor(color),
    )
}
pub fn build(c: &mut Commands) {
    c.spawn((
        Panel::Main,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(16.),
            top: Val::Px(16.),
            width: Val::Px(222.),
            max_width: Val::Percent(52.),
            padding: UiRect::all(Val::Px(12.)),
            border: UiRect::left(Val::Px(2.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.),
            ..default()
        },
        BorderColor::all(theme::GOLD),
        BackgroundColor(theme::PANEL),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn(text(HudText::Region, "Mossbound Court", 15., theme::GOLD));
        p.spawn(text(HudText::Realm, "LIVING / CIRCLE", 21., theme::LIVING));
        for (meter, label, color) in [
            (Meter::Vitality, "Vitality  100 / 100", theme::VITALITY),
            (Meter::Soul, "Soul  100 / 100", theme::LIVING),
            (Meter::Stamina, "Stamina  100 / 100", theme::STAMINA),
        ] {
            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.),
                margin: UiRect::top(Val::Px(3.)),
                ..default()
            })
            .with_children(|p| {
                p.spawn(text(HudText::Meter(meter), label, 13., theme::IVORY));
                p.spawn((
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(7.),
                        ..default()
                    },
                    BackgroundColor(theme::LINE),
                ))
                .with_children(|p| {
                    p.spawn((
                        meter,
                        Node {
                            width: Val::Percent(100.),
                            height: Val::Percent(100.),
                            ..default()
                        },
                        BackgroundColor(color),
                    ));
                });
            });
        }
        p.spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Px(1.),
                margin: UiRect::vertical(Val::Px(5.)),
                ..default()
            },
            BackgroundColor(theme::LINE),
        ));
        p.spawn(text(
            HudText::Objective,
            "Seals 0/2  |  Foes 3",
            14.,
            theme::IVORY,
        ));
        p.spawn(text(HudText::Combat, "Ready", 13., theme::GOLD));
    });
    c.spawn((
        Panel::Controls,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.),
            left: Val::Px(16.),
            max_width: Val::Percent(94.),
            padding: UiRect::all(Val::Px(8.)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
        Visibility::Hidden,
    )).with_children(|p| {
        p.spawn((
            Text::new("WASD Move  ·  Space Realm  ·  Shift Dash  ·  J / L Attack  ·  K Parry\nE Interact  ·  M Route  ·  C Journal  ·  R Retry  ·  Esc Menu"),
            TextFont{font_size:13.,..default()},TextColor(theme::MUTED),
        ));
    });
    // Event feedback receives its own short, centered line above the
    // desktop controls. During touch play the notice sits at the top.
    c.spawn((
        Panel::Notice,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(25.),
            right: Val::Percent(25.),
            bottom: Val::Px(66.),
            padding: UiRect::all(Val::Px(8.)),
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(theme::PANEL),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn((
            text(HudText::Notice, "", 16., theme::GOLD),
            TextLayout::new_with_justify(Justify::Center),
        ));
    });
    c.spawn((
        Outcome,
        Panel::Outcome,
        GlobalZIndex(20),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(5.),
            right: Val::Percent(5.),
            top: Val::Percent(32.),
            padding: UiRect::all(Val::Px(24.)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.)),
            ..default()
        },
        BorderColor::all(theme::LINE),
        BackgroundColor(theme::PANEL),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn((
            text(HudText::Outcome, "The gate remembers", 24., theme::IVORY),
            TextLayout::new_with_justify(Justify::Center),
            theme::DisplayFont,
        ));
    });
    c.spawn((
        RoutePanel,
        Panel::Route,
        GlobalZIndex(15),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.),
            top: Val::Px(16.),
            width: Val::Px(310.),
            max_width: Val::Percent(90.),
            padding: UiRect::all(Val::Px(18.)),
            border: UiRect::all(Val::Px(1.)),
            ..default()
        },
        BorderColor::all(theme::LINE),
        BackgroundColor(theme::PANEL),
        Visibility::Hidden,
    ))
    .with_children(|p| {
        p.spawn(text(HudText::Route, "Expedition", 17., theme::IVORY));
    });
}
pub(crate) fn refresh(
    time: Res<Time>,
    run: Res<Run>,
    arena: Res<Encounter>,
    world: Res<WorldState>,
    mut status: ResMut<HudStatus>,
    screen: Res<State<GameState>>,
    controls: Res<Controls>,
    mut texts: Query<(&HudText, &mut Text, &mut TextColor)>,
    mut fill: Query<(&Meter, &mut Node, &mut BackgroundColor), Without<Panel>>,
    mut panels: Query<(&Panel, &mut Visibility, &mut Node), Without<Meter>>,
) {
    let playing = *screen.get() == GameState::Playing;
    if playing {
        status.notice_left = (status.notice_left - time.delta_secs()).max(0.);
    }
    for (kind, mut value, mut color) in &mut texts {
        let next = match *kind {
            HudText::Region => world.route.region().name.to_owned(),
            HudText::Realm => {
                color.0 = accent(run.0.realm);
                if run.0.realm == Realm::Living {
                    "LIVING / CIRCLE"
                } else {
                    "HOLLOW / DIAMOND"
                }
                .into()
            }
            HudText::Meter(meter) => {
                let (name, current, max, _) = meter.style(&run, &arena);
                format!("{name}  {:.0} / {max:.0}", current)
            }
            HudText::Combat => {
                let state = if arena.fighter.dash > 0. {
                    "Dashing"
                } else if arena.fighter.parry > 0. {
                    "Parry ready"
                } else {
                    match arena.fighter.attack_phase() {
                        AttackPhase::Idle if arena.fighter.recovery > 0. => "Recovering",
                        AttackPhase::Idle => "Ready",
                        AttackPhase::Windup => "Windup",
                        AttackPhase::Active => "Strike",
                        AttackPhase::Recovery => "Recovering",
                    }
                };
                if arena.fighter.combo > 0 {
                    format!("{state}  ·  Combo {}", arena.fighter.combo)
                } else {
                    state.to_owned()
                }
            }
            HudText::Objective => {
                let seals = run.0.seals.iter().filter(|s| **s).count();
                let mut s = format!(
                    "Seals {seals}/2  ·  Foes {}\n{}",
                    arena.remaining(),
                    if run.0.gate_open() && arena.cleared() {
                        "Enter the northern gate"
                    } else {
                        "Recover seals and clear the arena"
                    }
                );
                if let Some(b) = arena
                    .foes
                    .iter()
                    .find(|f| f.kind == Kind::HollowKing && f.alive())
                {
                    s.push_str(&format!(
                        "\nKing  {}/3  ·  {:.0} HP\n{}",
                        b.stage(),
                        b.hp,
                        if b.realm == Realm::Living {
                            "LIVING"
                        } else {
                            "HOLLOW"
                        }
                    ));
                }
                s
            }
            HudText::Notice => status.notice.to_owned(),
            HudText::Outcome => {
                if run.0.health <= 0. {
                    "THE SOUL IS LOST\nR  Retry region  |  Esc  Menu".into()
                } else {
                    format!(
                        "THE GATE REMEMBERS\n{}\nEsc  Main menu",
                        echo_rebirth::narrative::ending(
                            world.route.secrets.iter().filter(|v| **v).count()
                        )
                    )
                }
            }
            HudText::Route => {
                let mut map = "EXPEDITION / PAUSED\n".to_owned();
                for (i, r) in REGIONS.iter().enumerate() {
                    map.push_str(&format!(
                        "\n{}  {}\n",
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
                    "\nMemories {} / 3\n{}\n\nM / Esc  Close route",
                    world.route.secrets.iter().filter(|v| **v).count(),
                    world.route.region().lore
                ));
                map
            }
        };
        if value.0 != next {
            value.0 = next;
        }
    }
    for (meter, mut node, mut bg) in &mut fill {
        let (_, v, max, color) = meter.style(&run, &arena);
        node.width = Val::Percent((v / max).clamp(0., 1.) * 100.);
        bg.0 = color;
    }
    for (panel, mut vis, mut node) in &mut panels {
        let show = match panel {
            Panel::Main => playing,
            Panel::Controls => playing && !controls.touch_mode,
            Panel::Notice => {
                // Touch controls occupy the bottom 32%; avoid the action grid.
                node.bottom = if controls.touch_mode {
                    Val::Percent(33.)
                } else {
                    Val::Px(66.)
                };
                playing && status.notice_left > 0. && !status.notice.is_empty()
            }
            Panel::Outcome => screen.get().is_outcome(),
            Panel::Route => *screen.get() == GameState::Map,
        };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    #[test]
    fn meters_reflect_rules_and_hide_keyboard_legend_for_touch() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<Time>()
            .init_resource::<Run>()
            .init_resource::<Encounter>()
            .init_resource::<WorldState>()
            .init_resource::<HudStatus>()
            .init_resource::<Controls>()
            .add_systems(Startup, |mut c: Commands| build(&mut c))
            .add_systems(Update, refresh);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.world_mut().resource_mut::<Run>().0.health = 42.;
        app.world_mut().resource_mut::<Run>().0.energy = 75.;
        app.world_mut().resource_mut::<Run>().0.realm = Realm::Hollow;
        app.world_mut().resource_mut::<Encounter>().fighter.stamina = 23.;
        app.world_mut().resource_mut::<Controls>().touch_mode = true;
        app.update();
        let world = app.world_mut();
        let mut fills = world.query::<(&Meter, &Node, &BackgroundColor)>();
        for (kind, node, bg) in fills.iter(world) {
            let want = match kind {
                Meter::Vitality => 42.,
                Meter::Soul => 75.,
                Meter::Stamina => 23.,
            };
            let Val::Percent(width) = node.width else {
                panic!("meter width")
            };
            assert!((width - want).abs() < 0.001);
            if *kind == Meter::Soul {
                assert_eq!(bg.0, theme::HOLLOW);
            }
        }
        assert_eq!(fills.iter(world).count(), 3);
        let mut panels = world.query::<(&Panel, &Visibility)>();
        assert!(panels
            .iter(world)
            .any(|(p, v)| matches!(p, Panel::Controls) && *v == Visibility::Hidden));
        world
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Map);
        app.update();
        assert!(panels
            .iter(app.world())
            .any(|(p, v)| matches!(p, Panel::Main) && *v == Visibility::Hidden));
        assert!(panels
            .iter(app.world())
            .any(|(p, v)| matches!(p, Panel::Route) && *v == Visibility::Visible));
    }
}
