use bevy::prelude::*;
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};
#[cfg(target_arch = "wasm32")]
use std::path::PathBuf;

use crate::camera::controller::{CameraFollowTarget, CameraMode, OrbitCamera, SurfaceLook};
use crate::experiment::ExperimentOverrides;
use crate::rendering::bodies::LabelsVisible;
use crate::rendering::moon_phase::{MoonPhaseSeeThrough, MoonPhaseVisible};
use crate::rendering::orientation::{
    BodyLinesVisible, EarthEqPlaneVisible, EclipticPlaneVisible, EclipseShadowsVisible,
    EquatorVisible, GeoGridVisible, HorizonVisible, InertialRefVisible, LunarNodesVisible,
    MonthLabelsVisible, MoonPathVisible, ObserverLatDeg, ObserverLonDeg, ObserverVisible,
    OrbitsVisible, OrientationVisible, RotationAxesVisible, SunPathVisible, SunRaysVisible,
    TerminatorVisible, TropicsLatLinesVisible,
};
use crate::rendering::performance::PerformanceProfile;
use crate::rendering::scale::{BodySizeMultipliers, CustomMoonDistFactor, DisplayScaleMode};
use crate::simulation::{LibrationEnabled, MoonCustomPeriodDays, MoonRotationMode, SimModelKind};
use crate::simulation::clock::MasterClock;
use crate::learning::scenario::{ScenarioController, ScenarioId};
use crate::observer::SurfaceBodySizeStep;

const SCHEMA_VERSION: u32 = 1;

/// Platform-aware save directory (native only).
#[cfg(not(target_arch = "wasm32"))]
pub fn app_saves_dir() -> PathBuf {
    let in_dev = std::env::current_exe()
        .map(|p| p.components().any(|c| c.as_os_str() == "target"))
        .unwrap_or(true);

    if in_dev {
        return PathBuf::from("saves");
    }

    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library/Application Support/SolarSystemSimulator/saves");
    }

    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join(r"SolarSystemSimulator\saves");
    }

    PathBuf::from("saves")
}

#[cfg(not(target_arch = "wasm32"))]
fn prefs_path() -> PathBuf { app_saves_dir().join("prefs.json") }

// ── Web localStorage helpers ───────────────────────────────────────────────────

#[cfg(target_arch = "wasm32")]
fn web_ls_set(key: &str, value: &str) {
    if let Some(storage) = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
    {
        let _ = storage.set_item(key, value);
    }
}

#[cfg(target_arch = "wasm32")]
fn web_ls_get(key: &str) -> Option<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(key).ok().flatten())
}

// Global channel for async file-upload → Bevy world handoff.
#[cfg(target_arch = "wasm32")]
static WEB_UPLOAD_DATA: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

// ── Save state ────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SaveState {
    pub schema_version: u32,
    // Clock
    pub sim_time_s: f64,
    pub playing: bool,
    pub speed: f64,
    pub direction: f64,
    pub speed_preset_idx: usize,
    // Model
    pub model_kind: SimModelKind,
    pub moon_rotation_mode: MoonRotationMode,
    pub moon_custom_period_days: f64,
    pub libration_enabled: bool,
    // Scale
    pub scale_mode: DisplayScaleMode,
    pub custom_moon_dist_factor: f64,
    pub body_size_sun: f32,
    pub body_size_earth: f32,
    pub body_size_moon: f32,
    // Camera
    pub camera_mode: CameraMode,
    pub camera_follow: CameraFollowTarget,
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    pub orbit_distance: f32,
    pub surface_yaw_deg: f32,
    pub surface_pitch_deg: f32,
    pub surface_fov_deg: f32,
    // Observer
    pub observer_lat_deg: f64,
    pub observer_lon_deg: f64,
    // Experiment
    pub experiment_tilt_deg: f64,
    pub experiment_inclination_deg: f64,
    pub experiment_eccentricity: f64,
    // Scenario
    pub active_scenario: Option<ScenarioId>,
    pub scenario_step: usize,
    // UI
    pub panel_collapsed: bool,
    pub bottom_panel_collapsed: bool,
    pub active_tab: String,
    // Overlays
    pub labels: bool,
    pub orientation: bool,
    pub orbits: bool,
    pub body_lines: bool,
    pub rot_axes: bool,
    pub equator: bool,
    pub terminator: bool,
    pub inertial_ref: bool,
    pub sun_rays: bool,
    pub observer_marker: bool,
    pub tropics: bool,
    pub geo_grid: bool,
    pub ecliptic_plane: bool,
    pub earth_eq_plane: bool,
    pub lunar_nodes: bool,
    pub horizon: bool,
    pub sun_path: bool,
    pub moon_path: bool,
    pub month_labels: bool,
    pub eclipse_shadows: bool,
    pub moon_phase_visible: bool,
    #[serde(default)]
    pub phase_thru_earth: bool,
    // Performance
    pub performance_profile: PerformanceProfile,
    // Surface observer
    #[serde(default)]
    pub surface_body_size_step: u8,
}

