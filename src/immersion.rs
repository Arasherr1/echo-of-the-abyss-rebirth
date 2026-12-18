//! Narrative UI and presentation motion. Gameplay pauses while reading.
use crate::controls::{Command as Input, Controls};
use crate::{encounter::Encounter, expedition::WorldState, hud::HudStatus, Run, Wanderer};
use bevy::prelude::*;
use echo_rebirth::{
    narrative::{Story, INTRO, MEMORIES},
    simulation::Realm,
};
#[derive(Resource)]
pub(crate) struct Immersion {
    pub story: Story,
    pub music: bool,
    pub sfx: bool,
    pub reduced: bool,
    pub block_frame: bool,
}
impl Default for Immersion {
    fn default() -> Self {
        Self {
            story: Story::default(),
            music: true,
            sfx: true,
            reduced: false,
            block_frame: false,
        }
    }
}
pub(crate) fn playing(i: Res<Immersion>, front: Res<crate::front::Front>) -> bool {
    i.story.playing() && !i.block_frame && !front.menu && !front.block
}
pub(crate) fn input(
    keys: Res<Controls>,
    world: Res<WorldState>,
    status: Res<HudStatus>,
    mut i: ResMut<Immersion>,
    front: Res<crate::front::Front>,
) {
    i.block_frame = false;
    if front.menu || front.block {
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
    if !i.story.started {
        if keys.just_pressed(Input::Back) {
            i.story.skip();
            i.block_frame = true;
        } else if keys.just_pressed(Input::Confirm) {
            i.story.advance();
            i.block_frame = true;
        }
    } else if (keys.just_pressed(Input::Journal)
        || i.story.journal && keys.just_pressed(Input::Back))
        && !world.map_open
        && !status.finished
    {
        i.story.toggle_journal();
        i.block_frame = true;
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
    pub index: usize,
}
#[derive(Component)]
pub(crate) struct Mote {
    pub origin: Vec3,
    pub phase: f32,
}
pub(crate) fn build(c: &mut Commands) {
    let ivory = Color::srgb(0.91, 0.87, 0.77);
    let gold = Color::srgb(0.77, 0.65, 0.45);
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
        BackgroundColor(Color::srgba(0.035, 0.047, 0.071, 0.97)),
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
                    font_size: FontSize::Px(16.),
                    ..default()
                },
                TextColor(gold),
            ));
            p.spawn((
                StoryTitle,
                Text::new(INTRO[0].0),
                TextFont {
                    font_size: FontSize::Px(34.),
                    ..default()
                },
                TextColor(ivory),
            ));
            p.spawn((
                StoryBody,
                Text::new(INTRO[0].1),
                TextFont {
                    font_size: FontSize::Px(22.),
                    ..default()
                },
                TextColor(ivory),
            ));
            p.spawn((
                StoryHint,
                Text::new("ENTER / tap right  Continue  |  ESC / tap left  Skip"),
                TextFont {
                    font_size: FontSize::Px(15.),
                    ..default()
                },
                TextColor(gold),
            ));
        });
    });
    c.spawn((
        AudioHint,
        Text::new("F7 Music / F8 Effects / F9 Reduced motion"),
        TextFont {
            font_size: FontSize::Px(12.),
            ..default()
        },
        TextColor(ivory),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(20.),
            bottom: Val::Px(20.),
            padding: UiRect::all(Val::Px(9.)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.035, 0.047, 0.071)),
    ));
}
pub(crate) fn text(
    i: Res<Immersion>,
    world: Res<WorldState>,
    mut panel: Query<&mut Visibility, With<StoryPanel>>,
    mut labels: Query<(
        &mut Text,
        Option<&StoryTitle>,
        Option<&StoryBody>,
        Option<&StoryHint>,
        Option<&AudioHint>,
    )>,
) {
    for mut v in &mut panel {
        *v = if i.story.playing() {
            Visibility::Hidden
        } else {
            Visibility::Visible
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
            if i.story.journal {
                "THE BOOK OF ECHOES".into()
            } else {
                INTRO[i.story.page].0.into()
            }
        } else if body.is_some() {
            if i.story.journal {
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
                INTRO[i.story.page].1.into()
            }
        } else if hint.is_some() {
            if i.story.journal {
                "C / ESC / tap  Close journal".into()
            } else {
                format!(
                    "{} / {}   ENTER  Continue   |   ESC  Skip",
                    i.story.page + 1,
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
    front: Res<crate::front::Front>,
    world: Res<WorldState>,
    status: Res<HudStatus>,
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
    let active = !front.menu && i.story.playing() && !world.map_open && !status.finished;
    if active && !i.reduced {
        *clock += time.delta_secs().min(0.05);
    }
    let t = *clock;
    for (part, mut tr) in &mut parts {
        tr.translation = part.base;
        tr.rotation = Quat::IDENTITY;
        if i.reduced || !active {
            continue;
        }
        let gait = if moving {
            (t * 11.).sin() * 0.055
        } else {
            (t * 2.).sin() * 0.012
        };
        tr.translation.y += gait;
        if part.index == 5 {
            tr.rotation = Quat::from_rotation_x(if arena.fighter.dash > 0. {
                -0.5
            } else {
                (t * 5.).sin() * 0.08
            });
        }
        if part.index == 6 || part.index == 7 {
            tr.rotation = Quat::from_rotation_z(if arena.fighter.effect > 0. {
                0.36 * (t * 12.).sin()
            } else if arena.fighter.parry > 0. {
                0.22
            } else {
                0.
            });
        }
        if part.index >= 8 {
            tr.translation.z += if moving {
                (t * 11. + part.index as f32 * std::f32::consts::PI).sin() * 0.12
            } else {
                0.
            };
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
