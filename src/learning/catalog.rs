use crate::astronomy::time::SimTime;
use crate::camera::controller::CameraFollowTarget;
use crate::rendering::scale::DisplayScaleMode;
use crate::simulation::SimModelKind;
use super::scenario::{
    CameraSpec, OverlaySpec, Scenario, ScenarioId, ScenarioStep, SimSpec,
};

pub fn build_catalog() -> Vec<Scenario> {
    vec![
        build_l01(), build_l02(), build_l03(), build_l04(), build_l05(), build_l06(),
        build_l07(), build_l08(), build_l09(), build_l10(), build_l11(), build_l12(),
        build_l13(), build_l14(), build_l15(), build_l16(), build_l17(), build_l18(),
    ]
}

// ── Helpers ───────────────────────────────────────────────────────────────────

// SPEED_PRESETS = [1×, 1,000×, 10,000×, 40,000×, 80,000×, 100,000×, 1,000,000×]
const ROTATION:   usize = 2; // 10,000×   — daily rotation / eclipse observation
const MOON_ORBIT: usize = 3; // 40,000×   — Moon orbit / phases / tidal locking
const MONTHS:     usize = 5; // 100,000×  — synodic/sidereal month, eclipse geometry
const YEAR_ORBIT: usize = 6; // 1,000,000× — Earth orbit / seasons / latitude

fn sim_edu(speed: usize) -> SimSpec {
    SimSpec {
        playing:      Some(true),
        speed_preset: Some(speed),
        model_kind:   Some(SimModelKind::Learning),
        scale_mode:   Some(DisplayScaleMode::Educational),
        ..Default::default()
    }
}

fn cam(follow: CameraFollowTarget) -> CameraSpec {
    CameraSpec { follow: Some(follow) }
}

// ── L-01 Day and Night ────────────────────────────────────────────────────────

fn build_l01() -> Scenario {
    Scenario {
        id: ScenarioId::L01,
        title: "Day and Night",
        description: "How Earth's rotation creates the cycle of day and night.",
        steps: vec![
            ScenarioStep::text(
                "Earth rotates on its axis once every 24 hours, sweeping the day-night \
                 boundary (Termintr) around the globe. Watch the lit half face the Sun \
                 as Earth spins.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                rotation_axes: Some(true),
                terminator: Some(true),
                observer: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "The Sun's rays (Sun Rays) always light the hemisphere facing the Sun. \
                 Use the Day slider to manually step through a full day.",
            )
            .with_overlays(OverlaySpec {
                sun_rays: Some(true),
                ..Default::default()
            }),
            ScenarioStep::text(
                "The observer marker (yellow dot, Observer) shows your location on Earth. \
                 Watch it cycle through day and night as Earth rotates.",
            ),
            ScenarioStep::text(
                "One full rotation takes 24 hours — one solar day. Because Earth also moves \
                 in its orbit, a solar day is slightly longer than one pure rotation \
                 (sidereal day). See L-02 for the full story.",
            ),
        ],
    }
}

// ── L-02 Solar Day vs Sidereal Day ────────────────────────────────────────────

fn build_l02() -> Scenario {
    Scenario {
        id: ScenarioId::L02,
        title: "Solar Day vs Sidereal Day",
        description: "Why a solar day is 4 minutes longer than a sidereal day.",
        steps: vec![
            ScenarioStep::text(
                "Start with Earth at a reference position. The Inert.Ref arrow points \
                 at a fixed distant star. Watch Earth rotate while moving in its orbit.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                rotation_axes: Some(true),
                terminator: Some(true),
                inertial_ref: Some(true),
                orbits: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "After one sidereal rotation (23 h 56 m) Earth faces the same star again \
                 — but has moved slightly in its orbit, so the Sun is not yet overhead.",
            ),
            ScenarioStep::text(
                "Earth needs about 4 extra minutes of rotation to bring the Sun back to \
                 noon. This is why a solar day is 24 h but a sidereal day is 23 h 56 m.",
            ),
        ],
    }
}