impl Default for SaveState {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            sim_time_s: 0.0,
            playing: true,
            speed: 10_000.0,
            direction: 1.0,
            speed_preset_idx: 2,
            model_kind: SimModelKind::Learning,
            moon_rotation_mode: MoonRotationMode::Synchronous,
            moon_custom_period_days: 27.32,
            libration_enabled: true,
            scale_mode: DisplayScaleMode::Educational,
            custom_moon_dist_factor: 40.0,
            body_size_sun: 1.0,
            body_size_earth: 1.0,
            body_size_moon: 1.0,
            camera_mode: CameraMode::Orbit,
            camera_follow: CameraFollowTarget::Free,
            orbit_yaw: 0.3,
            orbit_pitch: 0.45,
            orbit_distance: 25.0,
            surface_yaw_deg: 0.0,
            surface_pitch_deg: 5.0,
            surface_fov_deg: 75.0,
            observer_lat_deg: 0.0,
            observer_lon_deg: 0.0,
            experiment_tilt_deg: crate::experiment::DEFAULT_TILT_DEG,
            experiment_inclination_deg: crate::experiment::DEFAULT_INCL_DEG,
            experiment_eccentricity: crate::experiment::DEFAULT_ECC,
            active_scenario: None,
            scenario_step: 0,
            panel_collapsed: false,
            bottom_panel_collapsed: false,
            active_tab: "View".to_string(),
            labels: true,
            orientation: true,
            orbits: false,
            body_lines: true,
            rot_axes: true,
            equator: false,
            terminator: true,
            inertial_ref: false,
            sun_rays: false,
            observer_marker: true,
            tropics: false,
            geo_grid: false,
            ecliptic_plane: false,
            earth_eq_plane: false,
            lunar_nodes: false,
            horizon: false,
            sun_path: false,
            moon_path: false,
            month_labels: false,
            eclipse_shadows: true,
            moon_phase_visible: false,
            phase_thru_earth: false,
            performance_profile: PerformanceProfile::Balanced,
            surface_body_size_step: 0,
        }
    }
}

impl SaveState {
    fn validate(&self) -> Result<(), String> {
        if self.schema_version != SCHEMA_VERSION {
            return Err(format!("unsupported version {}", self.schema_version));
        }
        if self.speed <= 0.0 {
            return Err("speed must be positive".to_string());
        }
        if self.orbit_distance <= 0.0 {
            return Err("orbit distance must be positive".to_string());
        }
        if self.custom_moon_dist_factor <= 0.0 {
            return Err("moon dist factor must be positive".to_string());
        }
        for (name, v) in [
            ("body_size_sun", self.body_size_sun as f64),
            ("body_size_earth", self.body_size_earth as f64),
            ("body_size_moon", self.body_size_moon as f64),
        ] {
            if !(0.1..=5.0).contains(&v) {
                return Err(format!("{name} out of range"));
            }
        }
        if !(-90.0..=90.0).contains(&self.observer_lat_deg) {
            return Err("observer lat out of range".to_string());
        }
        if !(-180.0..=180.0).contains(&self.observer_lon_deg) {
            return Err("observer lon out of range".to_string());
        }
        if !(0.0..=90.0).contains(&self.experiment_tilt_deg) {
            return Err("tilt out of range".to_string());
        }
        if !(0.0..=20.0).contains(&self.experiment_inclination_deg) {
            return Err("inclination out of range".to_string());
        }
        if !(0.0..=0.5).contains(&self.experiment_eccentricity) {
            return Err("eccentricity out of range".to_string());
        }
        Ok(())
    }
}

// ── Prefs ─────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct SavePrefs {
    pub last_save_dir: Option<String>,
}

