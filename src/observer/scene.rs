use bevy::prelude::*;
use bevy::math::{DVec3, DQuat};
use bevy::render::view::RenderLayers;
use std::f32::consts::TAU;
use std::f64::consts::TAU as DTAU;

use crate::astronomy::coordinates::observer_local_frame;
use crate::astronomy::time::constants::{EARTH_RADIUS_M, EARTH_SIDEREAL_DAY_S};
use crate::camera::controller::SurfaceWindowActive;
use crate::rendering::orientation::{EquatorVisible, ObserverLatDeg, ObserverLonDeg, TropicsLatLinesVisible};
use crate::rendering::overlays::SurfaceViewGizmos;
use crate::simulation::state::CurrentSimState;
use super::{LocalSky, ObserverAltAz};

// ── Observer-scene cosmetic radii (all in Bevy observer-scene units) ──────────

/// Outer sky dome radius. Must be < far clip (set to 1200 in sync_surface_camera_clip).
pub const SKY_R: f32 = 1000.0;
/// Ground disc large-radius — must exceed BODY_R so the disc occludes any below-horizon body.
pub const GROUND_R: f32 = 1100.0;
/// Placement radius for Sun disc and Moon sphere.
pub const BODY_R: f32 = 950.0;
/// Placement radius for path arc polylines.
pub const PATH_R: f32 = 980.0;
/// Thin horizon ring radius.
pub const HORIZ_R: f32 = 985.0;

// ── Component markers ─────────────────────────────────────────────────────────

#[derive(Component)]
pub struct SkyDome;

#[derive(Component)]
pub struct GroundDisc;

/// Sun sphere rendered in the observer scene (SV-04).
#[derive(Component)]
pub struct SurfaceSun;

/// Moon sphere rendered in the observer scene (SV-04).
#[derive(Component)]
pub struct SurfaceMoon;

/// Directional light pointing from the Sun toward the scene (SV-05).
#[derive(Component)]
pub struct SurfaceSunLight;

/// Cycles Sun/Moon apparent size in the observer scene: 1× = true angular, 2×, 3×.
#[derive(Resource, Default)]
pub struct SurfaceBodySizeStep(pub u8);

impl SurfaceBodySizeStep {
    pub fn multiplier(&self) -> f32 { [1.0_f32, 2.0, 3.0][self.0 as usize] }
    pub fn label(&self)      -> &'static str { ["1x", "2x", "3x"][self.0 as usize] }
    pub fn advance(&mut self) { self.0 = (self.0 + 1) % 3; }
}

// ── Material handle resources ─────────────────────────────────────────────────

#[derive(Resource)]
pub struct SkyDomeMaterialHandle(pub Handle<StandardMaterial>);

#[derive(Resource)]
pub struct GroundMaterialHandle(pub Handle<StandardMaterial>);

// ── Initial colours ───────────────────────────────────────────────────────────

const NIGHT_SKY_COLOR: Color = Color::srgb(0.01, 0.01, 0.10);
const NIGHT_GROUND_COLOR: Color = Color::srgb(0.10, 0.09, 0.07);

// ── Spawn ─────────────────────────────────────────────────────────────────────

