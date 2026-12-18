//! Engine-independent narrative, adaptive score and original PCM synthesis.
use crate::simulation::Realm;
pub const INTRO:[(&str,&str);3]=[
    ("I / THE FRACTURE","Once, the world kept every memory in a single bell. When it rang for the last time, reality split."),
    ("II / THE WANDERER","You wake beneath a mask that remembers someone you cannot name. One half of your soul still wanders the Hollow."),
    ("III / THE PROMISE","Recover the seals. Listen to what the dead have left behind. At the northern gate, choose to remember."),
];
pub const MEMORIES: [(&str, &str); 3] = [
    (
        "The gardener",
        "I planted the roots around the bell, hoping something living would remember us.",
    ),
    (
        "The keeper",
        "We did not drown in the flood. We drowned in the silence after the bell.",
    ),
    (
        "The astronomer",
        "The stars were never distant. They were the missing pieces of our own sky.",
    ),
];
#[derive(Debug, Clone, Default)]
pub struct Story {
    pub page: usize,
    pub started: bool,
    pub journal: bool,
}
impl Story {
    pub fn advance(&mut self) {
        if self.started {
            return;
        }
        if self.page + 1 >= INTRO.len() {
            self.skip();
        } else {
            self.page += 1;
        }
    }
    pub fn skip(&mut self) {
        self.started = true;
        self.journal = false;
    }
    pub fn toggle_journal(&mut self) {
        if self.started {
            self.journal = !self.journal;
        }
    }
    pub fn playing(&self) -> bool {
        self.started && !self.journal
    }
}
pub fn ending(memories: usize) -> &'static str {
    match memories {
        0 => "The gate opens. The forgotten names still wait beyond it.",
        1 | 2 => "The gate opens. Some voices travel with you; others still wait.",
        _ => "The gate opens. Every recovered voice becomes part of your own.",
    }
}
/// Music layers: Living, Hollow and tension. Bounded and independently adjustable.
pub fn mix(realm: Realm, danger: bool, quiet: bool, enabled: bool) -> [f32; 3] {
    if !enabled {
        return [0.; 3];
    }
    let k = if quiet { 0.35 } else { 1. };
    [
        if realm == Realm::Living { 0.42 * k } else { 0. },
        if realm == Realm::Hollow { 0.42 * k } else { 0. },
        if danger && !quiet { 0.26 } else { 0. },
    ]
}
#[derive(Clone, Copy, Debug)]
pub enum Sound {
    Living,
    Hollow,
    Tension,
    Shift,
    Seal,
    Memory,
    Shrine,
    Hit,
    Echo,
    Parry,
    Warning,
    Step,
    Gate,
}
const RATE: u32 = 22050;
fn tone(f: f32, t: f32) -> f32 {
    (std::f32::consts::TAU * f * t).sin()
}
/// Mono PCM16 RIFF, generated from original simple motifs; no third-party samples.
pub fn wav(sound: Sound) -> Vec<u8> {
    use Sound::*;
    let duration = match sound {
        Living | Hollow | Tension => 8.,
        Step => 0.13,
        Hit => 0.24,
        Echo => 0.24,
        Warning => 0.42,
        Parry => 0.32,
        Shift => 0.55,
        _ => 0.9,
    };
    let n = (duration * RATE as f32) as u32;
    let size = n * 2;
    let mut out = Vec::with_capacity(size as usize + 44);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for i in 0..n {
        let t = i as f32 / RATE as f32;
        let fade = (t / 0.025).min(1.) * ((duration - t) / 0.045).clamp(0., 1.);
        let v = match sound {
            Living => {
                0.18 * tone(55., t)
                    + 0.12 * tone(82.5, t)
                    + 0.10 * tone(110., t)
                    + 0.045 * tone(165., t) * (0.5 + 0.5 * tone(0.25, t))
            }
            Hollow => {
                0.18 * tone(41.25, t)
                    + 0.10 * tone(55., t)
                    + 0.09 * tone(61.875, t)
                    + 0.04 * tone(123.75, t) * (0.5 + 0.5 * tone(0.375, t))
            }
            Tension => {
                0.21 * tone(82.5, t) * (0.5 + 0.5 * tone(1.5, t)).powi(3)
                    + 0.08 * tone(165., t) * (0.5 + 0.5 * tone(0.75, t))
            }
            Shift => 0.35 * tone(110. + 220. * t, t) * (-4. * t).exp(),
            Seal => 0.23 * (tone(440., t) + 0.5 * tone(660., t)) * (-3. * t).exp(),
            Memory => {
                0.22 * (tone(330., t) + 0.5 * tone(495., t) + 0.25 * tone(660., t))
                    * (-2.5 * t).exp()
            }
            Shrine => {
                0.2 * (tone(220., t) + tone(330., t) + 0.35 * tone(440., t)) * (-3. * t).exp()
            }
            Hit => 0.38 * tone(65. + 55. * t, t) * (-12. * t).exp(),
            Echo => 0.25 * tone(380. - 190. * t, t) * (-8. * t).exp(),
            Parry => 0.3 * (tone(660., t) + 0.25 * tone(990., t)) * (-7. * t).exp(),
            Warning => 0.20 * tone(150., t) * (0.55 + 0.45 * tone(8., t)),
            Step => 0.22 * tone(72., t) * (-22. * t).exp(),
            Gate => {
                0.20 * (tone(110., t) + 0.5 * tone(165., t) + 0.25 * tone(220., t))
                    * (-2. * t).exp()
            }
        };
        let sample = (v * fade * 32767.).clamp(-32767., 32767.) as i16;
        out.extend(sample.to_le_bytes());
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intro_requires_three_advances() {
        let mut s = Story::default();
        assert!(!s.playing());
        s.advance();
        s.advance();
        assert!(!s.playing());
        s.advance();
        assert!(s.playing());
    }
    #[test]
    fn skip_and_journal_are_consistent() {
        let mut s = Story::default();
        s.toggle_journal();
        assert!(!s.journal);
        s.skip();
        s.toggle_journal();
        assert!(!s.playing());
        s.toggle_journal();
        assert!(s.playing());
    }
    #[test]
    fn endings_reflect_discovery() {
        assert_ne!(ending(0), ending(2));
        assert_ne!(ending(2), ending(3));
        assert_eq!(ending(3), ending(9));
    }
    #[test]
    fn mix_respects_realm_and_mute() {
        assert_eq!(mix(Realm::Living, false, false, true), [0.42, 0., 0.]);
        assert_eq!(mix(Realm::Hollow, true, false, true), [0., 0.42, 0.26]);
        assert_eq!(mix(Realm::Hollow, true, false, false), [0.; 3]);
    }
    #[test]
    fn quiet_mix_removes_tension() {
        let v = mix(Realm::Living, true, true, true);
        assert!(v[0] < 0.42);
        assert_eq!(v[2], 0.);
    }
    #[test]
    fn generated_pcm_headers_and_payload_are_valid() {
        for s in [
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
            let b = wav(s);
            assert_eq!(&b[..4], b"RIFF");
            assert_eq!(&b[8..12], b"WAVE");
            assert_eq!(&b[36..40], b"data");
            assert_eq!(
                u32::from_le_bytes(b[40..44].try_into().unwrap()) as usize,
                b.len() - 44
            );
            assert!(b[44..].iter().any(|x| *x != 0));
        }
    }
}
