use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::astronomy::time::constants::AU_M;
use crate::camera::controller::{CameraFollowTarget, CameraMode, SurfaceWindowActive};
use crate::information::{CurrentEclipseData, CurrentMoonPhase};
use crate::rendering::orientation::EclipseShadowsVisible;
use crate::observer::ObserverAltAz;
use crate::rendering::bodies::{LabelsVisible, SurfaceMode};
use crate::rendering::orientation::{
    BarycentreVisible, BodyLinesVisible, DateLineVisible,
    EarthEqPlaneVisible, EclipticPlaneVisible,
    EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible, LunarNodesVisible,
    MonthLabelsVisible, MoonPathVisible, ObserverLatDeg, ObserverLonDeg, ObserverVisible,
    OrientationVisible, OrbitsVisible, RightPanelPx, RotationAxesVisible, SunPathVisible,
    SunRaysVisible, TerminatorVisible, TropicsLatLinesVisible, UtcMeridianVisible,
};
use crate::rendering::moon_phase::{MoonPhaseSeeThrough, MoonPhaseVisible};
use crate::rendering::performance::PerformanceProfile;
use crate::rendering::scale::{BodySizeMultipliers, BODY_SIZE_MAX, BODY_SIZE_MIN, CustomMoonDistFactor, DisplayScaleMode};
use crate::simulation::{LibrationEnabled, MoonCustomPeriodDays, MoonRotationMode, SimModelKind, SliderDragActive};
use crate::astronomy::time::{sim_time_to_utc_date, SimTime};
use crate::camera::controller::OrbitCamera;
use crate::learning::{spawn_learn_tab_content, ScenarioCmd, ScenarioController, ScenarioRegistry};
use crate::simulation::clock::MasterClock;
use crate::experiment::{ExperimentOverrides, DEFAULT_ECC, DEFAULT_INCL_DEG, DEFAULT_TILT_DEG};
use crate::persistence::{
    gather_save_state, load_from_file, preset_default, preset_realistic,
    preset_true_scale, preset_zero_inclination, preset_zero_tilt,
    refresh_browser_list, save_to_file, PendingLoad, SaveBrowserList, SaveStatus,
};
use super::time::TooltipText;

// ── State ─────────────────────────────────────────────────────────────────────

/// Brief timed message shown in the main window overlay (e.g. "feature under development").
/// text is displayed for timer seconds then hidden. Re-used for any surface-camera notification.
#[derive(Resource, Default)]
pub struct SurfaceViewMessage {
    pub text: String,
    pub timer: f32,
}

/// Marker for the notification overlay text node.
#[derive(Component)]
pub struct SurfaceNotificationText;

/// Whether the developer metrics overlay (FPS / frame time) is visible.
#[derive(Resource, Default)]
pub struct DevMetricsVisible(pub bool);

/// Marker for the dev-metrics overlay text node.
#[derive(Component)]
pub struct DevMetricsText;

/// Button that sets a specific PerformanceProfile.
#[derive(Component, Clone, Copy)]
pub struct ProfileButton(pub PerformanceProfile);

#[derive(Resource, Default)]
pub struct ControlPanelCollapsed(pub bool);

#[derive(Resource, Default, PartialEq, Clone, Copy, Debug)]
pub enum ActiveControlTab {
    #[default]
    View,
    Bodies,
    Controls,
    Info,
    Help,
    Learn,
    Experiment,
    Saves,
}

// ── Marker components ─────────────────────────────────────────────────────────

#[derive(Component)]
pub struct ControlPanelContent;

#[derive(Component)]
pub struct ControlPanelToggle;

#[derive(Component)]
pub struct ControlPanelToggleText;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum ControlTab {
    View,
    Bodies,
    Controls,
    Info,
    Help,
    Learn,
    Experiment,
    Saves,
}

#[derive(Component)]
pub struct TabButton(pub ControlTab);

#[derive(Component)]
pub struct TabContent(pub ControlTab);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct SurfaceModeButton(pub SurfaceMode);

#[derive(Component, Clone, Copy)]
pub enum ToggleKind {
    Labels,
    Orientation,
    Orbits,
    BodyLines,
    RotAxes,
    Equator,
    Terminator,
    InertialRef,
    SunRays,
    Observer,
    TropicsLatLines,
    GeoGrid,
    EclipticPlane,
    EarthEqPlane,
    LunarNodes,
    Horizon,
    SunPath,
    MoonPath,
    MonthLabels,
    EclipseShadows,
    Libration,
    MoonPhase,
    PhaseThruEarth,
    UtcMeridian,
    DateLine,
    Barycentre,
}

#[derive(Component)]
pub struct ToggleButtonText(pub ToggleKind);

#[derive(Component, Clone, Copy, PartialEq)]
pub enum BodySizeSlider {
    Sun,
    Earth,
    Moon,
}

/// Tracks which body-size slider is currently being dragged.
/// Using a dedicated resource keeps the drag alive even when the cursor
/// wanders outside the 10 px-tall slider track.
#[derive(Resource, Default)]
pub struct DraggingBodySlider(pub Option<BodySizeSlider>);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct MoonModeButton(pub MoonRotationMode);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct ModelKindButton(pub SimModelKind);

#[derive(Component)]
pub struct MoonPeriodSlider;

#[derive(Component)]
pub struct MoonPeriodFill;

#[derive(Component)]
pub struct MoonPeriodLabel;

#[derive(Resource, Default)]
pub struct DraggingMoonPeriod(pub bool);

#[derive(Component)]
pub struct BodySizeFill(pub BodySizeSlider);

/// Tags a text node in the Info tab that shows a dynamic value.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum InfoValue {
    // Date & Time
    SimDate,
    TimeSpeed,
    // Simulation
    ModelKindDisplay,
    ScaleModeDisplay,
    ExperimentStatus,
    // Earth
    EarthOrbAngle,
    AxialTilt,
    // Moon
    MoonOrbAngle,
    // Moon Phase
    PhaseName,
    Illuminated,
    Elongation,
    // Distances
    EarthSunMkm,
    EarthSunAu,
    EarthMoonKm,
    // Observer
    ObserverLatDisplay,
    ObserverLonDisplay,
    SunAlt,
    SunAz,
    MoonAlt,
    MoonAz,
    // Eclipse
    EclipseKindDisplay,
    EclipseMagnitude,
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum ResetKind {
    View,
    Time,
    Scenario,
    Experiment,
    All,
}

#[derive(Component)]
pub struct ResetButton(pub ResetKind);

/// Button to switch between Orbit and SurfaceObserver camera modes.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct CameraModeButton(pub CameraMode);

/// Identifies observer lat/lon sliders.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum ObserverSlider { Lat, Lon }

/// Fill node for observer sliders.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct ObserverSliderFill(pub ObserverSlider);

/// Label node for observer sliders.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct ObserverSliderLabel(pub ObserverSlider);

/// Tracks which observer slider is currently being dragged.
#[derive(Resource, Default)]
pub struct DraggingObserverSlider(pub Option<ObserverSlider>);

#[derive(Component)]
pub struct BodySizeLabel(pub BodySizeSlider);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct CameraFollowButton(pub CameraFollowTarget);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct ScaleModeButton(pub DisplayScaleMode);

#[derive(Component)]
pub struct CustomDistSlider;

#[derive(Component)]
pub struct CustomDistFill;

#[derive(Component)]
pub struct CustomDistLabel;

#[derive(Resource, Default)]
pub struct DraggingCustomDist(pub bool);

#[derive(Component)]
pub struct CustomDistRow;

#[derive(Component)]
pub struct MoonPeriodRow;

// ── Experiment tab ─────────────────────────────────────────────────────────────

#[derive(Component, Clone, Copy, PartialEq)]
pub enum ExperimentSlider { Tilt, Inclination, Eccentricity }

#[derive(Component, Clone, Copy, PartialEq)]
pub struct ExperimentSliderFill(pub ExperimentSlider);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct ExperimentSliderLabel(pub ExperimentSlider);

#[derive(Component)]
pub struct ExperimentResetButton;

#[derive(Resource, Default)]
pub struct DraggingExperimentSlider(pub Option<ExperimentSlider>);

#[derive(Component)]
pub struct HelpScrollPane;

#[derive(Component)]
pub struct SaveStatusText;

#[derive(Component)]
pub struct SaveBrowserEntry(pub std::path::PathBuf);

#[derive(Component)]
pub struct SaveBrowserContainer;

#[derive(Component)]
pub struct SaveDirText;

#[derive(Component, Clone, Copy, PartialEq)]
pub enum SavePresetButton {
    Default,
    TrueScale,
    Realistic,
    ZeroTilt,
    ZeroInclination,
}

#[derive(Component, Clone, Copy, PartialEq)]
pub enum SaveActionButton { Save, Load, Refresh }

// ── Colors ─────────────────────────────────────────────────────────────────────

fn bg_panel() -> Color        { Color::srgba(0.07, 0.07, 0.10, 0.92) }
fn bg_tab_active() -> Color   { Color::srgb(0.24, 0.26, 0.40) }
fn bg_tab_inactive() -> Color { Color::srgb(0.12, 0.12, 0.18) }
fn bg_toggle_on() -> Color    { Color::srgb(0.40, 0.42, 0.56) }
fn bg_toggle_off() -> Color   { Color::srgb(0.18, 0.18, 0.24) }
fn bg_slider() -> Color       { Color::srgb(0.18, 0.18, 0.24) }
fn bg_slider_fill() -> Color  { Color::srgb(0.30, 0.52, 0.80) }
fn color_label() -> Color     { Color::srgb(0.65, 0.68, 0.82) }

// ── Spawn ─────────────────────────────────────────────────────────────────────