fn read_prefs() -> SavePrefs {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(prefs_path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_ls_get("solar-prefs")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
}

pub fn write_prefs(prefs: &SavePrefs) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = std::fs::create_dir_all(app_saves_dir());
        if let Ok(s) = serde_json::to_string_pretty(prefs) {
            let _ = std::fs::write(prefs_path(), s);
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Ok(s) = serde_json::to_string_pretty(prefs) {
            web_ls_set("solar-prefs", &s);
        }
    }
}

// ── Resources ─────────────────────────────────────────────────────────────────

#[derive(Resource, Default)]
pub struct SaveBrowserList {
    pub dir: Option<PathBuf>,
    pub files: Vec<PathBuf>,
    pub loaded_file: Option<PathBuf>,
}

#[derive(Resource, Default)]
pub struct SaveStatus {
    pub message: String,
    pub timer_s: f32,
}

impl SaveStatus {
    pub fn set(&mut self, msg: impl Into<String>) {
        self.message = msg.into();
        self.timer_s = 3.0;
    }
}

/// Set by UI button systems; consumed by the exclusive apply system.
#[derive(Resource, Default)]
pub struct PendingLoad(pub Option<Box<SaveState>>);

// ── Native file I/O ───────────────────────────────────────────────────────────

#[cfg(not(target_arch = "wasm32"))]
pub fn save_to_file(state: &SaveState, path: &Path) -> Result<(), String> {
    let _ = std::fs::create_dir_all(app_saves_dir());
    serde_json::to_string_pretty(state)
        .map_err(|e| e.to_string())
        .and_then(|s| std::fs::write(path, s).map_err(|e| e.to_string()))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_from_file(path: &Path) -> (SaveState, Option<String>) {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(_) => return (SaveState::default(), Some("file not found — default loaded".to_string())),
    };
    parse_save_state(&text)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn refresh_browser_list(browser: &mut SaveBrowserList) {
    let dir = browser.dir.clone().unwrap_or_else(app_saves_dir);
    let _ = std::fs::create_dir_all(&dir);
    browser.files = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().map(|x| x == "json").unwrap_or(false))
                .filter(|p| p.file_name().map(|n| n != "prefs.json").unwrap_or(true))
                .collect()
        })
        .unwrap_or_default();
    browser.files.sort();
    browser.dir = Some(dir);
}

#[cfg(target_arch = "wasm32")]
pub fn refresh_browser_list(_browser: &mut SaveBrowserList) {}

// ── Shared parse helper ───────────────────────────────────────────────────────

fn parse_save_state(text: &str) -> (SaveState, Option<String>) {
    let state: SaveState = match serde_json::from_str(text) {
        Ok(s) => s,
        Err(_) => return (SaveState::default(), Some("invalid file — default loaded".to_string())),
    };
    if let Err(reason) = state.validate() {
        return (SaveState::default(), Some(format!("{reason} — default loaded")));
    }
    (state, None)
}

// ── Web save / load ───────────────────────────────────────────────────────────

