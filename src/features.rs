//! Ordered gameplay substeps and once-per-frame presentation.
use crate::{art, controls, encounter, expedition, front, game_state, hud, immersion, soundscape};
use bevy::{ecs::schedule::ScheduleLabel, prelude::*};
use echo_rebirth::timing::FramePlan;
use game_state::GameState;

/// A short gameplay substep. Render, audio, HUD and save systems stay in Update.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GameplayStep;

#[derive(Resource, Default)]
pub(crate) struct GameplayDt(pub(crate) f32);

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Step {
    Flow,
    Reset,
    Layout,
    Act,
    Interact,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Frame {
    Simulate,
    WorldVisuals,
    CombatVisuals,
    Hud,
    Audio,
    Persistence,
    Menus,
    Touch,
}

pub(crate) struct FramePlugin;

impl Plugin for FramePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameplayDt>()
            .init_schedule(GameplayStep)
            .configure_sets(
                GameplayStep,
                (
                    Step::Flow,
                    Step::Reset,
                    Step::Layout,
                    Step::Act,
                    Step::Interact,
                )
                    .chain(),
            )
            .configure_sets(GameplayStep, Step::Act.run_if(game_state::can_act))
            .configure_sets(GameplayStep, Step::Interact.run_if(game_state::can_act))
            .configure_sets(
                Update,
                (
                    Frame::Simulate,
                    Frame::WorldVisuals,
                    Frame::CombatVisuals,
                    Frame::Hud,
                    Frame::Audio,
                    Frame::Persistence,
                    Frame::Menus,
                    Frame::Touch,
                )
                    .chain(),
            )
            .add_systems(Update, run_gameplay.in_set(Frame::Simulate));
    }
}

/// Apply the input edges once, preserve held movement over catch-up substeps,
/// and stop immediately when the expedition reaches a terminal screen.
fn run_gameplay(world: &mut World) {
    if *world.resource::<State<GameState>>().get() != GameState::Playing {
        return;
    }
    let plan = FramePlan::new(world.resource::<Time>().delta_secs());
    for index in 0..plan.steps {
        if *world.resource::<State<GameState>>().get() != GameState::Playing {
            break;
        }
        if index > 0 {
            world.resource_mut::<controls::Controls>().clear_edges();
        }
        world.resource_mut::<GameplayDt>().0 = plan.step_dt;
        world.run_schedule(GameplayStep);
        game_state::resolve_outcome(world);
    }
}

pub(crate) struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::Run>()
            .init_resource::<expedition::WorldState>()
            .add_systems(Startup, crate::setup_world)
            .add_systems(GameplayStep, expedition::flow.in_set(Step::Flow))
            .add_systems(GameplayStep, expedition::layout.in_set(Step::Layout))
            .add_systems(
                GameplayStep,
                (crate::seals, expedition::interact)
                    .chain()
                    .in_set(Step::Interact),
            )
            .add_systems(
                Update,
                (
                    crate::presentation,
                    expedition::visibility,
                    art::surfaces,
                    art::animate,
                )
                    .chain()
                    .in_set(Frame::WorldVisuals),
            );
    }
}

pub(crate) struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<encounter::Encounter>()
            .add_systems(Startup, crate::setup_combat)
            .add_systems(OnExit(GameState::Playing), encounter::clear_buffer)
            .add_systems(GameplayStep, encounter::reset.in_set(Step::Reset))
            .add_systems(
                GameplayStep,
                (crate::movement, crate::shift, encounter::update)
                    .chain()
                    .in_set(Step::Act),
            )
            .add_systems(
                Update,
                (encounter::visuals, encounter::poses)
                    .chain()
                    .in_set(Frame::CombatVisuals),
            );
    }
}

pub(crate) struct HudPlugin;
impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<hud::HudStatus>()
            .init_resource::<immersion::Immersion>()
            .add_systems(Startup, crate::setup_hud)
            .add_systems(
                Update,
                (immersion::motion, hud::refresh, immersion::text)
                    .chain()
                    .in_set(Frame::Hud),
            );
    }
}

pub(crate) struct AudioPlugin;
impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, soundscape::setup)
            .add_systems(Update, soundscape::update.in_set(Frame::Audio));
    }
}

pub(crate) struct FrontPlugin;
impl Plugin for FrontPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<front::Front>()
            .add_systems(Startup, (crate::setup_front, front::apply_initial).chain())
            .add_systems(
                Update,
                (front::training, front::save)
                    .chain()
                    .in_set(Frame::Persistence),
            )
            .add_systems(Update, front::ui.in_set(Frame::Menus));
    }
}

