use bevy::prelude::*;

#[derive(Resource)]
pub struct OrbitCamera {
    pub target: Vec3,
    pub distance: f32,
    /// Yaw: rotation around world Y (radians).
    pub yaw: f32,
    /// Pitch: elevation angle (radians). Positive = looking down from above.
    pub pitch: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            distance: 25.0,
            yaw: 0.3,
            pitch: 0.45,
        }
    }
}
