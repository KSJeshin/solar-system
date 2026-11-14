use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use crate::camera::controller::CameraFollowTarget;
use crate::rendering::bodies::LabelsVisible;
use crate::rendering::orientation::{
    BodyLinesVisible, EarthEqPlaneVisible, EclipticPlaneVisible, EclipseShadowsVisible,
    EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible, LunarNodesVisible,
    MonthLabelsVisible, MoonPathVisible, ObserverVisible, OrientationVisible, OrbitsVisible,
    RotationAxesVisible, SunPathVisible, SunRaysVisible, TerminatorVisible, TropicsLatLinesVisible,
};
use crate::rendering::scale::DisplayScaleMode;
use crate::simulation::{MoonRotationMode, SimModelKind};
use crate::simulation::clock::{MasterClock, SPEED_PRESETS};
use super::scenario::{Scenario, ScenarioCmd, ScenarioController, ScenarioId, ScenarioRegistry};

// ── SystemParam bundles (keep apply_scenario_cmd under Bevy's param limit) ───

#[derive(SystemParam)]
pub(crate) struct ScenarioSimParams<'w> {
    clock:         ResMut<'w, MasterClock>,
    model_kind:    ResMut<'w, SimModelKind>,
    moon_rotation: ResMut<'w, MoonRotationMode>,
    scale_mode:    ResMut<'w, DisplayScaleMode>,
    follow:        ResMut<'w, CameraFollowTarget>,
}

#[derive(SystemParam)]
pub(crate) struct ScenarioVisibles<'w> {
    labels:          ResMut<'w, LabelsVisible>,
    orientation:     ResMut<'w, OrientationVisible>,
    orbits:          ResMut<'w, OrbitsVisible>,
    body_lines:      ResMut<'w, BodyLinesVisible>,
    rot_axes:        ResMut<'w, RotationAxesVisible>,
    equator:         ResMut<'w, EquatorVisible>,
    terminator:      ResMut<'w, TerminatorVisible>,
    inertial_ref:    ResMut<'w, InertialRefVisible>,
    sun_rays:        ResMut<'w, SunRaysVisible>,
    observer:        ResMut<'w, ObserverVisible>,
    tropics:         ResMut<'w, TropicsLatLinesVisible>,
    geo_grid:        ResMut<'w, GeoGridVisible>,
    ecliptic:        ResMut<'w, EclipticPlaneVisible>,
    earth_eq:        ResMut<'w, EarthEqPlaneVisible>,
    lun_nodes:       ResMut<'w, LunarNodesVisible>,
    horizon:         ResMut<'w, HorizonVisible>,
    sun_path:        ResMut<'w, SunPathVisible>,
    moon_path:       ResMut<'w, MoonPathVisible>,
    month_labels:    ResMut<'w, MonthLabelsVisible>,
    eclipse_shadows: ResMut<'w, EclipseShadowsVisible>,
}

// ── UI marker components ──────────────────────────────────────────────────────

#[derive(Component, Clone, Copy, PartialEq)]
pub struct ScenarioListButton(pub ScenarioId);

#[derive(Component, Clone, Copy, PartialEq)]
pub enum LearnNavButton {
    Prev,
    Next,
    Exit,
}

#[derive(Component)]
pub struct LearnStepText;

#[derive(Component)]
pub struct LearnStepCounter;

#[derive(Component)]
pub struct LearnActiveTitle;

// ── Spawn ─────────────────────────────────────────────────────────────────────

