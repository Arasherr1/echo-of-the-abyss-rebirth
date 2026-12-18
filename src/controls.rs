//! The only hardware input adapter. Gameplay uses semantic commands and a normalized movement vector.
use crate::game_state::GameState;
use bevy::{
    input::{
        gamepad::{Gamepad, GamepadAxis, GamepadButton},
        touch::Touches,
    },
    prelude::*,
    window::PrimaryWindow,
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Up,
    Down,
    Left,
    Right,
    Dash,
    ShiftRealm,
    Light,
    Heavy,
    Parry,
    Interact,
    Map,
    Journal,
    Retry,
    Menu,
    Back,
    Confirm,
    New,
    Continue,
    MusicLevel,
    EffectsLevel,
    Music,
    Effects,
    Motion,
}
const BINDINGS: &[(Command, &[KeyCode])] = &[
    (Command::Up, &[KeyCode::KeyW, KeyCode::ArrowUp]),
    (Command::Down, &[KeyCode::KeyS, KeyCode::ArrowDown]),
    (Command::Left, &[KeyCode::KeyA, KeyCode::ArrowLeft]),
    (Command::Right, &[KeyCode::KeyD, KeyCode::ArrowRight]),
    (Command::Dash, &[KeyCode::ShiftLeft, KeyCode::ShiftRight]),
    (Command::ShiftRealm, &[KeyCode::Space]),
    (Command::Light, &[KeyCode::KeyJ]),
    (Command::Heavy, &[KeyCode::KeyL]),
    (Command::Parry, &[KeyCode::KeyK]),
    (Command::Interact, &[KeyCode::KeyE]),
    (Command::Map, &[KeyCode::KeyM]),
    (Command::Journal, &[KeyCode::KeyC]),
    (Command::Retry, &[KeyCode::KeyR]),
    (Command::Menu, &[KeyCode::KeyN]),
    (Command::Back, &[KeyCode::Escape]),
    (Command::Confirm, &[KeyCode::Enter]),
    (Command::New, &[KeyCode::Digit1]),
    (Command::Continue, &[KeyCode::Digit2]),
    (Command::MusicLevel, &[KeyCode::Digit3]),
    (Command::EffectsLevel, &[KeyCode::Digit4]),
    (Command::Music, &[KeyCode::F7]),
    (Command::Effects, &[KeyCode::F8]),
    (Command::Motion, &[KeyCode::F9]),
];
#[derive(Resource, Default)]
pub(crate) struct Controls {
    pub movement: Vec2,
    edges: Vec<Command>,
    pub touch_mode: bool,
}
impl Controls {
    pub(crate) fn clear(&mut self) {
        self.clear_edges();
        self.movement = Vec2::ZERO;
    }

