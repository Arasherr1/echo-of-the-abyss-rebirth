//! Offline Python owns a trial. Immutable snapshots prevent accidental state edits.
use echo_core::{
    battle::{Battle, Point, FIXED_DT},
    combat::{Action, Kind, Phase},
    narrative::{self, Sound},
    simulation::Journey as Run,
    world::{Region, REGIONS},
};
use pyo3::{
    exceptions::PyValueError,
    prelude::*,
    types::{PyBytes, PyDict},
};

#[pyclass(frozen, get_all, module = "echo_py")]
struct Journey {
    health: f32,
    energy: f32,
    realm: String,
    seals: [bool; 2],
}
#[pyclass(frozen, get_all, module = "echo_py")]
struct Fighter {
    stamina: f32,
    combo: u8,
    recovery: f32,
    dash: f32,
    parry: f32,
    invulnerable: f32,
    phase: String,
    position: Point,
    facing: Point,
}
#[pyclass(frozen, get_all, module = "echo_py")]
struct Foe {
    kind: String,
    realm: String,
    hp: f32,
    max_hp: f32,
    stage: u8,
    position: Option<Point>,
    phase: &'static str,
    remaining: f32,
    reach: f32,
}

fn lookup(index: usize) -> PyResult<&'static Region> {
    REGIONS
        .get(index)
        .ok_or_else(|| PyValueError::new_err("unknown region"))
}

#[pyfunction]
fn region(py: Python<'_>, index: usize) -> PyResult<Bound<'_, PyDict>> {
    let r = lookup(index)?;
    let out = PyDict::new(py);
    out.set_item("name", r.name)?;
    out.set_item("lore", r.lore)?;
    out.set_item("walls", r.walls.map(|w| (w.x, w.z, w.width, w.depth)))?;
    out.set_item("seals", r.seals)?;
    out.set_item("first", r.first.map(|realm| format!("{realm:?}")))?;
    out.set_item("secret", r.secret)?;
    out.set_item("shrine", r.shrine)?;
    out.set_item(
        "foes",
        r.foes
            .map(|s| (format!("{:?}", s.kind), format!("{:?}", s.realm), s.x, s.z)),
    )?;
    Ok(out)
}

#[pyclass(module = "echo_py")]
struct Trial {
    battle: Battle,
    run: Run,
    region: &'static Region,
}

#[pymethods]
impl Trial {
    #[new]
    #[pyo3(signature=(region, boss_only=false))]
    fn new(region: usize, boss_only: bool) -> PyResult<Self> {
        let region = lookup(region)?;
        let mut battle = Battle::new(region);
        if boss_only {
            for (foe, pos) in battle.foes.iter_mut().zip(&mut battle.positions) {
                if foe.kind != Kind::HollowKing {
                    foe.hp = 0.;
                    *pos = None;
                }
            }
            if battle.cleared() {
                return Err(PyValueError::new_err("no boss in this region"));
            }
        }
        Ok(Self {
            battle,
            run: Run::default(),
            region,
        })
    }

    #[getter]
    fn journey(&self) -> Journey {
        Journey {
            health: self.run.health,
            energy: self.run.energy,
            realm: format!("{:?}", self.run.realm),
            seals: self.run.seals,
        }
    }
    #[getter]
    fn fighter(&self) -> Fighter {
        let f = &self.battle.fighter;
        Fighter {
            stamina: f.stamina,
            combo: f.combo,
            recovery: f.recovery,
            dash: f.dash,
            parry: f.parry,
            invulnerable: f.invulnerable,
            phase: format!("{:?}", f.attack_phase()),
            position: self.battle.player,
            facing: self.battle.facing,
        }
    }
    #[getter]
    fn foes(&self) -> Vec<Foe> {
        self.battle
            .foes
            .iter()
            .zip(self.battle.positions)
            .map(|(f, position)| {
                let (phase, remaining) = match f.phase {
                    Phase::Approach => ("Approach", 0.),
                    Phase::Tell(t) => ("Tell", t),
                    Phase::Recover(t) => ("Recover", t),
                };
                Foe {
                    kind: format!("{:?}", f.kind),
                    realm: format!("{:?}", f.realm),
                    hp: f.hp,
                    max_hp: f.max_hp(),
                    stage: f.stage(),
                    position,
                    phase,
                    remaining,
                    reach: f.reach(),
                }
            })
            .collect()
    }
    #[getter]
    fn starved(&self) -> u32 {
        self.battle.starved
    }

    /// Nearest active delta X/Z, distance, earliest tell in seconds, need shift,
    /// recovery and stamina. No tell uses -1. Zero distance can mean contact.
    fn observe(&self) -> (f32, f32, f32, f32, bool, f32, f32) {
        let b = &self.battle;
        let mut nearest = f32::INFINITY;
        let mut delta = (0., 0.);
        let mut tell = f32::INFINITY;
        for (foe, pos) in b.foes.iter().zip(b.positions) {
            let Some((x, z)) = pos else { continue };
            if !foe.alive() || foe.realm != self.run.realm {
                continue;
            }
            let d = (x - b.player.0, z - b.player.1);
            let len = d.0.hypot(d.1);
            if len < nearest {
                nearest = len;
                delta = d;
            }
            if let Phase::Tell(t) = foe.phase {
                tell = tell.min(t);
            }
        }
        (
            delta.0,
            delta.1,
            nearest,
            if tell.is_finite() { tell } else { -1. },
            nearest.is_infinite() && !b.cleared(),
            b.fighter.recovery,
            b.fighter.stamina,
        )
    }

    /// Advance exactly 1/60 s. Return +1 for victory, -1 for defeat and 0 otherwise.
    #[pyo3(signature=(movement, action=None, shift=false))]
    fn step(&mut self, movement: Point, action: Option<&str>, shift: bool) -> PyResult<i8> {
        if !movement.0.hypot(movement.1).is_finite() {
            return Err(PyValueError::new_err("movement must be finite"));
        }
        let command = match action {
            None => None,
            Some("light") => Some(Action::Light),
            Some("heavy") => Some(Action::Heavy),
            Some("dash") => Some(Action::Dash),
            Some("parry") => Some(Action::Parry),
            _ => {
                return Err(PyValueError::new_err(
                    "expected light, heavy, dash, parry or None",
                ))
            }
        };
        self.battle
            .step(&mut self.run, self.region, movement, command, shift);
        Ok(if self.run.health <= 0. {
            -1
        } else if self.battle.cleared() {
            1
        } else {
            0
        })
    }
}

const SOUNDS: [Sound; 13] = [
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
];

#[pyfunction]
fn wav(py: Python<'_>, index: usize) -> PyResult<Bound<'_, PyBytes>> {
    let sound = SOUNDS
        .get(index)
        .ok_or_else(|| PyValueError::new_err("unknown sound"))?;
    Ok(PyBytes::new(py, &narrative::wav(*sound)))
}

#[pymodule]
fn echo_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Journey>()?;
    m.add_class::<Fighter>()?;
    m.add_class::<Foe>()?;
    m.add_class::<Trial>()?;
    m.add_function(wrap_pyfunction!(region, m)?)?;
    m.add_function(wrap_pyfunction!(wav, m)?)?;
    m.add("REGION_COUNT", REGIONS.len())?;
    m.add("FIXED_DT", FIXED_DT)?;
    m.add("SOUNDS", SOUNDS.map(|s| format!("{s:?}")))?;
    Ok(())
}
