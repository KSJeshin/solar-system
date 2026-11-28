# Solar System Simulator

An interactive 3D educational simulator of the Sun, Earth, and Moon — built with Rust and Bevy, runs in the browser via WebAssembly.

> **V1 scope: Sun, Earth, and Moon.** Additional planets and bodies are planned for future versions.

**[Try it in your browser](https://ksjeshin.github.io/solar-system/)** *(Chrome or Edge required — WebGPU)*

---

## What it does

- **18 guided learning scenarios** covering day/night, seasons, Moon phases, eclipses, tidal locking, libration, reference frames, and more
- **Realistic Keplerian model** — elliptical orbits, nodal regression, apsidal precession, accurate eclipse timing
- **Surface observer view** — stand on Earth's surface and watch the Sun and Moon arc across the sky
- **Moon phase inset** with observer-correct parallactic tilt
- **Eclipse detection** — solar and lunar eclipses with umbra/penumbra geometry and jump-to-next buttons
- **Educational and true scale modes** — toggle between inflated bodies for visibility and accurate proportions
- **Overlays** — terminator, orbit rings, rotation axes, equator, tropics, lunar nodes, ecliptic plane, and more
- **Save/load state** — persists your session across reloads

## Controls

| Action | Control |
|---|---|
| Orbit camera | Left-drag |
| Zoom | Scroll wheel |
| Pan | Right-drag |
| Time speed | Slider or +/- buttons |
| Play / Pause | Space or the play button |

## Running locally

Requires [Rust](https://rustup.rs) (edition 2024).

```bash
# Native desktop
cargo run --release

# Browser (requires trunk: cargo install trunk)
trunk serve
# then open http://localhost:8080
```

## Browser requirements

The web version uses **WebGPU** and requires Chrome 113+ or Edge 113+. Firefox and Safari are not yet supported.

## Architecture

Built on [Bevy](https://bevyengine.org) with a strict layered architecture:

```
Astronomical Model (f64, pure math)
        |
 Simulation State
        |
 Rendering / Camera / UI
```

All orbital calculations use f64 SI units and a single deterministic master clock (J2000.0 epoch). Scale changes, camera state, and UI never affect the astronomical computation.

## Status

| Phase | Description | Status |
|---|---|---|
| 0-14 | Foundation through persistence | Confirmed |
| 15 | Performance and cross-platform stabilisation | In progress |
| 16 | macOS and Windows native packages | Planned |
| 17 | Final release (v1.0.0) | Planned |

## License

MIT

---

*Built with AI assisted coding.*
