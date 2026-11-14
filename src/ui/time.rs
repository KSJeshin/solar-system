use bevy::prelude::*;
use bevy::render::camera::RenderTarget;
use bevy::window::{PrimaryWindow, WindowRef};
use crate::astronomy::eclipse::compute_eclipse;
use crate::astronomy::time::{calendar::sim_time_to_utc_date, SimTime};
use crate::astronomy::time::constants::{EARTH_MEAN_LONGITUDE_J2000_RAD, EARTH_SIDEREAL_YEAR_S};
use crate::camera::controller::{SurfaceWindowActive, SurfaceWindowEntity};
use crate::simulation::clock::MasterClock;
use crate::simulation::state::ActiveModel;
use crate::simulation::{MoonCustomPeriodDays, MoonRotationMode, SliderDragActive};

// ── State ────────────────────────────────────────────────────────────────────

#[derive(Resource, Default)]
pub struct BottomPanelCollapsed(pub bool);

// ── Marker components ────────────────────────────────────────────────────────

#[derive(Component)]
pub struct DateTimeText;

#[derive(Component)]
pub struct SpeedText;

#[derive(Component)]
pub struct PlayPauseText;

#[derive(Component)]
pub struct OrbitBottomPanel;

#[derive(Component)]
pub struct BottomPanelContent;

#[derive(Component)]
pub struct BottomPanelToggle;

#[derive(Component)]
pub struct BottomPanelToggleText;

/// Applied only to transport buttons that should show hover highlight.
#[derive(Component)]
pub struct HoverButton;

/// Attach to any button to show a hovering tooltip label.
#[derive(Component)]
pub struct TooltipText(pub &'static str);

/// The single floating tooltip entity.
#[derive(Component)]
pub struct Tooltip;

/// Tracks which time slider is actively being dragged so the drag survives
/// cursor wandering outside the 10 px-tall track.
#[derive(Resource, Default)]
pub struct DraggingTimeSlider(pub Option<SliderKind>);

#[derive(Component, Clone, Copy, Debug)]
pub enum ClockButton {
    PlayPause,
    Reverse,
    SpeedDown,
    SpeedUp,
}

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum SliderKind {
    Year,
    Month,
    Day,
}

// ── Rotation-degree slider state ──────────────────────────────────────────────

#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum SelectedRotBody {
    #[default]
    Earth,
    Moon,
}

/// Identifies which equinox/solstice a season quick-jump button targets.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum SeasonKind {
    VernalEquinox,
    SummerSolstice,
    AutumnalEquinox,
    WinterSolstice,
}

impl SeasonKind {
    /// Target Earth heliocentric ecliptic longitude (radians) for each season.
    fn earth_lon_rad(self) -> f64 {
        use std::f64::consts::{FRAC_PI_2, PI};
        match self {
            Self::VernalEquinox   => PI,            // Earth at 180°, Sun at 0°
            Self::SummerSolstice  => PI + FRAC_PI_2, // Earth at 270°, Sun at 90°
            Self::AutumnalEquinox => 0.0,           // Earth at 0°, Sun at 180°
            Self::WinterSolstice  => FRAC_PI_2,     // Earth at 90°, Sun at 270°
        }
    }
}

/// Identifies whether an eclipse quick-jump button targets solar or lunar eclipses.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum EclipseJumpKind {
    Solar,
    Lunar,
}

#[derive(Resource, Default)]
pub struct DraggingRotDegree(pub bool);

#[derive(Component, Clone, Copy, PartialEq)]
pub struct RotBodyButton(pub SelectedRotBody);

#[derive(Component)]
pub struct RotDegreeSlider;

#[derive(Component)]
pub struct RotDegreeFill;

#[derive(Component)]
pub struct RotDegreeLabel;

#[derive(Component)]
pub struct SliderFill(pub SliderKind);

#[derive(Component)]
pub struct SliderTrack(pub SliderKind);

/// Shows the current value of each slider (year number or HH:MM for day).
#[derive(Component)]
pub struct SliderValueText(pub SliderKind);

// ±15 year window around J2000.0 epoch
const YEAR_HALF_S: f64 = 15.0 * 365.25 * 86_400.0;

// ── Spawn ─────────────────────────────────────────────────────────────────────

