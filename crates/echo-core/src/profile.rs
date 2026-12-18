//! Versioned checkpoint and preferences, independent of rendering and platform.
use crate::world::{Expedition, COUNT};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub checkpoint: Option<Expedition>,
    pub music: bool,
    pub effects: bool,
    pub reduced: bool,
    pub music_level: u8,
    pub effects_level: u8,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            checkpoint: None,
            music: true,
            effects: true,
            reduced: false,
            music_level: 70,
            effects_level: 80,
        }
    }
}
fn bits(v: [bool; COUNT]) -> u8 {
    v.iter()
        .enumerate()
        .fold(0, |n, (i, x)| if *x { n | (1 << i) } else { n })
}
fn unpack(n: u8) -> [bool; COUNT] {
    std::array::from_fn(|i| n & (1 << i) != 0)
}
impl Profile {
    pub fn encode(&self) -> String {
        let progress = self.checkpoint.as_ref().map_or("-".to_owned(), |r| {
            format!("{},{},{}", r.current, bits(r.secrets), bits(r.shrines))
        });
        format!(
            "REBIRTH1|{}|{}|{}|{}|{}|{}",
            self.music as u8,
            self.effects as u8,
            self.reduced as u8,
            self.music_level,
            self.effects_level,
            progress
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let fields: Vec<_> = s.trim().split('|').collect();
        if fields.len() != 7 || fields[0] != "REBIRTH1" {
            return None;
        }
        let flag = |x: &str| match x {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        };
        let music = flag(fields[1])?;
        let effects = flag(fields[2])?;
        let reduced = flag(fields[3])?;
        let music_level = fields[4].parse::<u8>().ok()?;
        let effects_level = fields[5].parse::<u8>().ok()?;
        if music_level > 100 || effects_level > 100 {
            return None;
        }
        let checkpoint = if fields[6] == "-" {
            None
        } else {
            let v: Vec<_> = fields[6].split(',').collect();
            if v.len() != 3 {
                return None;
            }
            let current = v[0].parse::<usize>().ok()?;
            let secret = v[1].parse::<u8>().ok()?;
            let shrine = v[2].parse::<u8>().ok()?;
            if current >= COUNT || secret >= 1 << COUNT || shrine >= 1 << COUNT {
                return None;
            }
            let allowed = (1u8 << (current + 1)) - 1;
            if (secret | shrine) & !allowed != 0 {
                return None;
            }
            Some(Expedition {
                current,
                completed: std::array::from_fn(|i| i < current),
                secrets: unpack(secret),
                shrines: unpack(shrine),
            })
        };
        Some(Self {
            checkpoint,
            music,
            effects,
            reduced,
            music_level,
            effects_level,
        })
    }
}
#[derive(Default)]
pub struct Lesson {
    pub step: u8,
}
impl Lesson {
    pub fn observe(&mut self, moved: bool, shifted: bool, dashed: bool, cast: bool, parry: bool) {
        let done = match self.step {
            0 => moved,
            1 => shifted,
            2 => dashed,
            3 => cast,
            4 => parry,
            _ => false,
        };
        if done {
            self.step += 1;
        }
    }
    pub fn hint(&self) -> Option<&'static str> {
        match self.step {
            0 => Some("WASD / arrows — move"),
            1 => Some("SPACE — change reality"),
            2 => Some("SHIFT — dash"),
            3 => Some("J / L — cast an echo"),
            4 => Some("K — prepare a parry"),
            _ => None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_round_trip() {
        let p = Profile::default();
        assert_eq!(Profile::decode(&p.encode()).unwrap().encode(), p.encode());
    }
    #[test]
    fn checkpoint_round_trip() {
        let mut p = Profile::default();
        p.checkpoint = Some(Expedition {
            current: 2,
            completed: [true, true, false],
            secrets: [true, false, true],
            shrines: [false, true, false],
        });
        let q = Profile::decode(&p.encode()).unwrap().checkpoint.unwrap();
        assert_eq!(q.current, 2);
        assert_eq!(q.completed, [true, true, false]);
        assert_eq!(q.secrets, [true, false, true]);
    }
    #[test]
    fn malformed_and_future_data_rejected() {
        for s in [
            "",
            "REBIRTH2|1|1|0|70|80|-",
            "REBIRTH1|2|1|0|70|80|-",
            "REBIRTH1|1|1|0|101|80|-",
            "REBIRTH1|1|1|0|70|80|3,0,0",
            "REBIRTH1|1|1|0|70|80|0,4,0",
        ] {
            assert!(Profile::decode(s).is_none());
        }
    }
    #[test]
    fn lesson_is_ordered_and_optional() {
        let mut l = Lesson::default();
        l.observe(false, true, true, true, true);
        assert_eq!(l.step, 0);
        for _ in 0..5 {
            l.observe(true, true, true, true, true);
        }
        assert_eq!(l.step, 5);
        assert!(l.hint().is_none());
    }
}
