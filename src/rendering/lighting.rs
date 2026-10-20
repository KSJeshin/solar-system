use bevy::prelude::*;
use bevy::render::view::RenderLayers;
use crate::rendering::scale::ScaleConfig;
use crate::simulation::state::CurrentSimState;

#[derive(Component)]
pub struct SunLightMarker;

pub fn setup_lighting(mut commands: Commands) {
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 12.0,
    });

    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.97, 0.92),
            intensity: 3_000_000.0,
            range: 150.0,
            radius: 1.5,
            shadows_enabled: false,
            ..default()
        },
        Transform::IDENTITY,
        SunLightMarker,
        Name::new("SunLight"),
        RenderLayers::from_layers(&[0, 1, 3, 4]),
    ));
}

/// Move the point light to the Sun's current Bevy position every frame.
/// Required because the floating-origin system shifts the Sun away from world
/// origin whenever a non-Sun body is followed.
pub fn sync_sun_light(
    sim_state: Res<CurrentSimState>,
    scale: Res<ScaleConfig>,
    mut query: Query<(&mut Transform, &mut PointLight), With<SunLightMarker>>,
) {
    let sun_pos = scale.ecliptic_to_bevy(sim_state.0.sun.position_m);
    for (mut t, mut light) in query.iter_mut() {
        t.translation = sun_pos;
        light.radius  = scale.sun_radius;
    }
}