pub fn spawn_learn_tab_content(parent: &mut ChildBuilder, registry: &ScenarioRegistry) {
    let btn_bg   = Color::srgba(0.15, 0.16, 0.25, 0.95);
    let text_col = Color::srgb(0.85, 0.88, 1.0);
    let label_col = Color::srgba(0.55, 0.55, 0.68, 0.9);
    let dim_col  = Color::srgb(0.50, 0.52, 0.65);
    let nav_bg   = Color::srgb(0.18, 0.18, 0.28);

    // Section label
    parent.spawn((
        Text::new("Scenarios"),
        TextFont { font_size: 11.0, ..default() },
        TextColor(label_col),
    ));

    // Flex-wrap grid of 18 scenario buttons
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(3.0),
            row_gap: Val::Px(3.0),
            ..default()
        })
        .with_children(|grid| {
            for &id in ScenarioId::all() {
                let title = registry
                    .get(id)
                    .map(|s| s.title)
                    .unwrap_or("");
                grid.spawn((
                    Button,
                    Node {
                        width: Val::Px(52.0),
                        height: Val::Px(18.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(btn_bg),
                    ScenarioListButton(id),
                    crate::ui::time::TooltipText(title),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(id.label()),
                        TextFont { font_size: 10.0, ..default() },
                        TextColor(text_col),
                    ));
                });
            }
        });

    // Thin divider
    parent.spawn((
        Node {
            height: Val::Px(1.0),
            width: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.3, 0.3, 0.5, 0.4)),
    ));

    // Active scenario section
    parent.spawn((
        Text::new("Select a scenario above"),
        TextFont { font_size: 12.0, ..default() },
        TextColor(text_col),
        LearnActiveTitle,
    ));

    parent.spawn((
        Text::new(""),
        TextFont { font_size: 11.5, ..default() },
        TextColor(dim_col),
        Node {
            width: Val::Percent(100.0),
            ..default()
        },
        LearnStepText,
    ));

    parent.spawn((
        Text::new(""),
        TextFont { font_size: 10.0, ..default() },
        TextColor(label_col),
        LearnStepCounter,
    ));

    // Nav row: Prev | Exit | Next
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(4.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|row| {
            for (label, btn_kind) in [
                ("< Prev", LearnNavButton::Prev),
                ("x Exit", LearnNavButton::Exit),
                ("Next >", LearnNavButton::Next),
            ] {
                row.spawn((
                    Button,
                    Node {
                        flex_grow: 1.0,
                        height: Val::Px(20.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(nav_bg),
                    btn_kind,
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(label),
                        TextFont { font_size: 11.0, ..default() },
                        TextColor(text_col),
                    ));
                });
            }
        });
}

// ── Helper: apply a scenario step's config to the world ──────────────────────

fn apply_step(scenario: &Scenario, step_index: usize, s: &mut ScenarioSimParams, v: &mut ScenarioVisibles) {
    let Some(step) = scenario.steps.get(step_index) else { return };

    if let Some(sim) = &step.sim {
        if let Some(t) = sim.time          { s.clock.sim_time         = t; }
        if let Some(p) = sim.playing       { s.clock.playing          = p; }
        if let Some(i) = sim.speed_preset {
            if i < SPEED_PRESETS.len() {
                s.clock.speed_preset_idx = i;
                s.clock.speed            = SPEED_PRESETS[i];
            }
        }
        if let Some(k) = sim.model_kind    { *s.model_kind    = k; }
        if let Some(m) = sim.moon_rotation { *s.moon_rotation = m; }
        if let Some(sc) = sim.scale_mode   { *s.scale_mode    = sc; }
    }

    if let Some(cam) = &step.camera {
        if let Some(f) = cam.follow { *s.follow = f; }
    }

    if let Some(ov) = &step.overlays {
        if let Some(b) = ov.labels          { v.labels.0          = b; }
        if let Some(b) = ov.orientation     { v.orientation.0     = b; }
        if let Some(b) = ov.orbits          { v.orbits.0          = b; }
        if let Some(b) = ov.body_lines      { v.body_lines.0      = b; }
        if let Some(b) = ov.rotation_axes   { v.rot_axes.0        = b; }
        if let Some(b) = ov.equator         { v.equator.0         = b; }
        if let Some(b) = ov.terminator      { v.terminator.0      = b; }
        if let Some(b) = ov.inertial_ref    { v.inertial_ref.0    = b; }
        if let Some(b) = ov.sun_rays        { v.sun_rays.0        = b; }
        if let Some(b) = ov.observer        { v.observer.0        = b; }
        if let Some(b) = ov.tropics         { v.tropics.0         = b; }
        if let Some(b) = ov.geo_grid        { v.geo_grid.0        = b; }
        if let Some(b) = ov.ecliptic_plane  { v.ecliptic.0        = b; }
        if let Some(b) = ov.earth_eq_plane  { v.earth_eq.0        = b; }
        if let Some(b) = ov.lunar_nodes     { v.lun_nodes.0       = b; }
        if let Some(b) = ov.horizon         { v.horizon.0         = b; }
        if let Some(b) = ov.sun_path        { v.sun_path.0        = b; }
        if let Some(b) = ov.moon_path       { v.moon_path.0       = b; }
        if let Some(b) = ov.month_labels    { v.month_labels.0    = b; }
        if let Some(b) = ov.eclipse_shadows { v.eclipse_shadows.0 = b; }
    }
}

