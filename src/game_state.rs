//! One screen state owns input routing and simulation permission.
use crate::{controls::Controls, expedition::WorldState, front, immersion, Run};
use bevy::{prelude::*, state::state::StateTransition};

#[derive(States, Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum GameState {
    #[default]
    Title,
    Intro,
    Playing,
    Paused,
    Journal,
    Map,
    Defeat,
    Victory,
}

impl GameState {
    pub(crate) fn menu_open(self) -> bool {
        matches!(self, Self::Title | Self::Paused)
    }

    pub(crate) fn is_outcome(self) -> bool {
        matches!(self, Self::Defeat | Self::Victory)
    }

    pub(crate) fn has_expedition(self) -> bool {
        !matches!(self, Self::Title | Self::Intro)
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct CollectInput;

pub(crate) struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_systems(
                PreUpdate,
                (front::input, immersion::input).chain().after(CollectInput),
            )
            .add_systems(OnEnter(GameState::Playing), clear_input)
            .add_systems(OnEnter(GameState::Title), front::reset_confirmation)
            .add_systems(OnEnter(GameState::Paused), front::reset_confirmation);
    }
}

fn clear_input(mut input: ResMut<Controls>) {
    input.clear();
}

/// A finished expedition or a dead hero cannot act, even during the outcome frame.
pub(crate) fn can_act(run: Res<Run>, world: Res<WorldState>) -> bool {
    run.0.health > 0. && !world.route.completed.iter().all(|done| *done)
}

/// Apply the terminal transition after simulation, before presentation and saving.
/// PreUpdate handles user navigation; no pending outcome can be overwritten by input.
pub(crate) fn resolve_outcome(world: &mut World) {
    if *world.resource::<State<GameState>>().get() != GameState::Playing {
        return;
    }
    let destination = if world.resource::<Run>().0.health <= 0. {
        Some(GameState::Defeat)
    } else if world
        .resource::<WorldState>()
        .route
        .completed
        .iter()
        .all(|done| *done)
    {
        Some(GameState::Victory)
    } else {
        None
    };
    if let Some(destination) = destination {
        world.resource_mut::<NextState<GameState>>().set(destination);
        world.run_schedule(StateTransition);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{controls::Command, encounter::Encounter, expedition, hud::HudStatus, Wanderer};
    use bevy::state::app::StatesPlugin;
    use echo_rebirth::world::Expedition;

    #[derive(Resource, Default)]
    struct Ticks(u32);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_resource::<Controls>()
            .init_resource::<front::Front>()
            .init_resource::<immersion::Immersion>()
            .init_resource::<WorldState>()
            .init_resource::<Run>()
            .init_resource::<Encounter>()
            .init_resource::<HudStatus>()
            .init_resource::<Ticks>()
            .add_plugins(GameStatePlugin)
            .add_systems(
                Update,
                (
                    (
                        expedition::flow,
                        (|mut ticks: ResMut<Ticks>| ticks.0 += 1).run_if(can_act),
                    )
                        .chain()
                        .run_if(in_state(GameState::Playing)),
                    resolve_outcome,
                )
                    .chain(),
            );
        app.world_mut()
            .spawn((Wanderer, Transform::from_xyz(0., 0., 4.)));
        app.update();
        app
    }

    fn state(app: &App) -> GameState {
        *app.world().resource::<State<GameState>>().get()
    }

    fn press(app: &mut App, commands: &[Command]) {
        let mut input = app.world_mut().resource_mut::<Controls>();
        input.clear();
        for command in commands {
            input.edge(*command);
        }
        app.update();
    }

    fn start(app: &mut App) {
        press(app, &[Command::New]);
        assert_eq!(state(app), GameState::Intro);
        press(app, &[Command::Back]);
        assert_eq!(state(app), GameState::Playing);
    }

    #[test]
    fn intro_advances_without_simulating_and_clears_skip_edge() {
        let mut app = app();
        assert_eq!(state(&app), GameState::Title);
        press(&mut app, &[Command::New]);
        assert_eq!(state(&app), GameState::Intro);
        for _ in 0..2 {
            press(&mut app, &[Command::Confirm]);
            assert_eq!(state(&app), GameState::Intro);
            assert_eq!(app.world().resource::<Ticks>().0, 0);
        }
        press(&mut app, &[Command::Confirm, Command::Light]);
        assert_eq!(state(&app), GameState::Playing);
        assert!(!app
            .world()
            .resource::<Controls>()
            .just_pressed(Command::Light));
        assert!(app.world().resource::<front::Front>().request.is_none());
    }

    #[test]
    fn overlays_preempt_gameplay_and_resume_discards_action_edges() {
        let mut app = app();
        start(&mut app);
        for (command, expected) in [
            (Command::Back, GameState::Paused),
            (Command::Journal, GameState::Journal),
            (Command::Map, GameState::Map),
        ] {
            let before = app.world().resource::<Ticks>().0;
            press(&mut app, &[command, Command::Light]);
            assert_eq!(state(&app), expected);
            assert_eq!(app.world().resource::<Ticks>().0, before);
            press(&mut app, &[]);
            assert_eq!(app.world().resource::<Ticks>().0, before);
            press(&mut app, &[Command::Back, Command::Heavy]);
            assert_eq!(state(&app), GameState::Playing);
            assert!(!app
                .world()
                .resource::<Controls>()
                .just_pressed(Command::Heavy));
        }
    }

    #[test]
    fn defeat_retry_and_victory_are_exclusive() {
        let mut app = app();
        start(&mut app);
        app.world_mut().resource_mut::<WorldState>().route.current = 1;
        app.world_mut().resource_mut::<Run>().0.health = 0.;
        press(&mut app, &[]);
        assert_eq!(state(&app), GameState::Defeat);
        press(&mut app, &[Command::Retry]);
        assert_eq!(state(&app), GameState::Playing);
        assert_eq!(app.world().resource::<WorldState>().route.current, 1);
        assert!(app.world().resource::<Run>().0.health > 0.);
        app.world_mut()
            .resource_mut::<WorldState>()
            .route
            .completed = [true; 3];
        press(&mut app, &[]);
        assert_eq!(state(&app), GameState::Victory);
        press(&mut app, &[Command::Retry]);
        assert_eq!(state(&app), GameState::Victory);
        press(&mut app, &[Command::Back]);
        assert_eq!(state(&app), GameState::Title);
    }

    #[test]
    fn continue_restores_region_and_new_requires_confirmation() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<front::Front>()
            .profile
            .checkpoint = Some(Expedition {
            current: 1,
            completed: [true, false, false],
            ..default()
        });
        press(&mut app, &[Command::New]);
        assert_eq!(state(&app), GameState::Title);
        press(&mut app, &[Command::Continue]);
        assert_eq!(state(&app), GameState::Playing);
        assert_eq!(app.world().resource::<WorldState>().route.current, 1);
        press(&mut app, &[Command::Back]);
        press(&mut app, &[Command::New]);
        assert_eq!(state(&app), GameState::Paused);
        press(&mut app, &[Command::New]);
        assert_eq!(state(&app), GameState::Intro);
    }
}
