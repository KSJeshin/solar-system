# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Commands

```bash
# Build
cargo build

# Build release
cargo build --release

# Run
cargo run

# Run tests
cargo test

# Run a single test
cargo test <test_name>

# Run tests for a specific module
cargo test astronomy::

# Lint
cargo clippy

# Format
cargo fmt
```

## Project Overview

An interactive 3-D educational solar system simulator built with **Rust + Bevy**. V1 covers Sun, Earth, and Moon. Target platforms: macOS and Windows native packages, offline-first.

The authoritative spec is at `references/Solar_System_Simulator_Master_Specification.txt`.

## Architecture

The non-negotiable layering is:

```
Authoritative Data / TOML Config
          |
    Astronomical Model   (f64, pure math, no UI/render deps)
          |
    Simulation State
          |
   ┌──────┼──────┐
Rendering  Camera  Information/Analysis
          |
   Interaction / UI / Learning
```

**Astronomy code must never depend on camera position, UI state, render scale, texture selection, or open/closed menus.** These are enforced architectural boundaries.

### Key design rules

- All authoritative astronomical calculations use **f64**. SI base units (metres, seconds, kilograms, radians) internally; display in km/AU/degrees/days.
- A **single deterministic master simulation clock** drives all motion. State is derived analytically from master time, not accumulated from render frames.
- Non-physical scaling (Educational/Custom) is applied only **after** astronomical calculation. Scale changes must never affect orbital angles, phases, illumination geometry, or eclipse classification.
- **Camera target, follow target, and reference frame are three distinct concepts.** Selecting a body must not automatically change the reference frame.
- Moon phases are illuminated geometrically from the actual Sun direction — never texture-swapped.
- Eclipses arise from computed alignment and shadow geometry.
- The Learning (circular) model and Realistic (Keplerian) model produce the same `SimulationState` struct so cameras, overlays, and UI need no separate implementations for each.

### Simulation modes

- **Learning Mode**: circular orbits, constant angular velocity, ideal tidal locking, configurable axial tilt.
- **Realistic Mode**: Keplerian elliptical orbits, varying speed, representative elements, simplified libration.
- **Explore Mode**: free control of time, viewpoint, overlays, scale, observer, model.
- **Experiment Mode**: non-destructive parameter overrides. Must display `EXPERIMENT MODE - PARAMETERS MODIFIED` prominently and never overwrite authoritative TOML data.

### Intended module structure

```
src/
  core/          app state, events, commands, units, identifiers
  astronomy/
    math/        angles, vectors, matrices, interpolation
    coordinates/ inertial, ecliptic, equatorial, body-fixed, local horizon
    orbit/       elements, circular, elliptical, Kepler, anomaly, nodes
    rotation/    axial, obliquity, sidereal, solar-day, tidal-lock, libration
    illumination/ sunlight, terminator, illuminated fraction, shadows
    eclipse/     solar, lunar, umbra, penumbra, alignment
    time/        astronomical time, calendar, periods, epoch (J2000.0 baseline)
    model/       model trait, learning model, realistic model
  bodies/        body registry, physical/orbital/rotational/visual properties
  simulation/    master clock, playback, state update, experiment mode
  rendering/     spheres, surfaces, lighting, scale, trails
  overlays/      geographic, orbital, rotational, illumination, labels
  camera/        controller, frames, follow, transitions
  observer/      location, local frame, horizon, sky camera, Sun/Moon tracking
  learning/      18 scenarios (L-01..L-18), scenario loader/controller
  experiment/    override layer, validation, reset-to-actual
  ui/            collapsible menus, Year/Day sliders, information panel, widgets
  information/   Earth/Moon/Sun derived data, phase, formatting
  config/        TOML loader, validation, schema versioning
  persistence/   JSON save/load, atomic apply, migration, presets
```

Major Bevy plugins: `CorePlugin`, `BodiesPlugin`, `SimulationPlugin`, `RenderingPlugin`, `OverlayPlugin`, `CameraPlugin`, `ObserverPlugin`, `LearningPlugin`, `ExperimentPlugin`, `InformationPlugin`, `UiPlugin`.

### Data files

- `data/bodies/{sun,earth,moon}.toml` — authoritative body parameters (every field carries value, unit, source authority, reference epoch, description).
- `assets/scenarios/` — TOML learning scenario definitions.
- Runtime save state uses JSON with `schema_version`.

Field names must be unit-bearing: `mean_radius_m`, `sidereal_period_s`, `obliquity_deg`, etc.

## Development Process

Follow the stage-gate cycle from the spec:

```
IMPLEMENT -> AUTOMATIC TEST -> VISUAL CHECK -> CORRECT -> CONFIRM -> RECORD CHECKPOINT -> ADD NEXT CAPABILITY
```

Stage statuses: `PLANNED | IN DEVELOPMENT | READY FOR CHECK | CORRECTION REQUIRED | CONFIRMED | DEFERRED`

A stage is CONFIRMED only after implementation + automated tests + visual check. Compiling alone is not sufficient.

**Visual check requirement (Phase 2 onwards):** Once Phase 2 delivers the first interactive 3-D window, every stage's visual check means running the actual application with `cargo run` and manually verifying the expected behaviour in the 3-D view. Native package assembly (`packaging/macos`, `packaging/windows`) is not required for this — `cargo run` from the source tree is sufficient for all development-time visual acceptance. Package assembly is only required at Phase 16.

Current starting point: **Phase 0, Stage 0.1** (blank Bevy window).

Phases proceed 0 → 17. Do not begin a major phase before the preceding checkpoint is confirmed (isolated throwaway prototypes are the only exception).

## Testing Requirements

Tests live in `tests/astronomy/`, `tests/simulation/`, `tests/observer/`, `tests/persistence/`.

Mandatory automated coverage includes:
- Degree/radian conversion and angle wrapping
- Coordinate-transform round trips
- Circular-orbit quarter-cycle positions
- Kepler solver and eccentric/true anomaly convergence
- f64 deterministic time: forward then reverse returns to same state within tolerance
- Tidal locking: ideal 1:1 at multiple orbital positions; disabling rotation breaks same-face behavior
- Moon phases: New/quarter/full geometry
- Equinox/solstice geometry; axial tilt effects
- Eclipse alignment and shadow intersection
- Observer local basis and Sun/Moon altitude/azimuth in controlled cases
- Scale isolation: True/Educational/Custom do not affect astronomical state
- Reference-frame invariance
- Year/Day slider synchronization to master clock
- Save/load reproducibility; atomic rejection of corrupt state

A confirmed astronomical defect gets a failing regression test before or alongside the fix.

## Dependency Rules

Required: `bevy`, `serde` (with derive), `toml`, `serde_json`, `thiserror`.

Do **not** add: a rigid-body physics engine, networking/cloud SDKs, a heavy math ecosystem (implement Kepler locally), WebAssembly target for V1.

Prefer Bevy core functionality before third-party Bevy plugins. Start with Bevy UI; only adopt an immediate-mode GUI plugin if collapsible controls/sliders fail prototype acceptance — without changing astronomy/simulation APIs.
