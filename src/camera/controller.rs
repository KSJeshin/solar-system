use bevy::prelude::*;

/// Marker for the main orbit camera (primary window).
#[derive(Component)]
pub struct MainCamera;

/// Marker for the second-window surface observer camera.
/// The camera renders to a separate OS window (RenderTarget::Window) on RenderLayers::layer(1)
/// so main-window overlays are not drawn in the surface view.
#[derive(Component)]
pub struct SurfaceCamera;

/// Whether the surface observer second window is currently open.
/// Driving flag: manage_surface_window spawns/despawns the window+camera when this changes.
/// Currently always false because the feature is under development (see Appendix A).
#[derive(Resource, Default)]
pub struct SurfaceWindowActive(pub bool);

/// Entity handles for the spawned surface window and its camera.
/// Both are None while SurfaceWindowActive is false; set in manage_surface_window.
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
    Emb,    // Follow the Earth-Moon Barycentre
    #[default]
    Free,   // Pan enabled; camera target stays where the user left it
}

/// What the surface observer camera tracks.
/// Free = manual yaw/pitch; Sun/Moon = look-at updated each frame in update_surface_camera_transform.
#[derive(Resource, Default, PartialEq, Clone, Copy, Debug)]
pub enum SurfaceTrack {
    #[default]
    Free,
    Sun,
    Moon,
}

/// Yaw/pitch look direction for the surface observer camera.
/// Coordinates are in the observer's local tangent-plane frame (see SurfaceWorldFrame).
#[derive(Resource)]
pub struct SurfaceLook {
    /// 0 = North, 90 = East, 180 = South, 270 = West (degrees, clockwise).
    pub yaw_deg: f32,
    /// −90 = nadir … 0 = horizon … +90 = zenith; clamped to [−89, 89].
    pub pitch_deg: f32,
    pub track: SurfaceTrack,
    /// Vertical FOV in degrees; changed by scroll wheel.
    /// TODO (Appendix A.4): raise lower clamp from 10 to 30 degrees to prevent sphere elongation.
    pub fov_deg: f32,
}

impl Default for SurfaceLook {
    fn default() -> Self {
        Self {
            yaw_deg: 0.0,
            pitch_deg: 5.0,
            track: SurfaceTrack::Free,
            fov_deg: 35.0,
        }
    }
}

/// Cardinal direction for a surface compass label.
/// Labels are spawned hidden in spawn_compass_labels and remain hidden while the surface window
/// is a separate OS window (Bevy UI nodes only render in the primary window).
/// TODO (Appendix A.1): replace with a rendered horizon ring drawn in world space
/// with 8-point tick marks so it appears correctly inside the surface window.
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

/// World-space tangent-plane frame for the surface observer, rebuilt each frame from Earth's
/// Bevy transform (see compute_surface_world_frame in camera/input.rs).
/// zenith = outward radial; north/east span the tangent plane at the observer latitude/longitude.
/// position is the camera anchor point; earth_r is the rendered Earth mesh radius.
#[derive(Resource, Default)]
pub struct SurfaceWorldFrame {
    pub position: Vec3,
    pub zenith: Vec3,
    pub north: Vec3,
    pub east: Vec3,
    pub earth_r: f32,
}