pub fn spawn_time_ui(mut commands: Commands) {
    commands
        .spawn((
            OrbitBottomPanel,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.06, 0.08, 0.92)),
        ))
        .with_children(|panel| {
            // ── Collapse toggle bar (always visible) ─────────────────────────
            panel
                .spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.12, 0.12, 0.16, 0.95)),
                    BottomPanelToggle,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("^"),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgba(0.7, 0.7, 0.8, 0.9)),
                        BottomPanelToggleText,
                    ));
                });

            // ── Main content (collapsible) ───────────────────────────────────
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::new(
                            Val::Px(6.0),
                            Val::Px(6.0),
                            Val::Px(4.0),
                            Val::Px(10.0),
                        ),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    BottomPanelContent,
                ))
                .with_children(|content| {
                    // ── Row 1: transport + speed + date ──────────────────────
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            // Reverse
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::Reverse,
                                HoverButton,
                                TooltipText("Reverse direction"),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("<>"),
                                    TextFont { font_size: 13.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            // Play/Pause
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::PlayPause,
                                HoverButton,
                                TooltipText("Play / Pause  (see panel for speed)"),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("||"),
                                    TextFont { font_size: 13.0, ..default() },
                                    TextColor(Color::WHITE),
                                    PlayPauseText,
                                ));
                            });

                            divider(row);

                            // Speed -
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::SpeedDown,
                                HoverButton,
                                TooltipText("Slower  (1x / 1Kx / 10Kx / 40Kx / 80Kx / 100Kx / 1Mx)"),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("-"),
                                    TextFont { font_size: 16.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            // Speed display
                            row.spawn((
                                Text::new("10Kx"),
                                TextFont { font_size: 12.0, ..default() },
                                TextColor(Color::srgb(0.8, 0.9, 1.0)),
                                Node {
                                    width: Val::Px(54.0),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                SpeedText,
                            ));

                            // Speed +
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::SpeedUp,
                                HoverButton,
                                TooltipText("Faster  (1x / 1Kx / 10Kx / 40Kx / 80Kx / 100Kx / 1Mx)"),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("+"),
                                    TextFont { font_size: 16.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            divider(row);

                            // Date/time
                            row.spawn((
                                Text::new("2000-01-01  12:00:00"),
                                TextFont { font_size: 12.0, ..default() },
                                TextColor(Color::srgb(0.9, 0.95, 1.0)),
                                DateTimeText,
                            ));
                        });

                    // ── Row 2: sliders ────────────────────────────────────────
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_slider_group(row, SliderKind::Year,  "Year");
                            spawn_slider_group(row, SliderKind::Month, "30d ");
                            spawn_slider_group(row, SliderKind::Day,   "Day ");
                        });

                    // ── Row 3: rotation degree slider ─────────────────────────
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new("Rot."),
                                TextFont { font_size: 11.0, ..default() },
                                TextColor(Color::srgb(0.6, 0.65, 0.78)),
                                Node { width: Val::Px(28.0), ..default() },
                            ));
                            spawn_rot_body_button(row, SelectedRotBody::Earth, "Earth", true,
                                "Earth rotation (sidereal day ~23h 56m)");
                            spawn_rot_body_button(row, SelectedRotBody::Moon, "Moon", false,
                                "Moon rotation  (period follows rotation mode)");
                            row.spawn((
                                Button,
                                Node {
                                    flex_grow: 1.0,
                                    height: Val::Px(10.0),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.18, 0.18, 0.22)),
                                RotDegreeSlider,
                            ))
                            .with_children(|track| {
                                track.spawn((
                                    Node {
                                        width: Val::Percent(0.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.72, 0.42, 0.22)),
                                    RotDegreeFill,
                                ));
                            });
                            row.spawn((
                                Text::new("  0 deg"),
                                TextFont { font_size: 11.0, ..default() },
                                TextColor(Color::srgb(0.75, 0.82, 0.95)),
                                Node { width: Val::Px(44.0), ..default() },
                                RotDegreeLabel,
                            ));
                        });

                    // ── Row 4: equinox / solstice quick jumps ─────────────────
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Text::new("Jump"),
                                TextFont { font_size: 11.0, ..default() },
                                TextColor(Color::srgb(0.6, 0.65, 0.78)),
                                Node { width: Val::Px(28.0), ..default() },
                            ));
                            spawn_season_button(row, SeasonKind::VernalEquinox,   "VE",
                                "Jump to nearest Vernal Equinox (~Mar 20) - Sun crosses equator northward");
                            spawn_season_button(row, SeasonKind::SummerSolstice,  "SS",
                                "Jump to nearest Summer Solstice (~Jun 21) - Sun at maximum northern declination");
                            spawn_season_button(row, SeasonKind::AutumnalEquinox, "AE",
                                "Jump to nearest Autumnal Equinox (~Sep 22) - Sun crosses equator southward");
                            spawn_season_button(row, SeasonKind::WinterSolstice,  "WS",
                                "Jump to nearest Winter Solstice (~Dec 21) - Sun at maximum southern declination");
                            divider(row);
                            spawn_eclipse_button(row, EclipseJumpKind::Solar, "SE",
                                "Jump to next Solar Eclipse - scans up to 1 year forward (L-08)");
                            spawn_eclipse_button(row, EclipseJumpKind::Lunar, "LE",
                                "Jump to next Lunar Eclipse - scans up to 1 year forward (L-09)");
                        });
                });
        });
}

fn spawn_rot_body_button(
    parent: &mut ChildBuilder,
    body: SelectedRotBody,
    label: &str,
    active: bool,
    tooltip: &'static str,
) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(36.0),
                height: Val::Px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(if active {
                Color::srgb(0.24, 0.26, 0.40)
            } else {
                Color::srgb(0.12, 0.12, 0.18)
            }),
            RotBodyButton(body),
            TooltipText(tooltip),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.85, 0.88, 1.0)),
            ));
        });
}

fn spawn_eclipse_button(parent: &mut ChildBuilder, kind: EclipseJumpKind, label: &str, tooltip: &'static str) {
    let (bg, fg) = match kind {
        EclipseJumpKind::Solar => (Color::srgb(0.22, 0.16, 0.09), Color::srgb(0.95, 0.72, 0.35)),
        EclipseJumpKind::Lunar => (Color::srgb(0.09, 0.13, 0.22), Color::srgb(0.55, 0.72, 0.98)),
    };
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(32.0),
                height: Val::Px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(bg),
            kind,
            TooltipText(tooltip),
            HoverButton,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(fg),
            ));
        });
}

fn spawn_season_button(parent: &mut ChildBuilder, kind: SeasonKind, label: &str, tooltip: &'static str) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(32.0),
                height: Val::Px(20.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.14, 0.22, 0.18)),
            kind,
            TooltipText(tooltip),
            HoverButton,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont { font_size: 10.0, ..default() },
                TextColor(Color::srgb(0.65, 0.92, 0.72)),
            ));
        });
}

fn divider(parent: &mut ChildBuilder) {
    parent.spawn((
        Node { width: Val::Px(1.0), height: Val::Px(22.0), ..default() },
        BackgroundColor(Color::srgba(0.5, 0.5, 0.6, 0.6)),
    ));
}