// ── Systems ───────────────────────────────────────────────────────────────────

pub(crate) fn apply_scenario_cmd(
    mut events: EventReader<ScenarioCmd>,
    registry: Res<ScenarioRegistry>,
    mut controller: ResMut<ScenarioController>,
    mut sim: ScenarioSimParams,
    mut vis: ScenarioVisibles,
) {
    for cmd in events.read() {
        match *cmd {
            ScenarioCmd::Load(id) => {
                controller.active = Some(id);
                controller.step_index = 0;
                if let Some(scenario) = registry.get(id) {
                    apply_step(scenario, 0, &mut sim, &mut vis);
                }
            }
            ScenarioCmd::Next => {
                if let Some(id) = controller.active {
                    if let Some(scenario) = registry.get(id) {
                        let next = controller.step_index + 1;
                        if next < scenario.steps.len() {
                            controller.step_index = next;
                            apply_step(scenario, next, &mut sim, &mut vis);
                        }
                    }
                }
            }
            ScenarioCmd::Prev => {
                if let Some(id) = controller.active {
                    if let Some(scenario) = registry.get(id) {
                        if controller.step_index > 0 {
                            let prev = controller.step_index - 1;
                            controller.step_index = prev;
                            apply_step(scenario, prev, &mut sim, &mut vis);
                        }
                    }
                }
            }
            ScenarioCmd::Exit => {
                controller.active = None;
                controller.step_index = 0;
            }
        }
    }
}

pub fn learn_scenario_button_system(
    mut buttons: Query<(&Interaction, &ScenarioListButton), Changed<Interaction>>,
    mut events: EventWriter<ScenarioCmd>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            events.send(ScenarioCmd::Load(btn.0));
        }
    }
}

pub fn learn_nav_button_system(
    mut buttons: Query<(&Interaction, &LearnNavButton), Changed<Interaction>>,
    mut events: EventWriter<ScenarioCmd>,
) {
    for (interaction, btn) in buttons.iter_mut() {
        if *interaction == Interaction::Pressed {
            let cmd = match btn {
                LearnNavButton::Prev => ScenarioCmd::Prev,
                LearnNavButton::Next => ScenarioCmd::Next,
                LearnNavButton::Exit => ScenarioCmd::Exit,
            };
            events.send(cmd);
        }
    }
}

pub fn update_learn_ui(
    controller: Res<ScenarioController>,
    registry: Res<ScenarioRegistry>,
    mut titles: Query<&mut Text, (With<LearnActiveTitle>, Without<LearnStepText>, Without<LearnStepCounter>)>,
    mut step_texts: Query<&mut Text, (With<LearnStepText>, Without<LearnActiveTitle>, Without<LearnStepCounter>)>,
    mut counters: Query<&mut Text, (With<LearnStepCounter>, Without<LearnActiveTitle>, Without<LearnStepText>)>,
) {
    if !controller.is_changed() {
        return;
    }

    let (title_str, step_str, counter_str) = match controller.active {
        None => (
            "Select a scenario above".to_string(),
            "".to_string(),
            "".to_string(),
        ),
        Some(id) => {
            if let Some(scenario) = registry.get(id) {
                let step_count = scenario.steps.len();
                let idx = controller.step_index.min(step_count.saturating_sub(1));
                let step_text = scenario
                    .steps
                    .get(idx)
                    .map(|s| s.text)
                    .unwrap_or("");
                (
                    format!("{}: {}", id.label(), scenario.title),
                    step_text.to_string(),
                    format!("Step {} / {}", idx + 1, step_count),
                )
            } else {
                ("Unknown scenario".to_string(), "".to_string(), "".to_string())
            }
        }
    };

    for mut t in titles.iter_mut()      { *t = Text::new(title_str.clone()); }
    for mut t in step_texts.iter_mut()  { *t = Text::new(step_str.clone()); }
    for mut t in counters.iter_mut()    { *t = Text::new(counter_str.clone()); }
}