pub fn spawn_control_panel(mut commands: Commands, registry: Res<ScenarioRegistry>) {
    // Outer container: collapse toggle strip + panel content, side by side.
    commands
        // bottom: 90 keeps the right panel above the bottom time panel so
        // Day-slider clicks are not intercepted by the right panel's hit area.
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(90.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|outer| {
            // ── Collapse toggle strip (left edge) ─────────────────────────────
            outer
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(16.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.10, 0.15, 0.92)),
                    ControlPanelToggle,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("<"),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgba(0.7, 0.7, 0.85, 0.9)),
                        ControlPanelToggleText,
                    ));
                });

            // ── Panel content (collapsible) ───────────────────────────────────
            outer
                .spawn((
                    Node {
                        // Row: tab column (left) + content area (right)
                        flex_direction: FlexDirection::Row,
                        width: Val::Px(260.0),
                        ..default()
                    },
                    BackgroundColor(bg_panel()),
                    ControlPanelContent,
                ))
                .with_children(|panel| {
                    // ── Vertical tab column ───────────────────────────────────
                    panel
                        .spawn(Node {
                            width: Val::Px(48.0),
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|tabs| {
                            spawn_tab_button(tabs, ControlTab::View,       "View",  true);
                            spawn_tab_button(tabs, ControlTab::Info,       "Info",  false);
                            spawn_tab_button(tabs, ControlTab::Bodies,     "Body",  false);
                            spawn_tab_button(tabs, ControlTab::Learn,      "Learn", false);
                            spawn_tab_button(tabs, ControlTab::Experiment, "Exp.",  false);
                            spawn_tab_button(tabs, ControlTab::Saves,      "Save",  false);
                            spawn_tab_button(tabs, ControlTab::Controls,   "Keys",  false);
                            spawn_tab_button(tabs, ControlTab::Help,       "Help",  false);
                        });

                    // ── Content area ──────────────────────────────────────────
                    panel
                        .spawn(Node {
                            flex_grow: 1.0,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        })
                        .with_children(|area| {
                            // View tab
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(8.0),
                                    ..default()
                                },
                                TabContent(ControlTab::View),
                            ))
                            .with_children(|c| {
                                // Interface
                                spawn_view_group_header(c, "Interface");
                                spawn_toggle_row(c, "Labels",    ToggleKind::Labels,      true,  "Show / hide body name labels");
                                spawn_toggle_row(c, "Orient.",   ToggleKind::Orientation, true,  "Show / hide orientation widget");
                                spawn_toggle_row(c, "PhaseVw",   ToggleKind::MoonPhase,       true,  "Show / hide Moon phase overlay (top-left corner); shows Earth phase when following Moon");
                                spawn_toggle_row(c, "PhaseThr",  ToggleKind::PhaseThruEarth, false, "Keep Moon phase visible even when Moon is below the horizon (camera points through Earth)");

                                // Body geometry
                                spawn_view_group_header(c, "Body geometry");
                                spawn_toggle_row(c, "Equator",   ToggleKind::Equator,          false, "Show / hide equatorial circles");
                                spawn_toggle_row(c, "GeoGrid",   ToggleKind::GeoGrid,           false, "Show / hide latitude/longitude grid on Earth");
                                spawn_toggle_row(c, "UTC Mer.",  ToggleKind::UtcMeridian,       true,  "Show / hide prime meridian (0 longitude) on Earth");
                                spawn_toggle_row(c, "Date Line", ToggleKind::DateLine,          false, "Show / hide International Date Line (180 longitude) on Earth");
                                spawn_toggle_row(c, "Rot.Axes",  ToggleKind::RotAxes,           true,  "Show / hide rotation axes");
                                spawn_toggle_row(c, "Termintr",  ToggleKind::Terminator,        true,  "Show / hide day/night terminator ring");
                                spawn_toggle_row(c, "Tropics",   ToggleKind::TropicsLatLines,   false, "Show / hide Tropics of Cancer & Capricorn + polar circles");

                                // Orbital geometry
                                spawn_view_group_header(c, "Orbital geometry");
                                spawn_toggle_row(c, "Body Lines", ToggleKind::BodyLines,    true,  "Show / hide connector lines");
                                spawn_toggle_row(c, "Ecliptic",   ToggleKind::EclipticPlane, false, "Show / hide ecliptic plane (Earth's orbital plane)");
                                spawn_toggle_row(c, "Eq.Plane",   ToggleKind::EarthEqPlane,  false, "Show / hide Earth equatorial plane");
                                spawn_toggle_row(c, "Inert.Ref",  ToggleKind::InertialRef,   false, "Show / hide inertial reference direction (vernal equinox - L-02)");
                                spawn_toggle_row(c, "LunNodes",   ToggleKind::LunarNodes,    false, "Show / hide lunar ascending/descending node line");
                                spawn_toggle_row(c, "Barycentre", ToggleKind::Barycentre,    false, "Show / hide Earth-Moon barycentre (EMB) marker + Earth/Moon trailing paths");
                                spawn_toggle_row(c, "Months",     ToggleKind::MonthLabels,   false, "Show / hide month labels around Earth's orbit (L-03)");
                                spawn_toggle_row(c, "Orbits",     ToggleKind::Orbits,        false, "Show / hide orbital path rings");

                                // Illumination
                                spawn_view_group_header(c, "Illumination");
                                spawn_toggle_row(c, "Eclip.Shd",  ToggleKind::EclipseShadows, true,  "Show / hide umbra and penumbra shadow cones (L-08/L-09)");
                                spawn_toggle_row(c, "Sun Rays",   ToggleKind::SunRays,        false, "Show / hide sunlight ray lines");

                                // Observer / sky
                                spawn_view_group_header(c, "Observer / sky");
                                spawn_toggle_row(c, "Horizon",    ToggleKind::Horizon,   false, "Show / hide horizon ring at observer position");
                                spawn_toggle_row(c, "Moon Path",  ToggleKind::MoonPath,  false, "Show / hide Moon sky-path arc (+/-12 h)");
                                spawn_toggle_row(c, "Observer",   ToggleKind::Observer,  true,  "Show / hide surface observer marker");
                                spawn_toggle_row(c, "Sun Path",   ToggleKind::SunPath,   false, "Show / hide Sun sky-path arc (+/-12 h)");
                            });

                            // Bodies tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(10.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Bodies),
                            ))
                            .with_children(|c| {
                                // ── Model selector ───────────────────────────
                                c.spawn((
                                    Text::new("Model"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                c.spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    for (label, kind, active, tip) in [
                                        ("Circular", SimModelKind::Learning,  true,  "Circular orbits - constant angular velocity (educational)"),
                                        ("Elliptic", SimModelKind::Realistic, false, "Keplerian elliptical orbits - varying speed (accurate)"),
                                    ] {
                                        row.spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                                            ModelKindButton(kind),
                                            TooltipText(tip),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                Text::new(label),
                                                TextFont { font_size: 10.0, ..default() },
                                                TextColor(Color::srgb(0.85, 0.88, 1.0)),
                                            ));
                                        });
                                    }
                                });

                                // ── Scale Mode ───────────────────────────────
                                c.spawn((
                                    Text::new("Scale"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                spawn_scale_mode_row(c);
                                spawn_custom_dist_row(c);

                                c.spawn((
                                    Text::new("Surface Mode"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                c.spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    column_gap: Val::Px(4.0),
                                    ..default()
                                })
                                .with_children(|row| {
                                    for (label, smode, tip) in [
                                        ("Plain",   SurfaceMode::Plain,    "Solid colour - best for day/night lessons"),
                                        ("Featrd",  SurfaceMode::Featured, "Procedural continents/maria surface"),
                                    ] {
                                        row.spawn((
                                            Button,
                                            Node {
                                                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                                                justify_content: JustifyContent::Center,
                                                align_items: AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(if smode == SurfaceMode::Featured { bg_tab_active() } else { bg_tab_inactive() }),
                                            SurfaceModeButton(smode),
                                            TooltipText(tip),
                                        ))
                                        .with_children(|b| {
                                            b.spawn((
                                                Text::new(label),
                                                TextFont { font_size: 10.0, ..default() },
                                                TextColor(Color::srgb(0.85, 0.88, 1.0)),
                                            ));
                                        });
                                    }
                                });
                                c.spawn((
                                    Text::new("Moon Rotation"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                spawn_moon_mode_row(c);
                                spawn_moon_period_row(c);
                                spawn_toggle_row(c, "Libration", ToggleKind::Libration, true,
                                    "Optical libration: rocking of Moon face due to elliptic orbit and equatorial tilt (L-14, Elliptic mode only)");

                                // ── Camera Mode ──────────────────────────────
                                c.spawn((
                                    Text::new("Camera"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                spawn_camera_mode_row(c);
                                spawn_camera_follow_row(c);

                                // ── Observer ─────────────────────────────────
                                c.spawn((
                                    Text::new("Observer"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                spawn_observer_slider_row(c, "Lat", ObserverSlider::Lat, 0.0);
                                spawn_observer_slider_row(c, "Lon", ObserverSlider::Lon, 0.0);

                                // ── Render Quality ────────────────────────────
                                c.spawn((
                                    Text::new("Render Quality"),
                                    TextFont { font_size: 10.0, ..default() },
                                    TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
                                ));
                                spawn_profile_row(c);
                            });

                            // Controls tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(5.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Controls),
                            ))
                            .with_children(|c| {
                                spawn_reset_section(c);
                                spawn_controls_ref(c);
                                spawn_dev_metrics_toggle(c);
                            });

                            // Info tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(6.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Info),
                            ))
                            .with_children(|c| {
                                spawn_info_section_header(c, "Date & Time");
                                spawn_info_row(c, "Date",    InfoValue::SimDate);
                                spawn_info_row(c, "Speed",   InfoValue::TimeSpeed);
                                spawn_info_section_header(c, "Simulation");
                                spawn_info_row(c, "Model",   InfoValue::ModelKindDisplay);
                                spawn_info_row(c, "Scale",   InfoValue::ScaleModeDisplay);
                                spawn_info_row(c, "Exp.",    InfoValue::ExperimentStatus);
                                spawn_info_section_header(c, "Earth");
                                spawn_info_row(c, "Orb. lon",  InfoValue::EarthOrbAngle);
                                spawn_info_row(c, "Tilt",      InfoValue::AxialTilt);
                                spawn_info_section_header(c, "Moon");
                                spawn_info_row(c, "Orb. lon",  InfoValue::MoonOrbAngle);
                                spawn_info_section_header(c, "Moon Phase");
                                spawn_info_row(c, "Phase",    InfoValue::PhaseName);
                                spawn_info_row(c, "Illum.",   InfoValue::Illuminated);
                                spawn_info_row(c, "Elongat.", InfoValue::Elongation);
                                spawn_info_section_header(c, "Distances");
                                spawn_info_row(c, "Earth-Sun",  InfoValue::EarthSunMkm);
                                spawn_info_row(c, "",           InfoValue::EarthSunAu);
                                spawn_info_row(c, "Earth-Moon", InfoValue::EarthMoonKm);
                                spawn_info_section_header(c, "Periods (ref)");
                                spawn_info_static_row(c, "Synodic",   "29.53 d");
                                spawn_info_static_row(c, "Sidereal",  "27.32 d");
                                spawn_info_section_header(c, "Observer");
                                spawn_info_row(c, "Lat",  InfoValue::ObserverLatDisplay);
                                spawn_info_row(c, "Lon",  InfoValue::ObserverLonDisplay);
                                spawn_info_section_header(c, "Sun (obs)");
                                spawn_info_row(c, "Altitude", InfoValue::SunAlt);
                                spawn_info_row(c, "Azimuth",  InfoValue::SunAz);
                                spawn_info_section_header(c, "Moon (obs)");
                                spawn_info_row(c, "Altitude", InfoValue::MoonAlt);
                                spawn_info_row(c, "Azimuth",  InfoValue::MoonAz);
                                spawn_info_section_header(c, "Eclipse");
                                spawn_info_row(c, "Type",    InfoValue::EclipseKindDisplay);
                                spawn_info_row(c, "Magnit.", InfoValue::EclipseMagnitude);
                            });
                            // Help tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Help),
                            ))
                            .with_children(|c| {
                                // Scroll viewport — bare node, just clips and scrolls.
                                c.spawn((
                                    Node {
                                        overflow: Overflow::scroll_y(),
                                        height: Val::Vh(70.0),
                                        ..default()
                                    },
                                    ScrollPosition::default(),
                                    Interaction::default(),
                                    HelpScrollPane,
                                ))
                                .with_children(|scroll| {
                                    // Content wrapper — carries padding/gap so they
                                    // scroll with the content instead of clipping it.
                                    scroll.spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        padding: UiRect {
                                            top:    Val::Px(8.0),
                                            left:   Val::Px(8.0),
                                            right:  Val::Px(14.0),
                                            bottom: Val::Px(48.0),
                                        },
                                        row_gap: Val::Px(5.0),
                                        ..default()
                                    })
                                    .with_children(|inner| {
                                        spawn_help_content(inner);
                                    });
                                });
                            });

                            // Learn tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(6.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Learn),
                            ))
                            .with_children(|c| {
                                spawn_learn_tab_content(c, &registry);
                            });

                            // Experiment tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(8.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Experiment),
                            ))
                            .with_children(|c| {
                                spawn_experiment_tab_content(c);
                            });

                            // Saves tab (hidden initially)
                            area.spawn((
                                Node {
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(6.0),
                                    display: Display::None,
                                    ..default()
                                },
                                TabContent(ControlTab::Saves),
                            ))
                            .with_children(|c| {
                                spawn_saves_tab_content(c);
                            });
                        });
                });
        });
}

fn spawn_tab_button(parent: &mut ChildBuilder, tab: ControlTab, label: &str, active: bool) {
    parent
        .spawn((
            Button,
            Node {
                height: Val::Px(36.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
            TabButton(tab),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(0.85, 0.88, 1.0)),
            ));
        });
}

fn spawn_view_group_header(parent: &mut ChildBuilder, title: &str) {
    parent.spawn((
        Text::new(title),
        TextFont { font_size: 9.0, ..default() },
        TextColor(Color::srgba(0.45, 0.60, 0.80, 0.75)),
        Node { margin: UiRect::top(Val::Px(3.0)), ..default() },
    ));
}

fn spawn_toggle_row(parent: &mut ChildBuilder, label: &str, kind: ToggleKind, initial: bool, tooltip: &'static str) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 12.0, ..default() },
                TextColor(color_label()),
            ));

            row.spawn((
                Button,
                Node {
                    width: Val::Px(40.0),
                    height: Val::Px(20.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(if initial { bg_toggle_on() } else { bg_toggle_off() }),
                kind,
                TooltipText(tooltip),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new(if initial { "ON" } else { "OFF" }),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.88, 0.90, 1.0)),
                    ToggleButtonText(kind),
                ));
            });
        });
}