pub(crate) struct InputPlugin;
impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<controls::Controls>()
            .add_systems(Startup, crate::setup_controls)
            .add_systems(
                PreUpdate,
                controls::collect
                    .in_set(game_state::CollectInput)
                    .after(bevy::input::InputSystems)
                    .after(bevy::ui::UiSystems::Focus),
            )
            .add_systems(Update, controls::visibility.in_set(Frame::Touch));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::controls::{Command, Controls};
    use bevy::state::app::StatesPlugin;
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct Trace {
        deltas: Vec<f32>,
        movements: Vec<Vec2>,
        light_edges: usize,
        dash_edges: usize,
        presentations: usize,
    }

    fn trace_step(time: Res<GameplayDt>, input: Res<Controls>, mut trace: ResMut<Trace>) {
        trace.deltas.push(time.0);
        trace.movements.push(input.movement);
        trace.light_edges += usize::from(input.just_pressed(Command::Light));
        trace.dash_edges += usize::from(input.just_pressed(Command::Dash));
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<Time>()
            .init_resource::<crate::Run>()
            .init_resource::<expedition::WorldState>()
            .init_resource::<Controls>()
            .init_resource::<Trace>()
            .add_plugins(FramePlugin)
            .add_systems(GameplayStep, trace_step.in_set(Step::Act))
            .add_systems(
                Update,
                (|mut trace: ResMut<Trace>| trace.presentations += 1).in_set(Frame::WorldVisuals),
            );
        app.update();
        *app.world_mut().resource_mut::<Trace>() = Trace::default();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app
    }

    fn advance(app: &mut App, millis: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.update();
    }

    #[test]
    fn catch_up_preserves_movement_delivers_edges_once_and_presents_once() {
        let mut app = app();
        {
            let mut input = app.world_mut().resource_mut::<Controls>();
            input.movement = Vec2::new(0.5, -0.25);
            input.edge(Command::Light);
            input.edge(Command::Dash);
        }
        advance(&mut app, 120);
        let trace = app.world().resource::<Trace>();
        assert_eq!(trace.deltas.len(), 3);
        assert!((trace.deltas.iter().sum::<f32>() - 0.12).abs() < 1e-6);
        assert_eq!(trace.movements, vec![Vec2::new(0.5, -0.25); 3]);
        assert_eq!(trace.light_edges, 1);
        assert_eq!(trace.dash_edges, 1);
        assert_eq!(trace.presentations, 1);
    }

    #[test]
    fn real_movement_uses_substep_time_and_keeps_dash_at_full_speed() {
        let mut app = app();
        app.init_resource::<encounter::Encounter>()
            .add_systems(GameplayStep, crate::movement.in_set(Step::Act));
        let hero = app
            .world_mut()
            .spawn((crate::Wanderer, Transform::from_xyz(0.0, 0.0, 4.0)))
            .id();
        app.world_mut().resource_mut::<Controls>().movement = Vec2::new(0.5, 0.0);
        advance(&mut app, 120);
        let x = app.world().get::<Transform>(hero).unwrap().translation.x;
        assert!((x - 0.24).abs() < 1e-5);

        app.world_mut()
            .resource_mut::<Controls>()
            .edge(Command::Dash);
        advance(&mut app, 120);
        let x = app.world().get::<Transform>(hero).unwrap().translation.x;
        assert!((x - 1.44).abs() < 1e-5);
    }

    fn combat_app() -> App {
        let mut app = app();
        app.init_resource::<encounter::Encounter>()
            .init_resource::<hud::HudStatus>()
            .add_systems(OnExit(GameState::Playing), encounter::clear_buffer)
            .add_systems(
                GameplayStep,
                (crate::movement, crate::shift, encounter::update)
                    .chain()
                    .in_set(Step::Act),
            );
        app.world_mut()
            .spawn((crate::Wanderer, Transform::default()));
        app.world_mut()
            .spawn((encounter::Enemy(1), Transform::from_xyz(0., 0., 1.)));
        app
    }

    fn combat_frame(app: &mut App, millis: u64, edges: &[Command], movement: Vec2) {
        {
            let mut input = app.world_mut().resource_mut::<Controls>();
            input.clear();
            input.movement = movement;
            for edge in edges {
                input.edge(*edge);
            }
        }
        advance(app, millis);
    }

    fn foe_hp(app: &App) -> f32 {
        app.world().resource::<encounter::Encounter>().foes[1].hp
    }

    #[test]
    fn attack_hits_once_after_windup_and_buffered_heavy_chains() {
        use echo_rebirth::combat::{Action, AttackPhase};

        let mut app = combat_app();
        combat_frame(&mut app, 0, &[Command::Light], Vec2::ZERO);
        assert_eq!(foe_hp(&app), 52.);
        combat_frame(&mut app, 90, &[], Vec2::new(0., -0.5));
        assert_eq!(foe_hp(&app), 52.);
        combat_frame(&mut app, 10, &[], Vec2::ZERO);
        // Turning/moving during windup must not retarget the committed strike.
        assert_eq!(foe_hp(&app), 32.);
        combat_frame(&mut app, 120, &[], Vec2::ZERO);
        assert_eq!(foe_hp(&app), 32.);

        combat_frame(&mut app, 0, &[Command::Heavy], Vec2::ZERO);
        assert_eq!(
            app.world()
                .resource::<encounter::Encounter>()
                .fighter
                .buffered_action(),
            Some(Action::Heavy)
        );
        combat_frame(&mut app, 70, &[], Vec2::ZERO);
        let fighter = &app.world().resource::<encounter::Encounter>().fighter;
        assert_eq!(fighter.attack_phase(), AttackPhase::Windup);
        assert_eq!(fighter.buffered_action(), None);
        assert_eq!(foe_hp(&app), 32.);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        assert_eq!(foe_hp(&app), 32.);
        combat_frame(&mut app, 60, &[], Vec2::ZERO);
        assert_eq!(foe_hp(&app), 0.);
    }

    #[test]
    fn simultaneous_edges_have_one_priority_and_pause_discards_buffer() {
        use echo_rebirth::combat::{Action, AttackPhase};

        let mut app = combat_app();
        combat_frame(
            &mut app,
            0,
            &[
                Command::Light,
                Command::Parry,
                Command::Dash,
                Command::Heavy,
            ],
            Vec2::ZERO,
        );
        let fighter = &app.world().resource::<encounter::Encounter>().fighter;
        assert!(fighter.dash > 0.);
        assert_eq!(fighter.attack_phase(), AttackPhase::Idle);
        assert_eq!(fighter.buffered_action(), None);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        combat_frame(&mut app, 50, &[Command::Light], Vec2::ZERO);
        assert_eq!(
            app.world()
                .resource::<encounter::Encounter>()
                .fighter
                .buffered_action(),
            Some(Action::Light)
        );
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        assert_eq!(
            app.world()
                .resource::<encounter::Encounter>()
                .fighter
                .buffered_action(),
            None
        );
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        assert_eq!(
            app.world()
                .resource::<encounter::Encounter>()
                .fighter
                .attack_phase(),
            AttackPhase::Idle
        );
    }

    #[test]
    fn realm_shift_cancels_windup_and_pending_command() {
        use echo_rebirth::{combat::AttackPhase, simulation::Realm};

        let mut app = combat_app();
        combat_frame(&mut app, 0, &[Command::Heavy], Vec2::ZERO);
        combat_frame(&mut app, 50, &[Command::Light], Vec2::ZERO);
        combat_frame(&mut app, 0, &[Command::ShiftRealm], Vec2::ZERO);
        assert_eq!(app.world().resource::<crate::Run>().0.realm, Realm::Hollow);
        let fighter = &app.world().resource::<encounter::Encounter>().fighter;
        assert_eq!(fighter.attack_phase(), AttackPhase::Idle);
        assert_eq!(fighter.buffered_action(), None);
        assert!(fighter.recovery > 0.);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        combat_frame(&mut app, 200, &[], Vec2::ZERO);
        assert_eq!(foe_hp(&app), 52.);
    }

    #[test]
    fn pause_does_not_simulate_and_resume_does_not_replay_elapsed_time() {
        let mut app = app();
        advance(&mut app, 10);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Paused);
        advance(&mut app, 200);
        assert_eq!(app.world().resource::<Trace>().deltas.len(), 1);
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        advance(&mut app, 10);
        let trace = app.world().resource::<Trace>();
        assert_eq!(trace.deltas.len(), 2);
        assert!((trace.deltas.iter().sum::<f32>() - 0.02).abs() < 1e-6);
        assert_eq!(trace.presentations, 3);
    }

    #[test]
    fn zero_time_frame_still_routes_one_gameplay_edge() {
        let mut app = app();
        app.world_mut()
            .resource_mut::<Controls>()
            .edge(Command::Light);
        advance(&mut app, 0);
        let trace = app.world().resource::<Trace>();
        assert_eq!(trace.deltas, vec![0.0]);
        assert_eq!(trace.light_edges, 1);
    }

    #[test]
    fn defeat_stops_remaining_substeps_before_presentation() {
        let mut app = app();
        app.add_systems(
            GameplayStep,
            (|mut run: ResMut<crate::Run>| run.0.health = 0.0).in_set(Step::Interact),
        );
        advance(&mut app, 200);
        let trace = app.world().resource::<Trace>();
        assert_eq!(trace.deltas.len(), 1);
        assert_eq!(trace.presentations, 1);
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Defeat
        );
    }

    #[test]
    fn victory_stops_remaining_substeps_before_presentation() {
        let mut app = app();
        app.add_systems(
            GameplayStep,
            (|mut world: ResMut<expedition::WorldState>| {
                world.route.completed.fill(true);
            })
            .in_set(Step::Interact),
        );
        advance(&mut app, 200);
        let trace = app.world().resource::<Trace>();
        assert_eq!(trace.deltas.len(), 1);
        assert_eq!(trace.presentations, 1);
        assert_eq!(
            *app.world().resource::<State<GameState>>().get(),
            GameState::Victory
        );
    }
}
