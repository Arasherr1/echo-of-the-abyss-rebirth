//! Explicit frame ordering across feature plugins.
use crate::{art, controls, encounter, expedition, front, game_state, hud, immersion, soundscape};
use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Frame {
    Flow,
    Reset,
    Layout,
    Act,
    Interact,
    Outcome,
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
        app.configure_sets(
            Update,
            (
                Frame::Flow,
                Frame::Reset,
                Frame::Layout,
                Frame::Act,
                Frame::Interact,
                Frame::Outcome,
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
        .configure_sets(
            Update,
            (
                Frame::Flow,
                Frame::Reset,
                Frame::Layout,
                Frame::Act,
                Frame::Interact,
            )
                .run_if(in_state(game_state::GameState::Playing)),
        )
        .configure_sets(Update, Frame::Act.run_if(game_state::can_act))
        .configure_sets(Update, Frame::Interact.run_if(game_state::can_act))
        .add_systems(Update, game_state::resolve_outcome.in_set(Frame::Outcome));
    }
}

pub(crate) struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::Run>()
            .init_resource::<expedition::WorldState>()
            .add_systems(Startup, crate::setup_world)
            .add_systems(Update, expedition::flow.in_set(Frame::Flow))
            .add_systems(Update, expedition::layout.in_set(Frame::Layout))
            .add_systems(
                Update,
                (crate::seals, expedition::interact)
                    .chain()
                    .in_set(Frame::Interact),
            )
            .add_systems(
                Update,
                (crate::presentation, expedition::visibility, art::animate)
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
            .add_systems(Update, encounter::reset.in_set(Frame::Reset))
            .add_systems(
                Update,
                (crate::movement, crate::shift, encounter::update)
                    .chain()
                    .in_set(Frame::Act),
            )
            .add_systems(Update, encounter::visuals.in_set(Frame::CombatVisuals));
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