fn spawn_body_size_row(
    parent: &mut ChildBuilder,
    label: &str,
    slider: BodySizeSlider,
    initial_mult: f32,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|col| {
            // Label row: name on left, current multiplier on right.
            // TODO: add ± buttons or numeric entry for precise control.
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(label),
                    TextFont { font_size: 11.0, ..default() },
                    TextColor(color_label()),
                ));
                row.spawn((
                    Text::new(format!("{:.1}x", initial_mult)),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.72, 0.76, 0.90)),
                    BodySizeLabel(slider),
                ));
            });

            let initial_frac = ((initial_mult - BODY_SIZE_MIN) / (BODY_SIZE_MAX - BODY_SIZE_MIN))
                .clamp(0.0, 1.0);
            col.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(bg_slider()),
                slider,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(initial_frac * 100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(bg_slider_fill()),
                    BodySizeFill(slider),
                ));
            });
        });
}

fn spawn_moon_mode_row(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (label, mode, active, tip) in [
                ("Sync",   MoonRotationMode::Synchronous, true,  "Tidally locked - same face towards Earth"),
                ("None",   MoonRotationMode::NoRotation,  false, "No rotation - fixed in inertial space"),
                ("Custom", MoonRotationMode::Custom,      false, "Custom rotation period - drag slider below"),
            ] {
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                    MoonModeButton(mode),
                    TooltipText(tip),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    ));
                });
            }
        });
}

fn spawn_moon_period_row(parent: &mut ChildBuilder) {
    const DEFAULT_PERIOD_DAYS: f64 = 27.32;
    const MIN_DAYS: f64 = 1.0;
    const MAX_DAYS: f64 = 100.0;
    let initial_frac = ((DEFAULT_PERIOD_DAYS - MIN_DAYS) / (MAX_DAYS - MIN_DAYS)) as f32;

    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                display: Display::None,
                ..default()
            },
            MoonPeriodRow,
        ))
        .with_children(|col| {
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Period"),
                    TextFont { font_size: 11.0, ..default() },
                    TextColor(color_label()),
                ));
                row.spawn((
                    Text::new(format!("{:.1} d", DEFAULT_PERIOD_DAYS)),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.72, 0.76, 0.90)),
                    MoonPeriodLabel,
                ));
            });

            col.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(bg_slider()),
                MoonPeriodSlider,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(initial_frac * 100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(bg_slider_fill()),
                    MoonPeriodFill,
                ));
            });
        });
}

fn spawn_camera_mode_row(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (label, mode, active, tip) in [
                ("Orbit",   CameraMode::Orbit,           true,  "Free orbit camera"),
                ("Surface", CameraMode::SurfaceObserver, false, "View from observer on Earth's surface"),
            ] {
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                    CameraModeButton(mode),
                    TooltipText(tip),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    ));
                });
            }
        });
}

fn spawn_observer_slider_row(
    parent: &mut ChildBuilder,
    label: &str,
    slider: ObserverSlider,
    initial_val: f64,
) {
    let (min, max) = match slider {
        ObserverSlider::Lat => (-90.0_f64, 90.0_f64),
        ObserverSlider::Lon => (0.0_f64, 360.0_f64),
    };
    let initial_frac = ((initial_val - min) / (max - min)).clamp(0.0, 1.0) as f32;
    let unit = match slider {
        ObserverSlider::Lat => "N",
        ObserverSlider::Lon => "E",
    };

    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new(label),
                    TextFont { font_size: 11.0, ..default() },
                    TextColor(color_label()),
                ));
                row.spawn((
                    Text::new(format!("{:.1} {}", initial_val, unit)),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.72, 0.76, 0.90)),
                    ObserverSliderLabel(slider),
                ));
            });

            col.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(bg_slider()),
                slider,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(initial_frac * 100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(bg_slider_fill()),
                    ObserverSliderFill(slider),
                ));
            });
        });
}

fn spawn_camera_follow_row(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (label, target, tip) in [
                ("Sun",   CameraFollowTarget::Sun,   "Orbit centred on the Sun (default)"),
                ("Earth", CameraFollowTarget::Earth, "Orbit centred on Earth"),
                ("Moon",  CameraFollowTarget::Moon,  "Orbit centred on the Moon"),
                ("EMB",   CameraFollowTarget::Emb,   "Orbit centred on the Earth-Moon Barycentre"),
                ("Free",  CameraFollowTarget::Free,  "Free pan - camera target stays where you left it"),
            ] {
                let active = target == CameraFollowTarget::Free;
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                    CameraFollowButton(target),
                    TooltipText(tip),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    ));
                });
            }
        });
}

fn spawn_scale_mode_row(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (label, mode, active, tip) in [
                ("Edu",    DisplayScaleMode::Educational, true,  "Educational: Moon 40x farther, bodies inflated for visibility"),
                ("True",   DisplayScaleMode::True,        false, "True scale: physical distances and sizes (Moon/Earth tiny dots)"),
                ("Custom", DisplayScaleMode::Custom,      false, "Custom: drag slider to set Moon distance factor"),
            ] {
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                    ScaleModeButton(mode),
                    TooltipText(tip),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    ));
                });
            }
        });
}

fn spawn_profile_row(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|row| {
            for (profile, tip) in [
                (PerformanceProfile::Performance, "Performance: fewer gizmo segments for lower-end hardware"),
                (PerformanceProfile::Balanced,    "Balanced: default quality (recommended)"),
                (PerformanceProfile::High,         "High: smoother orbit rings for capable hardware"),
            ] {
                let active = profile == PerformanceProfile::Balanced;
                row.spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() }),
                    ProfileButton(profile),
                    TooltipText(tip),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(profile.label()),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    ));
                });
            }
        });
}

/// Marker on the Dev Metrics toggle button.
#[derive(Component)]
pub struct DevMetricsToggleButton;

/// Marker on the label text inside the Dev Metrics toggle button.
#[derive(Component)]
pub struct DevMetricsButtonLabel;

fn spawn_dev_metrics_toggle(parent: &mut ChildBuilder) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new("Dev Metrics"),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
            ));
            row.spawn((
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(bg_tab_inactive()),
                DevMetricsToggleButton,
                TooltipText("Show FPS and frame time (F3)"),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Off"),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.85, 0.88, 1.0)),
                    DevMetricsButtonLabel,
                ));
            });
        });
}

fn spawn_custom_dist_row(parent: &mut ChildBuilder) {
    const DEFAULT_FACTOR: f64 = 40.0;
    const MIN_FACTOR: f64 = 1.0;
    const MAX_FACTOR: f64 = 80.0;
    let initial_frac = ((DEFAULT_FACTOR - MIN_FACTOR) / (MAX_FACTOR - MIN_FACTOR)) as f32;

    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                display: Display::None,
                ..default()
            },
            CustomDistRow,
        ))
        .with_children(|col| {
            col.spawn(Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Text::new("Moon dist"),
                    TextFont { font_size: 11.0, ..default() },
                    TextColor(color_label()),
                ));
                row.spawn((
                    Text::new(format!("{:.0}x", DEFAULT_FACTOR)),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.72, 0.76, 0.90)),
                    CustomDistLabel,
                ));
            });

            col.spawn((
                Button,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(bg_slider()),
                CustomDistSlider,
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(initial_frac * 100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(bg_slider_fill()),
                    CustomDistFill,
                ));
            });
        });
}

fn spawn_reset_section(parent: &mut ChildBuilder) {
    let head_color = Color::srgb(0.78, 0.82, 1.0);

    parent.spawn((
        Text::new("Resets"),
        TextFont { font_size: 10.0, ..default() },
        TextColor(head_color),
    ));

    let resets: &[(&str, ResetKind, &str)] = &[
        ("Reset View",       ResetKind::View,       "Camera back to default oblique view"),
        ("Reset Time",       ResetKind::Time,       "Jump back to J2000 epoch, paused"),
        ("Reset Scenario",   ResetKind::Scenario,   "Exit current learning scenario"),
        ("Reset Experiment", ResetKind::Experiment, "Restore all physical parameters"),
        ("Reset All",        ResetKind::All,        "View + Time + Scenario + Experiment"),
    ];

    for (label, kind, tooltip) in resets {
        parent
            .spawn((
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                    margin: UiRect::top(Val::Px(2.0)),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.18, 0.20, 0.32)),
                ResetButton(*kind),
                TooltipText(tooltip),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new(*label),
                    TextFont { font_size: 10.0, ..default() },
                    TextColor(Color::srgb(0.80, 0.84, 1.0)),
                ));
            });
    }

    // Separator before keyboard reference
    parent.spawn(Node {
        height: Val::Px(8.0),
        ..default()
    });
}

fn spawn_controls_ref(parent: &mut ChildBuilder) {
    let head_color = Color::srgb(0.78, 0.82, 1.0);
    let text_color = Color::srgb(0.58, 0.62, 0.76);

    let rows: &[(&str, &str, bool)] = &[
        ("Orbit Camera",  "",                   true),
        ("Orbit",         "Left drag",          false),
        ("Pan",           "Right drag",         false),
        ("Pan alt",       "Ctrl + left drag",   false),
        ("Zoom",          "Scroll",             false),
        ("Reset view",    "R",                  false),
        ("Time",          "",                   true),
        ("Play/Pause",    "|| button",          false),
        ("Reverse",       "<< button",          false),
        ("Speed",         "- / + buttons",      false),
        ("Year/Day",      "Sliders",            false),
        ("Surface Cam",   "",                   true),
        ("Look",          "Left drag",          false),
        ("Zoom FOV",      "Scroll",             false),
        ("Face N/E/S/W",  "N / E / S / W",      false),
        ("Look up",       "Z",                  false),
        ("Track Sun",     "T",                  false),
        ("Track Moon",    "M",                  false),
    ];

    for (key, val, is_header) in rows {
        if *is_header {
            parent.spawn((
                Text::new(*key),
                TextFont { font_size: 10.0, ..default() },
                TextColor(head_color),
            ));
        } else {
            parent
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new(*key),
                        TextFont { font_size: 9.5, ..default() },
                        TextColor(text_color),
                    ));
                    row.spawn((
                        Text::new(*val),
                        TextFont { font_size: 9.5, ..default() },
                        TextColor(Color::srgb(0.72, 0.76, 0.90)),
                    ));
                });
        }
    }
}