// ── L-03 Earth Revolution and Year ────────────────────────────────────────────

fn build_l03() -> Scenario {
    Scenario {
        id: ScenarioId::L03,
        title: "Earth Revolution and Year",
        description: "Earth's annual journey around the Sun.",
        steps: vec![
            ScenarioStep::text(
                "Earth orbits the Sun once per year (365.25 days). The Orbits ring shows \
                 the complete path. Months labels mark where Earth is each month.",
            )
            .with_sim(SimSpec {
                time: Some(SimTime::EPOCH),
                ..sim_edu(YEAR_ORBIT)
            })
            .with_camera(cam(CameraFollowTarget::Sun))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                month_labels: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "The Months labels show where Earth is at the start of each calendar month. \
                 Use the Year slider to jump to any month.",
            ),
            ScenarioStep::text(
                "Notice that Earth's distance from the Sun varies slightly — closest \
                 in January (perihelion) and farthest in July (aphelion). This is \
                 Earth's elliptical orbit.",
            ),
            ScenarioStep::text(
                "Earth's rotation axis always points toward Polaris as it orbits. \
                 This constant tilt (Rot.Axes) causes the seasons — see L-04.",
            )
            .with_overlays(OverlaySpec {
                rotation_axes: Some(true),
                ..Default::default()
            }),
        ],
    }
}

// ── L-04 Axial Tilt and Seasons ───────────────────────────────────────────────

fn build_l04() -> Scenario {
    Scenario {
        id: ScenarioId::L04,
        title: "Axial Tilt and Seasons",
        description: "How Earth's 23.5° tilt produces the four seasons.",
        steps: vec![
            ScenarioStep::text(
                "Earth's rotation axis (Rot.Axes) is tilted 23.5° relative to its \
                 orbital plane. It always points toward Polaris, regardless of where \
                 Earth is in its orbit.",
            )
            .with_sim(sim_edu(YEAR_ORBIT))
            .with_camera(cam(CameraFollowTarget::Sun))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                rotation_axes: Some(true),
                equator: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "In June the Northern Hemisphere leans toward the Sun: days are long, \
                 the Sun rises high, and temperatures are warm. In December it leans \
                 away, giving short days and low Sun angles.",
            ),
            ScenarioStep::text(
                "The Tropics of Cancer and Capricorn (Tropics) mark the latitudes where \
                 the Sun can be directly overhead. Seasons are opposite in each hemisphere.",
            )
            .with_overlays(OverlaySpec {
                tropics: Some(true),
                ..Default::default()
            }),
        ],
    }
}

// ── L-05 Why the Moon is Tidally Locked ──────────────────────────────────────

fn build_l05() -> Scenario {
    Scenario {
        id: ScenarioId::L05,
        title: "Why the Moon is Tidally Locked",
        description: "How tidal forces synchronise the Moon's rotation to its orbit.",
        steps: vec![
            ScenarioStep::text(
                "The Moon always shows the same face to Earth — synchronous rotation. \
                 Its rotation period equals its orbital period (about 27.3 days). \
                 Watch via Earth-follow as the Moon orbits.",
            )
            .with_sim(sim_edu(MOON_ORBIT))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Earth's gravity creates a tidal bulge on the Moon. When the Moon rotated \
                 faster, this bulge was dragged ahead of the Earth-Moon line. The resulting \
                 torque gradually slowed the rotation until the two periods matched.",
            ),
            ScenarioStep::text(
                "Switch Moon Rotation to 'None' in the Bodies tab to see what it would \
                 look like without tidal locking — from Earth you would see all sides \
                 over one orbit.",
            ),
        ],
    }
}

// ── L-06 Moon Phases ─────────────────────────────────────────────────────────

