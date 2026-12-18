//! Engine-independent gameplay frame subdivision.
//! No backlog is retained across frames, pauses or terminal outcomes.
use crate::config::MAX_FRAME_DT;

/// Limit work and elapsed gameplay time after a hitch or suspended tab.
pub const MAX_GAMEPLAY_STEPS: u8 = 4;
pub const MAX_GAMEPLAY_FRAME_DT: f32 = MAX_FRAME_DT * MAX_GAMEPLAY_STEPS as f32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FramePlan {
    pub steps: u8,
    pub step_dt: f32,
}

impl FramePlan {
    /// Simulate the accepted frame time in small, equal substeps. A zero-time
    /// frame still processes input and world transitions once.
    pub fn new(frame_dt: f32) -> Self {
        let elapsed = if frame_dt.is_finite() {
            frame_dt.clamp(0.0, MAX_GAMEPLAY_FRAME_DT)
        } else {
            0.0
        };
        let steps = (elapsed / MAX_FRAME_DT)
            .ceil()
            .clamp(1.0, MAX_GAMEPLAY_STEPS as f32) as u8;
        Self {
            steps,
            step_dt: elapsed / steps as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
    }

    #[test]
    fn normal_frame_is_not_quantized() {
        let delta = 1.0 / 60.0;
        let plan = FramePlan::new(delta);
        assert_eq!(plan.steps, 1);
        assert_close(plan.step_dt, delta);
    }

    #[test]
    fn slow_frame_subdivides_without_losing_accepted_time() {
        let plan = FramePlan::new(0.12);
        assert_eq!(plan.steps, 3);
        assert!(plan.step_dt <= MAX_FRAME_DT);
        assert_close(plan.step_dt * plan.steps as f32, 0.12);
    }

    #[test]
    fn catch_up_is_capped_at_four_small_steps() {
        for delta in [MAX_GAMEPLAY_FRAME_DT, 0.5, 10.0] {
            let plan = FramePlan::new(delta);
            assert_eq!(plan.steps, MAX_GAMEPLAY_STEPS);
            assert_close(plan.step_dt, MAX_FRAME_DT);
            assert_close(plan.step_dt * plan.steps as f32, MAX_GAMEPLAY_FRAME_DT);
        }
    }

    #[test]
    fn zero_negative_and_invalid_frames_process_once_without_advancing() {
        for delta in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let plan = FramePlan::new(delta);
            assert_eq!(plan.steps, 1);
            assert_eq!(plan.step_dt, 0.0);
        }
    }
}
