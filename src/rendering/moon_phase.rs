use bevy::prelude::*;
use bevy::render::{
    camera::{Camera, ClearColorConfig, RenderTarget},
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    view::RenderLayers,
};
use crate::astronomy::coordinates::observer_local_frame;
use crate::astronomy::model::body_state::BodyId;
use crate::astronomy::time::constants::EARTH_RADIUS_M;
use crate::camera::controller::{CameraFollowTarget, SurfaceWindowActive};
use crate::observer::ObserverAltAz;
use crate::rendering::bodies::BodyMarker;
use crate::rendering::orientation::{ObserverLatDeg, ObserverLonDeg};
use crate::rendering::scale::{DisplayScaleMode, ScaleConfig};
use crate::simulation::state::CurrentSimState;

const PHASE_SIZE: u32 = 160;

// Near plane small enough for true-scale Earth-Moon distance (~0.026 BU).
// Default Bevy near = 0.1, which clips everything at true scale.
const PHASE_CAM_NEAR: f32 = 1e-5;
const PHASE_CAM_FAR:  f32 = 2000.0;

// Moon altitude below which the overlay hides (unless see-through mode is on).
// The -5° buffer prevents flickering when the Moon sits exactly on the horizon.
const MOON_BELOW_HORIZON_DEG: f64 = -5.0;

#[derive(Resource)]
pub struct MoonPhaseVisible(pub bool);
impl Default for MoonPhaseVisible { fn default() -> Self { Self(true) } }

/// When true the Moon Phase window stays visible even when the Moon is below
/// the observer's horizon — the camera points through Earth to the Moon.
#[derive(Resource)]
pub struct MoonPhaseSeeThrough(pub bool);
impl Default for MoonPhaseSeeThrough { fn default() -> Self { Self(false) } }

#[derive(Component)]
pub struct MoonPhaseMiniCam;

#[derive(Component)]
pub struct MoonPhaseContainer;

#[derive(Component)]
pub struct MoonPhaseLabel;

pub fn spawn_moon_phase_overlay(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
) {
    let size = Extent3d { width: PHASE_SIZE, height: PHASE_SIZE, depth_or_array_layers: 1 };
    let pixel_count = (PHASE_SIZE * PHASE_SIZE * 4) as usize;
    let fill: Vec<u8> = (0..pixel_count).map(|i| match i % 4 {
        0 => 10, 1 => 13, 2 => 23, _ => 255,
    }).collect();
    let mut rt_image = Image::new(size, TextureDimension::D2, fill, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
    rt_image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
        | TextureUsages::COPY_DST
        | TextureUsages::RENDER_ATTACHMENT;
    let img_handle = images.add(rt_image);

    commands.spawn((
        Camera3d::default(),
        Camera {
            target: RenderTarget::Image(img_handle.clone().into()),
            order: -2,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.02, 0.02, 0.06)),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: std::f32::consts::FRAC_PI_6,
            near: PHASE_CAM_NEAR,
            far: PHASE_CAM_FAR,
            ..default()
        }),
        Transform::from_xyz(0.0, 0.0, 0.0),
        RenderLayers::layer(3),
        MoonPhaseMiniCam,
    ));

    let sz = PHASE_SIZE as f32;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(8.0),
            top: Val::Px(8.0),
            width: Val::Px(sz),    // fixed width — prevents horizontal jitter on label change
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            ..default()
        },
        ZIndex(100),
        Visibility::Hidden,
        MoonPhaseContainer,
    ))
    .with_children(|p| {
        p.spawn((
            ImageNode::new(img_handle),
            Node { width: Val::Px(sz), height: Val::Px(sz), ..default() },
        ));
        // Fixed-width label so longer text wraps to a second line rather than
        // expanding the container and shifting the image.
        p.spawn((
            Text::new("Moon Phase"),
            TextFont { font_size: 11.0, ..default() },
            TextColor(Color::srgba(0.75, 0.80, 1.0, 0.9)),
            TextLayout::new_with_justify(JustifyText::Center),
            Node { width: Val::Px(sz), ..default() },
            MoonPhaseLabel,
        ));
    });
}