fn spawn_slider_group(parent: &mut ChildBuilder, kind: SliderKind, label: &str) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            flex_grow: 1.0,
            column_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(0.6, 0.65, 0.78)),
                Node { width: Val::Px(28.0), ..default() },
            ));

            row.spawn((
                Button,
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.18, 0.18, 0.22)),
                SliderTrack(kind),
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(50.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.28, 0.55, 0.88)),
                    SliderFill(kind),
                ));
            });

            row.spawn((
                Text::new(""),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(0.75, 0.82, 0.95)),
                Node { width: Val::Px(44.0), ..default() },
                SliderValueText(kind),
            ));
        });
}

// ── Systems ───────────────────────────────────────────────────────────────────

pub fn bottom_panel_toggle(
    mut buttons: Query<(&Interaction, &BottomPanelToggle), Changed<Interaction>>,
    mut collapsed: ResMut<BottomPanelCollapsed>,
) {
    for (interaction, _) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            collapsed.0 = !collapsed.0;
        }
    }
}

/// Hide the orbit bottom panel entirely while surface view is active.
pub fn sync_orbit_panel_surface_visibility(
    surface_active: Res<SurfaceWindowActive>,
    mut panel: Query<&mut Node, With<OrbitBottomPanel>>,
    mut last: Local<bool>,
) {
    if surface_active.0 == *last { return; }
    *last = surface_active.0;
    for mut node in panel.iter_mut() {
        node.display = if surface_active.0 { Display::None } else { Display::Flex };
    }
}

pub fn update_bottom_panel_visibility(
    collapsed: Res<BottomPanelCollapsed>,
    mut content: Query<&mut Node, With<BottomPanelContent>>,
    mut toggle_text: Query<&mut Text, With<BottomPanelToggleText>>,
) {
    if !collapsed.is_changed() {
        return;
    }
    let display = if collapsed.0 { Display::None } else { Display::Flex };
    for mut node in content.iter_mut() {
        node.display = display;
    }
    if let Ok(mut text) = toggle_text.get_single_mut() {
        // "v" = expand (content hidden), "^" = collapse (content visible)
        *text = Text::new(if collapsed.0 { "v" } else { "^" });
    }
}

pub fn clock_button_system(
    mut query: Query<(&Interaction, &ClockButton), Changed<Interaction>>,
    mut clock: ResMut<MasterClock>,
) {
    for (interaction, button) in query.iter_mut() {
        if *interaction == Interaction::Pressed {
            match button {
                ClockButton::PlayPause => clock.toggle_play(),
                ClockButton::Reverse => clock.toggle_direction(),
                ClockButton::SpeedDown => clock.speed_down(),
                ClockButton::SpeedUp => clock.speed_up(),
            }
        }
    }
}

/// Hover highlight only for buttons explicitly tagged with `HoverButton`.
pub fn button_hover_system(
    mut query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<HoverButton>),
    >,
) {
    for (interaction, mut bg) in query.iter_mut() {
        *bg = match interaction {
            Interaction::Hovered | Interaction::Pressed => {
                BackgroundColor(Color::srgb(0.32, 0.32, 0.44))
            }
            Interaction::None => BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
        };
    }
}

pub fn slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    tracks: Query<(&Interaction, &SliderTrack)>,
    mut clock: ResMut<MasterClock>,
    mut dragging: ResMut<DraggingTimeSlider>,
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
        // Prefer Pressed (definitive) over Hovered (previous-frame fallback).
        let mut hovered_kind: Option<SliderKind> = None;
        for (interaction, track) in tracks.iter() {
            match interaction {
                Interaction::Pressed => { dragging.0 = Some(track.0); break; }
                Interaction::Hovered => { hovered_kind = Some(track.0); }
                Interaction::None    => {}
            }
        }
        if dragging.0.is_none() { dragging.0 = hovered_kind; }
    }

    let Some(active) = dragging.0 else { return };
    drag_active.0 = true;

    // Fraction computed from layout constants + logical window width — avoids
    // GlobalTransform which returns physical pixels on Retina displays while
    // cursor_position() returns logical pixels, causing Day (right half) to
    // always clamp to 0.
    let fraction = time_slider_fraction(cursor, active, window.width());
    match active {
        SliderKind::Year => {
            let new_s = -YEAR_HALF_S + fraction * (2.0 * YEAR_HALF_S);
            let day_s = clock.sim_time.seconds.rem_euclid(86_400.0);
            let day_base = (new_s / 86_400.0).floor() * 86_400.0;
            clock.sim_time = SimTime::from_seconds(day_base + day_s);
        }
        SliderKind::Month => {
            // 30-day window: drag sets position within current 30-day period.
            const PERIOD_S: f64 = 30.0 * 86_400.0;
            let period_base = (clock.sim_time.seconds / PERIOD_S).floor() * PERIOD_S;
            let offset = (fraction * PERIOD_S).min(PERIOD_S - 1.0);
            clock.sim_time = SimTime::from_seconds(period_base + offset);
        }
        SliderKind::Day => {
            let day_base = (clock.sim_time.seconds / 86_400.0).floor() * 86_400.0;
            // Cap at 86399 s so the slider never rolls into the next day.
            let offset = (fraction * 86_400.0).min(86_399.0);
            clock.sim_time = SimTime::from_seconds(day_base + offset);
        }
    }
}