fn build_l06() -> Scenario {
    Scenario {
        id: ScenarioId::L06,
        title: "Moon Phases",
        description: "The geometry behind the lunar cycle of phases.",
        steps: vec![
            ScenarioStep::text(
                "The Moon reflects sunlight — the phase you see from Earth depends on \
                 what fraction of the lit hemisphere faces you. Watch the Termintr sweep \
                 across the Moon's face as it orbits.",
            )
            .with_sim(sim_edu(MOON_ORBIT))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "At New Moon the lit face is turned away from Earth. At Full Moon you see \
                 the fully lit face. Quarter phases occur when the Moon is 90° from the Sun.",
            ),
            ScenarioStep::text(
                "The full cycle from New Moon back to New Moon takes about 29.5 days \
                 (the synodic month). The phase inset window (PhaseVw) top-left shows \
                 a close-up of the current phase.",
            ),
        ],
    }
}

// ── L-07 Sidereal vs Synodic Month ───────────────────────────────────────────

fn build_l07() -> Scenario {
    Scenario {
        id: ScenarioId::L07,
        title: "Sidereal vs Synodic Month",
        description: "Why the phase cycle is longer than the Moon's actual orbit.",
        steps: vec![
            ScenarioStep::text(
                "The Moon completes one orbit relative to the distant stars in 27.32 days \
                 — the sidereal month. The Inert.Ref arrow and Months labels show how \
                 Earth also moves during that time.",
            )
            .with_sim(sim_edu(MONTHS))
            .with_camera(cam(CameraFollowTarget::Sun))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                inertial_ref: Some(true),
                month_labels: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Because Earth has moved, the Moon needs about 2.2 more days to return \
                 to the same position relative to the Sun. This longer 29.53-day cycle \
                 is the synodic month.",
            ),
            ScenarioStep::text(
                "The Info tab shows both periods. Notice the ~2.2-day difference — it \
                 accumulates so that after a year the calendar does not align neatly \
                 with the lunar cycle.",
            ),
        ],
    }
}

// ── L-08 Solar Eclipse ────────────────────────────────────────────────────────

fn build_l08() -> Scenario {
    Scenario {
        id: ScenarioId::L08,
        title: "Solar Eclipse",
        description: "When the Moon's shadow falls on Earth.",
        steps: vec![
            ScenarioStep::text(
                "A solar eclipse occurs at New Moon when the Moon passes directly in front \
                 of the Sun. The shadow cones (Eclip.Shd) show the umbra (full shadow) \
                 and penumbra (partial shadow) cast on Earth.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                eclipse_shadows: Some(true),
                lunar_nodes: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Inside the umbra you see a total solar eclipse — the Moon completely \
                 covers the Sun. If the Moon is near apogee and appears smaller, an \
                 annular eclipse results, leaving a ring of sunlight.",
            ),
            ScenarioStep::text(
                "Use the SE button in the time panel to scan forward to the next solar \
                 eclipse. The LunNodes line shows where the Moon's orbit crosses the \
                 ecliptic — eclipses only happen near these nodes.",
            ),
        ],
    }
}

// ── L-09 Lunar Eclipse ────────────────────────────────────────────────────────

fn build_l09() -> Scenario {
    Scenario {
        id: ScenarioId::L09,
        title: "Lunar Eclipse",
        description: "When Earth's shadow falls on the Moon.",
        steps: vec![
            ScenarioStep::text(
                "A lunar eclipse occurs at Full Moon when Earth is between Sun and Moon. \
                 Earth's shadow cones (Eclip.Shd) stretch into space and can darken \
                 or redden the Moon.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                eclipse_shadows: Some(true),
                lunar_nodes: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "When the Moon enters the umbra fully, a total lunar eclipse occurs. \
                 The Moon turns deep red ('Blood Moon') because Earth's atmosphere \
                 refracts red sunlight around the globe into the shadow.",
            ),
            ScenarioStep::text(
                "Use the LE button to jump to the next lunar eclipse. The LunNodes line \
                 confirms the Moon crosses the ecliptic near the Full Moon alignment.",
            ),
        ],
    }
}