pub fn sync_moon_phase_camera(
    visible: Res<MoonPhaseVisible>,
    see_through: Res<MoonPhaseSeeThrough>,
    follow: Res<CameraFollowTarget>,
    surface_active: Res<SurfaceWindowActive>,
    bodies: Query<(&BodyMarker, &Transform), Without<MoonPhaseMiniCam>>,
    mut cam_q: Query<(&mut Transform, &mut Projection, &mut RenderLayers), With<MoonPhaseMiniCam>>,
    mut container_q: Query<&mut Visibility, With<MoonPhaseContainer>>,
    mut label_q: Query<&mut Text, With<MoonPhaseLabel>>,
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    observer_lat: Res<ObserverLatDeg>,
    observer_lon: Res<ObserverLonDeg>,
    observer_alt_az: Res<ObserverAltAz>,
) {
    let earth_phase_mode = *follow == CameraFollowTarget::Moon;
    let moon_above = earth_phase_mode
        || see_through.0
        || observer_alt_az.moon_alt_deg > MOON_BELOW_HORIZON_DEG;

    let show = visible.0 && !surface_active.0;
    if let Ok(mut vis) = container_q.get_single_mut() {
        *vis = if show { Visibility::Visible } else { Visibility::Hidden };
    }
    if !show { return; }

    let mut earth_pos = Vec3::ZERO;
    let mut earth_r = 1.0_f32;
    let mut moon_pos = Vec3::ZERO;
    let mut moon_r = 0.3_f32;
    for (marker, tf) in bodies.iter() {
        match marker.0 {
            BodyId::Earth => { earth_pos = tf.translation; earth_r = tf.scale.x; }
            BodyId::Moon  => { moon_pos  = tf.translation; moon_r  = tf.scale.x; }
            _ => {}
        }
    }

    // Layer 5 has no bodies on it — camera renders only its clear_color (dark navy),
    // making the Moon disc disappear while the window frame stays visible.
    let (cam_pos, look_target, target_r, up, layer) = if earth_phase_mode {
        // Earth-from-Moon: camera at Moon centre, no observer offset, fixed up.
        (moon_pos, earth_pos, earth_r, Vec3::Y, RenderLayers::layer(4))
    } else if !moon_above {
        // Moon below horizon and see-through OFF: render nothing, show dark image.
        // Layer 5 has no bodies — camera clears to dark navy and renders nothing.
        (moon_pos, earth_pos, earth_r, Vec3::Y, RenderLayers::layer(5))
    } else {
        // Moon Phase: place camera on Earth's surface at the observer's lat/lon.
        let earth_orient = sim_state.0.earth.orientation;
        let (zenith_ecl, north_ecl, _east) =
            observer_local_frame(observer_lat.0, observer_lon.0, earth_orient);

        // Ecliptic → Bevy coordinate permutation: (x, y, z)_ecl → (x, z, -y)_bevy
        let zenith_bevy = Vec3::new(zenith_ecl.x as f32, zenith_ecl.z as f32, -zenith_ecl.y as f32);
        let _north_bevy = Vec3::new(north_ecl.x  as f32, north_ecl.z  as f32, -north_ecl.y  as f32);

        let earth_r_disp = (EARTH_RADIUS_M * scale.display_per_m) as f32;
        let surface_pos  = earth_pos + zenith_bevy * earth_r_disp;

        (surface_pos, moon_pos, moon_r, zenith_bevy, RenderLayers::layer(3))
    };

    let dist = (look_target - cam_pos).length().max(1e-6);
    // Uniform formula for all scale modes: body fills ~60% of viewport height.
    let fov = ((target_r / dist).atan() * (4.0 / 1.2)).clamp(0.1_f32.to_radians(), 120.0_f32.to_radians());

    if let Ok((mut tf, mut proj, mut layers)) = cam_q.get_single_mut() {
        tf.translation = cam_pos;
        if (look_target - cam_pos).length_squared() > 1e-12 {
            tf.look_at(look_target, up);
        }
        *proj = Projection::Perspective(PerspectiveProjection {
            fov,
            near: PHASE_CAM_NEAR,
            far: PHASE_CAM_FAR,
            ..default()
        });
        *layers = layer;
    }

    if let Ok(mut text) = label_q.get_single_mut() {
        *text = Text::new(if earth_phase_mode {
            "Earth from Moon"
        } else if !moon_above {
            "Moon Phase\n(below horizon)"
        } else if see_through.0 && observer_alt_az.moon_alt_deg <= MOON_BELOW_HORIZON_DEG {
            "Moon Phase\n(thru Earth)"
        } else {
            "Moon Phase"
        });
    }
}

/// Adds Sun to phase render layers only in True scale so the Sun appears as a
/// background disk during solar/lunar eclipse alignment. In other scale modes
/// the inflated Sun would overwhelm the narrow phase FOV.
pub fn sync_sun_phase_layers(
    visible: Res<MoonPhaseVisible>,
    scale_mode: Res<DisplayScaleMode>,
    mut bodies: Query<(&BodyMarker, &mut RenderLayers)>,
) {
    if !visible.is_changed() && !scale_mode.is_changed() { return; }
    let sun_in_phase = visible.0 && *scale_mode == DisplayScaleMode::True;
    for (marker, mut layers) in bodies.iter_mut() {
        if marker.0 == BodyId::Sun {
            *layers = if sun_in_phase {
                RenderLayers::from_layers(&[0, 1, 3, 4])
            } else {
                RenderLayers::from_layers(&[0, 1])
            };
        }
    }
}