/// Fraction (0–1) for a time slider using layout constants + logical window width.
/// Constants must match spawn_time_ui / spawn_slider_group (3 equal groups).
fn time_slider_fraction(cursor: Vec2, kind: SliderKind, window_width: f32) -> f64 {
    const PANEL_PAD: f32 = 6.0;   // left/right padding on BottomPanelContent
    const GROUP_GAP: f32 = 14.0;  // column_gap between the three slider groups
    const LABEL_W:   f32 = 28.0;  // fixed width of the kind label
    const INNER_GAP: f32 = 5.0;   // column_gap inside each slider group
    const VALUE_W:   f32 = 44.0;  // fixed width of the value readout text

    let group_w  = (window_width - 2.0 * PANEL_PAD - 2.0 * GROUP_GAP) / 3.0;
    let track_w  = (group_w - LABEL_W - 2.0 * INNER_GAP - VALUE_W).max(1.0);
    let group_x  = match kind {
        SliderKind::Year  => PANEL_PAD,
        SliderKind::Month => PANEL_PAD + group_w + GROUP_GAP,
        SliderKind::Day   => PANEL_PAD + 2.0 * (group_w + GROUP_GAP),
    };
    let track_left = group_x + LABEL_W + INNER_GAP;

    ((cursor.x - track_left) / track_w).clamp(0.0, 1.0) as f64
}

/// Fraction (0–1) of where the cursor lands within a slider track's width.
pub fn slider_fraction(cursor: Vec2, computed: &ComputedNode, gt: &GlobalTransform) -> f64 {
    let center_x = gt.translation().x;
    let width = computed.size().x;
    let left = center_x - width * 0.5;
    ((cursor.x - left) / width).clamp(0.0, 1.0) as f64
}

pub fn spawn_tooltip(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont { font_size: 10.5, ..default() },
        TextColor(Color::srgb(0.90, 0.92, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.08, 0.14, 0.95)),
        ZIndex(500),
        Visibility::Hidden,
        Tooltip,
    ));
}

pub fn tooltip_system(
    windows: Query<&Window, With<PrimaryWindow>>,
    buttons: Query<(&Interaction, &TooltipText)>,
    mut tip_q: Query<(&mut Text, &mut Node, &mut Visibility), With<Tooltip>>,
) {
    let Ok((mut text, mut node, mut vis)) = tip_q.get_single_mut() else { return };
    let Ok(window) = windows.get_single() else { return };
    let Some(cursor) = window.cursor_position() else {
        *vis = Visibility::Hidden;
        return;
    };

    let mut hovered = None;
    for (interaction, tip) in buttons.iter() {
        if matches!(interaction, Interaction::Hovered) {
            hovered = Some(tip.0);
            break;
        }
    }
    if let Some(content) = hovered {
        *text = Text::new(content);
        const TIP_W: f32 = 260.0;
        const TIP_H: f32 = 22.0;
        const MARGIN: f32 = 5.0;
        let left = (cursor.x + 12.0).clamp(MARGIN, (window.width()  - TIP_W - MARGIN).max(MARGIN));
        let top  = (cursor.y - 28.0).clamp(MARGIN, (window.height() - TIP_H - MARGIN).max(MARGIN));
        node.left = Val::Px(left);
        node.top  = Val::Px(top);
        *vis = Visibility::Visible;
    } else {
        *vis = Visibility::Hidden;
    }
}

pub fn update_time_ui(
    clock: Res<MasterClock>,
    mut date_q: Query<
        &mut Text,
        (With<DateTimeText>, Without<SpeedText>, Without<PlayPauseText>, Without<SliderValueText>),
    >,
    mut speed_q: Query<
        &mut Text,
        (With<SpeedText>, Without<DateTimeText>, Without<PlayPauseText>, Without<SliderValueText>),
    >,
    mut pp_q: Query<
        &mut Text,
        (With<PlayPauseText>, Without<DateTimeText>, Without<SpeedText>, Without<SliderValueText>),
    >,
    mut fills: Query<(&SliderFill, &mut Node)>,
    mut value_texts: Query<(&SliderValueText, &mut Text), Without<DateTimeText>>,
) {
    if let Ok(mut text) = date_q.get_single_mut() {
        let d = sim_time_to_utc_date(clock.sim_time);
        *text = Text::new(format!(
            "{:04}-{:02}-{:02}  {:02}:{:02}:{:02} UTC",
            d.year, d.month, d.day, d.hour, d.minute, d.second as u32
        ));
    }

    if let Ok(mut text) = speed_q.get_single_mut() {
        let sp = clock.speed;
        let sp_str = if sp >= 1_000_000.0 {
            format!("{:.0}Mx", sp / 1_000_000.0)
        } else if sp >= 1_000.0 {
            format!("{:.0}Kx", sp / 1_000.0)
        } else {
            format!("{:.0}x", sp)
        };
        *text = Text::new(sp_str);
    }

    if let Ok(mut text) = pp_q.get_single_mut() {
        *text = Text::new(if clock.playing { "||" } else if clock.direction < 0.0 { "<" } else { ">" });
    }

    let sim_s = clock.sim_time.seconds;
    let year_frac  = ((sim_s + YEAR_HALF_S) / (2.0 * YEAR_HALF_S)).clamp(0.0, 1.0) as f32;
    let month_frac = (sim_s.rem_euclid(30.0 * 86_400.0) / (30.0 * 86_400.0)) as f32;
    let day_frac   = (sim_s.rem_euclid(86_400.0) / 86_400.0) as f32;

    for (fill, mut node) in fills.iter_mut() {
        match fill.0 {
            SliderKind::Year  => node.width = Val::Percent(year_frac  * 100.0),
            SliderKind::Month => node.width = Val::Percent(month_frac * 100.0),
            SliderKind::Day   => node.width = Val::Percent(day_frac   * 100.0),
        }
    }

    let d = sim_time_to_utc_date(clock.sim_time);
    let month_day = (sim_s.rem_euclid(30.0 * 86_400.0) / 86_400.0).floor() as u32 + 1;
    for (val_label, mut text) in value_texts.iter_mut() {
        match val_label.0 {
            SliderKind::Year  => *text = Text::new(format!("{:4}", d.year)),
            SliderKind::Month => *text = Text::new(format!("D{:2}", month_day)),
            SliderKind::Day   => *text = Text::new(format!("{:02}:{:02}", d.hour, d.minute)),
        }
    }
}

