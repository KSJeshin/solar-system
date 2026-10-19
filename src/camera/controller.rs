use bevy::prelude::*;

/// Marker for the main orbit camera (primary window).
#[derive(Component)]
pub struct MainCamera;

/// Marker for the second-window surface observer camera.
#[derive(Component)]
pub struct SurfaceCamera;

/// Whether the surface observer second window is currently open.
#[derive(Resource, Default)]
pub struct SurfaceWindowActive(pub bool);

/// Entity handles for the spawned surface window and its camera.
#[derive(Resource, Default)]
pub struct SurfaceWindowEntity {
    pub window: Option<Entity>,
    pub camera: Option<Entity>,
}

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

/// Which high-level camera mode is active.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum CameraMode {
    #[default]
    Orbit,
    SurfaceObserver,
}

/// Which body (if any) the orbit camera locks onto as it moves.
/// In follow mode the camera target is updated to the body's rendered position every frame;
/// pan input is suppressed so the view stays centred on the body.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum CameraFollowTarget {
    Sun,
    Earth,
    Moon,
    #[default]
    Free,   // Pan enabled; camera target stays where the user left it
}

/// What the surface observer camera tracks.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug)]
pub enum SurfaceTrack {
    #[default]
    Free,
    Sun,
    Moon,
}

/// Yaw/pitch look direction for the surface observer camera.
#[derive(Resource)]
pub struct SurfaceLook {
    /// 0 = North, 90 = East, 180 = South, 270 = West (degrees, clockwise).
    pub yaw_deg: f32,
    /// −90 = nadir … 0 = horizon … +90 = zenith; clamped to [−89, 89].
    pub pitch_deg: f32,
    pub track: SurfaceTrack,
    /// Vertical field of view in degrees; changed by scroll wheel. Range [10, 120].
    pub fov_deg: f32,
}

impl Default for SurfaceLook {
    fn default() -> Self {
        Self {
            yaw_deg: 0.0,
            pitch_deg: 5.0,
            track: SurfaceTrack::Free,
            fov_deg: 75.0,
        }
    }
}

/// Cardinal direction for a surface compass label.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum CompassDir { N, E, S, W }

impl CompassDir {
    pub fn label(self) -> &'static str {
        match self { Self::N => "N", Self::E => "E", Self::S => "S", Self::W => "W" }
    }
    pub fn color(self) -> bevy::prelude::Color {
        match self {
            Self::N => bevy::prelude::Color::srgb(0.4, 0.9, 1.0),
            Self::E | Self::W => bevy::prelude::Color::srgb(0.85, 0.85, 0.85),
            Self::S => bevy::prelude::Color::srgb(1.0, 0.55, 0.45),
        }
    }
}

/// World-space frame of the surface observer, rebuilt each frame from Earth's transform.
#[derive(Resource, Default)]
pub struct SurfaceWorldFrame {
    pub position: Vec3,
    pub zenith: Vec3,
    pub north: Vec3,
    pub east: Vec3,
    pub earth_r: f32,
}
