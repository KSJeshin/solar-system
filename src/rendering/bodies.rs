use bevy::image::{ImageAddressMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::prelude::*;
use bevy::render::view::RenderLayers;
use crate::astronomy::model::body_state::BodyId;
use crate::camera::controller::{MainCamera, SurfaceWindowActive};
use crate::simulation::clock::MasterClock;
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

#[derive(Resource)]
pub struct EarthTextures {
    pub handles: [Handle<Image>; 12],
    current_month: u8,
}

#[derive(Component)]
pub struct BodyMarker(pub BodyId);

#[derive(Component)]
pub struct LabelMarker(pub BodyId);

#[derive(Component)]
pub struct EmbLabel;

pub fn spawn_bodies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    scale: Res<ScaleConfig>,
    mode: Res<SurfaceMode>,
) {
    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(128, 64));

    let sun_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(2.5, 2.2, 1.6),
        base_color_texture: Some(asset_server.load("textures/sun.jpg")),
        unlit: true,
        ..default()
    });
    let earth_plain = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.45, 0.8),
        perceptual_roughness: 0.7,
        ..default()
    });
    // Earth textures need AddressMode::Repeat so the uv_transform U-shift of 0.5
    // (which aligns the Blue Marble prime meridian with body +X) wraps cleanly
    // at the antimeridian seam instead of clamping to the edge colour.
    let earth_sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::default()
    });
    let earth_handles: [Handle<Image>; 12] = std::array::from_fn(|i| {
        let sampler = earth_sampler.clone();
        asset_server.load_with_settings(
            format!("textures/earth/earth_{:02}.jpg", i + 1),
            move |s: &mut ImageLoaderSettings| { s.sampler = sampler.clone(); },
        )
    });
    // uv_transform shifts U by 0.5 (= 180° longitude), moving the Blue Marble
    // prime meridian from texture-centre (U=0.5) to mesh +X (U=0).  This keeps
    // earth.rotation * Vec3::X == Prime Meridian throughout the codebase so all
    // lon-based overlay and observer code works without any offset.
    let earth_featured = materials.add(StandardMaterial {
        base_color: Color::srgb(2.0, 2.0, 2.0),
        base_color_texture: Some(earth_handles[0].clone()),
        perceptual_roughness: 0.7,
        uv_transform: Affine2::from_translation(Vec2::new(0.5, 0.0)),
        ..default()
    });
    let moon_plain = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.6, 0.6),
        perceptual_roughness: 0.9,
        ..default()
    });
    let moon_featured = materials.add(StandardMaterial {
        base_color: Color::srgb(2.0, 2.0, 2.0),
        base_color_texture: Some(asset_server.load("textures/moon.jpg")),
        perceptual_roughness: 0.9,
        ..default()
    });

    let earth_mat = match *mode { SurfaceMode::Plain => earth_plain.clone(), SurfaceMode::Featured => earth_featured.clone() };
    let moon_mat  = match *mode { SurfaceMode::Plain => moon_plain.clone(),  SurfaceMode::Featured => moon_featured.clone() };

    let sun_layers   = RenderLayers::layer(0);
    let earth_layers = RenderLayers::from_layers(&[0, 4]);
    let moon_layers  = RenderLayers::from_layers(&[0, 3]);
    commands.spawn((Mesh3d(sphere.clone()), MeshMaterial3d(sun_mat.clone()),  Transform::from_scale(Vec3::splat(scale.sun_radius)),   BodyMarker(BodyId::Sun),   Name::new("Sun"),   sun_layers));
    commands.spawn((Mesh3d(sphere.clone()), MeshMaterial3d(earth_mat),        Transform::from_scale(Vec3::splat(scale.earth_radius)), BodyMarker(BodyId::Earth), Name::new("Earth"), earth_layers));
    commands.spawn((Mesh3d(sphere),        MeshMaterial3d(moon_mat),          Transform::from_scale(Vec3::splat(scale.moon_radius)),  BodyMarker(BodyId::Moon),  Name::new("Moon"),  moon_layers));

    commands.insert_resource(BodyMaterials { sun: sun_mat, earth_plain, earth_featured, moon_plain, moon_featured });
    commands.insert_resource(EarthTextures { handles: earth_handles, current_month: 1 });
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
    commands.spawn((
        Text::new("EMB"),
        TextFont { font_size: 13.0, ..default() },
        TextColor(Color::srgba(1.0, 0.75, 0.10, 0.85)),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
        ZIndex(100),
        Visibility::Hidden,
        EmbLabel,
    ));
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
        // Earth: longitude alignment is handled by uv_transform on the material
        // (U shift of 0.5), so no mesh rotation is needed — earth.rotation * Vec3::X
        // correctly equals the Prime Meridian direction throughout the codebase.
        // Moon: Rz(π) corrects both the longitude offset and the north/south inversion
        // present in the Solar System Scope texture.
        let sim_rot = Quat::from_xyzw(q.x as f32, q.z as f32, -q.y as f32, q.w as f32);
        let pole_align = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        let tex_offset = if marker.0 == BodyId::Moon {
            Quat::from_rotation_z(std::f32::consts::PI)
        } else {
            Quat::IDENTITY
        };
        transform.rotation = sim_rot * pole_align * tex_offset;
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
    surface_active: Res<SurfaceWindowActive>,
) {
    if !labels_visible.0 || surface_active.0 {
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

pub fn sync_earth_texture(
    clock: Res<MasterClock>,
    mut earth_textures: ResMut<EarthTextures>,
    mats: Res<BodyMaterials>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let month = sim_time_to_month(clock.sim_time.to_jd());
    if month == earth_textures.current_month { return; }
    earth_textures.current_month = month;
    if let Some(mat) = materials.get_mut(&mats.earth_featured) {
        mat.base_color_texture = Some(earth_textures.handles[(month - 1) as usize].clone());
    }
}


fn sim_time_to_month(jd: f64) -> u8 {
    let jd = jd.floor() as i64;
    let l = jd + 68569;
    let n = 4 * l / 146097;
    let l = l - (146097 * n + 3) / 4;
    let i = 4000 * (l + 1) / 1461001;
    let l = l - 1461 * i / 4 + 31;
    let j = 80 * l / 2447;
    let lm = j / 11;
    let m = j + 2 - 12 * lm;
    m.clamp(1, 12) as u8
}