fn spawn_help_content(parent: &mut ChildBuilder) {
    // section header: cyan-tinted, uppercase feel via font size bump
    let sec_color  = Color::srgb(0.45, 0.85, 0.92);
    // term: bright blue-white
    let term_color = Color::srgb(0.82, 0.86, 1.0);
    // description: dim grey-blue
    let desc_color = Color::srgb(0.52, 0.56, 0.70);

    // (section_header, &[(term, description)])
    let sections: &[(&str, &[(&str, &str)])] = &[
        ("SCALE MODES", &[
            ("Educational",
             "40x Moon distance, body sizes inflated for visibility"),
            ("True Scale",
             "Physical distances - bodies become tiny dots"),
            ("Custom Scale",
             "Drag slider to set Moon distance factor"),
        ]),
        ("CAMERA FOLLOW", &[
            ("Sun / Earth / Moon",
             "Lock orbit camera to that body"),
            ("Free",
             "Pan enabled, no locked target (default)"),
        ]),
        ("SEASON QUICK JUMPS", &[
            ("VE / SS / AE / WS buttons",
             "Jump forward to vernal equinox, summer solstice, autumnal equinox, or winter solstice"),
        ]),
        ("ECLIPSE QUICK JUMPS", &[
            ("SE / LE buttons",
             "Scan up to 1 year forward to find the next solar or lunar eclipse"),
        ]),
        ("SURFACE VIEW", &[
            ("Enter surface mode",
             "Body tab > Camera section > Surface button"),
            ("Look around",
             "Left drag"),
            ("Zoom field of view",
             "Scroll wheel"),
            ("Compass shortcuts",
             "N  E  S  W  Z  T  M"),
        ]),
        ("MOON PHASES", &[
            ("Illumination",
             "Computed geometrically from Sun direction each frame - not a texture swap"),
            ("Libration",
             "Moon wobble visible in Realistic model - toggle in View tab"),
        ]),
        ("ECLIPSES", &[
            ("Shadow cones",
             "Enable in View tab > Eclipse Shadows toggle"),
            ("Total solar",
             "Moon fully covers the Sun disk"),
            ("Annular solar",
             "Moon too far - ring of Sun remains visible"),
            ("Lunar",
             "Earth shadow falls on the Moon"),
        ]),
        ("BODY SIZES", &[
            ("Sun / Earth / Moon sliders",
             "0.2x to 2.0x visual scale - ignored in True Scale mode"),
        ]),
        ("EXPERIMENT MODE", &[
            ("Axial tilt slider",
             "Override Earth obliquity from 0 to 90 degrees"),
            ("Moon inclination slider",
             "Override lunar orbital plane tilt from 0 to 20 degrees"),
            ("Eccentricity slider",
             "Override Earth orbit eccentricity from 0 to 0.5"),
            ("Reset to Actual",
             "Restore all parameters to their physical values"),
        ]),
    ];

    for (section, entries) in sections {
        // section header — top margin after first section for breathing room
        parent.spawn((
            Node {
                margin: UiRect::top(Val::Px(8.0)),
                ..default()
            },
        )).with_children(|s| {
            s.spawn((
                Text::new(*section),
                TextFont { font_size: 10.0, ..default() },
                TextColor(sec_color),
            ));
        });

        for (term, desc) in *entries {
            // term line
            parent.spawn((
                Text::new(*term),
                TextFont { font_size: 10.0, ..default() },
                TextColor(term_color),
                Node {
                    margin: UiRect { left: Val::Px(6.0), top: Val::Px(3.0), ..default() },
                    width: Val::Percent(100.0),
                    ..default()
                },
            ));
            // description line, indented further
            parent.spawn((
                Text::new(*desc),
                TextFont { font_size: 9.0, ..default() },
                TextColor(desc_color),
                Node {
                    margin: UiRect { left: Val::Px(12.0), bottom: Val::Px(1.0), ..default() },
                    width: Val::Percent(100.0),
                    ..default()
                },
            ));
        }
    }

}

fn spawn_info_section_header(parent: &mut ChildBuilder, title: &str) {
    parent.spawn((
        Text::new(title),
        TextFont { font_size: 10.0, ..default() },
        TextColor(Color::srgba(0.55, 0.55, 0.68, 0.9)),
    ));
}

fn spawn_info_row(parent: &mut ChildBuilder, label: &str, value_kind: InfoValue) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.58, 0.62, 0.76)),
            ));
            row.spawn((
                Text::new("-"),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.85, 0.88, 1.0)),
                value_kind,
            ));
        });
}

fn spawn_info_static_row(parent: &mut ChildBuilder, label: &str, value: &str) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.58, 0.62, 0.76)),
            ));
            row.spawn((
                Text::new(value),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.72, 0.76, 0.90)),
            ));
        });
}

/// Fraction (0–1) for sliders inside the right control panel.
/// Uses layout constants to avoid GlobalTransform physical-pixel / logical-pixel
/// mismatch on Retina/HiDPI displays (same approach as time_slider_fraction).
/// Constants must match spawn_control_panel:
///   panel content width 240, tab column 48, content padding 8 on each side.
fn right_panel_slider_fraction(cursor: Vec2, window_width: f32) -> f64 {
    const PANEL_W: f32 = 240.0;
    const TAB_W:   f32 = 48.0;
    const PAD:     f32 = 8.0;
    let track_left = window_width - PANEL_W + TAB_W + PAD;
    let track_w    = (PANEL_W - TAB_W - 2.0 * PAD).max(1.0);
    ((cursor.x - track_left) / track_w).clamp(0.0, 1.0) as f64
}

// ── Systems ───────────────────────────────────────────────────────────────────

pub fn control_panel_toggle(
    mut buttons: Query<(&Interaction, &ControlPanelToggle), Changed<Interaction>>,
    mut collapsed: ResMut<ControlPanelCollapsed>,
) {
    for (interaction, _) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            collapsed.0 = !collapsed.0;
        }
    }
}

pub fn update_control_panel_visibility(
    collapsed: Res<ControlPanelCollapsed>,
    mut content: Query<&mut Node, With<ControlPanelContent>>,
    mut toggle_text: Query<&mut Text, With<ControlPanelToggleText>>,
    mut right_panel_px: ResMut<RightPanelPx>,
) {
    if !collapsed.is_changed() {
        return;
    }
    let display = if collapsed.0 { Display::None } else { Display::Flex };
    for mut node in content.iter_mut() {
        node.display = display;
    }
    if let Ok(mut text) = toggle_text.get_single_mut() {
        // "<" = collapse (panel visible), ">" = expand (panel hidden)
        *text = Text::new(if collapsed.0 { ">" } else { "<" });
    }
    // 16 px toggle strip only when collapsed; 260 content + 16 strip when open.
    right_panel_px.0 = if collapsed.0 { 16.0 } else { 276.0 };
}

pub fn tab_button_system(
    mut buttons: Query<(&Interaction, &TabButton), Changed<Interaction>>,
    mut active: ResMut<ActiveControlTab>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *active = match btn.0 {
                ControlTab::View       => ActiveControlTab::View,
                ControlTab::Bodies     => ActiveControlTab::Bodies,
                ControlTab::Controls   => ActiveControlTab::Controls,
                ControlTab::Info       => ActiveControlTab::Info,
                ControlTab::Help       => ActiveControlTab::Help,
                ControlTab::Learn      => ActiveControlTab::Learn,
                ControlTab::Experiment => ActiveControlTab::Experiment,
                ControlTab::Saves      => ActiveControlTab::Saves,
            };
        }
    }
}

pub fn update_tab_display(
    active: Res<ActiveControlTab>,
    mut tab_btns: Query<(&TabButton, &mut BackgroundColor)>,
    mut tab_content: Query<(&TabContent, &mut Node)>,
) {
    if !active.is_changed() {
        return;
    }
    for (btn, mut bg) in tab_btns.iter_mut() {
        let is_active = match (btn.0, *active) {
            (ControlTab::View,       ActiveControlTab::View)       => true,
            (ControlTab::Bodies,     ActiveControlTab::Bodies)     => true,
            (ControlTab::Controls,   ActiveControlTab::Controls)   => true,
            (ControlTab::Info,       ActiveControlTab::Info)       => true,
            (ControlTab::Help,       ActiveControlTab::Help)       => true,
            (ControlTab::Learn,      ActiveControlTab::Learn)      => true,
            (ControlTab::Experiment, ActiveControlTab::Experiment) => true,
            (ControlTab::Saves,      ActiveControlTab::Saves)      => true,
            _ => false,
        };
        *bg = BackgroundColor(if is_active { bg_tab_active() } else { bg_tab_inactive() });
    }
    for (content, mut node) in tab_content.iter_mut() {
        let visible = match (content.0, *active) {
            (ControlTab::View,       ActiveControlTab::View)       => true,
            (ControlTab::Bodies,     ActiveControlTab::Bodies)     => true,
            (ControlTab::Controls,   ActiveControlTab::Controls)   => true,
            (ControlTab::Info,       ActiveControlTab::Info)       => true,
            (ControlTab::Help,       ActiveControlTab::Help)       => true,
            (ControlTab::Learn,      ActiveControlTab::Learn)      => true,
            (ControlTab::Experiment, ActiveControlTab::Experiment) => true,
            (ControlTab::Saves,      ActiveControlTab::Saves)      => true,
            _ => false,
        };
        node.display = if visible { Display::Flex } else { Display::None };
    }
}

/// Mutable bundle of all toggle-controlled visibility resources (for toggle_button_system).
#[derive(SystemParam)]
pub struct AllVisiblesMut<'w> {
    pub labels:       ResMut<'w, LabelsVisible>,
    pub orientation:  ResMut<'w, OrientationVisible>,
    pub orbits:       ResMut<'w, OrbitsVisible>,
    pub body_lines:   ResMut<'w, BodyLinesVisible>,
    pub rot_axes:     ResMut<'w, RotationAxesVisible>,
    pub equator:      ResMut<'w, EquatorVisible>,
    pub terminator:   ResMut<'w, TerminatorVisible>,
    pub inertial:     ResMut<'w, InertialRefVisible>,
    pub sun_rays:     ResMut<'w, SunRaysVisible>,
    pub observer:     ResMut<'w, ObserverVisible>,
    pub tropics:      ResMut<'w, TropicsLatLinesVisible>,
    pub geo_grid:     ResMut<'w, GeoGridVisible>,
    pub ecliptic:     ResMut<'w, EclipticPlaneVisible>,
    pub earth_eq:     ResMut<'w, EarthEqPlaneVisible>,
    pub lun_nodes:    ResMut<'w, LunarNodesVisible>,
    pub horizon:      ResMut<'w, HorizonVisible>,
    pub sun_path:     ResMut<'w, SunPathVisible>,
    pub moon_path:    ResMut<'w, MoonPathVisible>,
    pub month_labels:    ResMut<'w, MonthLabelsVisible>,
    pub eclipse_shadows: ResMut<'w, EclipseShadowsVisible>,
    pub libration:       ResMut<'w, LibrationEnabled>,
    pub moon_phase:      ResMut<'w, MoonPhaseVisible>,
    pub phase_thru:      ResMut<'w, MoonPhaseSeeThrough>,
    pub utc_meridian:    ResMut<'w, UtcMeridianVisible>,
    pub date_line:       ResMut<'w, DateLineVisible>,
    pub barycentre:      ResMut<'w, BarycentreVisible>,
}

pub fn toggle_button_system(
    mut buttons: Query<(&Interaction, &ToggleKind), Changed<Interaction>>,
    mut vis: AllVisiblesMut,
) {
    for (interaction, kind) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            match kind {
                ToggleKind::Labels          => vis.labels.0          = !vis.labels.0,
                ToggleKind::Orientation     => vis.orientation.0     = !vis.orientation.0,
                ToggleKind::Orbits          => vis.orbits.0          = !vis.orbits.0,
                ToggleKind::BodyLines       => vis.body_lines.0      = !vis.body_lines.0,
                ToggleKind::RotAxes         => vis.rot_axes.0        = !vis.rot_axes.0,
                ToggleKind::Equator         => vis.equator.0         = !vis.equator.0,
                ToggleKind::Terminator      => vis.terminator.0      = !vis.terminator.0,
                ToggleKind::InertialRef     => vis.inertial.0        = !vis.inertial.0,
                ToggleKind::SunRays         => vis.sun_rays.0        = !vis.sun_rays.0,
                ToggleKind::Observer        => vis.observer.0        = !vis.observer.0,
                ToggleKind::TropicsLatLines => vis.tropics.0         = !vis.tropics.0,
                ToggleKind::GeoGrid         => vis.geo_grid.0        = !vis.geo_grid.0,
                ToggleKind::EclipticPlane   => vis.ecliptic.0        = !vis.ecliptic.0,
                ToggleKind::EarthEqPlane    => vis.earth_eq.0        = !vis.earth_eq.0,
                ToggleKind::LunarNodes      => vis.lun_nodes.0       = !vis.lun_nodes.0,
                ToggleKind::Horizon         => vis.horizon.0         = !vis.horizon.0,
                ToggleKind::SunPath         => vis.sun_path.0        = !vis.sun_path.0,
                ToggleKind::MoonPath        => vis.moon_path.0       = !vis.moon_path.0,
                ToggleKind::MonthLabels     => vis.month_labels.0    = !vis.month_labels.0,
                ToggleKind::EclipseShadows  => vis.eclipse_shadows.0 = !vis.eclipse_shadows.0,
                ToggleKind::Libration       => vis.libration.0       = !vis.libration.0,
                ToggleKind::MoonPhase       => vis.moon_phase.0      = !vis.moon_phase.0,
                ToggleKind::PhaseThruEarth  => vis.phase_thru.0      = !vis.phase_thru.0,
                ToggleKind::UtcMeridian     => vis.utc_meridian.0    = !vis.utc_meridian.0,
                ToggleKind::DateLine        => vis.date_line.0        = !vis.date_line.0,
                ToggleKind::Barycentre      => vis.barycentre.0       = !vis.barycentre.0,
            }
        }
    }
}