pub fn spawn_observer_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let layer1 = RenderLayers::layer(1);

    let sky_mat = materials.add(StandardMaterial {
        base_color: NIGHT_SKY_COLOR,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        alpha_mode: AlphaMode::Opaque,
        ..default()
    });
    commands.spawn((
        SkyDome,
        Mesh3d(meshes.add(Sphere::new(SKY_R).mesh().uv(64, 32))),
        MeshMaterial3d(sky_mat.clone()),
        Transform::default(),
        layer1.clone(),
    ));
    commands.insert_resource(SkyDomeMaterialHandle(sky_mat));

    let ground_mat = materials.add(StandardMaterial {
        base_color: NIGHT_GROUND_COLOR,
        unlit: true,
        cull_mode: None,
        double_sided: true,
        alpha_mode: AlphaMode::Opaque,
        ..default()
    });
    commands.spawn((
        GroundDisc,
        Mesh3d(meshes.add(Rectangle::new(GROUND_R * 2.0, GROUND_R * 2.0))),
        MeshMaterial3d(ground_mat.clone()),
        Transform::from_xyz(0.0, -0.5, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        layer1.clone(),
    ));
    commands.insert_resource(GroundMaterialHandle(ground_mat));

    // ── SV-04/05: Sun and Moon spheres + directional sun light ───────────────
    let sphere_mesh = meshes.add(Sphere::new(1.0).mesh().uv(64, 32));

    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.98, 0.85),
        base_color_texture: Some(asset_server.load("textures/sun.jpg")),
        unlit: true,
        ..default()
    });
    commands.spawn((
        SurfaceSun,
        Mesh3d(sphere_mesh.clone()),
        MeshMaterial3d(sun_mat),
        Transform::default(),
        Visibility::Hidden,
        layer1.clone(),
    ));

    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 1.0, 1.0),
        base_color_texture: Some(asset_server.load("textures/moon.jpg")),
        unlit: false,
        emissive: LinearRgba::BLACK,
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.spawn((
        SurfaceMoon,
        Mesh3d(sphere_mesh),
        MeshMaterial3d(moon_mat),
        Transform::default(),
        Visibility::Hidden,
        layer1.clone(),
    ));

    // SV-05: directional light mimicking the Sun for Moon phase shading on layer 1.
    commands.spawn((
        SurfaceSunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            illuminance: 5_000.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::default(),
        layer1,
    ));
}

// ── SV-04: Update Sun / Moon positions each frame ────────────────────────────

