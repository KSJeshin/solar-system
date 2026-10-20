use bevy::prelude::*;
use crate::astronomy::time::SimTime;

pub const SPEED_PRESETS: &[f64] = &[1.0, 1_000.0, 10_000.0, 40_000.0, 80_000.0, 100_000.0, 1_000_000.0];

/// Set true by the camera while the user is actively orbiting (left-drag without Ctrl).
#[derive(Resource, Default)]
pub struct OrbitFreezeActive(pub bool);

/// Set true by the UI while the user is dragging a body-size slider.
#[derive(Resource, Default)]
pub struct SliderDragActive(pub bool);

#[derive(Resource)]
pub struct MasterClock {
    pub sim_time: SimTime,
    pub playing: bool,
    /// Sim-seconds per real-second (positive; `direction` controls sign).
    pub speed: f64,
    /// +1.0 = forward, -1.0 = reverse.
    pub direction: f64,
    pub speed_preset_idx: usize,
}

impl Default for MasterClock {
    fn default() -> Self {
        Self {
            sim_time: SimTime::EPOCH,
            playing: true,
            speed: SPEED_PRESETS[2],
            direction: 1.0,
            speed_preset_idx: 2,
        }
    }
}

impl MasterClock {
    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    pub fn toggle_direction(&mut self) {
        self.direction = -self.direction;
    }

    pub fn speed_up(&mut self) {
        if self.speed_preset_idx + 1 < SPEED_PRESETS.len() {
            self.speed_preset_idx += 1;
            self.speed = SPEED_PRESETS[self.speed_preset_idx];
        }
    }

    pub fn speed_down(&mut self) {
        if self.speed_preset_idx > 0 {
            self.speed_preset_idx -= 1;
            self.speed = SPEED_PRESETS[self.speed_preset_idx];
        }
    }

    pub fn effective_speed(&self) -> f64 {
        if self.playing { self.speed * self.direction } else { 0.0 }
    }
}

pub fn update_master_clock(
    mut clock: ResMut<MasterClock>,
    time: Res<Time>,
    orbit_freeze: Res<OrbitFreezeActive>,
    slider_drag: Res<SliderDragActive>,
) {
    if orbit_freeze.0 || slider_drag.0 {
        return;
    }
    let dt = time.delta_secs_f64();
    clock.sim_time =
        SimTime::from_seconds(clock.sim_time.seconds + clock.effective_speed() * dt);
}
