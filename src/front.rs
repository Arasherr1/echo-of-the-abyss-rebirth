//! Title, pause, settings and checkpoint lifecycle.
use crate::controls::{Command as Input, Controls};
use crate::{
    encounter::Encounter, expedition::WorldState, hud::HudStatus, immersion::Immersion, Run,
    Wanderer,
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{observe, Activate, Button},
};
use echo_rebirth::{
    narrative::Story,
    profile::{Lesson, Profile},
    simulation::Realm,
};
#[cfg(target_arch = "wasm32")]
const STORAGE_KEY: &str = "echo-rebirth-profile-v1";
#[cfg(not(target_arch = "wasm32"))]
fn path() -> Option<std::path::PathBuf> {
    // Native launchers can inject their OS-provided private app data directory.
    if let Some(base) = std::env::var_os("ECHO_DATA_DIR")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return Some(base.join("profile-v1.txt"));
    }
    #[cfg(target_os = "android")]
    {
        return bevy::winit::ANDROID_APP
            .get()?
            .internal_data_path()
            .map(|p| p.join("echo-rebirth/profile-v1.txt"));
    }
    #[cfg(target_os = "ios")]
    {
        return std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .map(|p| p.join("Library/Application Support/Echo Rebirth/profile-v1.txt"));
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
        })?;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        Some(base.join("echo-rebirth").join("profile-v1.txt"))
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn load() -> Option<String> {
    std::fs::read_to_string(path()?).ok()
}
#[cfg(not(target_arch = "wasm32"))]
fn store(s: &str) -> bool {
    let Some(p) = path() else {
        return false;
    };
    let Some(parent) = p.parent() else {
        return false;
    };
    if std::fs::create_dir_all(parent).is_err() {
        return false;
    }
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, s).is_ok() && std::fs::rename(tmp, p).is_ok()
}
#[cfg(target_arch = "wasm32")]
fn load() -> Option<String> {
    web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(STORAGE_KEY)
        .ok()?
}
#[cfg(target_arch = "wasm32")]
fn store(s: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .map_or(false, |st| st.set_item(STORAGE_KEY, s).is_ok())
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Request {
    New,
    Continue,
}
#[derive(Resource)]
pub(crate) struct Front {
    pub profile: Profile,
    pub menu: bool,
    pub in_run: bool,
    pub block: bool,
    pub request: Option<Request>,
    confirm: bool,
    pub lesson: Lesson,
    pub message: &'static str,
    last: Profile,
    dirty: bool,
    retry_in: f32,
}
impl Default for Front {
    fn default() -> Self {
        let raw = load();
        let parsed = raw.as_deref().and_then(Profile::decode);
        let message = if raw.is_some() && parsed.is_none() {
            "Invalid checkpoint ignored"
        } else {
            ""
        };
        let profile = parsed.unwrap_or_default();
        let last = profile.clone();
        Self {
            profile,
            menu: true,
            in_run: false,
            block: false,
            request: None,
            confirm: false,
            lesson: Lesson::default(),
            message,
            last,
            dirty: false,
            retry_in: 0.,
        }
    }
}
#[derive(Component)]
pub(crate) struct Menu;
#[derive(Component)]
pub(crate) struct MenuLine;
#[derive(Component)]
pub(crate) struct Hint;
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    New,
    Continue,
    Music,
    Effects,
    Motion,
    MusicLevel,
    EffectsLevel,
}
pub(crate) fn apply_initial(front: Res<Front>, mut i: ResMut<Immersion>) {
    i.music = front.profile.music;
    i.sfx = front.profile.effects;
    i.reduced = front.profile.reduced;
}
#[derive(Resource, Default)]
pub(crate) struct MenuActivation(Option<Choice>);