// ── L-10 Why No Eclipse Every Month ──────────────────────────────────────────

fn build_l10() -> Scenario {
    Scenario {
        id: ScenarioId::L10,
        title: "Why No Eclipse Every Month",
        description: "The Moon's orbital inclination prevents monthly eclipses.",
        steps: vec![
            ScenarioStep::text(
                "If the Moon orbited exactly in Earth's orbital plane (Ecliptic), there \
                 would be a solar eclipse every New Moon. But the Moon's orbit is tilted \
                 about 5.1°. The LunNodes line shows where the orbits intersect.",
            )
            .with_sim(sim_edu(MONTHS))
            .with_camera(cam(CameraFollowTarget::Emb))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                ecliptic_plane: Some(true),
                lunar_nodes: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Because of this tilt, the Moon usually passes above or below the Sun \
                 (at New Moon) or above or below Earth's shadow (at Full Moon). Only \
                 near a node can an eclipse happen.",
            ),
            ScenarioStep::text(
                "Eclipse seasons occur roughly every 6 months when the Sun-Earth-Moon \
                 geometry aligns with the LunNodes. Toggle Ecliptic and Eq.Plane to see \
                 both orbital planes and the angle between them.",
            ),
        ],
    }
}

// ── L-11 Scale of the System ──────────────────────────────────────────────────

fn build_l11() -> Scenario {
    Scenario {
        id: ScenarioId::L11,
        title: "Scale of the System",
        description: "The enormous difference between educational and true scale.",
        steps: vec![
            ScenarioStep::text(
                "By default the simulator uses Educational scale: the Moon is shown 40× \
                 closer than its real distance and all bodies are inflated. This makes \
                 the system easy to see and understand.",
            )
            .with_sim(sim_edu(MOON_ORBIT))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Switch to True scale in the Bodies tab. The Moon and Earth become tiny \
                 dots. The real Earth-Moon distance is about 384,400 km — roughly 30 \
                 Earth diameters. The Sun is 150 million km away.",
            )
            .with_sim(SimSpec {
                scale_mode: Some(DisplayScaleMode::True),
                ..Default::default()
            }),
            ScenarioStep::text(
                "In true scale the Moon is just 3,474 km across compared to Earth's \
                 12,742 km. That it can precisely cover the Sun during a total solar \
                 eclipse is a remarkable coincidence of our cosmic neighbourhood.",
            )
            .with_camera(cam(CameraFollowTarget::Moon)),
        ],
    }
}

// ── L-12 Reference Frames ─────────────────────────────────────────────────────

fn build_l12() -> Scenario {
    Scenario {
        id: ScenarioId::L12,
        title: "Reference Frames",
        description: "Understanding inertial and body-centred reference frames.",
        steps: vec![
            ScenarioStep::text(
                "An inertial reference frame is fixed relative to distant stars. The \
                 Inert.Ref arrow keeps pointing the same direction all year, while \
                 Earth orbits the Sun.",
            )
            .with_sim(sim_edu(MONTHS))
            .with_camera(cam(CameraFollowTarget::Free))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                inertial_ref: Some(true),
                rotation_axes: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "A body-centred frame moves with the body. Following Earth (camera > Earth) \
                 keeps Earth centred, making the Moon's monthly orbit clearly visible. \
                 Following the Moon shows its phases changing.",
            )
            .with_camera(cam(CameraFollowTarget::Earth)),
            ScenarioStep::text(
                "Note: selecting a camera target does not change the reference frame used \
                 for astronomical calculations — angles, phases, and eclipses are always \
                 computed in the inertial frame.",
            ),
        ],
    }
}

// ── L-13 Build the System ─────────────────────────────────────────────────────