/// Saves `state` to localStorage (auto-save) and triggers a browser download.
#[cfg(target_arch = "wasm32")]
pub fn web_save_download(state: &SaveState) -> Result<(), String> {
    use wasm_bindgen::JsCast;

    let json = serde_json::to_string_pretty(state).map_err(|e| e.to_string())?;
    web_ls_set("solar-autosave", &json);

    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;

    let arr = js_sys::Array::new();
    arr.push(&wasm_bindgen::JsValue::from_str(&json));
    let mut opts = web_sys::BlobPropertyBag::new();
    opts.type_("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&arr, &opts)
        .map_err(|_| "blob failed")?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "URL failed")?;

    let anchor: web_sys::HtmlAnchorElement = document
        .create_element("a").map_err(|_| "element failed")?
        .dyn_into().map_err(|_| "dyn_into failed")?;
    anchor.set_href(&url);
    anchor.set_download("solar-system-save.json");
    if let Some(body) = document.body() {
        let _ = body.append_child(&anchor);
        anchor.click();
        let _ = body.remove_child(&anchor);
    }
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

/// Opens a file picker; the selected JSON is delivered to the world via `poll_web_upload`.
#[cfg(target_arch = "wasm32")]
pub fn trigger_web_upload() {
    use wasm_bindgen::{closure::Closure, JsCast};
    use web_sys::{Event, FileReader, HtmlInputElement};

    let Some(window) = web_sys::window() else { return };
    let Some(document) = window.document() else { return };
    let Ok(elem) = document.create_element("input") else { return };
    let Ok(input) = elem.dyn_into::<HtmlInputElement>() else { return };
    input.set_type("file");
    input.set_accept(".json,application/json");

    let onchange = Closure::<dyn Fn(Event)>::new(|e: Event| {
        let Some(target) = e.target() else { return };
        let Ok(input) = target.dyn_into::<HtmlInputElement>() else { return };
        let Some(file) = input.files().and_then(|f| f.get(0)) else { return };
        let Ok(reader) = FileReader::new() else { return };
        let reader_clone = reader.clone();
        let onload = Closure::<dyn Fn(Event)>::new(move |_: Event| {
            if let Ok(result) = reader_clone.result() {
                if let Some(text) = result.as_string() {
                    if let Ok(mut guard) = WEB_UPLOAD_DATA.lock() {
                        *guard = Some(text);
                    }
                }
            }
        });
        reader.set_onload(Some(onload.as_ref().unchecked_ref()));
        onload.forget();
        let _ = reader.read_as_text(&file);
    });
    input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
    onchange.forget();
    input.click();
}

/// Bevy system: poll the upload channel and apply any received JSON as a pending load.
#[cfg(target_arch = "wasm32")]
pub fn poll_web_upload(mut pending: ResMut<PendingLoad>, mut status: ResMut<SaveStatus>) {
    let data = WEB_UPLOAD_DATA.lock().ok().and_then(|mut g| g.take());
    if let Some(json) = data {
        let (state, err) = parse_save_state(&json);
        if let Some(msg) = err {
            status.set(msg);
        } else {
            status.set("Loaded from file.");
            pending.0 = Some(Box::new(state));
        }
    }
}

// ── Gather state from world ───────────────────────────────────────────────────

pub fn gather_save_state(world: &World) -> SaveState {
    let clock   = world.resource::<MasterClock>();
    let model   = world.resource::<SimModelKind>();
    let moon_rm = world.resource::<MoonRotationMode>();
    let moon_cp = world.resource::<MoonCustomPeriodDays>();
    let lib     = world.resource::<LibrationEnabled>();
    let scale   = world.resource::<DisplayScaleMode>();
    let cdist   = world.resource::<CustomMoonDistFactor>();
    let sizes   = world.resource::<BodySizeMultipliers>();
    let cam_mode= world.resource::<CameraMode>();
    let follow  = world.resource::<CameraFollowTarget>();
    let orbit   = world.resource::<OrbitCamera>();
    let surface = world.resource::<SurfaceLook>();
    let lat     = world.resource::<ObserverLatDeg>();
    let lon     = world.resource::<ObserverLonDeg>();
    let exp     = world.resource::<ExperimentOverrides>();
    let scen    = world.resource::<ScenarioController>();
    let panel   = world.resource::<crate::ui::controls::ControlPanelCollapsed>();
    let bottom  = world.resource::<crate::ui::time::BottomPanelCollapsed>();
    let tab     = world.resource::<crate::ui::controls::ActiveControlTab>();

    SaveState {
        schema_version: SCHEMA_VERSION,
        sim_time_s: clock.sim_time.seconds,
        playing: clock.playing,
        speed: clock.speed,
        direction: clock.direction,
        speed_preset_idx: clock.speed_preset_idx,
        model_kind: *model,
        moon_rotation_mode: *moon_rm,
        moon_custom_period_days: moon_cp.0,
        libration_enabled: lib.0,
        scale_mode: *scale,
        custom_moon_dist_factor: cdist.0,
        body_size_sun: sizes.sun,
        body_size_earth: sizes.earth,
        body_size_moon: sizes.moon,
        camera_mode: *cam_mode,
        camera_follow: *follow,
        orbit_yaw: orbit.yaw,
        orbit_pitch: orbit.pitch,
        orbit_distance: orbit.distance,
        surface_yaw_deg: surface.yaw_deg,
        surface_pitch_deg: surface.pitch_deg,
        surface_fov_deg: surface.fov_deg,
        observer_lat_deg: lat.0,
        observer_lon_deg: lon.0,
        experiment_tilt_deg: exp.axial_tilt_deg,
        experiment_inclination_deg: exp.moon_inclination_deg,
        experiment_eccentricity: exp.eccentricity,
        active_scenario: scen.active,
        scenario_step: scen.step_index,
        panel_collapsed: panel.0,
        bottom_panel_collapsed: bottom.0,
        active_tab: format!("{:?}", tab),
        labels:         world.resource::<LabelsVisible>().0,
        orientation:    world.resource::<OrientationVisible>().0,
        orbits:         world.resource::<OrbitsVisible>().0,
        body_lines:     world.resource::<BodyLinesVisible>().0,
        rot_axes:       world.resource::<RotationAxesVisible>().0,
        equator:        world.resource::<EquatorVisible>().0,
        terminator:     world.resource::<TerminatorVisible>().0,
        inertial_ref:   world.resource::<InertialRefVisible>().0,
        sun_rays:       world.resource::<SunRaysVisible>().0,
        observer_marker:world.resource::<ObserverVisible>().0,
        tropics:        world.resource::<TropicsLatLinesVisible>().0,
        geo_grid:       world.resource::<GeoGridVisible>().0,
        ecliptic_plane: world.resource::<EclipticPlaneVisible>().0,
        earth_eq_plane: world.resource::<EarthEqPlaneVisible>().0,
        lunar_nodes:    world.resource::<LunarNodesVisible>().0,
        horizon:        world.resource::<HorizonVisible>().0,
        sun_path:       world.resource::<SunPathVisible>().0,
        moon_path:      world.resource::<MoonPathVisible>().0,
        month_labels:   world.resource::<MonthLabelsVisible>().0,
        eclipse_shadows:world.resource::<EclipseShadowsVisible>().0,
        moon_phase_visible: world.resource::<MoonPhaseVisible>().0,
        phase_thru_earth:   world.resource::<MoonPhaseSeeThrough>().0,
        performance_profile: *world.resource::<PerformanceProfile>(),
        surface_body_size_step: world.resource::<SurfaceBodySizeStep>().0,
    }
}

// ── Apply state to world (exclusive system) ───────────────────────────────────

pub fn apply_pending_load(world: &mut World) {
    let state = {
        let mut pending = world.resource_mut::<PendingLoad>();
        pending.0.take()
    };
    let Some(s) = state else { return };

    use crate::astronomy::time::SimTime;

    world.resource_mut::<MasterClock>().sim_time       = SimTime::from_seconds(s.sim_time_s);
    world.resource_mut::<MasterClock>().playing        = s.playing;
    world.resource_mut::<MasterClock>().speed          = s.speed;
    world.resource_mut::<MasterClock>().direction      = s.direction;
    world.resource_mut::<MasterClock>().speed_preset_idx = s.speed_preset_idx;

    *world.resource_mut::<SimModelKind>()     = s.model_kind;
    *world.resource_mut::<MoonRotationMode>() = s.moon_rotation_mode;
    world.resource_mut::<MoonCustomPeriodDays>().0 = s.moon_custom_period_days;
    world.resource_mut::<LibrationEnabled>().0     = s.libration_enabled;

    *world.resource_mut::<DisplayScaleMode>()       = s.scale_mode;
    world.resource_mut::<CustomMoonDistFactor>().0  = s.custom_moon_dist_factor;
    let sizes = world.resource_mut::<BodySizeMultipliers>().into_inner();
    sizes.sun   = s.body_size_sun;
    sizes.earth = s.body_size_earth;
    sizes.moon  = s.body_size_moon;

    *world.resource_mut::<CameraMode>()         = s.camera_mode;
    *world.resource_mut::<CameraFollowTarget>() = s.camera_follow;
    let orbit = world.resource_mut::<OrbitCamera>().into_inner();
    orbit.yaw      = s.orbit_yaw;
    orbit.pitch    = s.orbit_pitch;
    orbit.distance = s.orbit_distance;
    let surf = world.resource_mut::<SurfaceLook>().into_inner();
    surf.yaw_deg   = s.surface_yaw_deg;
    surf.pitch_deg = s.surface_pitch_deg;
    surf.fov_deg   = s.surface_fov_deg;

    world.resource_mut::<ObserverLatDeg>().0 = s.observer_lat_deg;
    world.resource_mut::<ObserverLonDeg>().0 = s.observer_lon_deg;

    let exp = world.resource_mut::<ExperimentOverrides>().into_inner();
    exp.axial_tilt_deg       = s.experiment_tilt_deg;
    exp.moon_inclination_deg = s.experiment_inclination_deg;
    exp.eccentricity         = s.experiment_eccentricity;

    let scen = world.resource_mut::<ScenarioController>().into_inner();
    scen.active     = s.active_scenario;
    scen.step_index = s.scenario_step;

    world.resource_mut::<crate::ui::controls::ControlPanelCollapsed>().0 = s.panel_collapsed;
    world.resource_mut::<crate::ui::time::BottomPanelCollapsed>().0      = s.bottom_panel_collapsed;

    world.resource_mut::<LabelsVisible>().0          = s.labels;
    world.resource_mut::<OrientationVisible>().0     = s.orientation;
    world.resource_mut::<OrbitsVisible>().0          = s.orbits;
    world.resource_mut::<BodyLinesVisible>().0       = s.body_lines;
    world.resource_mut::<RotationAxesVisible>().0    = s.rot_axes;
    world.resource_mut::<EquatorVisible>().0         = s.equator;
    world.resource_mut::<TerminatorVisible>().0      = s.terminator;
    world.resource_mut::<InertialRefVisible>().0     = s.inertial_ref;
    world.resource_mut::<SunRaysVisible>().0         = s.sun_rays;
    world.resource_mut::<ObserverVisible>().0        = s.observer_marker;
    world.resource_mut::<TropicsLatLinesVisible>().0 = s.tropics;
    world.resource_mut::<GeoGridVisible>().0         = s.geo_grid;
    world.resource_mut::<EclipticPlaneVisible>().0   = s.ecliptic_plane;
    world.resource_mut::<EarthEqPlaneVisible>().0    = s.earth_eq_plane;
    world.resource_mut::<LunarNodesVisible>().0      = s.lunar_nodes;
    world.resource_mut::<HorizonVisible>().0         = s.horizon;
    world.resource_mut::<SunPathVisible>().0         = s.sun_path;
    world.resource_mut::<MoonPathVisible>().0        = s.moon_path;
    world.resource_mut::<MonthLabelsVisible>().0     = s.month_labels;
    world.resource_mut::<EclipseShadowsVisible>().0  = s.eclipse_shadows;
    world.resource_mut::<MoonPhaseVisible>().0       = s.moon_phase_visible;
    world.resource_mut::<MoonPhaseSeeThrough>().0    = s.phase_thru_earth;
    *world.resource_mut::<PerformanceProfile>()       = s.performance_profile;
    world.resource_mut::<SurfaceBodySizeStep>().0    = s.surface_body_size_step.min(2);
}

// ── Status tick ───────────────────────────────────────────────────────────────

pub fn save_status_tick(time: Res<Time>, mut status: ResMut<SaveStatus>) {
    if status.timer_s > 0.0 {
        status.timer_s -= time.delta_secs();
        if status.timer_s <= 0.0 {
            status.message.clear();
            status.timer_s = 0.0;
        }
    }
}

// ── Built-in presets ──────────────────────────────────────────────────────────

pub fn preset_default() -> SaveState { SaveState::default() }

pub fn preset_true_scale() -> SaveState {
    SaveState { scale_mode: DisplayScaleMode::True, ..SaveState::default() }
}

pub fn preset_realistic() -> SaveState {
    SaveState {
        model_kind: SimModelKind::Realistic,
        libration_enabled: true,
        ..SaveState::default()
    }
}

pub fn preset_zero_tilt() -> SaveState {
    SaveState { experiment_tilt_deg: 0.0, ..SaveState::default() }
}

pub fn preset_zero_inclination() -> SaveState {
    SaveState { experiment_inclination_deg: 0.0, ..SaveState::default() }
}

// ── Plugin ────────────────────────────────────────────────────────────────────

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        // Native: build file browser from prefs dir.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let prefs = read_prefs();
            let mut browser = SaveBrowserList::default();
            browser.dir = prefs.last_save_dir.as_ref().map(PathBuf::from);
            refresh_browser_list(&mut browser);
            app.insert_resource(browser);
        }
        // Web: empty browser; restore last session from localStorage if available.
        #[cfg(target_arch = "wasm32")]
        {
            app.insert_resource(SaveBrowserList::default());
        }

        app.init_resource::<SaveStatus>()
            .init_resource::<PendingLoad>()
            .add_systems(Update, (save_status_tick, apply_pending_load));

        #[cfg(target_arch = "wasm32")]
        app.add_systems(Update, poll_web_upload);

        // Restore last web session from localStorage autosave.
        #[cfg(target_arch = "wasm32")]
        if let Some(json) = web_ls_get("solar-autosave") {
            let (state, err) = parse_save_state(&json);
            if err.is_none() {
                app.world_mut().resource_mut::<PendingLoad>().0 = Some(Box::new(state));
            }
        }
    }
}