/// Position the Sun and Moon spheres in the observer scene based on LocalSky.
/// Both are hidden when below the horizon.
pub fn update_surface_bodies(
    surface_active: Res<SurfaceWindowActive>,
    sky: Res<LocalSky>,
    size_step: Res<SurfaceBodySizeStep>,
    sim_state: Res<CurrentSimState>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    mut sun_q: Query<(&mut Transform, &mut Visibility), (With<SurfaceSun>, Without<SurfaceMoon>)>,
    mut moon_q: Query<(&mut Transform, &mut Visibility), (With<SurfaceMoon>, Without<SurfaceSun>)>,
) {
    let mul = size_step.multiplier();
    for (mut t, mut vis) in sun_q.iter_mut() {
        if surface_active.0 && sky.sun.above_horizon && sky.sun.dir.length_squared() > 0.5 {
            t.translation = sky.sun.dir * BODY_R;
            t.scale = Vec3::splat((BODY_R * sky.sun.ang_radius_rad as f32 * mul).max(2.5));
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (mut t, mut vis) in moon_q.iter_mut() {
        if surface_active.0 && sky.moon.above_horizon && sky.moon.dir.length_squared() > 0.5 {
            t.translation = sky.moon.dir * BODY_R;
            t.scale = Vec3::splat((BODY_R * sky.moon.ang_radius_rad as f32 * mul).max(2.5));
            // Moon rotation must be expressed in observer local space (X=East, Y=Zenith,
            // Z=−North), not ecliptic Bevy space. Transform via R_ecl_to_obs built from
            // the observer's basis vectors to get correct near-side orientation and
            // parallactic tilt.
            let q = sim_state.0.moon.orientation;
            let sim_rot = Quat::from_xyzw(q.x as f32, q.z as f32, -q.y as f32, q.w as f32);
            let r_ecl = Mat3::from_quat(
                sim_rot * Quat::from_rotation_x(-TAU / 4.0) * Quat::from_rotation_z(TAU / 2.0),
            );
            let (zenith_ecl, north_ecl, east_ecl) =
                observer_local_frame(lat_deg.0.clamp(-89.99, 89.99), lon_deg.0, sim_state.0.earth.orientation);
            let to_bev = |v: DVec3| Vec3::new(v.x as f32, v.z as f32, -v.y as f32);
            // Columns: observer X=East, Y=Zenith, Z=−North expressed in ecliptic Bevy space.
            let r_obs_to_ecl = Mat3::from_cols(to_bev(east_ecl), to_bev(zenith_ecl), -to_bev(north_ecl));
            t.rotation = Quat::from_mat3(&(r_obs_to_ecl.transpose() * r_ecl));
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

// ── SV-06: Dynamic sky & ground colour ───────────────────────────────────────

/// Colour keyframes: (sun_altitude_deg, [r, g, b]).
/// Values between knots are linearly interpolated; outside range clamps to end knots.
const SKY_KEYS: &[(f32, [f32; 3])] = &[
    (-18.0, [0.01, 0.01, 0.10]), // deep night
    ( -6.0, [0.03, 0.03, 0.14]), // astronomical/nautical twilight
    ( -2.0, [0.42, 0.22, 0.10]), // pre-sunrise / post-sunset glow
    (  0.0, [0.60, 0.40, 0.18]), // horizon at sunrise/sunset
    ( 15.0, [0.38, 0.62, 1.00]), // full daytime sky
];
const GROUND_KEYS: &[(f32, [f32; 3])] = &[
    (-18.0, [0.10, 0.09, 0.07]), // night ground
    (  0.0, [0.18, 0.15, 0.10]), // just at sunrise
    ( 15.0, [0.28, 0.42, 0.18]), // daytime ground
];

fn sky_lerp(alt: f32, keys: &[(f32, [f32; 3])]) -> [f32; 3] {
    if alt <= keys[0].0 { return keys[0].1; }
    let last = keys[keys.len() - 1];
    if alt >= last.0 { return last.1; }
    for w in keys.windows(2) {
        let (a0, c0) = w[0];
        let (a1, c1) = w[1];
        if alt <= a1 {
            let t = (alt - a0) / (a1 - a0);
            return [
                c0[0] + t * (c1[0] - c0[0]),
                c0[1] + t * (c1[1] - c0[1]),
                c0[2] + t * (c1[2] - c0[2]),
            ];
        }
    }
    last.1
}

/// Update sky dome and ground disc base colours from the Sun's altitude each frame.
pub fn update_sky_color(
    obs: Res<ObserverAltAz>,
    surface_active: Res<SurfaceWindowActive>,
    sky_handle: Option<Res<SkyDomeMaterialHandle>>,
    gnd_handle: Option<Res<GroundMaterialHandle>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !surface_active.0 { return; }
    let (Some(sky_h), Some(gnd_h)) = (sky_handle, gnd_handle) else { return };

    let alt = obs.sun_alt_deg as f32;
    let sc = sky_lerp(alt, SKY_KEYS);
    let gc = sky_lerp(alt, GROUND_KEYS);

    if let Some(mat) = materials.get_mut(&sky_h.0) {
        mat.base_color = Color::srgb(sc[0], sc[1], sc[2]);
    }
    if let Some(mat) = materials.get_mut(&gnd_h.0) {
        mat.base_color = Color::srgb(gc[0], gc[1], gc[2]);
    }
}

// ── Horizon ring + 8-point compass ticks + cardinal letter strokes ────────────

/// Draw the horizon ring, 8-point compass ticks, and direction letter strokes.
///
/// Text2d is not used: Camera3d lacks the Transparent2d render phase the sprite/text
/// pipeline requires.  Gizmo line strokes are the only reliable text-in-3d approach
/// without adding a dependency.
///
pub fn draw_observer_horizon(
    mut gizmos: Gizmos<SurfaceViewGizmos>,
    surface_active: Res<SurfaceWindowActive>,
    equator_vis: Res<EquatorVisible>,
) {
    if !surface_active.0 { return; }

    // ── Horizon ring ──────────────────────────────────────────────────────────
    let ring_color = Color::srgba(0.55, 0.55, 0.55, 0.65);
    let u = Vec3::X * HORIZ_R;
    let v = Vec3::Z * HORIZ_R;
    for i in 0..128_u32 {
        let t0 = i as f32 / 128.0 * TAU;
        let t1 = (i + 1) as f32 / 128.0 * TAU;
        gizmos.line(u * t0.cos() + v * t0.sin(), u * t1.cos() + v * t1.sin(), ring_color);
    }

    // ── Compass tick marks ────────────────────────────────────────────────────
    // (dx, dz) in observer frame: X=East, Z=-North. Heights reduced to ~33%.
    let ticks: &[(f32, f32, Color, f32)] = &[
        ( 0.0, -1.0, Color::srgba(0.40, 0.90, 1.00, 0.95),  20.0), // N
        ( 1.0, -1.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // NE
        ( 1.0,  0.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // E
        ( 1.0,  1.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // SE
        ( 0.0,  1.0, Color::srgba(1.00, 0.55, 0.45, 0.95),  20.0), // S
        (-1.0,  1.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // SW
        (-1.0,  0.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // W
        (-1.0, -1.0, Color::srgba(0.65, 0.65, 0.65, 0.70),  20.0), // NW
    ];
    for &(dx, dz, color, height) in ticks {
        let d = Vec2::new(dx, dz).normalize();
        let base = Vec3::new(d.x * HORIZ_R, 0.0,    d.y * HORIZ_R);
        let top  = Vec3::new(d.x * HORIZ_R, height, d.y * HORIZ_R);
        gizmos.line(base, top, color);
    }

    // ── Shared stroke data for letter shapes ─────────────────────────────────
    // Stroke coords: x in [-0.5, 0.5], y in [0, 1] (bottom-centre origin).
    let n_strokes: &[([f32;2],[f32;2])] = &[
        ([-0.5, 0.0], [-0.5, 1.0]),
        ([-0.5, 1.0], [ 0.5, 0.0]),
        ([ 0.5, 0.0], [ 0.5, 1.0]),
    ];
    let e_strokes: &[([f32;2],[f32;2])] = &[
        ([-0.5, 0.0], [-0.5, 1.0]),
        ([-0.5, 1.0], [ 0.5, 1.0]),
        ([-0.5, 0.5], [ 0.3, 0.5]),
        ([-0.5, 0.0], [ 0.5, 0.0]),
    ];
    let s_strokes: &[([f32;2],[f32;2])] = &[
        ([ 0.5, 1.0], [-0.5, 1.0]),
        ([-0.5, 1.0], [-0.5, 0.5]),
        ([-0.5, 0.5], [ 0.5, 0.5]),
        ([ 0.5, 0.5], [ 0.5, 0.0]),
        ([ 0.5, 0.0], [-0.5, 0.0]),
    ];
    let w_strokes: &[([f32;2],[f32;2])] = &[
        ([-0.5, 1.0], [-0.2, 0.0]),
        ([-0.2, 0.0], [ 0.0, 0.5]),
        ([ 0.0, 0.5], [ 0.2, 0.0]),
        ([ 0.2, 0.0], [ 0.5, 1.0]),
    ];

    // ── Cardinal letter strokes: N, E, S, W ──────────────────────────────────
    // All at same size as NW per-character: lw=10, lh=16, gap=6 above tick top (y=26).
    // N=cyan, S=warm-red, E/W=grey (same as diagonals).
    let lw = 10.0_f32;
    let lh = 16.0_f32;

    // (compass_direction_3d, bottom-centre_world_pos, color, strokes)
    let letters: &[(Vec3, Vec3, Color, &[([f32;2],[f32;2])])] = &[
        (
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 26.0, -HORIZ_R),
            Color::srgba(0.40, 0.90, 1.00, 0.95),
            n_strokes,
        ),
        (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(HORIZ_R, 26.0, 0.0),
            Color::srgba(0.65, 0.65, 0.65, 0.75),
            e_strokes,
        ),
        (
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 26.0, HORIZ_R),
            Color::srgba(1.00, 0.55, 0.45, 0.95),
            s_strokes,
        ),
        (
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(-HORIZ_R, 26.0, 0.0),
            Color::srgba(0.65, 0.65, 0.65, 0.75),
            w_strokes,
        ),
    ];

    for &(d3d, origin, color, strokes) in letters {
        let right = d3d.cross(Vec3::Y);
        for &(a, b) in strokes {
            let pa = origin + right * (a[0] * lw) + Vec3::Y * (a[1] * lh);
            let pb = origin + right * (b[0] * lw) + Vec3::Y * (b[1] * lh);
            gizmos.line(pa, pb, color);
        }
    }

    // ── Diagonal two-character labels: NE, SE, SW, NW ────────────────────────
    // Each label is two narrow characters side by side.
    // Per-character: cw=10, ch=16. Spacing between chars: sp=2.
    // Label gap above tick top: 6 units.
    let cw = 10.0_f32;
    let ch = 16.0_f32;
    let sp = 2.0_f32;
    let diag_gap = 6.0_f32;
    let half_offset = cw / 2.0 + sp / 2.0; // distance from label centre to each char centre

    // (dx, dz, left_strokes, right_strokes)
    let diag_labels: &[(f32, f32, &[([f32;2],[f32;2])], &[([f32;2],[f32;2])])] = &[
        ( 1.0, -1.0, n_strokes, e_strokes), // NE
        ( 1.0,  1.0, s_strokes, e_strokes), // SE
        (-1.0,  1.0, s_strokes, w_strokes), // SW
        (-1.0, -1.0, n_strokes, w_strokes), // NW
    ];
    let diag_color = Color::srgba(0.65, 0.65, 0.65, 0.75);

    for &(dx, dz, left_s, right_s) in diag_labels {
        let d = Vec2::new(dx, dz).normalize();
        let d3d = Vec3::new(d.x, 0.0, d.y);
        let right = d3d.cross(Vec3::Y);
        let label_centre = Vec3::new(d.x * HORIZ_R, 20.0 + diag_gap, d.y * HORIZ_R);

        for &(a, b) in left_s {
            let pa = label_centre - right * (half_offset - a[0] * cw) + Vec3::Y * (a[1] * ch);
            let pb = label_centre - right * (half_offset - b[0] * cw) + Vec3::Y * (b[1] * ch);
            gizmos.line(pa, pb, diag_color);
        }
        for &(a, b) in right_s {
            let pa = label_centre + right * (half_offset + a[0] * cw) + Vec3::Y * (a[1] * ch);
            let pb = label_centre + right * (half_offset + b[0] * cw) + Vec3::Y * (b[1] * ch);
            gizmos.line(pa, pb, diag_color);
        }
    }

    // ── Zenith marker — always-on small ring at the top of the sky dome ────────
    let zenith_color = Color::srgba(0.80, 0.80, 0.80, 0.70);
    let zr = 15.0_f32;
    for i in 0..24_u32 {
        let a0 = i as f32 / 24.0 * TAU;
        let a1 = (i + 1) as f32 / 24.0 * TAU;
        gizmos.line(
            Vec3::new(zr * a0.cos(), SKY_R, zr * a0.sin()),
            Vec3::new(zr * a1.cos(), SKY_R, zr * a1.sin()),
            zenith_color,
        );
    }

    // ── Local meridian arc (N → Zenith → S) — gated on the Equator toggle ─────
    if equator_vis.0 {
        let meridian_color = Color::srgba(0.65, 0.70, 0.70, 0.55);
        for i in 0..40_u32 {
            let t0 = i as f32 / 40.0 * (TAU / 2.0);
            let t1 = (i + 1) as f32 / 40.0 * (TAU / 2.0);
            gizmos.line(
                Vec3::new(0.0, t0.sin() * SKY_R, -t0.cos() * SKY_R),
                Vec3::new(0.0, t1.sin() * SKY_R, -t1.cos() * SKY_R),
                meridian_color,
            );
        }
    }
}

// ── Sun and Moon 24-hour path arcs ───────────────────────────────────────────

/// Draw 24-hour sky-path arcs for the Sun and Moon.
///
/// Samples 48 steps (30-min intervals, ±12 h) by rotating Earth's current
/// orientation around its spin axis.  Sun and Moon ecliptic positions are held
/// fixed (< 1° error for Sun, < 7° for Moon over 12 h — acceptable for arcs).
///
/// **Horizon clipping**: every segment is clipped to y ≥ 0 by linear interpolation.
/// When the direction crosses y = 0, the endpoint is computed as:
///   `clip = p.lerp(q, p.y / (p.y - q.y))`
/// so the arc reaches exactly to the horizon with no gap.
///
/// **Circumpolar closure**: if both the first (t = -12 h) and last (t = +12 h)
/// sample directions are above the horizon the body never sets; a closing segment
/// from last to first is drawn to complete the circle.
pub fn draw_surface_path_arcs(
    mut gizmos: Gizmos<SurfaceViewGizmos>,
    surface_active: Res<SurfaceWindowActive>,
    sim_state: Res<CurrentSimState>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
) {
    if !surface_active.0 { return; }

    let state = &sim_state.0;
    let lat = lat_deg.0.clamp(-89.99, 89.99);
    let lon = lon_deg.0;

    let lat_r = lat.to_radians();
    let lon_r = lon.to_radians();
    let body_dir = DVec3::new(lat_r.cos() * lon_r.cos(), lat_r.cos() * lon_r.sin(), lat_r.sin());

    let spin_axis = (state.earth.orientation * DVec3::Z).normalize_or_zero();
    if spin_axis.length_squared() < 0.5 { return; }

    let spin_rate = DTAU / EARTH_SIDEREAL_DAY_S;

    const SAMPLES: usize = 48;
    let sun_color  = Color::srgba(1.00, 0.85, 0.10, 0.80);
    let moon_color = Color::srgba(0.75, 0.80, 0.95, 0.60);

    let mut sun_dirs:  Vec<Vec3> = Vec::with_capacity(SAMPLES + 1);
    let mut moon_dirs: Vec<Vec3> = Vec::with_capacity(SAMPLES + 1);

    for i in 0..=SAMPLES {
        let dt = (i as f64 / SAMPLES as f64 - 0.5) * 86_400.0; // ±12 h

        let spin   = DQuat::from_axis_angle(spin_axis, spin_rate * dt);
        let orient = spin * state.earth.orientation;

        let zenith_ecl = orient * body_dir;
        let r_obs = state.earth.position_m + EARTH_RADIUS_M * zenith_ecl;

        let (zenith, north, east) = observer_local_frame(lat, lon, orient);

        sun_dirs.push(enu_to_bevy_local(state.sun.position_m  - r_obs, east, north, zenith));
        moon_dirs.push(enu_to_bevy_local(state.moon.position_m - r_obs, east, north, zenith));
    }

    draw_arc(&mut gizmos, &sun_dirs,  PATH_R, sun_color);
    draw_arc(&mut gizmos, &moon_dirs, PATH_R, moon_color);
}

// ── Seasonal Sun path comparison arcs ────────────────────────────────────────

/// Draw faint analytical Sun-path arcs for summer solstice, equinox, and winter
/// solstice at the current observer latitude, gated on the main-window
/// Tropics and Equator toggles respectively.
///
/// Formula (spherical astronomy, H = hour angle, 0 = solar noon, φ = latitude,
/// δ = declination):
///   sin(alt) = sin(φ)·sin(δ) + cos(φ)·cos(δ)·cos(H)
/// ENU → Bevy (X=East, Y=Up, Z=−North):
///   x = −cos(δ)·sin(H),  y = sin(alt),  z = −(sin(δ)·cos(φ) − cos(δ)·cos(H)·sin(φ))
///
/// H sweeps −π … +π; the existing horizon-clipping and circumpolar-closure
/// logic from `draw_arc` handles polar regions automatically.
pub fn draw_seasonal_arcs(
    mut gizmos: Gizmos<SurfaceViewGizmos>,
    surface_active: Res<SurfaceWindowActive>,
    lat_deg: Res<ObserverLatDeg>,
    equator_vis: Res<EquatorVisible>,
    tropics_vis: Res<TropicsLatLinesVisible>,
) {
    if !surface_active.0 { return; }

    let show_equinox  = equator_vis.0;
    let show_solstice = tropics_vis.0;
    if !show_equinox && !show_solstice { return; }

    let lat = (lat_deg.0 as f32).clamp(-89.99, 89.99).to_radians();
    let sin_lat = lat.sin();
    let cos_lat = lat.cos();

    // (declination_rad, color, visible)
    // High-luminosity colours chosen to contrast against both dark night sky
    // and bright daytime blue sky (0.38, 0.62, 1.00).
    let seasons: &[(f32, Color, bool)] = &[
        ( 23.5_f32.to_radians(), Color::srgba(1.00, 0.95, 0.20, 0.45), show_solstice), // bright yellow
        (  0.0_f32,              Color::srgba(0.90, 0.90, 0.90, 0.38), show_equinox),  // bright white
        (-23.5_f32.to_radians(), Color::srgba(0.20, 0.95, 1.00, 0.45), show_solstice), // bright cyan
    ];

    const STEPS: usize = 72;
    let mut dirs: Vec<Vec3> = Vec::with_capacity(STEPS + 1);

    for &(dec, color, visible) in seasons {
        if !visible { continue; }
        let sin_dec = dec.sin();
        let cos_dec = dec.cos();
        dirs.clear();

        for i in 0..=STEPS {
            // H in [−π, +π]: i=0 → midnight, i=STEPS/2 → noon.
            let h = (i as f32 / STEPS as f32 - 0.5) * TAU;
            let cos_h = h.cos();
            let sin_h = h.sin();

            // ENU unit vector to sun position at hour angle H.
            let e =  -cos_dec * sin_h;
            let n =   sin_dec * cos_lat - cos_dec * cos_h * sin_lat;
            let u =   sin_dec * sin_lat + cos_dec * cos_h * cos_lat;

            // Bevy observer frame: X=East, Y=Up, Z=−North.
            dirs.push(Vec3::new(e, u, -n).normalize_or_zero());
        }

        draw_arc(&mut gizmos, &dirs, PATH_R - 2.0, color);
    }
}

// ── Private helpers ───────────────────────────────────────────────────────────

/// Draw an arc of direction samples with horizon clipping and circumpolar closure.
fn draw_arc(gizmos: &mut Gizmos<SurfaceViewGizmos>, dirs: &[Vec3], r: f32, c: Color) {
    for w in dirs.windows(2) {
        draw_clipped(gizmos, w[0], w[1], r, c);
    }
    // Close the loop for circumpolar bodies (first and last both above horizon).
    if dirs.first().map_or(false, |d| d.y > 0.0) && dirs.last().map_or(false, |d| d.y > 0.0) {
        draw_clipped(gizmos, *dirs.last().unwrap(), *dirs.first().unwrap(), r, c);
    }
}

/// Draw a single segment from p to q (both scaled by r), clipped to y ≥ 0.
fn draw_clipped(gizmos: &mut Gizmos<SurfaceViewGizmos>, p: Vec3, q: Vec3, r: f32, c: Color) {
    match (p.y > 0.0, q.y > 0.0) {
        (true, true) => {
            gizmos.line(p * r, q * r, c);
        }
        (true, false) => {
            let clip = p.lerp(q, p.y / (p.y - q.y));
            gizmos.line(p * r, clip * r, c);
        }
        (false, true) => {
            let clip = p.lerp(q, p.y / (p.y - q.y));
            gizmos.line(clip * r, q * r, c);
        }
        (false, false) => {}
    }
}

// ── SV-05: Orient the surface directional light toward the Sun ───────────────

/// Orient the surface-scene directional light so it shines from the Sun's direction.
/// Runs each frame so the Moon's phase tracks the Sun as time advances.
pub fn update_surface_lights(
    surface_active: Res<SurfaceWindowActive>,
    sky: Res<LocalSky>,
    mut lights_q: Query<&mut Transform, With<SurfaceSunLight>>,
) {
    if !surface_active.0 { return; }
    let sun_dir = sky.sun.dir;
    if sun_dir.length_squared() < 0.1 { return; }
    let up = if sun_dir.dot(Vec3::Y).abs() > 0.99 { Vec3::Z } else { Vec3::Y };
    for mut t in lights_q.iter_mut() {
        t.look_to(-sun_dir, up);
    }
}

/// Project a topocentric vector onto the observer's ENU basis and return a unit
/// direction in the observer-scene Bevy frame (X=East, Y=Up, Z=-North).
fn enu_to_bevy_local(v: DVec3, east: DVec3, north: DVec3, zenith: DVec3) -> Vec3 {
    if v.length_squared() < 1.0 { return Vec3::NEG_Z; }
    Vec3::new(v.dot(east) as f32, v.dot(zenith) as f32, -v.dot(north) as f32).normalize_or_zero()
}