pub(crate) fn input(
    keys: Res<Controls>,
    mut front: ResMut<Front>,
    mut i: ResMut<Immersion>,
    world: Res<WorldState>,
    status: Res<HudStatus>,
    mut activation: ResMut<MenuActivation>,
) {
    front.block = false;
    let click = activation.0.take();
    if !front.menu {
        if i.story.playing()
            && !world.map_open
            && (keys.just_pressed(Input::Back) || keys.just_pressed(Input::Menu))
        {
            front.menu = true;
            front.block = true;
            front.confirm = false;
        }
        return;
    }
    let choice = click.or_else(|| {
        if keys.just_pressed(Input::New) {
            Some(Choice::New)
        } else if keys.just_pressed(Input::Continue) || keys.just_pressed(Input::Confirm) {
            Some(Choice::Continue)
        } else if keys.just_pressed(Input::Music) {
            Some(Choice::Music)
        } else if keys.just_pressed(Input::Effects) {
            Some(Choice::Effects)
        } else if keys.just_pressed(Input::Motion) {
            Some(Choice::Motion)
        } else if keys.just_pressed(Input::MusicLevel) {
            Some(Choice::MusicLevel)
        } else if keys.just_pressed(Input::EffectsLevel) {
            Some(Choice::EffectsLevel)
        } else {
            None
        }
    });
    if keys.just_pressed(Input::Back) && front.in_run && !status.finished {
        front.menu = false;
        front.block = true;
        front.confirm = false;
        return;
    }
    match choice {
        Some(Choice::New) => {
            if (front.profile.checkpoint.is_some() || front.in_run) && !front.confirm {
                front.confirm = true;
                front.message = "Choose New Journey again to replace the checkpoint";
                return;
            }
            front.request = Some(Request::New);
            front.in_run = true;
            front.menu = false;
            front.block = true;
            front.confirm = false;
            front.lesson = Lesson::default();
            i.story = Story::default();
        }
        Some(Choice::Continue) => {
            if front.in_run && !status.finished {
                front.menu = false;
                front.block = true;
            } else if front.profile.checkpoint.is_some() {
                front.request = Some(Request::Continue);
                front.in_run = true;
                front.menu = false;
                front.block = true;
                front.lesson.step = 5;
                i.story.skip();
            } else {
                front.message = "No checkpoint yet. Choose New Journey.";
            }
            front.confirm = false;
        }
        Some(Choice::Music) => i.music = !i.music,
        Some(Choice::Effects) => i.sfx = !i.sfx,
        Some(Choice::Motion) => i.reduced = !i.reduced,
        Some(Choice::MusicLevel) => {
            front.profile.music_level = (front.profile.music_level + 10) % 110
        }
        Some(Choice::EffectsLevel) => {
            front.profile.effects_level = (front.profile.effects_level + 10) % 110
        }
        None => {}
    }
}
pub(crate) fn save(
    mut front: ResMut<Front>,
    time: Res<Time>,
    i: Res<Immersion>,
    world: Res<WorldState>,
    run: Res<Run>,
    status: Res<HudStatus>,
) {
    front.profile.music = i.music;
    front.profile.effects = i.sfx;
    front.profile.reduced = i.reduced;
    if front.in_run && i.story.started && front.request.is_none() && !world.dirty {
        let desired = if status.finished && run.0.health > 0. {
            None
        } else {
            Some(&world.route)
        };
        if front.profile.checkpoint.as_ref() != desired {
            front.profile.checkpoint = desired.cloned();
        }
    }
    front.dirty = front.profile != front.last;
    if !front.dirty {
        return;
    }
    front.retry_in = (front.retry_in - time.delta_secs()).max(0.);
    if front.retry_in > 0. {
        return;
    }
    let encoded = front.profile.encode();
    if store(&encoded) {
        front.last = front.profile.clone();
        front.dirty = false;
        front.message = "Checkpoint / settings saved";
    } else {
        front.message = "Storage unavailable — retrying; progress currently session-only";
        front.retry_in = 5.;
    }
}
pub(crate) fn build(c: &mut Commands) {
    let ivory = Color::srgb(0.91, 0.87, 0.77);
    let gold = Color::srgb(0.77, 0.65, 0.45);
    c.spawn((
        Menu,
        GlobalZIndex(30),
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
        BackgroundColor(Color::srgb(0.035, 0.047, 0.071)),
    ))
    .with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(88.),
            max_width: Val::Px(590.),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.),
            padding: UiRect::all(Val::Px(16.)),
            ..default()
        })
        .with_children(|p| {
            p.spawn((
                Text::new("ECHO OF THE ABYSS"),
                TextFont {
                    font_size: FontSize::Px(36.),
                    ..default()
                },
                TextColor(ivory),
            ));
            p.spawn((
                Text::new("R E B I R T H  /  VERTICAL SLICE"),
                TextFont {
                    font_size: FontSize::Px(15.),
                    ..default()
                },
                TextColor(gold),
            ));
            for (choice, label) in [
                (Choice::New, "1  New Journey"),
                (Choice::Continue, "2  Continue / Resume"),
                (Choice::Music, "F7  Music"),
                (Choice::Effects, "F8  Sound Effects"),
                (Choice::Motion, "F9  Reduced Motion"),
                (Choice::MusicLevel, "3  Music Level"),
                (Choice::EffectsLevel, "4  Effects Level"),
            ] {
                p.spawn((
                    choice,
                    Button,
                    Hovered::default(),
                    observe(
                        move |_: On<Activate>, mut pending: ResMut<MenuActivation>| {
                            pending.0 = Some(choice);
                        },
                    ),
                    Node {
                        min_height: Val::Px(44.),
                        padding: UiRect::axes(Val::Px(14.), Val::Px(8.)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.11, 0.15, 0.18)),
                ))
                .with_children(|p| {
                    p.spawn((
                        choice,
                        Text::new(label),
                        TextFont {
                            font_size: FontSize::Px(17.),
                            ..default()
                        },
                        TextColor(ivory),
                    ));
                });
            }
            p.spawn((
                MenuLine,
                Text::new("Two worlds. One broken soul."),
                TextFont {
                    font_size: FontSize::Px(14.),
                    ..default()
                },
                TextColor(gold),
            ));
        });
    });
    c.spawn((
        Hint,
        GlobalZIndex(3),
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(15.),
            ..default()
        },
        TextColor(ivory),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.),
            right: Val::Px(16.),
            padding: UiRect::all(Val::Px(10.)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.035, 0.047, 0.071, 0.94)),
        Visibility::Hidden,
    ));
}
pub(crate) fn ui(
    front: Res<Front>,
    i: Res<Immersion>,
    world: Res<WorldState>,
    status: Res<HudStatus>,
    mut panels: Query<&mut Visibility, (With<Menu>, Without<Hint>)>,
    mut hints: Query<&mut Visibility, (With<Hint>, Without<Menu>)>,
    mut labels: Query<(&mut Text, Option<&Choice>, Option<&MenuLine>, Option<&Hint>)>,
    mut buttons: Query<(&Choice, &Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
) {
    for mut v in &mut panels {
        *v = if front.menu {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let hint = front.lesson.hint();
    for mut v in &mut hints {
        *v = if !front.menu
            && i.story.playing()
            && !world.map_open
            && !status.finished
            && world.route.current == 0
            && hint.is_some()
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for (mut t, c, line, h) in &mut labels {
        let s = if h.is_some() {
            format!(
                "LEARN {} / 5\n{}",
                front.lesson.step.min(5),
                hint.unwrap_or("")
            )
        } else if line.is_some() {
            format!(
                "{}\n{}",
                if front.profile.checkpoint.is_some() {
                    "Checkpoint available (region entry)"
                } else {
                    "No saved expedition"
                },
                front.message
            )
        } else if let Some(c) = c {
            match c {
                Choice::New => {
                    if front.confirm {
                        "1  Confirm New Journey".into()
                    } else {
                        "1  New Journey".into()
                    }
                }
                Choice::Continue => {
                    if front.in_run && !status.finished {
                        "2  Resume".into()
                    } else if let Some(p) = &front.profile.checkpoint {
                        format!("2  Continue — {}", p.region().name)
                    } else {
                        "2  Continue — unavailable".into()
                    }
                }
                Choice::Music => format!("F7  Music  {}", if i.music { "ON" } else { "OFF" }),
                Choice::Effects => format!("F8  Effects  {}", if i.sfx { "ON" } else { "OFF" }),
                Choice::Motion => format!("F9  Motion  {}", if i.reduced { "LOW" } else { "FULL" }),
                Choice::MusicLevel => format!("3  Music volume  {}%", front.profile.music_level),
                Choice::EffectsLevel => {
                    format!("4  Effects volume  {}%", front.profile.effects_level)
                }
            }
        } else {
            continue;
        };
        if t.0 != s {
            t.0 = s;
        }
    }
    for (c, hovered, pressed, mut bg) in &mut buttons {
        let next = if *c == Choice::Continue && !front.in_run && front.profile.checkpoint.is_none()
        {
            Color::srgb(0.07, 0.09, 0.11)
        } else if hovered.get() || pressed {
            Color::srgb(0.24, 0.27, 0.28)
        } else {
            Color::srgb(0.11, 0.15, 0.18)
        };
        if bg.0 != next {
            bg.0 = next;
        }
    }
}
pub(crate) fn lesson(
    front: &mut Front,
    moved: bool,
    shifted: bool,
    dashed: bool,
    cast: bool,
    parry: bool,
) {
    if !front.menu {
        front.lesson.observe(moved, shifted, dashed, cast, parry);
    }
}
pub(crate) fn training(
    mut front: ResMut<Front>,
    i: Res<Immersion>,
    world: Res<WorldState>,
    run: Res<Run>,
    arena: Res<Encounter>,
    status: Res<HudStatus>,
    hero: Query<&Transform, With<Wanderer>>,
    mut prior: Local<Option<(Vec3, Realm)>>,
) {
    let Ok(t) = hero.single() else {
        return;
    };
    let p = t.translation;
    let (moved, shifted) = prior.map_or((false, false), |(old, r)| {
        (
            old.distance(p) > 0.005 && old.distance(p) < 1.,
            r != run.0.realm,
        )
    });
    *prior = Some((p, run.0.realm));
    if !i.story.playing()
        || world.map_open
        || status.finished
        || world.route.current != 0
        || front.block
        || front.request.is_some()
    {
        return;
    }
    lesson(
        &mut front,
        moved,
        shifted,
        arena.fighter.dash > 0.,
        arena.fighter.effect > 0.,
        arena.fighter.parry > 0.,
    );
}