    pub(crate) fn clear_edges(&mut self) {
        self.edges.clear();
    }
    pub fn just_pressed(&self, c: Command) -> bool {
        self.edges.contains(&c)
    }
    pub(crate) fn edge(&mut self, c: Command) {
        if !self.edges.contains(&c) {
            self.edges.push(c);
        }
    }
}
#[derive(Component)]
pub(crate) struct TouchPanel;
#[derive(Component)]
pub(crate) struct TouchLabel(usize);
const CELLS: [Command; 8] = [
    Command::Light,
    Command::Heavy,
    Command::Dash,
    Command::ShiftRealm,
    Command::Parry,
    Command::Interact,
    Command::Map,
    Command::Journal,
];
const LABELS: [&str; 8] = [
    "LIGHT", "HEAVY", "DASH", "REALM", "PARRY", "USE", "MAP", "BOOK",
];
pub(crate) fn collect(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    touches: Res<Touches>,
    window: Query<&Window, With<PrimaryWindow>>,
    screen: Res<State<GameState>>,
    mut c: ResMut<Controls>,
) {
    c.clear();
    let Ok(w) = window.single() else {
        return;
    };
    if !w.focused {
        return;
    }
    for &(command, bindings) in BINDINGS {
        if bindings.iter().any(|k| keys.just_pressed(*k)) {
            c.edge(command);
        }
    }
    let held = |command| {
        BINDINGS
            .iter()
            .find(|(x, _)| *x == command)
            .is_some_and(|(_, b)| b.iter().any(|k| keys.pressed(*k)))
    };
    c.movement = Vec2::new(
        held(Command::Right) as u8 as f32 - held(Command::Left) as u8 as f32,
        held(Command::Down) as u8 as f32 - held(Command::Up) as u8 as f32,
    );
    if let Some(pad) = pads.iter().next() {
        let raw = Vec2::new(
            pad.get(GamepadAxis::LeftStickX).unwrap_or(0.),
            -pad.get(GamepadAxis::LeftStickY).unwrap_or(0.),
        );
        if raw.length() > 0.2 {
            c.movement = raw.clamp_length_max(1.);
        }
        let menu = screen.get().menu_open();
        let reading = matches!(
            *screen.get(),
            GameState::Intro | GameState::Journal | GameState::Map
        );
        for (button, command) in [
            (
                GamepadButton::South,
                if menu {
                    Command::Continue
                } else if reading {
                    Command::Confirm
                } else {
                    Command::Light
                },
            ),
            (
                GamepadButton::East,
                if menu || reading {
                    Command::Back
                } else {
                    Command::Dash
                },
            ),
            (
                GamepadButton::West,
                if menu { Command::New } else { Command::Heavy },
            ),
            (GamepadButton::North, Command::Interact),
            (GamepadButton::LeftTrigger, Command::Parry),
            (GamepadButton::RightTrigger, Command::ShiftRealm),
            (GamepadButton::Start, Command::Back),
            (GamepadButton::Select, Command::Map),
            (GamepadButton::DPadUp, Command::Journal),
            (GamepadButton::DPadDown, Command::Retry),
        ] {
            if pad.just_pressed(button) {
                c.edge(command);
            }
        }
    }
    let size = Vec2::new(w.width().max(1.), w.height().max(1.));
    if touches.iter_just_pressed().next().is_some() {
        c.touch_mode = true;
    }
    if cfg!(any(target_os = "android", target_os = "ios")) {
        c.touch_mode = true;
    }
    if !screen.get().menu_open() {
        for touch in touches.iter_just_pressed() {
            let p = touch.position() / size;
            if *screen.get() == GameState::Intro {
                c.edge(if p.x < 0.5 {
                    Command::Back
                } else {
                    Command::Confirm
                });
                continue;
            }
            if *screen.get() == GameState::Journal {
                c.edge(Command::Journal);
                continue;
            }
            if *screen.get() == GameState::Map {
                c.edge(Command::Map);
                continue;
            }
            if screen.get().is_outcome() {
                c.edge(if p.x < 0.5 {
                    Command::Retry
                } else {
                    Command::Back
                });
                continue;
            }
            if p.y > 0.90 && p.x > 0.35 && p.x < 0.52 {
                c.edge(Command::Back);
            }
            if p.y >= 0.68 && p.y < 0.96 && p.x >= 0.56 && p.x < 0.98 {
                let col = ((p.x - 0.56) / 0.105).floor() as usize;
                let row = ((p.y - 0.68) / 0.14).floor() as usize;
                if let Some(command) = CELLS.get(row * 4 + col) {
                    c.edge(*command);
                }
            }
        }
        if *screen.get() == GameState::Playing {
            for touch in touches.iter() {
                let start = touch.start_position() / size;
                if start.x < 0.34 && start.y >= 0.68 {
                    let delta = (touch.position() - touch.start_position()) / size.y;
                    if delta.length() > 0.015 {
                        c.movement = (delta / 0.10).clamp_length_max(1.);
                    }
                    break;
                }
            }
        }
    }
    c.movement = c.movement.clamp_length_max(1.);
}
fn block(c: &mut Commands, x: f32, y: f32, w: f32, h: f32, label: &str, index: usize) {
    c.spawn((
        TouchPanel,
        TouchLabel(index),
        GlobalZIndex(if index >= 10 { 25 } else { 5 }),
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(x),
            top: Val::Percent(y),
            width: Val::Percent(w),
            height: Val::Percent(h),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.047, 0.071, 0.82)),
    ))
    .with_children(|p| {
        p.spawn((
            Text::new(label),
            TextFont {
                font_size: 12.,
                ..default()
            },
            TextColor(Color::srgb(0.91, 0.87, 0.77)),
        ));
    });
}
pub(crate) fn build(c: &mut Commands) {
    block(c, 2., 68., 31., 28., "DRAG TO MOVE", 8);
    for (n, label) in LABELS.iter().enumerate() {
        block(
            c,
            56. + (n % 4) as f32 * 10.5,
            68. + (n / 4) as f32 * 14.,
            10.,
            13.,
            label,
            n,
        );
    }
    block(c, 35., 90., 17., 8., "MENU", 9);
    block(c, 3., 83., 43., 13., "SKIP / RETRY", 10);
    block(c, 54., 83., 43., 13., "CONTINUE / MENU", 11);
}
pub(crate) fn visibility(
    c: Res<Controls>,
    screen: Res<State<GameState>>,
    mut panels: Query<(&TouchLabel, &mut Visibility)>,
) {
    for (label, mut v) in &mut panels {
        let game = *screen.get() == GameState::Playing;
        // Narrative overlays already have z-index 20; these controls are hints, raw touch works independently.
        *v = if c.touch_mode
            && !screen.get().menu_open()
            && ((game && label.0 < 10) || (!game && label.0 >= 10))
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
