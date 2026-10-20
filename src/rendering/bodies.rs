use bevy::prelude::*;
use bevy::render::{
    render_asset::RenderAssetUsages,
    render_resource::{Extent3d, TextureDimension, TextureFormat},
    view::RenderLayers,
};
use crate::astronomy::model::body_state::BodyId;
use crate::camera::controller::MainCamera;
use crate::simulation::state::CurrentSimState;
use super::scale::{BodySizeMultipliers, DisplayScaleMode, ScaleConfig};

#[derive(Resource)]
pub struct LabelsVisible(pub bool);

impl Default for LabelsVisible {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Resource, Default, PartialEq, Clone, Copy, Eq)]
pub enum SurfaceMode { Plain, #[default] Featured }

#[derive(Resource)]
pub struct BodyMaterials {
    pub sun:            Handle<StandardMaterial>,
    pub earth_plain:    Handle<StandardMaterial>,
    pub earth_featured: Handle<StandardMaterial>,
    pub moon_plain:     Handle<StandardMaterial>,
    pub moon_featured:  Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct BodyMarker(pub BodyId);

#[derive(Component)]
pub struct LabelMarker(pub BodyId);

pub fn spawn_bodies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    scale: Res<ScaleConfig>,
    mode: Res<SurfaceMode>,
) {
    // Higher stack count gives smoother icecap boundaries and continent edges
    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(64, 32));

    let sun_mat = materials.add(StandardMaterial {
        emissive: LinearRgba::new(1.4, 1.2, 0.5, 1.0),
        base_color: Color::srgb(1.0, 0.9, 0.5),
        ..default()
    });
    let earth_plain = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.45, 0.8),
        perceptual_roughness: 0.7,
        ..default()
    });
    let earth_tex      = images.add(generate_earth_texture());
    let earth_featured = materials.add(StandardMaterial {
        base_color_texture: Some(earth_tex),
        perceptual_roughness: 0.7,
        ..default()
    });
    let moon_plain = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.6, 0.6),
        perceptual_roughness: 0.9,
        ..default()
    });
    let moon_tex      = images.add(generate_moon_texture());
    let moon_featured = materials.add(StandardMaterial {
        base_color_texture: Some(moon_tex),
        perceptual_roughness: 0.9,
        ..default()
    });

    let earth_mat = match *mode { SurfaceMode::Plain => earth_plain.clone(), SurfaceMode::Featured => earth_featured.clone() };
    let moon_mat  = match *mode { SurfaceMode::Plain => moon_plain.clone(),  SurfaceMode::Featured => moon_featured.clone() };

    let sun_layers   = RenderLayers::from_layers(&[0, 1]);
    let earth_layers = RenderLayers::from_layers(&[0, 1, 4]);
    let moon_layers  = RenderLayers::from_layers(&[0, 1, 3]);
    commands.spawn((Mesh3d(sphere.clone()), MeshMaterial3d(sun_mat.clone()),  Transform::from_scale(Vec3::splat(scale.sun_radius)),   BodyMarker(BodyId::Sun),   Name::new("Sun"),   sun_layers));
    commands.spawn((Mesh3d(sphere.clone()), MeshMaterial3d(earth_mat),        Transform::from_scale(Vec3::splat(scale.earth_radius)), BodyMarker(BodyId::Earth), Name::new("Earth"), earth_layers));
    commands.spawn((Mesh3d(sphere),        MeshMaterial3d(moon_mat),          Transform::from_scale(Vec3::splat(scale.moon_radius)),  BodyMarker(BodyId::Moon),  Name::new("Moon"),  moon_layers));

    commands.insert_resource(BodyMaterials { sun: sun_mat, earth_plain, earth_featured, moon_plain, moon_featured });
}

pub fn spawn_labels(mut commands: Commands) {
    for (id, name) in [
        (BodyId::Sun, "Sun"),
        (BodyId::Earth, "Earth"),
        (BodyId::Moon, "Moon"),
    ] {
        commands.spawn((
            Text::new(name),
            TextFont { font_size: 14.0, ..default() },
            TextColor(Color::WHITE),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            ZIndex(100),
            Visibility::Visible,
            LabelMarker(id),
        ));
    }
}

