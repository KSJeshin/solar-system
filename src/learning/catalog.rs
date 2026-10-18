use crate::astronomy::time::SimTime;
use crate::camera::controller::CameraFollowTarget;
use crate::rendering::scale::DisplayScaleMode;
use crate::simulation::{SimModelKind};
use super::scenario::{
    CameraSpec, OverlaySpec, Scenario, ScenarioId, ScenarioStep, SimSpec,
};

pub fn build_catalog() -> Vec<Scenario> {
    vec![
        build_l01(),
        build_l02(),
        build_l03(),
        build_l04(),
        build_l05(),
        build_l06(),
        build_l07(),
        build_l08(),
        build_l09(),
        build_l10(),
        build_l11(),
        build_l12(),
        build_l13(),
        build_l14(),
        build_l15(),
        build_l16(),
        build_l17(),
        build_l18(),
    ]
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
                 boundary (terminator) around the globe. Watch the lit half face the Sun \
                 as Earth spins.",
            )
            .with_sim(SimSpec {
                playing: Some(true),
                speed_preset: Some(2), // 10,000×
                model_kind: Some(SimModelKind::Learning),
                ..Default::default()
            })
            .with_camera(CameraSpec {
                follow: Some(CameraFollowTarget::Earth),
            })
            .with_overlays(OverlaySpec {
                labels: Some(true),
                orientation: Some(true),
                orbits: Some(false),
                body_lines: Some(true),
                rotation_axes: Some(true),
                equator: Some(false),
                terminator: Some(true),
                inertial_ref: Some(false),
                sun_rays: Some(false),
                observer: Some(true),
                tropics: Some(false),
                geo_grid: Some(false),
                ecliptic_plane: Some(false),
                earth_eq_plane: Some(false),
                lunar_nodes: Some(false),
                horizon: Some(false),
                sun_path: Some(false),
                moon_path: Some(false),
                month_labels: Some(false),
                eclipse_shadows: Some(false),
            }),
            ScenarioStep::text(
                "The Sun's rays always light the hemisphere facing the Sun. Use the Day \
                 slider to manually step through a full day.",
            )
            .with_overlays(OverlaySpec {
                sun_rays: Some(true),
                ..Default::default()
            }),
            ScenarioStep::text(
                "The observer marker (yellow dot) shows your location on Earth. Watch it \
                 cycle through day and night as Earth rotates.",
            ),
            ScenarioStep::text(
                "One full rotation takes 24 hours — one solar day. Because Earth also moves \
                 in its orbit, a solar day is slightly longer than one pure rotation \
                 (sidereal day).",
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
                "Start with Earth at a reference position. The inertial reference arrow \
                 points at a distant star.",
            ),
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
                "Earth orbits the Sun once per year (365.25 days). The orbit ring shows \
                 the complete path. Watch Earth move around the Sun.",
            )
            .with_sim(SimSpec {
                playing: Some(true),
                speed_preset: Some(4), // 1,000,000×
                model_kind: Some(SimModelKind::Learning),
                scale_mode: Some(DisplayScaleMode::Educational),
                time: Some(SimTime::EPOCH),
                ..Default::default()
            })
            .with_camera(CameraSpec {
                follow: Some(CameraFollowTarget::Free),
            })
            .with_overlays(OverlaySpec {
                labels: Some(true),
                orientation: Some(true),
                orbits: Some(true),
                body_lines: Some(true),
                rotation_axes: Some(false),
                equator: Some(false),
                terminator: Some(false),
                inertial_ref: Some(false),
                sun_rays: Some(false),
                observer: Some(false),
                tropics: Some(false),
                geo_grid: Some(false),
                ecliptic_plane: Some(false),
                earth_eq_plane: Some(false),
                lunar_nodes: Some(false),
                horizon: Some(false),
                sun_path: Some(false),
                moon_path: Some(false),
                month_labels: Some(true),
                eclipse_shadows: Some(false),
            }),
            ScenarioStep::text(
                "The orbit is divided into months. Each marker shows where Earth is at the \
                 start of that calendar month. Use the Year slider to jump to any month.",
            ),
            ScenarioStep::text(
                "Notice that Earth's distance from the Sun varies slightly — it is closest \
                 in January (perihelion) and farthest in July (aphelion). This is Earth's \
                 elliptical orbit.",
            ),
            ScenarioStep::text(
                "Earth's rotation axis always points in the same direction in space (toward \
                 the north star Polaris) as it orbits. This constant tilt causes the seasons.",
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
                "Earth's rotation axis is tilted 23.5° relative to the plane of its orbit \
                 (the ecliptic). This tilt is constant — it always points toward Polaris.",
            ),
            ScenarioStep::text(
                "In June the Northern Hemisphere leans toward the Sun: days are long, the \
                 Sun rises high, and temperatures are warm. In December it leans away, giving \
                 short days and low Sun angles.",
            ),
            ScenarioStep::text(
                "The Tropics of Cancer and Capricorn mark the latitudes where the Sun can \
                 be directly overhead. Between them lies the tropics; outside them lie the \
                 temperate and polar zones. Seasons are opposite in each hemisphere.",
            ),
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
                "The Moon always shows the same face to Earth. This is called synchronous \
                 rotation or tidal locking: the Moon's rotation period equals its orbital \
                 period (about 27.3 days).",
            ),
            ScenarioStep::text(
                "Earth's gravity creates a tidal bulge on the Moon. When the Moon rotated \
                 faster, the bulge was dragged ahead of the Earth-Moon line. The resulting \
                 torque gradually slowed the rotation until the two periods matched.",
            ),
            ScenarioStep::text(
                "Switch Moon Rotation to 'None' in the Bodies tab to see what it would look \
                 like if the Moon did not rotate at all — from Earth you would see all sides \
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
                "The Moon does not emit its own light — it reflects sunlight. The phase you \
                 see from Earth depends on what fraction of the lit hemisphere faces you.",
            ),
            ScenarioStep::text(
                "At New Moon the Moon is between Earth and Sun: the lit face is turned away. \
                 At Full Moon Earth is between Moon and Sun: you see the fully lit face. \
                 Quarter phases occur when the Moon is 90° from the Sun.",
            ),
            ScenarioStep::text(
                "The full cycle from New Moon back to New Moon takes about 29.5 days (the \
                 synodic month). Watch the terminator sweep across the Moon's face as it \
                 orbits Earth.",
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
                 — the sidereal month. But Earth has also moved in its orbit during that time.",
            ),
            ScenarioStep::text(
                "Because Earth has moved, the Moon needs about 2.2 more days to return to \
                 the same position relative to the Sun and reproduce the same phase. This \
                 longer cycle of 29.53 days is the synodic month.",
            ),
            ScenarioStep::text(
                "The Info tab shows both periods as reference values. Notice the difference \
                 of about 2.2 days — that extra time accumulates so that after a year the \
                 calendar does not align neatly with the lunar cycle.",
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
                 of the Sun as seen from Earth. The Moon casts an umbra (full shadow) and \
                 penumbra (partial shadow) onto Earth's surface.",
            ),
            ScenarioStep::text(
                "Inside the umbra you see a total solar eclipse — the Moon completely covers \
                 the Sun. The corona becomes visible. If the Moon is near apogee and appears \
                 smaller than the Sun, an annular eclipse results, leaving a ring of sunlight.",
            ),
            ScenarioStep::text(
                "Enable 'Eclip.Shd' in the View tab to see the shadow cones. Use the SE \
                 button in the time panel to scan forward for the next solar eclipse.",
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
                "A lunar eclipse occurs at Full Moon when Earth is directly between the Sun \
                 and Moon. Earth's shadow stretches out into space and can darken or redden \
                 the Moon.",
            ),
            ScenarioStep::text(
                "When the Moon enters the umbra fully, a total lunar eclipse occurs. The \
                 Moon turns deep red ('Blood Moon') because Earth's atmosphere refracts red \
                 sunlight around the globe into the shadow. A partial eclipse occurs when \
                 only part of the Moon enters the umbra.",
            ),
            ScenarioStep::text(
                "Enable 'Eclip.Shd' in the View tab to see Earth's umbra and penumbra cones. \
                 Use the LE button to jump to the next lunar eclipse.",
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
                "If the Moon orbited exactly in Earth's orbital plane (the ecliptic), there \
                 would be a solar eclipse every New Moon and a lunar eclipse every Full Moon. \
                 But the Moon's orbit is tilted about 5.1° relative to the ecliptic.",
            ),
            ScenarioStep::text(
                "Because of this tilt, the Moon usually passes above or below the Sun (at \
                 New Moon) or above or below Earth's shadow (at Full Moon). Only when New \
                 or Full Moon occurs near a node — where the orbits intersect — can an \
                 eclipse happen.",
            ),
            ScenarioStep::text(
                "Enable 'LunNodes' in the View tab to see the ascending and descending node \
                 line. Eclipse seasons occur roughly every 6 months when the Sun-Earth-Moon \
                 geometry aligns with the nodes.",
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
                 closer than its real distance and all bodies are inflated in size. This \
                 makes the system easy to see and understand.",
            ),
            ScenarioStep::text(
                "Switch to True scale in the Bodies tab. The Moon and Earth become tiny \
                 dots. The real Earth-Moon distance is about 384,400 km — roughly 30 Earth \
                 diameters. The Sun is 150 million km away.",
            ),
            ScenarioStep::text(
                "In true scale the Moon is just 3,474 km across compared to Earth's \
                 12,742 km. That it can cover the Sun precisely during a total solar eclipse \
                 is a remarkable coincidence of our cosmic neighbourhood.",
            ),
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
                "An inertial reference frame is fixed relative to distant stars. In this \
                 frame Earth's rotation axis keeps pointing at the same star (Polaris) \
                 throughout the year.",
            ),
            ScenarioStep::text(
                "A body-centred frame moves with the body. Following Earth (Camera > Earth) \
                 keeps Earth centred on screen, making the Moon's monthly orbit clearly \
                 visible. Following the Moon shows its phases changing.",
            ),
            ScenarioStep::text(
                "Note: selecting a body as camera target does not change the reference frame \
                 used for astronomical calculations — angles, phases, and eclipses are always \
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
                "Step 1 — The Sun: at the centre sits the Sun, the source of all light in \
                 the system. Every other object is in gravitational orbit around it.",
            ),
            ScenarioStep::text(
                "Step 2 — Earth's orbit: Earth travels a nearly circular ellipse around \
                 the Sun once per year. The orbit ring shows this path.",
            ),
            ScenarioStep::text(
                "Step 3 — Earth's rotation: Earth also spins on its own axis once per day. \
                 The rotation axis, shown here, tilts 23.5° from the orbital-plane normal.",
            ),
            ScenarioStep::text(
                "Step 4 — Earth's tilt: the fixed tilt of the axis (pointing toward Polaris) \
                 combined with the annual orbit is the sole cause of the seasons.",
            ),
            ScenarioStep::text(
                "Step 5 — The Moon: the Moon orbits Earth every 27.3 days in a slightly \
                 tilted plane. It is tidally locked, so the same face always points toward \
                 Earth, and its phases change as its position relative to the Sun changes.",
            ),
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
                 libration.",
            ),
            ScenarioStep::text(
                "Optical libration has two main causes: the Moon's orbit is an ellipse, so \
                 it speeds up and slows down while its rotation stays constant (longitudinal \
                 libration); and the Moon's equator is tilted slightly relative to its orbit \
                 (latitudinal libration).",
            ),
            ScenarioStep::text(
                "Enable 'Libration' in the Bodies tab and switch to Elliptic model to see \
                 the effect. With libration disabled the Moon's face is rigidly fixed. The \
                 difference over one month reveals an extra ~7° of surface near the limb.",
            ),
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
                "Switch to Surface camera mode (Bodies > Camera > Surface) and look east at \
                 sunrise. The Sun rises somewhere on the eastern horizon, arcs across the \
                 sky, and sets in the west — but the exact path depends on the date.",
            ),
            ScenarioStep::text(
                "At the summer solstice (northern hemisphere) the Sun rises north of east, \
                 reaches a high noon altitude, and sets north of west. At the winter solstice \
                 it hugs a low southern arc. Enable 'Sun Path' to see the arc traced \
                 over 24 hours.",
            ),
            ScenarioStep::text(
                "Use the Observer Lat slider to move between the equator, mid-latitudes, and \
                 polar regions. At the Arctic Circle the Sun never fully sets at the summer \
                 solstice (midnight sun) and never rises at the winter solstice.",
            ),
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
                 Day and night are nearly equal year-round. Seasons are mild — mostly wet \
                 and dry rather than hot and cold.",
            ),
            ScenarioStep::text(
                "At mid-latitudes (30°–60°) the contrast between summer and winter is \
                 pronounced: long hot days in summer, short cold days in winter. The Sun's \
                 noon altitude swings by up to 47° between solstices.",
            ),
            ScenarioStep::text(
                "Beyond the Arctic and Antarctic circles (66.5° latitude) the Sun can remain \
                 above the horizon for 24 hours (midnight sun) or below it for 24 hours \
                 (polar night). Enable 'Tropics' to see these boundary lines on Earth.",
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
                "In Surface camera mode you can track the Moon across the sky just as an \
                 observer on Earth would. Press M to lock the view on the Moon. The phase \
                 shown matches what a real observer would see.",
            ),
            ScenarioStep::text(
                "A full Moon rises near sunset and sets near sunrise, staying visible all \
                 night. A new Moon rises near sunrise and sets near sunset — so close to \
                 the Sun it is lost in the glare.",
            ),
            ScenarioStep::text(
                "Enable 'Moon Path' to see the arc the Moon traces across the sky over the \
                 next 12 hours. The Info tab shows the Moon's current altitude and azimuth \
                 for your observer position.",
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
                "The Moon's phase depends on the Sun-Earth-Moon angle — it is a geometric \
                 effect visible from Earth. The Moon's rotation is an independent physical \
                 motion: it rotates once per orbit (tidal lock).",
            ),
            ScenarioStep::text(
                "Try switching Moon Rotation to 'None' in the Bodies tab. The terminator \
                 still sweeps across the Moon's face as it orbits — the phase cycle \
                 continues unchanged. Only the face that Earth sees is different.",
            ),
            ScenarioStep::text(
                "Set Moon Rotation to 'Custom' and drag the Period slider to a short value. \
                 You will see the Moon's face spinning independently of its phase. This \
                 confirms that phase and rotation are separate phenomena: phase depends on \
                 orbital position, rotation on the body's own angular momentum.",
            ),
        ],
    }
}