// ── Rotation-degree slider systems ────────────────────────────────────────────

// Earth sidereal rotation period and Moon mean orbital/rotation period (sync).
const EARTH_SIDEREAL_S: f64 = 86_164.1;
const MOON_SYNC_S:       f64 = 27.321_661 * 86_400.0;

fn rotation_period_s(body: SelectedRotBody, mode: MoonRotationMode, custom_days: f64) -> f64 {
    match body {
        SelectedRotBody::Earth => EARTH_SIDEREAL_S,
        SelectedRotBody::Moon  => match mode {
            MoonRotationMode::Synchronous => MOON_SYNC_S,
            MoonRotationMode::NoRotation  => 0.0,
            MoonRotationMode::Custom      => custom_days * 86_400.0,
        }
    }
}

fn body_rotation_degree(t_s: f64, body: SelectedRotBody, mode: MoonRotationMode, custom_days: f64) -> f64 {
    let period = rotation_period_s(body, mode, custom_days);
    if period <= 0.0 { return 0.0; }
    (t_s / period).rem_euclid(1.0) * 360.0
}

fn time_from_degree(degree: f64, current_t_s: f64, body: SelectedRotBody, mode: MoonRotationMode, custom_days: f64) -> f64 {
    let period = rotation_period_s(body, mode, custom_days);
    if period <= 0.0 { return current_t_s; }
    let n = (current_t_s / period).floor();
    n * period + (degree / 360.0) * period
}

/// Fraction (0–1) for the rotation-degree slider in row 3 of the bottom panel.
/// Constants must match spawn_time_ui row 3 layout:
///   label 28, body button × 2 at 36 each, value 44, column_gap 5, panel_pad 6.
fn rot_degree_slider_fraction(cursor: Vec2, window_width: f32) -> f64 {
    const PANEL_PAD: f32 = 6.0;
    const COL_GAP:   f32 = 5.0;
    const LABEL_W:   f32 = 28.0;
    const BTN_W:     f32 = 36.0;
    const N_BTNS:    f32 = 2.0;
    const VALUE_W:   f32 = 44.0;
    // 5 children → 4 col-gaps; 3 are before the slider
    let track_left = PANEL_PAD + LABEL_W + COL_GAP + BTN_W + COL_GAP + BTN_W + COL_GAP;
    let track_w    = (window_width - 2.0 * PANEL_PAD - LABEL_W - N_BTNS * BTN_W - VALUE_W - 4.0 * COL_GAP).max(1.0);
    ((cursor.x - track_left) / track_w).clamp(0.0, 1.0) as f64
}

pub fn rot_body_button_system(
    mut buttons: Query<(&Interaction, &RotBodyButton), Changed<Interaction>>,
    mut selected: ResMut<SelectedRotBody>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            *selected = btn.0;
        }
    }
}

pub fn rot_degree_slider_interaction(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    sliders: Query<&Interaction, With<RotDegreeSlider>>,
    selected: Res<SelectedRotBody>,
    mode: Res<MoonRotationMode>,
    custom_period: Res<MoonCustomPeriodDays>,
    mut clock: ResMut<MasterClock>,
    mut dragging: ResMut<DraggingRotDegree>,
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
                break;
            }
        }
    }

    if !dragging.0 { return; }
    drag_active.0 = true;

    let frac   = rot_degree_slider_fraction(cursor, window.width()).min(0.9999);
    let degree = frac * 360.0;
    let new_t  = time_from_degree(degree, clock.sim_time.seconds, *selected, *mode, custom_period.0);
    clock.sim_time = SimTime::from_seconds(new_t);
}

pub fn update_rot_degree_ui(
    clock: Res<MasterClock>,
    selected: Res<SelectedRotBody>,
    mode: Res<MoonRotationMode>,
    custom_period: Res<MoonCustomPeriodDays>,
    mut buttons: Query<(&RotBodyButton, &mut BackgroundColor)>,
    mut fills: Query<&mut Node, With<RotDegreeFill>>,
    mut labels: Query<&mut Text, With<RotDegreeLabel>>,
) {
    if selected.is_changed() {
        for (btn, mut bg) in buttons.iter_mut() {
            *bg = BackgroundColor(if btn.0 == *selected {
                Color::srgb(0.24, 0.26, 0.40)
            } else {
                Color::srgb(0.12, 0.12, 0.18)
            });
        }
    }

    let angle = body_rotation_degree(clock.sim_time.seconds, *selected, *mode, custom_period.0);
    let frac  = (angle / 360.0) as f32;

    for mut node in fills.iter_mut() {
        node.width = Val::Percent(frac * 100.0);
    }
    for mut text in labels.iter_mut() {
        *text = Text::new(format!("{:3.0} deg", angle));
    }
}

/// Jump the simulation clock to the nearest occurrence of an equinox or solstice.
pub fn season_button_system(
    mut buttons: Query<(&Interaction, &SeasonKind), Changed<Interaction>>,
    mut clock: ResMut<MasterClock>,
) {
    for (interaction, kind) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed { continue; }
        let target_lon = kind.earth_lon_rad();
        let omega = std::f64::consts::TAU / EARTH_SIDEREAL_YEAR_S;
        let current_lon = (EARTH_MEAN_LONGITUDE_J2000_RAD + omega * clock.sim_time.seconds)
            .rem_euclid(std::f64::consts::TAU);
        let delta = (target_lon - current_lon).rem_euclid(std::f64::consts::TAU);
        // Choose forward or backward — whichever is closer (within half a year)
        let dt = if delta <= std::f64::consts::PI {
            delta / omega
        } else {
            (delta - std::f64::consts::TAU) / omega
        };
        clock.sim_time = SimTime::from_seconds(clock.sim_time.seconds + dt);
    }
}

