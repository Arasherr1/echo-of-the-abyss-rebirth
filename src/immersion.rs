//! Narrative UI and presentation motion. Gameplay pauses while reading.
use crate::controls::{Command as Input, Controls};
use crate::{
    encounter::Encounter, expedition::WorldState, game_state::GameState, theme, Run, Wanderer,
};
use bevy::prelude::*;
use echo_rebirth::{
    combat::AttackPhase,
    config::MAX_FRAME_DT,
    narrative::{INTRO, MEMORIES},
    simulation::Realm,
};
#[derive(Resource)]
pub(crate) struct Immersion {
    pub page: usize,
    pub music: bool,
    pub sfx: bool,
    pub reduced: bool,
}
impl Default for Immersion {
    fn default() -> Self {
        Self {
            page: 0,
            music: true,
            sfx: true,
            reduced: false,
        }
    }
}
pub(crate) fn input(
    keys: Res<Controls>,
    screen: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mut i: ResMut<Immersion>,
    mut front: ResMut<crate::front::Front>,
) {
    use GameState::*;
    if screen.get().menu_open() {
        return;
    }
    if keys.just_pressed(Input::Music) {
        i.music = !i.music;
    }
    if keys.just_pressed(Input::Effects) {
        i.sfx = !i.sfx;
    }
    if keys.just_pressed(Input::Motion) {
        i.reduced = !i.reduced;
    }
    let back = keys.just_pressed(Input::Back);
    let confirm = keys.just_pressed(Input::Confirm);
    let destination = match *screen.get() {
        Intro if back => Some(Playing),
        Intro if confirm => {
            if i.page + 1 == INTRO.len() {
                Some(Playing)
            } else {
                i.page += 1;
                None
            }
        }
        Playing if back || keys.just_pressed(Input::Menu) => Some(Paused),
        Playing if keys.just_pressed(Input::Journal) => Some(Journal),
        Playing if keys.just_pressed(Input::Map) => Some(Map),
        Journal if back || confirm || keys.just_pressed(Input::Journal) => Some(Playing),
        Map if back || confirm || keys.just_pressed(Input::Map) => Some(Playing),
        Defeat if back => Some(Title),
        Defeat if keys.just_pressed(Input::Retry) => {
            front.request = Some(crate::front::Request::Retry);
            Some(Playing)
        }
        Victory if back => Some(Title),
        _ => None,
    };
    if let Some(destination) = destination {
        next.set(destination);
    }
}
#[derive(Component)]
pub(crate) struct StoryPanel;
#[derive(Component)]
pub(crate) struct StoryTitle;
#[derive(Component)]
pub(crate) struct StoryBody;
#[derive(Component)]
pub(crate) struct StoryHint;
#[derive(Component)]
pub(crate) struct AudioHint;
#[derive(Component)]
pub(crate) struct HeroPart {
    pub base: Vec3,
    pub kind: HeroMotion,
}
#[derive(Clone, Copy)]
pub(crate) enum HeroMotion {
    Body,
    Cloak,
    Arm(f32),
    Foot(f32),
}
impl HeroPart {
    pub fn new(base: Vec3, kind: HeroMotion) -> Self {
        Self { base, kind }
    }
}
#[derive(Component)]
pub(crate) struct Mote {
    pub origin: Vec3,
    pub phase: f32,
}
pub(crate) fn build(c: &mut Commands) {
    let ivory = theme::IVORY;
    let gold = theme::GOLD;
    c.spawn((
        StoryPanel,
        GlobalZIndex(20),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.),
            right: Val::Px(0.),
            top: Val::Px(0.),
            bottom: Val::Px(0.),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.05, 0.06, 0.96)),
    ))
    .with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(84.),
            max_width: Val::Px(700.),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(20.),
            padding: UiRect::all(Val::Px(26.)),
            ..default()
        })
        .with_children(|p| {
            p.spawn((
                Text::new("ECHO OF THE ABYSS / REBIRTH"),
                TextFont {
                    font_size: 16.,
                    ..default()
                },
                TextColor(gold),
            ));
            p.spawn((
                StoryTitle,
                theme::DisplayFont,
                Text::new(INTRO[0].0),
                TextFont {
                    font_size: 34.,
                    ..default()
                },
                TextColor(ivory),
            ));
            p.spawn((
                StoryBody,
                Text::new(INTRO[0].1),
                TextFont {
                    font_size: 22.,
                    ..default()
                },
                TextColor(ivory),
            ));
            p.spawn((
                StoryHint,
                Text::new("ENTER / tap right  Continue  |  ESC / tap left  Skip"),
                TextFont {
                    font_size: 15.,
                    ..default()
                },
                TextColor(gold),
            ));
        });
    });
    c.spawn((
        AudioHint,
        Visibility::Hidden,
        Text::new("F7 Music / F8 Effects / F9 Reduced motion"),
        TextFont {
            font_size: 12.,
            ..default()
        },
        TextColor(ivory),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.),
            bottom: Val::Px(12.),
            max_width: Val::Percent(45.),
            padding: UiRect::all(Val::Px(9.)),
            ..default()
        },
        BackgroundColor(theme::PANEL),
    ));
}
pub(crate) fn text(
    i: Res<Immersion>,
    screen: Res<State<GameState>>,
    world: Res<WorldState>,
    time: Res<Time>,
    mut panel: Query<&mut Visibility, (With<StoryPanel>, Without<AudioHint>)>,
    mut audio_panel: Query<&mut Visibility, (With<AudioHint>, Without<StoryPanel>)>,
    mut last: Local<Option<(bool, bool, bool)>>,
    mut toast: Local<f32>,
    mut labels: Query<(
        &mut Text,
        Option<&StoryTitle>,
        Option<&StoryBody>,
        Option<&StoryHint>,
        Option<&AudioHint>,
    )>,
) {
    let settings = (i.music, i.sfx, i.reduced);
    if last.is_some_and(|last| last != settings) && *screen.get() == GameState::Playing {
        *toast = 2.5;
    }
    *last = Some(settings);
    *toast = (*toast - time.delta_secs()).max(0.);
    for mut v in &mut audio_panel {
        *v = if *toast > 0. && *screen.get() == GameState::Playing {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut v in &mut panel {
        *v = if matches!(*screen.get(), GameState::Intro | GameState::Journal) {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (mut t, title, body, hint, audio) in &mut labels {
        let next = if audio.is_some() {
            format!(
                "F7 Music {}  |  F8 Effects {}  |  F9 Motion {}",
                if i.music { "ON" } else { "OFF" },
                if i.sfx { "ON" } else { "OFF" },
                if i.reduced { "LOW" } else { "FULL" }
            )
        } else if title.is_some() {
            if *screen.get() == GameState::Journal {
                "THE BOOK OF ECHOES".into()
            } else {
                INTRO[i.page].0.into()
            }
        } else if body.is_some() {
            if *screen.get() == GameState::Journal {
                let mut b = String::new();
                for (n, (name, line)) in MEMORIES.iter().enumerate() {
                    if world.route.secrets[n] {
                        b.push_str(&format!("{}\n{}\n\n", name, line));
                    } else {
                        b.push_str(&format!("Memory {} — undiscovered\n\n", n + 1));
                    }
                }
                b
            } else {
                INTRO[i.page].1.into()
            }
        } else if hint.is_some() {
            if *screen.get() == GameState::Journal {
                "C / ESC / tap  Close journal".into()
            } else {
                format!(
                    "{} / {}   ENTER  Continue   |   ESC  Skip",
                    i.page + 1,
                    INTRO.len()
                )
            }
        } else {
            continue;
        };
        if t.0 != next {
            t.0 = next;
        }
    }
}
pub(crate) fn motion(
    time: Res<Time>,
    i: Res<Immersion>,
    screen: Res<State<GameState>>,
    arena: Res<Encounter>,
    run: Res<Run>,
    hero: Query<&Transform, With<Wanderer>>,
    mut parts: Query<(&HeroPart, &mut Transform), (Without<Wanderer>, Without<Mote>)>,
    mut motes: Query<
        (&Mote, &mut Transform, &mut Visibility),
        (Without<Wanderer>, Without<HeroPart>),
    >,
    mut previous: Local<Option<Vec3>>,
    mut clock: Local<f32>,
) {
    let Ok(h) = hero.single() else {
        return;
    };
    let moving = previous.map_or(false, |p| p.distance(h.translation) > 0.001);
    *previous = Some(h.translation);
    let active = *screen.get() == GameState::Playing;
    if active && !i.reduced {
        *clock += time.delta_secs().min(MAX_FRAME_DT);
    }
    let t = *clock;
    let moving = moving && !i.reduced;
    for (part, mut tr) in &mut parts {
        // Freeze the pose beneath overlays; in reduced mode keep semantic
        // attack/parry stances without gait, sway or idle bobbing.
        if !active && !i.reduced {
            continue;
        }
        tr.translation = part.base;
        tr.rotation = Quat::IDENTITY;
        let gait = if i.reduced {
            0.
        } else if moving {
            (t * 11.).sin() * 0.055
        } else {
            (t * 2.).sin() * 0.012
        };
        tr.translation.y += gait;
        match part.kind {
            HeroMotion::Body => {
                if arena.fighter.dash > 0. {
                    tr.rotation = Quat::from_rotation_x(0.24);
                }
            }
            HeroMotion::Cloak => {
                tr.rotation = Quat::from_rotation_x(if arena.fighter.dash > 0. {
                    -0.75
                } else if moving {
                    -0.24 + (t * 11.).sin() * 0.09
                } else {
                    -0.06
                });
            }
            HeroMotion::Arm(side) => {
                let phase = arena.fighter.attack_phase();
                let (yaw, pitch) = if arena.fighter.parry > 0. {
                    (-side * 0.55, -0.7)
                } else if side > 0. {
                    match phase {
                        AttackPhase::Windup => (0.98, -0.72),
                        AttackPhase::Active => (-0.72, -0.13),
                        AttackPhase::Recovery => (-0.30, 0.14),
                        AttackPhase::Idle => {
                            (0.22, if moving { (t * 11.).sin() * 0.16 } else { 0.0 })
                        }
                    }
                } else {
                    (
                        side * 0.14,
                        if moving { -(t * 11.).sin() * 0.26 } else { 0.0 },
                    )
                };
                tr.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            }
            HeroMotion::Foot(side) => {
                if moving {
                    let step = (t * 11.).sin() * side;
                    tr.translation.z += step * 0.18;
                    tr.translation.y += step.max(0.) * 0.07;
                    tr.rotation = Quat::from_rotation_x(step * 0.22);
                }
            }
        }
    }
    for (m, mut tr, mut v) in &mut motes {
        *v = if i.reduced || run.0.realm == Realm::Hollow {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        tr.translation = m.origin
            + Vec3::new(
                (t * 0.32 + m.phase).sin() * 0.3,
                (t * 0.65 + m.phase).sin() * 0.35,
                (t * 0.4 + m.phase).cos() * 0.3,
            );
    }
}

#[cfg(test)]
mod presentation_tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use echo_rebirth::combat::Action;

    #[test]
    fn reduced_motion_preserves_semantic_attack_pose_without_idle_motion() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .init_state::<GameState>()
            .init_resource::<Time>()
            .init_resource::<Run>()
            .init_resource::<Encounter>()
            .init_resource::<Immersion>()
            .add_systems(Update, motion);
        app.world_mut().resource_mut::<Immersion>().reduced = true;
        app.world_mut().spawn((Wanderer, Transform::default()));
        let origin = Vec3::new(0.34, 0.91, 0.);
        let arm = app
            .world_mut()
            .spawn((
                HeroPart::new(origin, HeroMotion::Arm(1.)),
                Transform::from_translation(origin),
            ))
            .id();
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        let idle = *app.world().get::<Transform>(arm).unwrap();
        app.world_mut()
            .resource_mut::<Encounter>()
            .fighter
            .resolve_input(Some(Action::Light));
        app.update();
        let tell = *app.world().get::<Transform>(arm).unwrap();
        assert_eq!(tell.translation, origin);
        assert_ne!(tell.rotation, idle.rotation);
        app.update();
        assert_eq!(
            app.world().get::<Transform>(arm).unwrap().rotation,
            tell.rotation
        );
    }
}