/// Bundle of the 10 original visibility resources for `update_toggle_buttons`.
#[derive(SystemParam)]
pub struct OrigVisibles<'w> {
    pub labels:      Res<'w, LabelsVisible>,
    pub orientation: Res<'w, OrientationVisible>,
    pub orbits:      Res<'w, OrbitsVisible>,
    pub body_lines:  Res<'w, BodyLinesVisible>,
    pub rot_axes:    Res<'w, RotationAxesVisible>,
    pub equator:     Res<'w, EquatorVisible>,
    pub terminator:  Res<'w, TerminatorVisible>,
    pub inertial:    Res<'w, InertialRefVisible>,
    pub sun_rays:    Res<'w, SunRaysVisible>,
    pub observer:    Res<'w, ObserverVisible>,
}

/// Bundle of the 5 new visibility resources added in Phase 4.
#[derive(SystemParam)]
pub struct Phase4Visibles<'w> {
    pub tropics:   Res<'w, TropicsLatLinesVisible>,
    pub geo_grid:  Res<'w, GeoGridVisible>,
    pub ecliptic:  Res<'w, EclipticPlaneVisible>,
    pub earth_eq:  Res<'w, EarthEqPlaneVisible>,
    pub lun_nodes: Res<'w, LunarNodesVisible>,
}

/// Bundle of the 3 new visibility resources added in Phase 7.
#[derive(SystemParam)]
pub struct Phase7Visibles<'w> {
    pub horizon:   Res<'w, HorizonVisible>,
    pub sun_path:  Res<'w, SunPathVisible>,
    pub moon_path: Res<'w, MoonPathVisible>,
}

/// Bundle of the visibility resources added in Phase 8/9.
#[derive(SystemParam)]
pub struct Phase8Visibles<'w> {
    pub month_labels:    Res<'w, MonthLabelsVisible>,
    pub eclipse_shadows: Res<'w, EclipseShadowsVisible>,
}

/// Bundle of the model-parameter resources added in Phase 10.
#[derive(SystemParam)]
pub struct Phase10Params<'w> {
    pub libration: Res<'w, LibrationEnabled>,
}

/// Bundle of overlay resources added in Phase 15.
#[derive(SystemParam)]
pub struct Phase15Visibles<'w> {
    pub moon_phase:  Res<'w, MoonPhaseVisible>,
    pub phase_thru:  Res<'w, MoonPhaseSeeThrough>,
}

/// Bundle of geographic meridian toggles.
#[derive(SystemParam)]
pub struct MeridianVisibles<'w> {
    pub utc_meridian: Res<'w, UtcMeridianVisible>,
    pub date_line:    Res<'w, DateLineVisible>,
}

/// Bundle of motion-perfection overlay resources.
#[derive(SystemParam)]
pub struct MotionPerfVisibles<'w> {
    pub barycentre: Res<'w, BarycentreVisible>,
}

pub fn update_toggle_buttons(
    orig: OrigVisibles,
    p4: Phase4Visibles,
    p7: Phase7Visibles,
    p8: Phase8Visibles,
    p10: Phase10Params,
    p15: Phase15Visibles,
    mer: MeridianVisibles,
    mp: MotionPerfVisibles,
    mut buttons: Query<(&ToggleKind, &mut BackgroundColor)>,
    mut texts: Query<(&ToggleButtonText, &mut Text)>,
) {
    if !orig.labels.is_changed()
        && !orig.orientation.is_changed()
        && !orig.orbits.is_changed()
        && !orig.body_lines.is_changed()
        && !orig.rot_axes.is_changed()
        && !orig.equator.is_changed()
        && !orig.terminator.is_changed()
        && !orig.inertial.is_changed()
        && !orig.sun_rays.is_changed()
        && !orig.observer.is_changed()
        && !p4.tropics.is_changed()
        && !p4.geo_grid.is_changed()
        && !p4.ecliptic.is_changed()
        && !p4.earth_eq.is_changed()
        && !p4.lun_nodes.is_changed()
        && !p7.horizon.is_changed()
        && !p7.sun_path.is_changed()
        && !p7.moon_path.is_changed()
        && !p8.month_labels.is_changed()
        && !p8.eclipse_shadows.is_changed()
        && !p10.libration.is_changed()
        && !p15.moon_phase.is_changed()
        && !p15.phase_thru.is_changed()
        && !mer.utc_meridian.is_changed()
        && !mer.date_line.is_changed()
        && !mp.barycentre.is_changed()
    {
        return;
    }
    let labels_on        = orig.labels.0;
    let orient_on        = orig.orientation.0;
    let orbits_on        = orig.orbits.0;
    let body_lines_on    = orig.body_lines.0;
    let rotax_on         = orig.rot_axes.0;
    let equator_on       = orig.equator.0;
    let term_on          = orig.terminator.0;
    let iref_on          = orig.inertial.0;
    let rays_on          = orig.sun_rays.0;
    let obs_on           = orig.observer.0;
    let tropics_on       = p4.tropics.0;
    let geo_grid_on      = p4.geo_grid.0;
    let ecliptic_on      = p4.ecliptic.0;
    let earth_eq_on      = p4.earth_eq.0;
    let lun_nodes_on     = p4.lun_nodes.0;
    let horizon_on       = p7.horizon.0;
    let sun_path_on      = p7.sun_path.0;
    let moon_path_on     = p7.moon_path.0;
    let month_labels_on   = p8.month_labels.0;
    let eclipse_shadows_on = p8.eclipse_shadows.0;
    let libration_on       = p10.libration.0;
    let moon_phase_on      = p15.moon_phase.0;
    let phase_thru_on      = p15.phase_thru.0;
    let utc_meridian_on    = mer.utc_meridian.0;
    let date_line_on       = mer.date_line.0;
    let barycentre_on      = mp.barycentre.0;

    for (kind, mut bg) in buttons.iter_mut() {
        let on = match kind {
            ToggleKind::Labels          => labels_on,
            ToggleKind::Orientation     => orient_on,
            ToggleKind::Orbits          => orbits_on,
            ToggleKind::BodyLines       => body_lines_on,
            ToggleKind::RotAxes         => rotax_on,
            ToggleKind::Equator         => equator_on,
            ToggleKind::Terminator      => term_on,
            ToggleKind::InertialRef     => iref_on,
            ToggleKind::SunRays         => rays_on,
            ToggleKind::Observer        => obs_on,
            ToggleKind::TropicsLatLines => tropics_on,
            ToggleKind::GeoGrid         => geo_grid_on,
            ToggleKind::EclipticPlane   => ecliptic_on,
            ToggleKind::EarthEqPlane    => earth_eq_on,
            ToggleKind::LunarNodes      => lun_nodes_on,
            ToggleKind::Horizon         => horizon_on,
            ToggleKind::SunPath         => sun_path_on,
            ToggleKind::MoonPath        => moon_path_on,
            ToggleKind::MonthLabels     => month_labels_on,
            ToggleKind::EclipseShadows  => eclipse_shadows_on,
            ToggleKind::Libration       => libration_on,
            ToggleKind::MoonPhase       => moon_phase_on,
            ToggleKind::PhaseThruEarth  => phase_thru_on,
            ToggleKind::UtcMeridian     => utc_meridian_on,
            ToggleKind::DateLine        => date_line_on,
            ToggleKind::Barycentre      => barycentre_on,
        };
        *bg = BackgroundColor(if on { bg_toggle_on() } else { bg_toggle_off() });
    }
    for (tbt, mut text) in texts.iter_mut() {
        let on = match tbt.0 {
            ToggleKind::Labels          => labels_on,
            ToggleKind::Orientation     => orient_on,
            ToggleKind::Orbits          => orbits_on,
            ToggleKind::BodyLines       => body_lines_on,
            ToggleKind::RotAxes         => rotax_on,
            ToggleKind::Equator         => equator_on,
            ToggleKind::Terminator      => term_on,
            ToggleKind::InertialRef     => iref_on,
            ToggleKind::SunRays         => rays_on,
            ToggleKind::Observer        => obs_on,
            ToggleKind::TropicsLatLines => tropics_on,
            ToggleKind::GeoGrid         => geo_grid_on,
            ToggleKind::EclipticPlane   => ecliptic_on,
            ToggleKind::EarthEqPlane    => earth_eq_on,
            ToggleKind::LunarNodes      => lun_nodes_on,
            ToggleKind::Horizon         => horizon_on,
            ToggleKind::SunPath         => sun_path_on,
            ToggleKind::MoonPath        => moon_path_on,
            ToggleKind::MonthLabels     => month_labels_on,
            ToggleKind::EclipseShadows  => eclipse_shadows_on,
            ToggleKind::Libration       => libration_on,
            ToggleKind::MoonPhase       => moon_phase_on,
            ToggleKind::PhaseThruEarth  => phase_thru_on,
            ToggleKind::UtcMeridian     => utc_meridian_on,
            ToggleKind::DateLine        => date_line_on,
            ToggleKind::Barycentre      => barycentre_on,
        };
        *text = Text::new(if on { "ON" } else { "OFF" });
    }
}


pub fn body_size_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<(&Interaction, &BodySizeSlider)>,
    mut multipliers: ResMut<BodySizeMultipliers>,
    mut dragging: ResMut<DraggingBodySlider>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = None;
        drag_active.0 = false;
        return;
    }

    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        dragging.0 = None;
        for (interaction, slider) in sliders.iter() {
            if matches!(interaction, Interaction::Pressed) {
                dragging.0 = Some(*slider);
                break;
            }
        }
    }

    let Some(active) = dragging.0 else { return };
    drag_active.0 = true;

    let fraction = right_panel_slider_fraction(cursor, window.width());
    let mult = (BODY_SIZE_MIN as f64 + fraction * (BODY_SIZE_MAX - BODY_SIZE_MIN) as f64) as f32;
    match active {
        BodySizeSlider::Sun   => multipliers.sun   = mult,
        BodySizeSlider::Earth => multipliers.earth = mult,
        BodySizeSlider::Moon  => multipliers.moon  = mult,
    }
}

pub fn update_body_size_ui(
    multipliers: Res<BodySizeMultipliers>,
    mut fills: Query<(&BodySizeFill, &mut Node)>,
    mut labels: Query<(&BodySizeLabel, &mut Text)>,
) {
    if !multipliers.is_changed() {
        return;
    }
    for (fill, mut node) in fills.iter_mut() {
        let mult = match fill.0 {
            BodySizeSlider::Sun   => multipliers.sun,
            BodySizeSlider::Earth => multipliers.earth,
            BodySizeSlider::Moon  => multipliers.moon,
        };
        let frac = ((mult - BODY_SIZE_MIN) / (BODY_SIZE_MAX - BODY_SIZE_MIN)).clamp(0.0, 1.0);
        node.width = Val::Percent(frac * 100.0);
    }
    for (label, mut text) in labels.iter_mut() {
        let mult = match label.0 {
            BodySizeSlider::Sun   => multipliers.sun,
            BodySizeSlider::Earth => multipliers.earth,
            BodySizeSlider::Moon  => multipliers.moon,
        };
        *text = Text::new(format!("{:.1}x", mult));
    }
}

const MOON_PERIOD_MIN_DAYS: f64 = 1.0;
const MOON_PERIOD_MAX_DAYS: f64 = 100.0;

pub fn moon_mode_button_system(
    mut buttons: Query<(&Interaction, &MoonModeButton), Changed<Interaction>>,
    mut mode: ResMut<MoonRotationMode>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *mode = btn.0;
        }
    }
}

pub fn moon_period_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<&Interaction, With<MoonPeriodSlider>>,
    mut custom_period: ResMut<MoonCustomPeriodDays>,
    mut mode: ResMut<MoonRotationMode>,
    mut dragging: ResMut<DraggingMoonPeriod>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = false;
        drag_active.0 = false;
        return;
    }

    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        dragging.0 = false;
        for interaction in sliders.iter() {
            if matches!(interaction, Interaction::Pressed) {
                dragging.0 = true;
                *mode = MoonRotationMode::Custom;
                break;
            }
        }
    }

    if !dragging.0 { return; }
    drag_active.0 = true;

    let frac = right_panel_slider_fraction(cursor, window.width());
    custom_period.0 = MOON_PERIOD_MIN_DAYS + frac * (MOON_PERIOD_MAX_DAYS - MOON_PERIOD_MIN_DAYS);
}