/// Jump the simulation clock forward to the next solar or lunar eclipse.
/// Scans in 6-hour steps for up to 100 days; lands at the first detection frame.
pub fn eclipse_jump_button_system(
    mut buttons: Query<(&Interaction, &EclipseJumpKind), Changed<Interaction>>,
    active_model: Res<ActiveModel>,
    mut clock: ResMut<MasterClock>,
) {
    for (interaction, kind) in buttons.iter_mut() {
        if *interaction != Interaction::Pressed { continue; }
        let want_solar = *kind == EclipseJumpKind::Solar;
        if let Some(t) = find_next_eclipse(&*active_model.0, clock.sim_time.seconds, want_solar) {
            clock.sim_time = SimTime::from_seconds(t);
        }
    }
}

fn find_next_eclipse(
    model: &dyn crate::astronomy::model::body_state::AstronomyModel,
    start_s: f64,
    want_solar: bool,
) -> Option<f64> {
    const STEP: f64 = 6.0 * 3600.0; // 6-hour coarse scan
    const MAX_STEPS: usize = 1500;   // ~375 days — covers any eclipse gap in realistic mode
    for i in 1..=MAX_STEPS {
        let t = start_s + i as f64 * STEP;
        let s = model.evaluate(SimTime::from_seconds(t));
        let ecl = compute_eclipse(s.sun.position_m, s.earth.position_m, s.moon.position_m);
        let hit = if want_solar { ecl.kind.is_solar() } else { ecl.kind.is_lunar() };
        if hit {
            return Some(t);
        }
    }
    None
}

// ── Surface observer bottom panel ─────────────────────────────────────────────
// Duplicates the transport + slider rows of the main panel, but uses distinct
// marker components so that get_single_mut() calls in the main-panel systems
// never collide with the surface-panel entities.

#[derive(Component)] pub struct SurfaceDateTimeText;
#[derive(Component)] pub struct SurfaceSpeedText;
#[derive(Component)] pub struct SurfacePlayPauseText;
#[derive(Component)] pub struct SurfaceBottomPanelContent;
#[derive(Component)] pub struct SurfaceBottomPanelToggleText;
#[derive(Component)] pub struct SurfaceBottomPanelToggle;
/// Marker for the Sun/Moon apparent-size cycle button.
#[derive(Component)] pub struct SurfaceBodySizeButton;
/// Marker for the text label inside the size cycle button.
#[derive(Component)] pub struct SurfaceBodySizeText;

use crate::observer::SurfaceBodySizeStep;

#[derive(Component, Clone, Copy)]
pub struct SurfaceSliderTrack(pub SliderKind);

#[derive(Component, Clone, Copy)]
pub struct SurfaceSliderFill(pub SliderKind);

#[derive(Component, Clone, Copy)]
pub struct SurfaceSliderValueText(pub SliderKind);

#[derive(Resource, Default)]
pub struct SurfacePanelCollapsed(pub bool);

#[derive(Resource, Default)]
pub struct SurfacePanelEntities {
    pub ui_camera: Option<Entity>,
    pub panel_root: Option<Entity>,
}

#[derive(Resource, Default)]
pub struct DraggingSurfaceTimeSlider(pub Option<SliderKind>);

fn spawn_surface_slider_group(parent: &mut ChildBuilder, kind: SliderKind, label: &str) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            flex_grow: 1.0,
            column_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                Text::new(label),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(0.6, 0.65, 0.78)),
                Node { width: Val::Px(28.0), ..default() },
            ));
            row.spawn((
                Button,
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(10.0),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.18, 0.18, 0.22)),
                SurfaceSliderTrack(kind),
            ))
            .with_children(|track| {
                track.spawn((
                    Node {
                        width: Val::Percent(50.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.28, 0.55, 0.88)),
                    SurfaceSliderFill(kind),
                ));
            });
            row.spawn((
                Text::new(""),
                TextFont { font_size: 11.0, ..default() },
                TextColor(Color::srgb(0.75, 0.82, 0.95)),
                Node { width: Val::Px(44.0), ..default() },
                SurfaceSliderValueText(kind),
            ));
        });
}