pub fn sync_body_transforms(
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    scale_mode: Res<DisplayScaleMode>,
    multipliers: Res<BodySizeMultipliers>,
    mut bodies: Query<(&BodyMarker, &mut Transform)>,
) {
    let state = &sim_state.0;
    let sun_bevy = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_bevy = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_bevy =
        earth_bevy + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    // In True scale the sizes are physically fixed; size sliders are ignored.
    let (ms, me, mm) = if *scale_mode == DisplayScaleMode::True {
        (1.0_f32, 1.0_f32, 1.0_f32)
    } else {
        (multipliers.sun, multipliers.earth, multipliers.moon)
    };

    for (marker, mut transform) in bodies.iter_mut() {
        let (pos, q, display_radius) = match marker.0 {
            BodyId::Sun   => (sun_bevy,   state.sun.orientation,   scale.sun_radius   * ms),
            BodyId::Earth => (earth_bevy, state.earth.orientation, scale.earth_radius * me),
            BodyId::Moon  => (moon_bevy,  state.moon.orientation,  scale.moon_radius  * mm),
        };
        transform.translation = pos;
        // Ecliptic DQuat → Bevy Quat: axis permutation (ax, ay, az) → (ax, az, −ay).
        // Bevy's UV sphere poles are at ±Z in mesh local space, but the simulation
        // quaternion maps local +Y → world north (after axis permutation).
        // Rx(−90°) pre-rotates the mesh so its native +Z pole aligns with +Y,
        // making texture poles land exactly on the geographic poles.
        let sim_rot = Quat::from_xyzw(q.x as f32, q.z as f32, -q.y as f32, q.w as f32);
        transform.rotation = sim_rot * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        transform.scale = Vec3::splat(display_radius);
    }
}

