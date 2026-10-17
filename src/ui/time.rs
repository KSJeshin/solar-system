use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::astronomy::time::{calendar::sim_time_to_date, SimTime};
use crate::simulation::clock::MasterClock;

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
    Day,
}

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
                                    Text::new("<<"),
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
                                TooltipText("Slower  (1x / 1Kx / 10Kx / 100Kx / 1Mx)"),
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
                                TooltipText("Faster  (1x / 1Kx / 10Kx / 100Kx / 1Mx)"),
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
                            spawn_slider_group(row, SliderKind::Year, "Year");
                            spawn_slider_group(row, SliderKind::Day, "Day ");
                        });
                });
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
) {
    if !mouse.pressed(MouseButton::Left) {
        dragging.0 = None;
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
        SliderKind::Day => {
            let day_base = (clock.sim_time.seconds / 86_400.0).floor() * 86_400.0;
            // Cap at 86399 s so the slider never rolls into the next day.
            let offset = (fraction * 86_400.0).min(86_399.0);
            clock.sim_time = SimTime::from_seconds(day_base + offset);
        }
    }
}

/// Fraction (0–1) for a time slider using layout constants + logical window width.
/// Constants must match the values hard-coded in spawn_time_ui / spawn_slider_group.
fn time_slider_fraction(cursor: Vec2, kind: SliderKind, window_width: f32) -> f64 {
    const PANEL_PAD: f32 = 6.0;   // left/right padding on BottomPanelContent
    const GROUP_GAP: f32 = 14.0;  // column_gap between the two slider groups
    const LABEL_W:   f32 = 28.0;  // fixed width of the kind label ("Year"/"Day ")
    const INNER_GAP: f32 = 5.0;   // column_gap inside each slider group
    const VALUE_W:   f32 = 44.0;  // fixed width of the value readout text

    let group_w  = (window_width - 2.0 * PANEL_PAD - GROUP_GAP) / 2.0;
    let track_w  = (group_w - LABEL_W - 2.0 * INNER_GAP - VALUE_W).max(1.0);
    let group_x  = match kind {
        SliderKind::Year => PANEL_PAD,
        SliderKind::Day  => PANEL_PAD + group_w + GROUP_GAP,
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
        // Position above cursor, shifted left so it doesn't clip right edge.
        node.left = Val::Px((cursor.x + 12.0).min(window.width() - 260.0));
        node.top  = Val::Px(cursor.y - 28.0);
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
        let d = sim_time_to_date(clock.sim_time);
        *text = Text::new(format!(
            "{:04}-{:02}-{:02}  {:02}:{:02}:{:02}",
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
        let prefix = if !clock.playing {
            "|| "
        } else if clock.direction < 0.0 {
            "<< "
        } else {
            ""
        };
        *text = Text::new(format!("{}{}", prefix, sp_str));
    }

    if let Ok(mut text) = pp_q.get_single_mut() {
        *text = Text::new(if clock.playing { "||" } else { "|>" });
    }

    let sim_s = clock.sim_time.seconds;
    let year_frac =
        ((sim_s + YEAR_HALF_S) / (2.0 * YEAR_HALF_S)).clamp(0.0, 1.0) as f32;
    let day_frac = (sim_s.rem_euclid(86_400.0) / 86_400.0) as f32;

    for (fill, mut node) in fills.iter_mut() {
        match fill.0 {
            SliderKind::Year => node.width = Val::Percent(year_frac * 100.0),
            SliderKind::Day => node.width = Val::Percent(day_frac * 100.0),
        }
    }

    let d = sim_time_to_date(clock.sim_time);
    for (val_label, mut text) in value_texts.iter_mut() {
        match val_label.0 {
            SliderKind::Year => *text = Text::new(format!("{:4}", d.year)),
            SliderKind::Day  => *text = Text::new(format!("{:02}:{:02}", d.hour, d.minute)),
        }
    }
}
