use bevy::prelude::*;

pub fn setup_lighting(mut commands: Commands) {
    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 12.0, // low ambient so the night side is visibly dark
    });

    // Point light at the Sun (origin in display space).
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
        Name::new("SunLight"),
    ));
}
