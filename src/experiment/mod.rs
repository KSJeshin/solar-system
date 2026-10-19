use bevy::prelude::*;
use crate::astronomy::time::constants::{
    EARTH_ECCENTRICITY, EARTH_OBLIQUITY_RAD, MOON_INCLINATION_RAD,
};

// ── Physical defaults (degrees / dimensionless) ───────────────────────────────

pub const DEFAULT_TILT_DEG:  f64 = EARTH_OBLIQUITY_RAD * 180.0 / std::f64::consts::PI;
pub const DEFAULT_INCL_DEG:  f64 = MOON_INCLINATION_RAD * 180.0 / std::f64::consts::PI;
pub const DEFAULT_ECC:       f64 = EARTH_ECCENTRICITY;

// ── Resource ──────────────────────────────────────────────────────────────────

/// Non-destructive parameter overrides for Experiment Mode.
/// Values are stored in degrees / dimensionless matching the UI sliders.
/// When any value differs from the physical default, the banner shows.
#[derive(Resource)]
pub struct ExperimentOverrides {
    pub axial_tilt_deg:       f64,
    pub moon_inclination_deg: f64,
    pub eccentricity:         f64,
}

impl Default for ExperimentOverrides {
    fn default() -> Self {
        Self {
            axial_tilt_deg:       DEFAULT_TILT_DEG,
            moon_inclination_deg: DEFAULT_INCL_DEG,
            eccentricity:         DEFAULT_ECC,
        }
    }
}

impl ExperimentOverrides {
    pub fn is_active(&self) -> bool {
        (self.axial_tilt_deg       - DEFAULT_TILT_DEG).abs() > 0.01
        || (self.moon_inclination_deg - DEFAULT_INCL_DEG).abs() > 0.01
        || (self.eccentricity         - DEFAULT_ECC).abs()      > 1e-5
    }

    pub fn reset(&mut self) {
        self.axial_tilt_deg       = DEFAULT_TILT_DEG;
        self.moon_inclination_deg = DEFAULT_INCL_DEG;
        self.eccentricity         = DEFAULT_ECC;
    }

    pub fn axial_tilt_rad(&self) -> f64 {
        self.axial_tilt_deg.to_radians()
    }

    pub fn moon_inclination_rad(&self) -> f64 {
        self.moon_inclination_deg.to_radians()
    }
}

// ── Banner marker ─────────────────────────────────────────────────────────────

#[derive(Component)]
pub struct ExperimentBanner;

// ── Plugin ────────────────────────────────────────────────────────────────────

pub struct ExperimentPlugin;

impl Plugin for ExperimentPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExperimentOverrides>()
            .add_systems(Startup, spawn_experiment_banner)
            .add_systems(Update, update_experiment_banner);
    }
}

fn spawn_experiment_banner(mut commands: Commands) {
    // Full-width transparent row at top — justifies banner text to center.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(4.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                ..default()
            },
            ZIndex(300),
            Visibility::Hidden,
            ExperimentBanner,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new("EXPERIMENT MODE - PARAMETERS MODIFIED"),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(1.0, 0.82, 0.18)),
                Node {
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.14, 0.09, 0.0, 0.92)),
            ));
        });
}

pub fn update_experiment_banner(
    overrides: Res<ExperimentOverrides>,
    mut banner_q: Query<&mut Visibility, With<ExperimentBanner>>,
) {
    if !overrides.is_changed() { return; }
    if let Ok(mut vis) = banner_q.get_single_mut() {
        *vis = if overrides.is_active() { Visibility::Visible } else { Visibility::Hidden };
    }
}