pub fn update_moon_rotation_ui(
    mode: Res<MoonRotationMode>,
    custom_period: Res<MoonCustomPeriodDays>,
    mut buttons: Query<(&MoonModeButton, &mut BackgroundColor)>,
    mut fills: Query<&mut Node, With<MoonPeriodFill>>,
    mut labels: Query<&mut Text, With<MoonPeriodLabel>>,
) {
    if !mode.is_changed() && !custom_period.is_changed() { return; }

    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *mode { bg_tab_active() } else { bg_tab_inactive() });
    }

    let frac = ((custom_period.0 - MOON_PERIOD_MIN_DAYS) / (MOON_PERIOD_MAX_DAYS - MOON_PERIOD_MIN_DAYS))
        .clamp(0.0, 1.0) as f32;
    for mut node in fills.iter_mut() {
        node.width = Val::Percent(frac * 100.0);
    }
    for mut text in labels.iter_mut() {
        *text = Text::new(format!("{:.1} d", custom_period.0));
    }
}

pub fn surface_mode_button_system(
    mut buttons: Query<(&Interaction, &SurfaceModeButton), Changed<Interaction>>,
    mut mode: ResMut<SurfaceMode>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *mode = btn.0;
        }
    }
}

pub fn update_surface_mode_ui(
    mode: Res<SurfaceMode>,
    mut buttons: Query<(&SurfaceModeButton, &mut BackgroundColor)>,
) {
    if !mode.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *mode { bg_tab_active() } else { bg_tab_inactive() });
    }
}

pub fn model_kind_button_system(
    mut buttons: Query<(&Interaction, &ModelKindButton), Changed<Interaction>>,
    mut model_kind: ResMut<SimModelKind>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *model_kind = btn.0;
        }
    }
}

pub fn update_model_kind_ui(
    model_kind: Res<SimModelKind>,
    mut buttons: Query<(&ModelKindButton, &mut BackgroundColor)>,
) {
    if !model_kind.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *model_kind { bg_tab_active() } else { bg_tab_inactive() });
    }
}

pub fn update_info_display(
    moon_phase: Res<CurrentMoonPhase>,
    eclipse: Res<CurrentEclipseData>,
    obs: Res<ObserverAltAz>,
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    clock: Res<MasterClock>,
    model_kind: Res<SimModelKind>,
    scale_mode: Res<DisplayScaleMode>,
    custom_dist: Res<CustomMoonDistFactor>,
    overrides: Res<ExperimentOverrides>,
    sim_state: Res<crate::simulation::state::CurrentSimState>,
    mut fields: Query<(&InfoValue, &mut Text)>,
) {
    let d = &moon_phase.0;
    let e = &eclipse.0;

    let date = sim_time_to_utc_date(clock.sim_time);
    let months = ["Jan","Feb","Mar","Apr","May","Jun",
                  "Jul","Aug","Sep","Oct","Nov","Dec"];
    let month_str = months.get(date.month.saturating_sub(1) as usize).unwrap_or(&"???");
    let date_str  = format!("{} {} {}", date.day, month_str, date.year);

    let speed_str = {
        let s = clock.speed.abs();
        if s < 120.0          { format!("{:.0} s/s", s) }
        else if s < 7_200.0   { format!("{:.1} min/s", s / 60.0) }
        else if s < 172_800.0 { format!("{:.1} hr/s", s / 3_600.0) }
        else                  { format!("{:.1} d/s", s / 86_400.0) }
    };

    let earth_pos = sim_state.0.earth.position_m;
    let moon_rel  = sim_state.0.moon.position_m - earth_pos;
    let earth_lon = earth_pos.y.atan2(earth_pos.x).to_degrees().rem_euclid(360.0);
    let moon_lon  = moon_rel.y.atan2(moon_rel.x).to_degrees().rem_euclid(360.0);

    for (kind, mut text) in fields.iter_mut() {
        *text = Text::new(match kind {
            // Date & Time
            InfoValue::SimDate   => date_str.clone(),
            InfoValue::TimeSpeed => speed_str.clone(),
            // Simulation
            InfoValue::ModelKindDisplay => match *model_kind {
                SimModelKind::Learning  => "Learning".to_string(),
                SimModelKind::Realistic => "Realistic".to_string(),
            },
            InfoValue::ScaleModeDisplay => match *scale_mode {
                DisplayScaleMode::Educational => "Educational".to_string(),
                DisplayScaleMode::True        => "True".to_string(),
                DisplayScaleMode::Custom      => format!("Custom {:.0}x", custom_dist.0),
            },
            InfoValue::ExperimentStatus => {
                if overrides.is_active() { "Active".to_string() } else { "Off".to_string() }
            }
            // Earth
            InfoValue::EarthOrbAngle => format!("{:.1} deg", earth_lon),
            InfoValue::AxialTilt     => format!("{:.1} deg", overrides.axial_tilt_deg),
            // Moon
            InfoValue::MoonOrbAngle  => format!("{:.1} deg", moon_lon),
            // Moon Phase
            InfoValue::PhaseName   => d.phase.name().to_string(),
            InfoValue::Illuminated => format!("{:.1}%", d.illuminated_fraction * 100.0),
            InfoValue::Elongation  => format!("{:.1} deg", d.elongation_deg),
            // Distances
            InfoValue::EarthSunMkm  => format!("{:.1} Mkm", d.earth_sun_dist_m / 1.0e9),
            InfoValue::EarthSunAu   => format!("{:.4} AU", d.earth_sun_dist_m / AU_M),
            InfoValue::EarthMoonKm  => format!("{:.0} km", d.earth_moon_dist_m / 1000.0),
            // Observer
            InfoValue::ObserverLatDisplay => format!("{:.1} N", lat_deg.0),
            InfoValue::ObserverLonDisplay => format!("{:.1} E", lon_deg.0),
            InfoValue::SunAlt  => format!("{:.1} deg", obs.sun_alt_deg),
            InfoValue::SunAz   => format!("{:.1} deg", obs.sun_az_deg),
            InfoValue::MoonAlt => format!("{:.1} deg", obs.moon_alt_deg),
            InfoValue::MoonAz  => format!("{:.1} deg", obs.moon_az_deg),
            // Eclipse
            InfoValue::EclipseKindDisplay => e.kind.name().to_string(),
            InfoValue::EclipseMagnitude   => {
                use crate::astronomy::eclipse::EclipseKind;
                if e.kind == EclipseKind::None { "-".to_string() }
                else { format!("{:.2}", e.magnitude) }
            }
        });
    }
}

pub fn camera_mode_button_system(
    mut buttons: Query<(&Interaction, &CameraModeButton), Changed<Interaction>>,
    mut surface_active: ResMut<SurfaceWindowActive>,
    mut msg: ResMut<SurfaceViewMessage>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed { continue; }
        match btn.0 {
            CameraMode::SurfaceObserver => {
                // DEFERRED: Surface Camera is under active development.
                // The dual-window skeleton is in place (see camera/input.rs: manage_surface_window,
                // update_surface_camera_transform, compute_surface_world_frame) but several
                // Appendix A items must be completed before this feature is confirmed:
                //   A.1 Horizon ring with cardinal markers
                //   A.2 Hemispheric sky-dome sub-mode
                //   A.3 Sun/Moon daily arc traces
                //   A.4 Minimum FOV clamp raised to 30 degrees
                //   A.5 Auto-hide overlays when surface mode is active
                //   A.6 Eye height corrected to 1.005x radius
                // When Appendix A is complete, remove this message and restore the
                // toggle logic: surface_active.0 = !surface_active.0
                msg.text = "Surface Camera - feature under development.".to_string();
                msg.timer = 3.5;
            }
            CameraMode::Orbit => {
                surface_active.0 = false;
            }
        }
    }
}

pub fn update_camera_mode_ui(
    surface_active: Res<SurfaceWindowActive>,
    mut buttons: Query<(&CameraModeButton, &mut BackgroundColor)>,
) {
    if !surface_active.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        let active = match btn.0 {
            CameraMode::SurfaceObserver => surface_active.0,
            CameraMode::Orbit => !surface_active.0,
        };
        *bg = BackgroundColor(if active { bg_tab_active() } else { bg_tab_inactive() });
    }
}

pub fn observer_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<(&Interaction, &ObserverSlider)>,
    mut lat_deg: ResMut<ObserverLatDeg>,
    mut lon_deg: ResMut<ObserverLonDeg>,
    mut dragging: ResMut<DraggingObserverSlider>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = None;
        drag_active.0 = false;
        return;
    }

    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        dragging.0 = None;
        for (interaction, slider) in sliders.iter() {
            if matches!(interaction, Interaction::Pressed) {
                dragging.0 = Some(*slider);
                break;
            }
        }
    }

    let Some(active) = dragging.0 else { return };
    drag_active.0 = true;

    let frac = right_panel_slider_fraction(cursor, window.width());
    match active {
        ObserverSlider::Lat => {
            lat_deg.0 = -90.0 + frac * 180.0;
        }
        ObserverSlider::Lon => {
            lon_deg.0 = frac * 360.0;
        }
    }
}

pub fn update_observer_slider_ui(
    lat_deg: Res<ObserverLatDeg>,
    lon_deg: Res<ObserverLonDeg>,
    mut fills: Query<(&ObserverSliderFill, &mut Node)>,
    mut labels: Query<(&ObserverSliderLabel, &mut Text)>,
) {
    if !lat_deg.is_changed() && !lon_deg.is_changed() { return; }
    for (fill, mut node) in fills.iter_mut() {
        let frac = match fill.0 {
            ObserverSlider::Lat => ((lat_deg.0 + 90.0) / 180.0).clamp(0.0, 1.0) as f32,
            ObserverSlider::Lon => (lon_deg.0 / 360.0).clamp(0.0, 1.0) as f32,
        };
        node.width = Val::Percent(frac * 100.0);
    }
    for (label, mut text) in labels.iter_mut() {
        *text = Text::new(match label.0 {
            ObserverSlider::Lat => format!("{:.1} N", lat_deg.0),
            ObserverSlider::Lon => format!("{:.1} E", lon_deg.0),
        });
    }
}

pub fn camera_follow_button_system(
    mut buttons: Query<(&Interaction, &CameraFollowButton), Changed<Interaction>>,
    mut follow: ResMut<CameraFollowTarget>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *follow = btn.0;
        }
    }
}

pub fn update_camera_follow_ui(
    follow: Res<CameraFollowTarget>,
    mut buttons: Query<(&CameraFollowButton, &mut BackgroundColor)>,
) {
    if !follow.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *follow { bg_tab_active() } else { bg_tab_inactive() });
    }
}

pub fn scale_mode_button_system(
    mut buttons: Query<(&Interaction, &ScaleModeButton), Changed<Interaction>>,
    mut mode: ResMut<DisplayScaleMode>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *mode = btn.0;
        }
    }
}

pub fn update_scale_mode_ui(
    mode: Res<DisplayScaleMode>,
    mut buttons: Query<(&ScaleModeButton, &mut BackgroundColor)>,
) {
    if !mode.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *mode { bg_tab_active() } else { bg_tab_inactive() });
    }
}

const CUSTOM_DIST_MIN: f64 = 1.0;
const CUSTOM_DIST_MAX: f64 = 80.0;

pub fn custom_dist_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<&Interaction, With<CustomDistSlider>>,
    mut custom_dist: ResMut<CustomMoonDistFactor>,
    mut mode: ResMut<DisplayScaleMode>,
    mut dragging: ResMut<DraggingCustomDist>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = false;
        drag_active.0 = false;
        return;
    }

    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        dragging.0 = false;
        for interaction in sliders.iter() {
            if matches!(interaction, Interaction::Pressed) {
                dragging.0 = true;
                *mode = DisplayScaleMode::Custom;
                break;
            }
        }
    }

    if !dragging.0 { return; }
    drag_active.0 = true;

    let frac = right_panel_slider_fraction(cursor, window.width());
    custom_dist.0 = CUSTOM_DIST_MIN + frac * (CUSTOM_DIST_MAX - CUSTOM_DIST_MIN);
}

