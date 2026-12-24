//! Native/WASM Bevy audio adapter; original synthesized cues.
use crate::{
    encounter::{Encounter, Enemy},
    expedition::WorldState,
    game_state::GameState,
    immersion::Immersion,
    Run, Wanderer,
};
use bevy::{
    audio::{
        AudioSink, AudioSinkPlayback, PlaybackSettings, SpatialAudioSink, SpatialListener, Volume,
    },
    prelude::*,
};
use echo_rebirth::{
    combat::Phase,
    narrative::{self, Sound},
    simulation::Realm,
};
#[derive(Resource)]
pub(crate) struct Clips {
    music: [Handle<AudioSource>; 3],
    effects: [Handle<AudioSource>; 10],
}
#[derive(Component)]
pub(crate) struct Score(usize);
#[derive(Component)]
pub(crate) struct CueLife(f32);
#[derive(Component)]
pub(crate) struct Ears;
// Masters are generated offline from the original core motifs. Embedding
// them makes the packaged native/WASM game independent of asset paths,
// network fetches, Python, and run-time synthesis.
const MASTER_GAIN: f32 = 0.65;
fn master(sound: Sound) -> &'static [u8] {
    use Sound::*;
    match sound {
        Living => include_bytes!("../assets/audio/Living.wav"),
        Hollow => include_bytes!("../assets/audio/Hollow.wav"),
        Tension => include_bytes!("../assets/audio/Tension.wav"),
        Shift => include_bytes!("../assets/audio/Shift.wav"),
        Seal => include_bytes!("../assets/audio/Seal.wav"),
        Memory => include_bytes!("../assets/audio/Memory.wav"),
        Shrine => include_bytes!("../assets/audio/Shrine.wav"),
        Hit => include_bytes!("../assets/audio/Hit.wav"),
        Echo => include_bytes!("../assets/audio/Echo.wav"),
        Parry => include_bytes!("../assets/audio/Parry.wav"),
        Warning => include_bytes!("../assets/audio/Warning.wav"),
        Step => include_bytes!("../assets/audio/Step.wav"),
        Gate => include_bytes!("../assets/audio/Gate.wav"),
    }
}
fn clip(sound: Sound) -> Vec<u8> {
    let packaged = master(sound);
    // Retain contributor-only desktop audition. Invalid and missing
    // replacements fall back to the checked-in master rather than silence.
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    if let Some(dir) = std::env::var_os("ECHO_AUDIO_DIR") {
        let path = std::path::PathBuf::from(dir).join(format!("{sound:?}.wav"));
        if let Ok(bytes) = std::fs::read(&path) {
            if bytes.len() == packaged.len() && bytes[..44] == packaged[..44] {
                return bytes;
            }
        }
        warn!("Using bundled audio instead of {}", path.display());
    }
    packaged.to_vec()
}
pub(crate) fn setup(mut c: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let mut load = |s| {
        assets.add(AudioSource {
            bytes: clip(s).into(),
        })
    };
    let music = [Sound::Living, Sound::Hollow, Sound::Tension].map(&mut load);
    let effects = [
        Sound::Shift,
        Sound::Seal,
        Sound::Memory,
        Sound::Shrine,
        Sound::Hit,
        Sound::Echo,
        Sound::Parry,
        Sound::Warning,
        Sound::Step,
        Sound::Gate,
    ]
    .map(&mut load);
    c.insert_resource(Clips { music, effects });
    c.spawn((Ears, SpatialListener::new(0.8), Transform::default()));
}
#[derive(Default)]
pub(crate) struct Last {
    started: bool,
    realm: Option<Realm>,
    region: usize,
    seals: [bool; 2],
    memory: bool,
    shrine: bool,
    health: f32,
    remaining: usize,
    effect: bool,
    dash: bool,
    parry: bool,
    finished: bool,
    tells: [bool; 3],
    pos: Option<Vec3>,
    step: f32,
    gain: [f32; 3],
}
fn cue(c: &mut Commands, clips: &Clips, index: usize, pos: Vec3, volume: f32) {
    c.spawn((
        AudioPlayer::new(clips.effects[index].clone()),
        PlaybackSettings::DESPAWN
            .with_volume(Volume::Linear(volume * MASTER_GAIN))
            .with_spatial(true),
        Transform::from_translation(pos),
        CueLife(2.0),
    ));
}
pub(crate) fn update(
    mut c: Commands,
    time: Res<Time>,
    i: Res<Immersion>,
    front: Res<crate::front::Front>,
    run: Res<Run>,
    world: Res<WorldState>,
    arena: Res<Encounter>,
    screen: Res<State<GameState>>,
    clips: Res<Clips>,
    hero: Query<&Transform, With<Wanderer>>,
    enemies: Query<(&Enemy, &Transform)>,
    mut ears: Query<&mut Transform, (With<Ears>, Without<Wanderer>, Without<Enemy>)>,
    mut score: Query<(&Score, &mut AudioSink)>,
    mut effects: Query<(Entity, &mut CueLife, Option<&mut SpatialAudioSink>)>,
    mut last: Local<Last>,
) {
    let Ok(h) = hero.single() else {
        return;
    };
    let p = h.translation;
    let dt = time.delta_secs().min(0.1);
    for mut ear in &mut ears {
        ear.translation = p;
    }
    // Also remove cues on machines without an audio device, and mute active effects immediately.
    for (e, mut life, sink) in &mut effects {
        life.0 -= dt;
        if !i.sfx {
            if let Some(mut s) = sink {
                s.set_volume(Volume::Linear(0.));
            }
        }
        if life.0 <= 0. {
            c.entity(e).despawn();
        }
    }
    if !last.started && !screen.get().has_expedition() {
        return;
    }
    let region = world.route.current;
    let memory = world.route.secrets[region];
    let shrine = world.route.shrines[region];
    let quiet = *screen.get() != GameState::Playing;
    let danger = arena
        .foes
        .iter()
        .any(|f| f.alive() && f.realm == run.0.realm && matches!(f.phase, Phase::Tell(_)));
    let target = narrative::mix(run.0.realm, danger, quiet, i.music)
        .map(|v| v * MASTER_GAIN * front.profile.music_level as f32 / 100.);
    if !last.started {
        for (n, h) in clips.music.iter().enumerate() {
            c.spawn((
                Score(n),
                AudioPlayer::new(h.clone()),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
            ));
        }
    }
    for n in 0..3 {
        last.gain[n] += (target[n] - last.gain[n]) * (dt * 3.).min(1.);
    }
    for (layer, mut sink) in &mut score {
        sink.set_volume(Volume::Linear(if i.music {
            last.gain[layer.0]
        } else {
            0.
        }));
    }
    let effect = arena.fighter.effect > 0.;
    let dash = arena.fighter.dash > 0.;
    let parry = arena.fighter.parry > 0.;
    let reset = last.region != region
        || !last.started
        || run
            .0
            .seals
            .iter()
            .zip(last.seals)
            .any(|(now, old)| !*now && old);
    if last.started && i.sfx && (!quiet || screen.get().is_outcome()) {
        let gain = front.profile.effects_level as f32 / 100.;
        if !reset && last.realm != Some(run.0.realm) {
            cue(&mut c, &clips, 0, p, 0.46 * gain);
        }
        if !reset
            && run
                .0
                .seals
                .iter()
                .zip(last.seals)
                .any(|(now, old)| *now && !old)
        {
            cue(&mut c, &clips, 1, p, 0.5 * gain);
        }
        if !reset && memory && !last.memory {
            cue(&mut c, &clips, 2, p, 0.5 * gain);
        }
        if !reset && shrine && !last.shrine {
            cue(&mut c, &clips, 3, p, 0.45 * gain);
        }
        if !reset && run.0.health < last.health {
            cue(&mut c, &clips, 4, p, 0.42 * gain);
        }
        if !quiet && ((effect && !last.effect) || (dash && !last.dash)) {
            cue(&mut c, &clips, 5, p, 0.35 * gain);
        }
        if !quiet && parry && !last.parry {
            cue(&mut c, &clips, 6, p, 0.3 * gain);
        }
        if last.region != region || *screen.get() == GameState::Victory && !last.finished {
            cue(&mut c, &clips, 9, p, 0.45 * gain);
        }
        if !quiet {
            for (enemy, t) in &enemies {
                let n = enemy.0;
                let f = &arena.foes[n];
                let tell = f.alive() && f.realm == run.0.realm && matches!(f.phase, Phase::Tell(_));
                if tell && !last.tells[n] {
                    cue(&mut c, &clips, 7, t.translation, 0.5 * gain);
                }
                last.tells[n] = tell;
            }
            last.step = (last.step - dt).max(0.);
            if !reset
                && last
                    .pos
                    .map_or(false, |old| old.distance(p) > 0.005 && old.distance(p) < 1.)
                && last.step == 0.
            {
                cue(&mut c, &clips, 8, p, 0.18 * gain);
                last.step = 0.34;
            }
        }
    }
    if quiet || reset {
        last.tells = [false; 3];
        last.step = 0.;
    }
    last.started = true;
    last.realm = Some(run.0.realm);
    last.region = region;
    last.memory = memory;
    last.shrine = shrine;
    last.health = run.0.health;
    last.remaining = arena.remaining();
    last.seals = run.0.seals;
    last.effect = effect;
    last.dash = dash;
    last.parry = parry;
    last.finished = screen.get().is_outcome();
    last.pos = Some(p);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_wav_masters_match_core_layout_and_peak_budget() {
        for sound in [
            Sound::Living,
            Sound::Hollow,
            Sound::Tension,
            Sound::Shift,
            Sound::Seal,
            Sound::Memory,
            Sound::Shrine,
            Sound::Hit,
            Sound::Echo,
            Sound::Parry,
            Sound::Warning,
            Sound::Step,
            Sound::Gate,
        ] {
            let original = narrative::wav(sound);
            let mastered = master(sound);
            assert_eq!(mastered.len(), original.len(), "{sound:?} duration");
            assert_eq!(&mastered[..44], &original[..44], "{sound:?} header");
            let peak = mastered[44..]
                .chunks_exact(2)
                .map(|pair| i16::from_le_bytes([pair[0], pair[1]]).unsigned_abs())
                .max()
                .unwrap();
            assert!((23000..=23200).contains(&peak), "{sound:?} peak {peak}");
            assert_eq!(&mastered[44..46], &[0, 0], "{sound:?} starts at zero");
            assert_eq!(
                &mastered[mastered.len() - 2..],
                &[0, 0],
                "{sound:?} ends at zero"
            );
        }
    }
}