pub fn sync_surface_mode(
    mode: Res<SurfaceMode>,
    mats: Res<BodyMaterials>,
    mut bodies: Query<(&BodyMarker, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if !mode.is_changed() { return; }
    for (marker, mut mat) in bodies.iter_mut() {
        mat.0 = match marker.0 {
            BodyId::Sun   => mats.sun.clone(),
            BodyId::Earth => match *mode { SurfaceMode::Plain => mats.earth_plain.clone(), SurfaceMode::Featured => mats.earth_featured.clone() },
            BodyId::Moon  => match *mode { SurfaceMode::Plain => mats.moon_plain.clone(),  SurfaceMode::Featured => mats.moon_featured.clone() },
        };
    }
}

pub fn update_labels(
    camera_q: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    bodies: Query<(&BodyMarker, &Transform)>,
    mut labels: Query<(&LabelMarker, &mut Node, &mut Visibility)>,
    labels_visible: Res<LabelsVisible>,
) {
    if !labels_visible.0 {
        for (_, _, mut vis) in labels.iter_mut() {
            *vis = Visibility::Hidden;
        }
        return;
    }

    let Ok((camera, camera_gt)) = camera_q.get_single() else {
        return;
    };

    for (label, mut node, mut vis) in labels.iter_mut() {
        let Some(world_pos) = bodies
            .iter()
            .find(|(m, _)| m.0 == label.0)
            .map(|(_, t)| t.translation)
        else {
            continue;
        };

        match camera.world_to_viewport(camera_gt, world_pos) {
            Ok(vp) => {
                node.left = Val::Px(vp.x + 8.0);
                node.top = Val::Px(vp.y - 20.0);
                *vis = Visibility::Visible;
            }
            Err(_) => {
                *vis = Visibility::Hidden;
            }
        }
    }
}

fn generate_earth_texture() -> Image {
    const W: u32 = 512;
    const H: u32 = 256;
    let mut data = vec![0u8; (W * H * 4) as usize];
    for y in 0..H {
        for x in 0..W {
            let lon = (x as f32 / W as f32) * 360.0;
            // UV sphere: v=0 at north pole (mesh +Z), y=0 = top of texture = north
            let lat = 90.0 - (y as f32 / H as f32) * 180.0;
            let [r, g, b, a] = earth_pixel(lat, lon);
            let i = ((y * W + x) * 4) as usize;
            data[i] = r; data[i + 1] = g; data[i + 2] = b; data[i + 3] = a;
        }
    }
    Image::new(
        Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn earth_pixel(lat: f32, lon: f32) -> [u8; 4] {
    let l = if lon > 180.0 { lon - 360.0 } else { lon };
    if is_earth_land(lat, l) {
        if lat.abs() > 64.0 { [210, 218, 224, 255] }
        else if lat.abs() < 15.0 { [55, 118, 42, 255] }
        else { [78, 130, 54, 255] }
    } else if lat.abs() > 68.0 { [218, 226, 233, 255] }
    else { [38, 80, 160, 255] }
}

fn is_earth_land(lat: f32, lon: f32) -> bool {
    // Ocean exclusions: clearly water bodies inside continental bounding boxes
    // Hudson Bay
    if lon > -95.0 && lon < -79.0 && lat > 51.0 && lat < 64.0 { return false; }
    // Caspian Sea
    if lon > 49.5 && lon < 54.5 && lat > 36.5 && lat < 47.5 { return false; }
    // Persian Gulf
    if lon > 48.5 && lon < 57.0 && lat > 24.0 && lat < 30.5 { return false; }

    // North America
    if lon > -168.0 && lon < -52.0 && lat > 7.0 && lat < 74.0 { return true; }
    // South America
    if lon > -82.0 && lon < -34.0 && lat > -57.0 && lat < 13.0 { return true; }
    // Greenland
    if lon > -57.0 && lon < -17.0 && lat > 59.0 && lat < 84.0 { return true; }
    // Europe
    if lon > -11.0 && lon < 42.0 && lat > 35.0 && lat < 72.0 { return true; }
    // Africa
    if lon > -18.0 && lon < 52.0 && lat > -35.0 && lat < 38.0 { return true; }
    // Arabian Peninsula + Middle East
    if lon > 26.0 && lon < 65.0 && lat > 10.0 && lat < 44.0 { return true; }
    // Asia main body
    if lon > 45.0 && lon < 145.0 && lat > 20.0 && lat < 74.0 { return true; }
    // South Asia (India)
    if lon > 68.0 && lon < 92.0 && lat > 6.0 && lat < 26.0 { return true; }
    // SE Asia mainland
    if lon > 92.0 && lon < 110.0 && lat > 0.0 && lat < 28.0 { return true; }
    // SE Asian islands
    if lon > 95.0 && lon < 142.0 && lat > -10.0 && lat < 22.0 { return true; }
    // Japan
    if lon > 129.0 && lon < 146.0 && lat > 30.0 && lat < 46.0 { return true; }
    // Australia
    if lon > 113.0 && lon < 154.0 && lat > -43.0 && lat < -11.0 { return true; }
    // New Zealand
    if lon > 166.0 && lon < 178.0 && lat > -47.0 && lat < -34.0 { return true; }
    // Antarctica
    if lat < -65.0 { return true; }
    false
}

fn generate_moon_texture() -> Image {
    const W: u32 = 256;
    const H: u32 = 128;
    let mut data = vec![0u8; (W * H * 4) as usize];
    for y in 0..H {
        for x in 0..W {
            let lon = (x as f32 / W as f32) * 360.0;
            let lat = 90.0 - (y as f32 / H as f32) * 180.0;
            let [r, g, b, a] = moon_pixel(lat, lon);
            let i = ((y * W + x) * 4) as usize;
            data[i] = r; data[i + 1] = g; data[i + 2] = b; data[i + 3] = a;
        }
    }
    Image::new(
        Extent3d { width: W, height: H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn moon_pixel(lat: f32, lon: f32) -> [u8; 4] {
    let l = if lon > 180.0 { lon - 360.0 } else { lon };
    let is_mare =
        (l > -22.0 && l < 15.0 && lat > 27.0 && lat < 47.0) ||   // Mare Imbrium
        (l > 14.0  && l < 30.0 && lat > 22.0 && lat < 40.0) ||   // Mare Serenitatis
        (l > 22.0  && l < 58.0 && lat > -5.0  && lat < 22.0) ||  // Mare Tranquillitatis
        (l > 53.0  && l < 65.0 && lat > 11.0  && lat < 23.0) ||  // Mare Crisium
        (l > -62.0 && l < -10.0 && lat > -20.0 && lat < 48.0) || // Oceanus Procellarum
        (l > -28.0 && l < 2.0  && lat > -30.0 && lat < -12.0) || // Mare Nubium
        (l > -43.0 && l < -26.0 && lat > -33.0 && lat < -18.0);  // Mare Humorum
    if is_mare { [95, 93, 90, 255] } else { [175, 172, 167, 255] }
}