fn build_l13() -> Scenario {
    Scenario {
        id: ScenarioId::L13,
        title: "Build the System",
        description: "A guided tour assembling the solar system layer by layer.",
        steps: vec![
            ScenarioStep::text(
                "Step 1 — The Sun: at the centre sits the Sun, the source of all light. \
                 Every other object is in gravitational orbit around it.",
            )
            .with_sim(sim_edu(YEAR_ORBIT))
            .with_camera(cam(CameraFollowTarget::Sun))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Step 2 — Earth's orbit: Earth travels a nearly circular ellipse around \
                 the Sun once per year. The Orbits ring shows this path.",
            )
            .with_overlays(OverlaySpec {
                orbits: Some(true),
                body_lines: Some(true),
                ..Default::default()
            }),
            ScenarioStep::text(
                "Step 3 — Earth's rotation: Earth also spins on its own axis once per day. \
                 The Rot.Axes line tilts 23.5° from the orbital-plane normal.",
            )
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                rotation_axes: Some(true),
                ..Default::default()
            }),
            ScenarioStep::text(
                "Step 4 — Earth's tilt: the fixed tilt of the axis (pointing toward Polaris) \
                 combined with the annual orbit is the sole cause of the seasons.",
            ),
            ScenarioStep::text(
                "Step 5 — The Moon: the Moon orbits Earth every 27.3 days. It is tidally \
                 locked, so the same face always points toward Earth. Its phases (Termintr) \
                 change as its position relative to the Sun changes.",
            )
            .with_sim(SimSpec {
                speed_preset: Some(MOON_ORBIT),
                ..Default::default()
            })
            .with_overlays(OverlaySpec {
                terminator: Some(true),
                ..Default::default()
            }),
        ],
    }
}

// ── L-14 Lunar Libration ──────────────────────────────────────────────────────

fn build_l14() -> Scenario {
    Scenario {
        id: ScenarioId::L14,
        title: "Lunar Libration",
        description: "The subtle rocking of the Moon that reveals more than 50% of its surface.",
        steps: vec![
            ScenarioStep::text(
                "Although the Moon is tidally locked, observers on Earth can see slightly \
                 more than 50% of its surface over time due to a rocking motion called \
                 libration. Follow the Moon to watch its face.",
            )
            .with_sim(sim_edu(MOON_ORBIT))
            .with_camera(cam(CameraFollowTarget::Moon))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Optical libration has two main causes: the Moon's elliptical orbit causes \
                 it to speed up and slow down while rotation stays constant (longitudinal \
                 libration); and the Moon's equator is slightly tilted to its orbit \
                 (latitudinal libration).",
            ),
            ScenarioStep::text(
                "Enable 'Libration' in the Bodies tab and switch to Realistic model to see \
                 the effect. The difference over one month reveals an extra ~7° of surface \
                 near the limb.",
            )
            .with_sim(SimSpec {
                model_kind: Some(SimModelKind::Realistic),
                ..Default::default()
            }),
        ],
    }
}

// ── L-15 Sun Across the Sky ───────────────────────────────────────────────────

fn build_l15() -> Scenario {
    Scenario {
        id: ScenarioId::L15,
        title: "Sun Across the Sky",
        description: "How the Sun's daily path changes with season and latitude.",
        steps: vec![
            ScenarioStep::text(
                "Switch to Surface camera (Bodies > Camera > Surface) and look east at \
                 sunrise. The Sun Path arc (Sun Path) shows the full daily arc. \
                 The Horizon ring marks the visible sky boundary.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                terminator: Some(true),
                observer: Some(true),
                horizon: Some(true),
                sun_path: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "At summer solstice (N. hemisphere) the Sun rises north of east and reaches \
                 a high noon altitude. At winter solstice it hugs a low southern arc. \
                 The Sun Path arc updates every step.",
            ),
            ScenarioStep::text(
                "Use the Observer Lat slider to move between the equator, mid-latitudes, \
                 and polar regions. The Tropics lines mark the Arctic/Antarctic circles \
                 where midnight sun and polar night occur.",
            )
            .with_overlays(OverlaySpec {
                tropics: Some(true),
                ..Default::default()
            }),
        ],
    }
}

