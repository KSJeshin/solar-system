use bevy::prelude::*;
use crate::astronomy::model::body_state::BodyId;
use crate::simulation::state::CurrentSimState;
use super::scale::{BodySizeMultipliers, ScaleConfig};

#[derive(Resource)]
pub struct LabelsVisible(pub bool);

impl Default for LabelsVisible {
    fn default() -> Self {
        Self(true)
    }
}

#[derive(Component)]
pub struct BodyMarker(pub BodyId);

#[derive(Component)]
pub struct LabelMarker(pub BodyId);

pub fn spawn_bodies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    scale: Res<ScaleConfig>,
) {
    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(32, 16));

    let sun_mat = materials.add(StandardMaterial {
        emissive: LinearRgba::new(1.4, 1.2, 0.5, 1.0),
        base_color: Color::srgb(1.0, 0.9, 0.5),
        ..default()
    });
    commands.spawn((
        Mesh3d(sphere.clone()),
        MeshMaterial3d(sun_mat),
        Transform::from_scale(Vec3::splat(scale.sun_radius)),
        BodyMarker(BodyId::Sun),
        Name::new("Sun"),
    ));

    let earth_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.2, 0.45, 0.8),
        perceptual_roughness: 0.7,
        ..default()
    });
    commands.spawn((
        Mesh3d(sphere.clone()),
        MeshMaterial3d(earth_mat),
        Transform::from_scale(Vec3::splat(scale.earth_radius)),
        BodyMarker(BodyId::Earth),
        Name::new("Earth"),
    ));

    let moon_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.6, 0.6, 0.6),
        perceptual_roughness: 0.9,
        ..default()
    });
    commands.spawn((
        Mesh3d(sphere.clone()),
        MeshMaterial3d(moon_mat),
        Transform::from_scale(Vec3::splat(scale.moon_radius)),
        BodyMarker(BodyId::Moon),
        Name::new("Moon"),
    ));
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
    multipliers: Res<BodySizeMultipliers>,
    mut bodies: Query<(&BodyMarker, &mut Transform)>,
) {
    let state = &sim_state.0;
    let sun_bevy = scale.ecliptic_to_bevy(state.sun.position_m);
    let earth_bevy = scale.ecliptic_to_bevy(state.earth.position_m);
    let moon_offset = state.moon.position_m - state.earth.position_m;
    let moon_bevy =
        earth_bevy + scale.ecliptic_offset_to_bevy(moon_offset, scale.moon_distance_factor);

    for (marker, mut transform) in bodies.iter_mut() {
        let (pos, q, display_radius) = match marker.0 {
            BodyId::Sun => (sun_bevy, state.sun.orientation, scale.sun_radius * multipliers.sun),
            BodyId::Earth => (earth_bevy, state.earth.orientation, scale.earth_radius * multipliers.earth),
            BodyId::Moon => (moon_bevy, state.moon.orientation, scale.moon_radius * multipliers.moon),
        };
        transform.translation = pos;
        // Ecliptic DQuat → Bevy Quat: axis permutation (ax, ay, az) → (ax, az, −ay)
        transform.rotation =
            Quat::from_xyzw(q.x as f32, q.z as f32, -q.y as f32, q.w as f32);
        transform.scale = Vec3::splat(display_radius);
    }
}

pub fn update_labels(
    camera_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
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