pub fn update_custom_dist_ui(
    custom_dist: Res<CustomMoonDistFactor>,
    mut fills: Query<&mut Node, With<CustomDistFill>>,
    mut labels: Query<&mut Text, With<CustomDistLabel>>,
) {
    if !custom_dist.is_changed() { return; }
    let frac = ((custom_dist.0 - CUSTOM_DIST_MIN) / (CUSTOM_DIST_MAX - CUSTOM_DIST_MIN))
        .clamp(0.0, 1.0) as f32;
    for mut node in fills.iter_mut() {
        node.width = Val::Percent(frac * 100.0);
    }
    for mut text in labels.iter_mut() {
        *text = Text::new(format!("{:.0}x", custom_dist.0));
    }
}

pub fn update_custom_dist_row_visibility(
    scale_mode: Res<DisplayScaleMode>,
    mut rows: Query<&mut Node, With<CustomDistRow>>,
) {
    if !scale_mode.is_changed() { return; }
    let display = if *scale_mode == DisplayScaleMode::Custom { Display::Flex } else { Display::None };
    for mut node in rows.iter_mut() {
        node.display = display;
    }
}

pub fn update_moon_period_row_visibility(
    mode: Res<MoonRotationMode>,
    mut rows: Query<&mut Node, With<MoonPeriodRow>>,
) {
    if !mode.is_changed() { return; }
    let display = if *mode == MoonRotationMode::Custom { Display::Flex } else { Display::None };
    for mut node in rows.iter_mut() {
        node.display = display;
    }
}

// ── Experiment tab ────────────────────────────────────────────────────────────

fn spawn_experiment_tab_content(parent: &mut ChildBuilder) {
    let head_col  = Color::srgba(0.55, 0.55, 0.68, 0.9);
    let text_col  = Color::srgb(0.85, 0.88, 1.0);
    let dim_col   = Color::srgb(0.62, 0.66, 0.82);
    let actual_col = Color::srgb(0.50, 0.80, 0.55);

    parent.spawn((
        Text::new("Override physical parameters."),
        TextFont { font_size: 9.5, ..default() },
        TextColor(dim_col),
        Node { width: Val::Percent(100.0), ..default() },
    ));
    parent.spawn((
        Text::new("Banner shows when active."),
        TextFont { font_size: 9.5, ..default() },
        TextColor(dim_col),
        Node { width: Val::Percent(100.0), ..default() },
    ));

    // ── Axial Tilt ──────────────────────────────────────────────────────────
    spawn_experiment_row(
        parent, "Axial Tilt",
        &format!("Actual: {:.2}", DEFAULT_TILT_DEG),
        ExperimentSlider::Tilt,
        (DEFAULT_TILT_DEG / 90.0) as f32,
        &format!("{:.1} deg", DEFAULT_TILT_DEG),
        text_col, head_col, actual_col,
    );

    // ── Moon Inclination ────────────────────────────────────────────────────
    spawn_experiment_row(
        parent, "Moon Incl.",
        &format!("Actual: {:.2}", DEFAULT_INCL_DEG),
        ExperimentSlider::Inclination,
        (DEFAULT_INCL_DEG / 20.0) as f32,
        &format!("{:.2} deg", DEFAULT_INCL_DEG),
        text_col, head_col, actual_col,
    );

    // ── Eccentricity ────────────────────────────────────────────────────────
    spawn_experiment_row(
        parent, "Eccentricity",
        &format!("Actual: {:.4}", DEFAULT_ECC),
        ExperimentSlider::Eccentricity,
        (DEFAULT_ECC / 0.5) as f32,
        &format!("{:.4}", DEFAULT_ECC),
        text_col, head_col, actual_col,
    );

    // ── Body Sizes ──────────────────────────────────────────────────────────────
    parent.spawn((
        Text::new("Body Sizes  (0.2x - 2.0x)"),
        TextFont { font_size: 9.5, ..default() },
        TextColor(head_col),
        Node { width: Val::Percent(100.0), ..default() },
    ));
    spawn_body_size_row(parent, "Sun  ", BodySizeSlider::Sun,   1.0);
    spawn_body_size_row(parent, "Earth", BodySizeSlider::Earth, 1.0);
    spawn_body_size_row(parent, "Moon ", BodySizeSlider::Moon,  1.0);

    // ── Reset button ────────────────────────────────────────────────────────
    parent.spawn((
        Button,
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(22.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.35, 0.18, 0.18)),
        ExperimentResetButton,
        TooltipText("Reset all parameters to their physical values"),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new("Reset to Actual"),
            TextFont { font_size: 10.0, ..default() },
            TextColor(Color::srgb(1.0, 0.72, 0.72)),
        ));
    });
}

#[allow(clippy::too_many_arguments)]
fn spawn_experiment_row(
    parent: &mut ChildBuilder,
    label: &str,
    actual_str: &str,
    slider_kind: ExperimentSlider,
    initial_frac: f32,
    initial_val_str: &str,
    text_col: Color,
    head_col: Color,
    actual_col: Color,
) {
    // Label row: name + actual value
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(head_col),
            ));
            row.spawn((
                Text::new(actual_str),
                TextFont { font_size: 9.0, ..default() },
                TextColor(actual_col),
            ));
        });

    // Current value label
    parent.spawn((
        Text::new(initial_val_str),
        TextFont { font_size: 9.5, ..default() },
        TextColor(text_col),
        ExperimentSliderLabel(slider_kind),
    ));

    // Slider track
    parent
        .spawn((
            Button,
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(10.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg_slider()),
            slider_kind,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    width: Val::Percent(initial_frac * 100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(bg_slider_fill()),
                ExperimentSliderFill(slider_kind),
            ));
        });
}

pub fn experiment_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<(&Interaction, &ExperimentSlider)>,
    mut overrides: ResMut<ExperimentOverrides>,
    mut dragging: ResMut<DraggingExperimentSlider>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = None;
        drag_active.0 = false;
        return;
    }

    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        dragging.0 = None;
        for (interaction, kind) in sliders.iter() {
            if matches!(interaction, Interaction::Pressed) {
                dragging.0 = Some(*kind);
                break;
            }
        }
    }

    let Some(active) = dragging.0 else { return };
    drag_active.0 = true;

    let frac = right_panel_slider_fraction(cursor, window.width()) as f64;
    match active {
        ExperimentSlider::Tilt        => overrides.axial_tilt_deg       = frac * 90.0,
        ExperimentSlider::Inclination => overrides.moon_inclination_deg = frac * 20.0,
        ExperimentSlider::Eccentricity => overrides.eccentricity        = frac * 0.5,
    }
}

pub fn update_experiment_slider_ui(
    overrides: Res<ExperimentOverrides>,
    mut fills:  Query<(&ExperimentSliderFill, &mut Node)>,
    mut labels: Query<(&ExperimentSliderLabel, &mut Text)>,
) {
    if !overrides.is_changed() { return; }
    for (fill, mut node) in fills.iter_mut() {
        let frac = match fill.0 {
            ExperimentSlider::Tilt         => (overrides.axial_tilt_deg / 90.0).clamp(0.0, 1.0),
            ExperimentSlider::Inclination  => (overrides.moon_inclination_deg / 20.0).clamp(0.0, 1.0),
            ExperimentSlider::Eccentricity => (overrides.eccentricity / 0.5).clamp(0.0, 1.0),
        } as f32;
        node.width = Val::Percent(frac * 100.0);
    }
    for (label, mut text) in labels.iter_mut() {
        *text = Text::new(match label.0 {
            ExperimentSlider::Tilt         => format!("{:.1} deg", overrides.axial_tilt_deg),
            ExperimentSlider::Inclination  => format!("{:.2} deg", overrides.moon_inclination_deg),
            ExperimentSlider::Eccentricity => format!("{:.4}", overrides.eccentricity),
        });
    }
}

pub fn experiment_reset_button_system(
    mut buttons: Query<&Interaction, (With<ExperimentResetButton>, Changed<Interaction>)>,
    mut overrides: ResMut<ExperimentOverrides>,
) {
    for interaction in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            overrides.reset();
        }
    }
}

pub fn help_scroll_system(
    mut scroll_events: EventReader<MouseWheel>,
    hovered: Query<&Interaction, With<HelpScrollPane>>,
    mut scroll_pos: Query<&mut ScrollPosition, With<HelpScrollPane>>,
) {
    let is_hovered = hovered
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));
    if !is_hovered {
        return;
    }
    let delta: f32 = scroll_events
        .read()
        .map(|e| match e.unit {
            MouseScrollUnit::Line  => e.y * 20.0,
            MouseScrollUnit::Pixel => e.y,
        })
        .sum();
    if delta == 0.0 {
        return;
    }
    if let Ok(mut pos) = scroll_pos.get_single_mut() {
        pos.offset_y = (pos.offset_y - delta).max(0.0);
    }
}

pub fn reset_button_system(
    mut buttons: Query<(&Interaction, &ResetButton), Changed<Interaction>>,
    mut orbit_cam: ResMut<OrbitCamera>,
    mut follow: ResMut<CameraFollowTarget>,
    mut surface_active: ResMut<SurfaceWindowActive>,
    mut clock: ResMut<MasterClock>,
    mut overrides: ResMut<ExperimentOverrides>,
    controller: Res<ScenarioController>,
    mut scenario_events: EventWriter<ScenarioCmd>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed { continue; }
        match btn.0 {
            ResetKind::View => {
                *orbit_cam = OrbitCamera::default();
                surface_active.0 = false;
                *follow    = CameraFollowTarget::Free;
            }
            ResetKind::Time => {
                clock.sim_time = SimTime::EPOCH;
                clock.playing  = false;
            }
            ResetKind::Scenario => {
                if controller.active.is_some() {
                    scenario_events.send(ScenarioCmd::Exit);
                }
            }
            ResetKind::Experiment => {
                overrides.reset();
            }
            ResetKind::All => {
                *orbit_cam = OrbitCamera::default();
                surface_active.0 = false;
                *follow    = CameraFollowTarget::Free;
                clock.sim_time = SimTime::EPOCH;
                clock.playing  = false;
                if controller.active.is_some() {
                    scenario_events.send(ScenarioCmd::Exit);
                }
                overrides.reset();
            }
        }
    }
}