// ── L-16 Latitude and Seasons ─────────────────────────────────────────────────

fn build_l16() -> Scenario {
    Scenario {
        id: ScenarioId::L16,
        title: "Latitude and Seasons",
        description: "How your latitude determines the character of your seasons.",
        steps: vec![
            ScenarioStep::text(
                "At the equator the Sun always rises near due east and sets near due west. \
                 Day and night are nearly equal year-round. The Tropics and Equator lines \
                 show the key latitude boundaries.",
            )
            .with_sim(sim_edu(YEAR_ORBIT))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                rotation_axes: Some(true),
                equator: Some(true),
                tropics: Some(true),
                observer: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "At mid-latitudes (30°–60°) the contrast between summer and winter is \
                 pronounced: long hot days in summer, short cold days in winter. The Sun's \
                 noon altitude swings by up to 47° between solstices.",
            ),
            ScenarioStep::text(
                "Beyond the Arctic and Antarctic circles (66.5°) the Sun can remain above \
                 the horizon for 24 hours (midnight sun) or below for 24 hours (polar night). \
                 Drag the Observer Lat slider to see the Tropics boundary shift.",
            ),
        ],
    }
}

// ── L-17 Moon Across the Sky ──────────────────────────────────────────────────

fn build_l17() -> Scenario {
    Scenario {
        id: ScenarioId::L17,
        title: "Moon Across the Sky",
        description: "Tracking the Moon's position and phase from the surface.",
        steps: vec![
            ScenarioStep::text(
                "In Surface camera mode you can track the Moon across the sky. The \
                 Moon Path arc (Moon Path) shows where it moves over the next 12 hours. \
                 The Horizon ring marks what is visible above ground.",
            )
            .with_sim(sim_edu(ROTATION))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                observer: Some(true),
                moon_path: Some(true),
                horizon: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "A full Moon rises near sunset and stays visible all night. A new Moon \
                 rises near sunrise and is lost in the Sun's glare. The phase inset \
                 window (PhaseVw) confirms the current phase.",
            ),
            ScenarioStep::text(
                "The Info tab shows the Moon's current altitude and azimuth for your \
                 observer position. Use the Observer Lat/Lon sliders to change location \
                 and watch the Moon Path arc shift.",
            ),
        ],
    }
}

// ── L-18 Phase vs Rotation ────────────────────────────────────────────────────

fn build_l18() -> Scenario {
    Scenario {
        id: ScenarioId::L18,
        title: "Phase vs Rotation",
        description: "Distinguishing the Moon's phase cycle from its rotation.",
        steps: vec![
            ScenarioStep::text(
                "The Moon's phase depends on the Sun-Earth-Moon angle (geometric, visible \
                 via Termintr). The Moon's rotation is an independent physical motion: \
                 it rotates once per orbit (tidal lock).",
            )
            .with_sim(sim_edu(MOON_ORBIT))
            .with_camera(cam(CameraFollowTarget::Earth))
            .with_overlays(OverlaySpec {
                labels: Some(true),
                body_lines: Some(true),
                orbits: Some(true),
                terminator: Some(true),
                orientation: Some(true),
                ..OverlaySpec::all_off()
            }),
            ScenarioStep::text(
                "Switch Moon Rotation to 'None' in the Bodies tab. The Termintr still \
                 sweeps across the Moon's face as it orbits — the phase cycle continues \
                 unchanged. Only the face that Earth sees is different.",
            ),
            ScenarioStep::text(
                "Set Moon Rotation to 'Custom' and drag the Period slider to a short value. \
                 The Moon's face spins independently of its phase — confirming that phase \
                 depends on orbital position, rotation on the body's own angular momentum.",
            ),
        ],
    }
}