/// Spawns or despawns the surface bottom panel when surface mode toggles.
/// Native: also spawns a Camera2d targeting the second OS window and uses TargetCamera.
/// WASM: no second window, panel spawns directly in the primary canvas without TargetCamera.
/// Uses Local<bool> to avoid the same-tick is_changed() miss.
pub fn manage_surface_panel(
    surface_active: Res<SurfaceWindowActive>,
    surface_ent: Res<SurfaceWindowEntity>,
    mut commands: Commands,
    mut surf_panel: ResMut<SurfacePanelEntities>,
    mut collapsed: ResMut<SurfacePanelCollapsed>,
    size_step: Res<SurfaceBodySizeStep>,
    mut last_active: Local<bool>,
) {
    if surface_active.0 == *last_active { return; }
    *last_active = surface_active.0;

    if surface_active.0 {
        collapsed.0 = false;

        // Native only: spawn a dedicated Camera2d targeting the second OS window.
        let maybe_ui_cam = if let Some(win) = surface_ent.window {
            let cam = commands.spawn((
                Camera2d,
                Camera {
                    target: RenderTarget::Window(WindowRef::Entity(win)),
                    order: 10,
                    ..default()
                },
            )).id();
            surf_panel.ui_camera = Some(cam);
            Some(cam)
        } else {
            None // WASM: panel renders through SurfaceCamera (order 1) automatically
        };

        let panel_root = commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.06, 0.08, 0.92)),
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Button,
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.12, 0.12, 0.16, 0.95)),
                    SurfaceBottomPanelToggle,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("^"),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(Color::srgba(0.7, 0.7, 0.8, 0.9)),
                        SurfaceBottomPanelToggleText,
                    ));
                });

            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::new(
                            Val::Px(6.0),
                            Val::Px(6.0),
                            Val::Px(4.0),
                            Val::Px(10.0),
                        ),
                        row_gap: Val::Px(4.0),
                        ..default()
                    },
                    SurfaceBottomPanelContent,
                ))
                .with_children(|content| {
                    // Row 1: transport + date
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::Reverse,
                                HoverButton,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("<>"),
                                    TextFont { font_size: 13.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::PlayPause,
                                HoverButton,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("||"),
                                    TextFont { font_size: 13.0, ..default() },
                                    TextColor(Color::WHITE),
                                    SurfacePlayPauseText,
                                ));
                            });

                            divider(row);

                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::SpeedDown,
                                HoverButton,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("-"),
                                    TextFont { font_size: 16.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            row.spawn((
                                Text::new("10Kx"),
                                TextFont { font_size: 12.0, ..default() },
                                TextColor(Color::srgb(0.8, 0.9, 1.0)),
                                Node {
                                    width: Val::Px(54.0),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                SurfaceSpeedText,
                            ));

                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(26.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                ClockButton::SpeedUp,
                                HoverButton,
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("+"),
                                    TextFont { font_size: 16.0, ..default() },
                                    TextColor(Color::WHITE),
                                ));
                            });

                            divider(row);

                            row.spawn((
                                Text::new("2000-01-01  12:00:00"),
                                TextFont { font_size: 12.0, ..default() },
                                TextColor(Color::srgb(0.9, 0.95, 1.0)),
                                SurfaceDateTimeText,
                            ));

                            divider(row);

                            row.spawn((
                                Text::new("Size"),
                                TextFont { font_size: 11.0, ..default() },
                                TextColor(Color::srgb(0.65, 0.65, 0.70)),
                            ));

                            row.spawn((
                                Button,
                                Node {
                                    width: Val::Px(34.0),
                                    height: Val::Px(28.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.22, 0.28)),
                                SurfaceBodySizeButton,
                                HoverButton,
                                TooltipText("Cycle Sun & Moon apparent size: 1x (true angular) → 2x → 3x"),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(size_step.label()),
                                    TextFont { font_size: 13.0, ..default() },
                                    TextColor(Color::srgb(0.85, 0.95, 1.0)),
                                    SurfaceBodySizeText,
                                ));
                            });
                        });

                    // Row 2: year / month / day sliders
                    content
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(14.0),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_surface_slider_group(row, SliderKind::Year,  "Year");
                            spawn_surface_slider_group(row, SliderKind::Month, "30d ");
                            spawn_surface_slider_group(row, SliderKind::Day,   "Day ");
                        });
                });
        })
        .id();

        // On native, wire TargetCamera so the panel renders in the second OS window.
        if let Some(cam) = maybe_ui_cam {
            commands.entity(panel_root).insert(TargetCamera(cam));
        }
        surf_panel.panel_root = Some(panel_root);
    } else {
        if let Some(cam) = surf_panel.ui_camera.take() {
            commands.entity(cam).try_despawn();
        }
        if let Some(root) = surf_panel.panel_root.take() {
            commands.entity(root).despawn_recursive();
        }
    }
}

pub fn surface_panel_toggle(
    mut buttons: Query<(&Interaction, &SurfaceBottomPanelToggle), Changed<Interaction>>,
    mut collapsed: ResMut<SurfacePanelCollapsed>,
) {
    for (interaction, _) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            collapsed.0 = !collapsed.0;
        }
    }
}

pub fn update_surface_panel_visibility(
    collapsed: Res<SurfacePanelCollapsed>,
    mut content: Query<&mut Node, With<SurfaceBottomPanelContent>>,
    mut toggle_text: Query<&mut Text, With<SurfaceBottomPanelToggleText>>,
) {
    if !collapsed.is_changed() { return; }
    let display = if collapsed.0 { Display::None } else { Display::Flex };
    for mut node in content.iter_mut() {
        node.display = display;
    }
    if let Ok(mut text) = toggle_text.get_single_mut() {
        *text = Text::new(if collapsed.0 { "v" } else { "^" });
    }
}

/// Handles time-slider drags in the surface view.
/// On native reads cursor from the second OS window; on WASM reads from the primary window.
pub fn surface_slider_interaction(
    surface_active: Res<SurfaceWindowActive>,
    surface_ent: Res<SurfaceWindowEntity>,
    all_windows: Query<&Window>,
    primary_window: Query<Entity, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    surf_tracks: Query<(&Interaction, &SurfaceSliderTrack)>,
    mut clock: ResMut<MasterClock>,
    mut dragging: ResMut<DraggingSurfaceTimeSlider>,
    mut drag_active: ResMut<SliderDragActive>,
) {
    if !surface_active.0 || !mouse.pressed(MouseButton::Left) {
        if dragging.0.is_some() {
            dragging.0 = None;
            drag_active.0 = false;
        }
        return;
    }

    let Some(win_entity) = surface_ent.window.or_else(|| primary_window.get_single().ok()) else { return };
    let Ok(surf_win) = all_windows.get(win_entity) else { return };
    let Some(cursor) = surf_win.cursor_position() else { return };

    if mouse.just_pressed(MouseButton::Left) {
        let mut hovered_kind: Option<SliderKind> = None;
        for (interaction, track) in surf_tracks.iter() {
            match interaction {
                Interaction::Pressed => { dragging.0 = Some(track.0); break; }
                Interaction::Hovered => { hovered_kind = Some(track.0); }
                Interaction::None    => {}
            }
        }
        if dragging.0.is_none() { dragging.0 = hovered_kind; }
    }

    let Some(active) = dragging.0 else { return };
    drag_active.0 = true;

    let fraction = time_slider_fraction(cursor, active, surf_win.width());
    match active {
        SliderKind::Year => {
            let new_s = -YEAR_HALF_S + fraction * (2.0 * YEAR_HALF_S);
            let day_s = clock.sim_time.seconds.rem_euclid(86_400.0);
            let day_base = (new_s / 86_400.0).floor() * 86_400.0;
            clock.sim_time = SimTime::from_seconds(day_base + day_s);
        }
        SliderKind::Month => {
            const PERIOD_S: f64 = 30.0 * 86_400.0;
            let period_base = (clock.sim_time.seconds / PERIOD_S).floor() * PERIOD_S;
            let offset = (fraction * PERIOD_S).min(PERIOD_S - 1.0);
            clock.sim_time = SimTime::from_seconds(period_base + offset);
        }
        SliderKind::Day => {
            let day_base = (clock.sim_time.seconds / 86_400.0).floor() * 86_400.0;
            let offset = (fraction * 86_400.0).min(86_399.0);
            clock.sim_time = SimTime::from_seconds(day_base + offset);
        }
    }
}