fn spawn_saves_tab_content(parent: &mut ChildBuilder) {
    let head_color = Color::srgb(0.78, 0.82, 1.0);
    let dim_color  = Color::srgb(0.52, 0.56, 0.70);
    let btn_bg     = Color::srgb(0.18, 0.20, 0.32);
    let btn_text   = Color::srgb(0.80, 0.84, 1.0);

    // Dir display
    parent.spawn((
        Text::new("Dir: (none)"),
        TextFont { font_size: 9.0, ..default() },
        TextColor(dim_color),
        Node { width: Val::Percent(100.0), ..default() },
        SaveDirText,
    ));

    // Action buttons row
    parent.spawn(Node {
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(4.0),
        ..default()
    }).with_children(|row| {
        for (label, kind, tip) in [
            ("Browse & Save", SaveActionButton::Save,    "Choose location and save current state"),
            ("Browse & Load", SaveActionButton::Load,    "Open a save file from any location"),
        ] {
            row.spawn((
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                    justify_content: JustifyContent::Center,
                    flex_grow: 1.0,
                    ..default()
                },
                BackgroundColor(btn_bg),
                kind,
                TooltipText(tip),
            )).with_children(|b| {
                b.spawn((
                    Text::new(label),
                    TextFont { font_size: 9.5, ..default() },
                    TextColor(btn_text),
                ));
            });
        }
    });

    // Saved files section
    parent.spawn((
        Text::new("Saved Files"),
        TextFont { font_size: 10.0, ..default() },
        TextColor(head_color),
        Node { margin: UiRect::top(Val::Px(4.0)), ..default() },
    ));

    // Browser container — populated by update_save_browser_ui
    parent.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            ..default()
        },
        SaveBrowserContainer,
    ));

    parent.spawn((
        Button,
        Node {
            padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
            justify_content: JustifyContent::Center,
            width: Val::Percent(100.0),
            margin: UiRect::top(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(btn_bg),
        SaveActionButton::Refresh,
        TooltipText("Re-scan save directory for new files"),
    )).with_children(|b| {
        b.spawn((
            Text::new("Refresh List"),
            TextFont { font_size: 9.5, ..default() },
            TextColor(btn_text),
        ));
    });

    // Presets section
    parent.spawn((
        Text::new("Built-in Presets"),
        TextFont { font_size: 10.0, ..default() },
        TextColor(head_color),
        Node { margin: UiRect::top(Val::Px(6.0)), ..default() },
    ));

    let presets = [
        ("Default View",      SavePresetButton::Default,         "Epoch, Learning model, Educational scale"),
        ("True Scale",        SavePresetButton::TrueScale,       "Switch to physical scale"),
        ("Realistic Model",   SavePresetButton::Realistic,       "Keplerian orbits with libration"),
        ("Zero Tilt",         SavePresetButton::ZeroTilt,        "Experiment: axial tilt = 0 deg"),
        ("Zero Inclination",  SavePresetButton::ZeroInclination, "Experiment: moon inclination = 0 deg"),
    ];
    for (label, kind, tip) in presets {
        parent.spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
                justify_content: JustifyContent::Center,
                width: Val::Percent(100.0),
                margin: UiRect::top(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(btn_bg),
            kind,
            TooltipText(tip),
        )).with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font_size: 9.5, ..default() },
                TextColor(btn_text),
            ));
        });
    }

    // Status line
    parent.spawn((
        Text::new(""),
        TextFont { font_size: 9.0, ..default() },
        TextColor(Color::srgb(0.70, 0.90, 0.70)),
        Node {
            margin: UiRect::top(Val::Px(6.0)),
            width: Val::Percent(100.0),
            ..default()
        },
        SaveStatusText,
    ));
}

// ── Save/Load button system ───────────────────────────────────────────────────

pub fn save_load_button_system(
    world: &mut World,
) {
    // Collect which buttons were pressed this frame
    let mut save_pressed    = false;
    let mut load_pressed    = false;
    let mut refresh_pressed = false;
    let mut file_entry: Option<std::path::PathBuf> = None;
    let mut preset: Option<SavePresetButton> = None;

    {
        let mut q = world.query::<(&Interaction, &SaveActionButton)>();
        for (interaction, btn) in q.iter(world) {
            if *interaction == Interaction::Pressed {
                match btn {
                    SaveActionButton::Save    => save_pressed    = true,
                    SaveActionButton::Load    => load_pressed    = true,
                    SaveActionButton::Refresh => refresh_pressed = true,
                }
            }
        }
    }
    {
        let mut q = world.query::<(&Interaction, &SavePresetButton)>();
        for (interaction, btn) in q.iter(world) {
            if *interaction == Interaction::Pressed {
                preset = Some(*btn);
            }
        }
    }
    {
        let mut q = world.query::<(&Interaction, &SaveBrowserEntry)>();
        for (interaction, entry) in q.iter(world) {
            if *interaction == Interaction::Pressed {
                file_entry = Some(entry.0.clone());
            }
        }
    }

    if save_pressed {
        let last_dir = world.resource::<SaveBrowserList>().dir.clone()
            .unwrap_or_else(|| std::path::PathBuf::from("saves"));
        let path = rfd::FileDialog::new()
            .set_directory(&last_dir)
            .add_filter("JSON save", &["json"])
            .save_file();
        if let Some(mut p) = path {
            if p.extension().is_none() { p.set_extension("json"); }
            let state = gather_save_state(world);
            let msg = match save_to_file(&state, &p) {
                Ok(_) => {
                    // Remember dir + refresh list
                    let dir = p.parent().map(|d| d.to_path_buf());
                    let browser = world.resource_mut::<SaveBrowserList>().into_inner();
                    browser.dir = dir.clone();
                    browser.loaded_file = Some(p.clone());
                    refresh_browser_list(browser);
                    if let Some(d) = dir {
                        let prefs = crate::persistence::SavePrefs { last_save_dir: Some(d.to_string_lossy().to_string()) };
                        crate::persistence::write_prefs(&prefs);
                    }
                    "Saved.".to_string()
                }
                Err(e) => format!("Save failed: {e}"),
            };
            world.resource_mut::<SaveStatus>().set(msg);
        }
    }

    if load_pressed {
        let last_dir = world.resource::<SaveBrowserList>().dir.clone()
            .unwrap_or_else(|| std::path::PathBuf::from("saves"));
        let path = rfd::FileDialog::new()
            .set_directory(&last_dir)
            .add_filter("JSON save", &["json"])
            .pick_file();
        if let Some(p) = path {
            do_load(world, &p);
        }
    }

    if let Some(p) = file_entry {
        do_load(world, &p);
    }

    if refresh_pressed {
        refresh_browser_list(world.resource_mut::<SaveBrowserList>().into_inner());
    }

    if let Some(kind) = preset {
        let state = match kind {
            SavePresetButton::Default        => preset_default(),
            SavePresetButton::TrueScale      => preset_true_scale(),
            SavePresetButton::Realistic      => preset_realistic(),
            SavePresetButton::ZeroTilt       => preset_zero_tilt(),
            SavePresetButton::ZeroInclination => preset_zero_inclination(),
        };
        world.resource_mut::<PendingLoad>().0 = Some(Box::new(state));
        world.resource_mut::<SaveStatus>().set("Preset loaded.");
    }
}

fn do_load(world: &mut World, path: &std::path::Path) {
    let (state, err_msg) = load_from_file(path);
    let msg = match &err_msg {
        Some(e) => e.clone(),
        None    => "Loaded.".to_string(),
    };
    world.resource_mut::<SaveBrowserList>().loaded_file =
        if err_msg.is_none() { Some(path.to_path_buf()) } else { None };
    world.resource_mut::<PendingLoad>().0 = Some(Box::new(state));
    world.resource_mut::<SaveStatus>().set(msg);
}

// ── Update save browser UI ────────────────────────────────────────────────────

pub fn update_save_browser_ui(
    browser: Res<SaveBrowserList>,
    status: Res<SaveStatus>,
    mut commands: Commands,
    container_q: Query<Entity, With<SaveBrowserContainer>>,
    mut status_q: Query<&mut Text, With<SaveStatusText>>,
    mut dir_q: Query<&mut Text, (With<SaveDirText>, Without<SaveStatusText>)>,
) {
    // Update status text
    if status.is_changed() {
        if let Ok(mut t) = status_q.get_single_mut() {
            *t = Text::new(&status.message);
        }
    }

    // Update dir text
    if browser.is_changed() {
        if let Ok(mut t) = dir_q.get_single_mut() {
            let dir_str = browser.dir.as_ref()
                .map(|p| {
                    let s = p.to_string_lossy();
                    if s.len() > 28 { format!("...{}", &s[s.len()-25..]) } else { s.to_string() }
                })
                .unwrap_or_else(|| "saves/".to_string());
            *t = Text::new(format!("Dir: {dir_str}"));
        }

        // Rebuild browser entries
        if let Ok(container) = container_q.get_single() {
            commands.entity(container).despawn_descendants();
            if browser.files.is_empty() {
                commands.entity(container).with_children(|p| {
                    p.spawn((
                        Text::new("No saves found"),
                        TextFont { font_size: 9.5, ..default() },
                        TextColor(Color::srgb(0.45, 0.48, 0.60)),
                    ));
                });
            } else {
                let loaded = browser.loaded_file.clone();
                let btn_bg      = Color::srgb(0.18, 0.20, 0.32);
                let btn_active  = Color::srgb(0.28, 0.35, 0.55);
                let btn_text    = Color::srgb(0.80, 0.84, 1.0);
                for path in &browser.files {
                    let name = path.file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let is_loaded = loaded.as_ref().map(|l| l == path).unwrap_or(false);
                    let bg = if is_loaded { btn_active } else { btn_bg };
                    let p_clone = path.clone();
                    commands.entity(container).with_children(|parent| {
                        parent.spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
                                width: Val::Percent(100.0),
                                ..default()
                            },
                            BackgroundColor(bg),
                            SaveBrowserEntry(p_clone),
                        )).with_children(|b| {
                            b.spawn((
                                Text::new(name),
                                TextFont { font_size: 9.5, ..default() },
                                TextColor(btn_text),
                            ));
                        });
                    });
                }
            }
        }
    }
}

// ── Surface-view notification overlay ────────────────────────────────────────

pub fn spawn_surface_notification(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont { font_size: 14.0, ..default() },
        TextColor(Color::srgb(1.0, 0.75, 0.2)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(60.0),
            left: Val::Percent(25.0),
            width: Val::Percent(50.0),
            ..default()
        },
        ZIndex(500),
        Visibility::Hidden,
        SurfaceNotificationText,
    ));
}

pub fn surface_notification_system(
    time: Res<Time>,
    mut msg: ResMut<SurfaceViewMessage>,
    mut texts: Query<(&mut Text, &mut Visibility), With<SurfaceNotificationText>>,
) {
    let Ok((mut text, mut vis)) = texts.get_single_mut() else { return };
    if msg.timer > 0.0 {
        msg.timer -= time.delta_secs();
        text.0 = msg.text.clone();
        *vis = Visibility::Visible;
        if msg.timer <= 0.0 {
            msg.timer = 0.0;
            *vis = Visibility::Hidden;
        }
    }
}

// ── Performance profile buttons ───────────────────────────────────────────────

pub fn profile_button_system(
    mut buttons: Query<(&Interaction, &ProfileButton), Changed<Interaction>>,
    mut profile: ResMut<PerformanceProfile>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed { continue; }
        *profile = btn.0;
    }
}

pub fn update_profile_ui(
    profile: Res<PerformanceProfile>,
    mut buttons: Query<(&ProfileButton, &mut BackgroundColor)>,
) {
    if !profile.is_changed() { return; }
    for (btn, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if btn.0 == *profile { bg_tab_active() } else { bg_tab_inactive() });
    }
}

// ── Developer metrics overlay ─────────────────────────────────────────────────

pub fn spawn_dev_metrics_overlay(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont { font_size: 12.0, ..default() },
        TextColor(Color::srgb(0.6, 1.0, 0.6)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(4.0),
            left: Val::Px(4.0),
            ..default()
        },
        ZIndex(600),
        Visibility::Hidden,
        DevMetricsText,
    ));
}

pub fn update_dev_metrics(
    diagnostics: Res<bevy::diagnostic::DiagnosticsStore>,
    visible: Res<DevMetricsVisible>,
    mut texts: Query<(&mut Text, &mut Visibility), With<DevMetricsText>>,
) {
    let Ok((mut text, mut vis)) = texts.get_single_mut() else { return };
    if !visible.0 {
        *vis = Visibility::Hidden;
        return;
    }
    *vis = Visibility::Visible;
    let fps = diagnostics
        .get(&bevy::diagnostic::FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    let ms = diagnostics
        .get(&bevy::diagnostic::FrameTimeDiagnosticsPlugin::FRAME_TIME)
        .and_then(|d| d.smoothed())
        .unwrap_or(0.0);
    text.0 = format!("{fps:.0} fps  {ms:.1} ms");
}

/// Toggle dev metrics with F3 key or the button in the Controls tab.
pub fn dev_metrics_toggle_system(
    keys: Res<ButtonInput<KeyCode>>,
    mut buttons: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<DevMetricsToggleButton>)>,
    mut labels: Query<&mut Text, With<DevMetricsButtonLabel>>,
    mut visible: ResMut<DevMetricsVisible>,
) {
    let key_pressed = keys.just_pressed(KeyCode::F3);
    let btn_pressed = buttons.iter_mut().any(|(i, _)| *i == Interaction::Pressed);

    if !key_pressed && !btn_pressed { return; }

    visible.0 = !visible.0;

    for (_, mut bg) in buttons.iter_mut() {
        *bg = BackgroundColor(if visible.0 { bg_tab_active() } else { bg_tab_inactive() });
    }
    if let Ok(mut t) = labels.get_single_mut() {
        t.0 = if visible.0 { "On" } else { "Off" }.to_string();
    }
}