pub fn update_surface_time_ui(
    clock: Res<MasterClock>,
    mut date_q: Query<
        &mut Text,
        (
            With<SurfaceDateTimeText>,
            Without<SurfaceSpeedText>,
            Without<SurfacePlayPauseText>,
            Without<SurfaceSliderValueText>,
        ),
    >,
    mut speed_q: Query<
        &mut Text,
        (
            With<SurfaceSpeedText>,
            Without<SurfaceDateTimeText>,
            Without<SurfacePlayPauseText>,
            Without<SurfaceSliderValueText>,
        ),
    >,
    mut pp_q: Query<
        &mut Text,
        (
            With<SurfacePlayPauseText>,
            Without<SurfaceDateTimeText>,
            Without<SurfaceSpeedText>,
            Without<SurfaceSliderValueText>,
        ),
    >,
    mut fills: Query<(&SurfaceSliderFill, &mut Node)>,
    mut value_texts: Query<
        (&SurfaceSliderValueText, &mut Text),
        (
            Without<SurfaceDateTimeText>,
            Without<SurfaceSpeedText>,
            Without<SurfacePlayPauseText>,
        ),
    >,
) {
    if let Ok(mut text) = date_q.get_single_mut() {
        let d = sim_time_to_utc_date(clock.sim_time);
        *text = Text::new(format!(
            "{:04}-{:02}-{:02}  {:02}:{:02}:{:02} UTC",
            d.year, d.month, d.day, d.hour, d.minute, d.second as u32
        ));
    }

    if let Ok(mut text) = speed_q.get_single_mut() {
        let sp = clock.speed;
        let sp_str = if sp >= 1_000_000.0 {
            format!("{:.0}Mx", sp / 1_000_000.0)
        } else if sp >= 1_000.0 {
            format!("{:.0}Kx", sp / 1_000.0)
        } else {
            format!("{:.0}x", sp)
        };
        *text = Text::new(sp_str);
    }

    if let Ok(mut text) = pp_q.get_single_mut() {
        *text = Text::new(if clock.playing { "||" } else if clock.direction < 0.0 { "<" } else { ">" });
    }

    let sim_s = clock.sim_time.seconds;
    let year_frac  = ((sim_s + YEAR_HALF_S) / (2.0 * YEAR_HALF_S)).clamp(0.0, 1.0) as f32;
    let month_frac = (sim_s.rem_euclid(30.0 * 86_400.0) / (30.0 * 86_400.0)) as f32;
    let day_frac   = (sim_s.rem_euclid(86_400.0) / 86_400.0) as f32;

    for (fill, mut node) in fills.iter_mut() {
        match fill.0 {
            SliderKind::Year  => node.width = Val::Percent(year_frac  * 100.0),
            SliderKind::Month => node.width = Val::Percent(month_frac * 100.0),
            SliderKind::Day   => node.width = Val::Percent(day_frac   * 100.0),
        }
    }

    let d = sim_time_to_utc_date(clock.sim_time);
    let month_day = (sim_s.rem_euclid(30.0 * 86_400.0) / 86_400.0).floor() as u32 + 1;
    for (val_label, mut text) in value_texts.iter_mut() {
        match val_label.0 {
            SliderKind::Year  => *text = Text::new(format!("{:4}", d.year)),
            SliderKind::Month => *text = Text::new(format!("D{:2}", month_day)),
            SliderKind::Day   => *text = Text::new(format!("{:02}:{:02}", d.hour, d.minute)),
        }
    }
}

/// Cycle the Sun/Moon apparent-size step each time the button is pressed.
pub fn surface_body_size_interaction(
    buttons: Query<&Interaction, (Changed<Interaction>, With<SurfaceBodySizeButton>)>,
    mut step: ResMut<SurfaceBodySizeStep>,
    mut texts: Query<&mut Text, With<SurfaceBodySizeText>>,
) {
    for interaction in buttons.iter() {
        if *interaction == Interaction::Pressed {
            step.advance();
            let label = step.label();
            for mut t in texts.iter_mut() {
                *t = Text::new(label);
            }
        }
    }
}

/// Keep the size button label in sync with the resource — handles post-load updates.
pub fn sync_body_size_button_text(
    step: Res<SurfaceBodySizeStep>,
    mut texts: Query<&mut Text, With<SurfaceBodySizeText>>,
) {
    if !step.is_changed() { return; }
    let label = step.label();
    for mut t in texts.iter_mut() {
        *t = Text::new(label);
    }
}
