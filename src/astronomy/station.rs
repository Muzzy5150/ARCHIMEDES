use super::{data::*, physics::*};
use crate::visual::{
    math::{Matrix, Q, V},
    mesh::{BLUE, BRASS, IVORY, Mark, Mesh, OLIVE, Scene},
    surface,
};
use anyhow::{Context, Result, bail, ensure};
use image::RgbImage;
use serde::{Deserialize, Serialize};
use std::{
    f64::consts::{PI, TAU},
    sync::LazyLock,
};
pub const TOPICS: [&str; 11] = [
    "solar",
    "surface",
    "planetarium",
    "orbits",
    "gravity",
    "missions",
    "deep-space",
    "relativity",
    "datasets",
    "transit",
    "redshift",
];
pub const TITLES: [&str; 11] = [
    "Solar system",
    "Planetary atlas",
    "Planetarium",
    "Orbital mechanics",
    "Gravitational systems",
    "Mission laboratory",
    "Stellar spectra",
    "Relativity",
    "Astronomical data",
    "Exoplanet transit",
    "Gravitational redshift",
];
const COLORS: [[u8; 3]; 18] = [
    [255, 208, 106],
    [183, 178, 162],
    [229, 198, 142],
    [106, 169, 208],
    [183, 190, 191],
    [212, 133, 94],
    [216, 183, 146],
    [222, 204, 158],
    [135, 207, 215],
    [102, 145, 213],
    [188, 156, 133],
    [229, 199, 117],
    [195, 179, 151],
    [171, 155, 139],
    [162, 149, 129],
    [220, 178, 109],
    [209, 218, 221],
    [179, 193, 197],
];
static TEXTURE: LazyLock<RgbImage> = LazyLock::new(|| {
    image::load_from_memory(include_bytes!("../../assets/astronomy/earth.jpg"))
        .unwrap()
        .into_rgb8()
});
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Session {
    pub topic: String,
    pub jd_tdb: f64,
    pub body: usize,
    pub actual_scale: bool,
    pub track: bool,
    pub full: bool,
    pub system: bool,
    pub site: Option<[f64; 2]>,
    pub star: usize,
    pub red: bool,
    pub reverse: bool,
    pub step_hours: f64,
    pub elements: Elements,
    pub steps: u32,
    pub scenario: String,
    pub custom: Option<Vec<super::gravity::Particle>>,
    pub dt: f64,
    pub plan: super::mission::Plan,
    pub r1: f64,
    pub r2: f64,
    pub mass: f64,
    pub isp: f64,
    pub temperature: f64,
    pub beta: f64,
    pub phenomena: super::phenomena::Parameters,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            topic: "solar".into(),
            jd_tdb: 2461380.,
            body: 3,
            actual_scale: false,
            track: false,
            full: false,
            system: false,
            site: None,
            star: 0,
            red: false,
            reverse: false,
            step_hours: 1.,
            elements: Default::default(),
            steps: 0,
            scenario: "earth-moon".into(),
            custom: None,
            dt: 600.,
            plan: Default::default(),
            r1: 7000.,
            r2: 42164.,
            mass: 1000.,
            isp: 320.,
            temperature: 5772.,
            beta: 0.8,
            phenomena: Default::default(),
        }
    }
}
impl Session {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            TOPICS.contains(&self.topic.as_str())
                && self.body < NAMES.len()
                && self.star < STARS.len()
                && (START..=END).contains(&self.jd_tdb),
            "Unknown object, workspace or date outside Horizons coverage"
        );
        ensure!(
            self.site
                .is_none_or(|[a, b]| (-90.0..=90.).contains(&a) && (-180.0..=180.).contains(&b)),
            "Latitude ±90°, east longitude ±180°"
        );
        ensure!(
            (0.01..=48.).contains(&self.step_hours)
                && self.steps <= 4096
                && (1.0..=3600.).contains(&self.dt)
                && (1500.0..=30000.).contains(&self.temperature),
            "Parameter outside scientific model limits"
        );
        ensure!(
            super::gravity::PRESETS.contains(&self.scenario.as_str())
                || self.scenario == "custom" && self.custom.is_some(),
            "Unknown gravity preset"
        );
        if let Some(b) = &self.custom {
            super::gravity::solve(b.clone(), 0, self.dt)?;
        }
        self.phenomena.validate()?;
        gamma(self.beta)?;
        self.plan.run(self.r1, self.r2, self.mass, self.isp)?;
        self.elements.valid()
    }
    pub fn title(&self) -> &'static str {
        TOPICS
            .iter()
            .position(|&x| x == self.topic)
            .map(|i| TITLES[i])
            .unwrap_or("Observatory")
    }
    pub fn mode(&self) -> &'static str {
        match self.topic.as_str() {
            "solar" | "surface" | "datasets" => "SOURCED EPHEMERIS",
            "planetarium" => "CATALOG OBSERVATIONS",
            "gravity" => "NUMERICAL SIMULATION",
            _ => "IDEALIZED ANALYTICAL MODEL",
        }
    }
    pub fn set(&mut self, key: &str, v: &str) -> Result<()> {
        match key {
            "date" => self.jd_tdb = epoch(v)?,
            "state" => {
                let v = v
                    .split(',')
                    .map(str::parse::<f64>)
                    .collect::<std::result::Result<Vec<_>, _>>()?;
                ensure!(v.len() == 6, "state X,Y,Z,VX,VY,VZ (km, km/s)");
                self.elements = Elements::from_state(State {
                    position_km: V(v[0], v[1], v[2]),
                    velocity_km_s: V(v[3], v[4], v[5]),
                })?;
            }
            "body" => self.body = body(v)?,
            "observer" => {
                let (a, b) = v.split_once(',').context("observer LAT,EAST-LON")?;
                self.site = Some([a.parse()?, b.parse()?])
            }
            "star" => {
                self.star = STARS
                    .iter()
                    .position(|s| s.1.eq_ignore_ascii_case(v) || s.0.to_string() == v)
                    .context("Unknown proper name or Hipparcos ID")?
            }
            "scale" => {
                self.actual_scale = match v {
                    "true" => true,
                    "exploration" => false,
                    _ => bail!("scale true|exploration"),
                }
            }
            "hours" => self.step_hours = v.parse()?,
            "e" => self.elements.e = v.parse()?,
            "periapsis" => self.elements.periapsis_km = v.parse()?,
            "inclination" => self.elements.inclination = v.parse()?,
            "node" => self.elements.node = v.parse()?,
            "argument" => self.elements.argument = v.parse()?,
            "anomaly" => self.elements.anomaly = v.parse()?,
            "dt" => self.dt = v.parse()?,
            "system-file" => {
                let bytes = crate::geometry::read_limited(std::path::Path::new(v), 16_384)?;
                self.custom = Some(serde_json::from_slice(&bytes)?);
                self.scenario = "custom".into();
                self.steps = 0;
            }
            "preset" => {
                self.scenario = v.to_owned();
                self.custom = None;
                self.steps = 0;
            }
            "steps" => self.steps = v.parse()?,
            "central" => {
                let i = body(v)?;
                self.plan.central = i;
                let r = PHYSICAL[i].radii_km[0];
                (self.r1, self.r2) = if i == 0 {
                    (AU, AU * 1.524)
                } else {
                    (r * 2., r * 6.)
                };
                self.plan.intermediate_km = self.r2 * 2.;
            }
            "maneuver" => self.plan.kind = v.into(),
            "intermediate" => self.plan.intermediate_km = v.parse()?,
            "turn" => self.plan.turn_deg = v.parse()?,
            "initial" => self.r1 = v.parse()?,
            "destination" => self.r2 = v.parse()?,
            "mass" => self.mass = v.parse()?,
            "isp" => self.isp = v.parse()?,
            "temperature" => self.temperature = v.parse()?,
            "radius-ratio" => self.phenomena.radius_ratio = v.parse()?,
            "impact" => self.phenomena.impact = v.parse()?,
            "phase" => self.phenomena.phase = v.parse()?,
            "solar-masses" => self.phenomena.solar_masses = v.parse()?,
            "radius-rs" => self.phenomena.radial_ratio = v.parse()?,
            "second-beta" => self.phenomena.second_beta = v.parse()?,
            "beta" => self.beta = v.parse()?,
            _ => bail!("Unknown astronomical parameter"),
        };
        self.validate()
    }
    pub fn advance(&mut self, n: u32) -> Result<()> {
        let sign = if self.reverse { -1. } else { 1. };
        match self.topic.as_str() {
            "solar" | "surface" | "planetarium" => {
                self.jd_tdb += sign * self.step_hours / 24. * f64::from(n)
            }
            "gravity" => {
                self.steps = if self.reverse {
                    self.steps.checked_sub(n)
                } else {
                    self.steps.checked_add(n)
                }
                .context("Beginning of integration")?
            }
            "orbits" => self.elements.advance(sign * self.dt * f64::from(n))?,
            _ => bail!("This plate is static"),
        };
        self.validate()
    }
    pub fn draw(&self, s: &mut Scene) -> Result<String> {
        self.validate()?;
        s.plate = Some(Default::default());
        match self.topic.as_str() {
            "solar" => self.solar(s),
            "datasets" => {
                let mut samples = Vec::new();
                for i in 0..=124 {
                    let jd = START + i as f64 / 4.;
                    samples.push(query(self.body, jd)?.velocity_km_s.norm())
                }
                let lo = samples.iter().copied().fold(f64::INFINITY, f64::min);
                let hi = samples.iter().copied().fold(0., f64::max);
                let loc = |t: f64, v: f64| {
                    V(
                        4. * (t - START) / (END - START) - 2.,
                        (v - lo) / (hi - lo).max(1e-12),
                        0.,
                    )
                };
                curve(
                    s,
                    "Barycentric speed",
                    samples
                        .iter()
                        .enumerate()
                        .map(|(i, v)| loc(START + i as f64 / 4., *v))
                        .collect(),
                    BLUE,
                );
                curve(s, "Time", vec![V(-2., 0., 0.), V(2., 0., 0.)], OLIVE);
                mark(
                    s,
                    loc(
                        self.jd_tdb,
                        query(self.body, self.jd_tdb)?.velocity_km_s.norm(),
                    ),
                    3.,
                    BRASS,
                    "Selected epoch",
                );
                mark(s, V(-2., 0., 0.), 0., IVORY, "01 Dec");
                mark(s, V(1.7, 0., 0.), 0., IVORY, "01 Jan");
                Ok(format!(
                    "{} · barycentric speed {:.4}–{:.4} km/s · December 2026 TDB",
                    NAMES[self.body], lo, hi
                ))
            }
            "surface" => self.surface(s),
            "planetarium" => self.sky(s),
            _ => self.experiment(s),
        }
    }
    pub fn gravity(&self) -> Result<super::gravity::Outcome> {
        let bodies = if self.scenario == "custom" {
            self.custom.clone().context("Missing custom system")?
        } else {
            super::gravity::initial(&self.scenario, self.jd_tdb)?
        };
        super::gravity::solve(bodies, self.steps, self.dt)
    }
    pub fn inspect(&self) -> Result<Vec<String>> {
        let mut v = vec![
            self.mode().into(),
            utc_text(self.jd_tdb),
            format!("JD {:.6} TDB", self.jd_tdb),
            String::new(),
        ];
        match self.topic.as_str() {
            "solar" | "surface" | "datasets" => {
                let b = self.body;
                let st = query(b, self.jd_tdb)?;
                let sun = query(0, self.jd_tdb)?;
                v.extend([
                    NAMES[b].to_uppercase(),
                    format!("NAIF {}", META["bodies"][b]["id"]),
                    format!("Vol. radius  {:.1} km", mean_radius(b)),
                    format!("Spin   {:+.3} days", 360. / PHYSICAL[b].meridian[1]),
                    format!(
                        "{:.6} AU to Sun",
                        (st.position_km - sun.position_km).norm() / AU
                    ),
                    format!(
                        "{:.4} km/s wrt Sun",
                        (st.velocity_km_s - sun.velocity_km_s).norm()
                    ),
                    "".into(),
                    "BARYCENTRIC  /  ICRF".into(),
                    format!("X  {:+.0} km", st.position_km.0),
                    format!("Y  {:+.0} km", st.position_km.1),
                    format!("Z  {:+.0} km", st.position_km.2),
                    "".into(),
                    "2026 DEC 01 — JAN 01".into(),
                    "1 h geometric vectors".into(),
                    "Cubic Hermite · JPL".into(),
                ]);
            }
            "planetarium" => {
                let st = &STARS[self.star];
                v.extend([
                    st.1.to_uppercase(),
                    format!("HIP {}  /  {}", st.0, st.2),
                    format!("RA   {:.4} h", st.3 / 15.),
                    format!("Dec  {:+.4}°", st.4),
                    format!("V magnitude  {:.2}", st.5),
                    "".into(),
                    format!("{} stars · V ≤ 5", STARS.len()),
                    "HYG v4.1   /   J2000".into(),
                ]);
                if let Some([lat, lon]) = self.site {
                    let (az, alt) = horizontal(st.3, st.4, lat, lon, self.jd_tdb);
                    v.extend([
                        format!("Observer {lat:.2}°, {lon:.2}°"),
                        format!("Az {:.2}° · Alt {:.2}°", az.to_degrees(), alt.to_degrees()),
                        "Geometric horizon".into(),
                    ])
                } else {
                    v.push(":astro observer LAT,LON".into())
                }
            }
            "orbits" => {
                let e = &self.elements;
                let st = e.state(e.anomaly.to_radians());
                let (h, _, energy) = invariants(st, EARTH);
                v.extend([
                    format!("e       {:.5}", e.e),
                    format!("ν       {:.2}°", e.anomaly),
                    format!("i       {:.2}°", e.inclination),
                    format!("Ω / ω   {:.0}° / {:.0}°", e.node, e.argument),
                    format!("Periapsis  {:.0} km", e.periapsis_km),
                    format!("Radius  {:.1} km", st.position_km.norm()),
                    format!("Speed   {:.4} km/s", st.velocity_km_s.norm()),
                    format!("Energy  {:.4} km²/s²", energy),
                    format!("h   {:.0} km²/s", h.norm()),
                    period_days(e).map_or("Open trajectory".into(), |d| {
                        format!("Period  {:.2} h", 24. * d)
                    }),
                ]);
            }
            "gravity" => {
                let g = self.gravity()?;
                v.extend([
                    self.scenario.to_uppercase(),
                    "Velocity Verlet".into(),
                    format!("Step {} × {} s", self.steps, self.dt),
                    format!(
                        "Distance {:.1} km",
                        (g.bodies[1].position_km - g.bodies[0].position_km).norm()
                    ),
                    "".into(),
                    "CONSERVATION".into(),
                    format!("ΔE/|E₀|  {:+.3e}", g.energy),
                    format!("|Δh|/h₀   {:.3e}", g.angular),
                    format!("|ΔvCM| {:.2e} km/s", g.momentum),
                    "Point masses · no tides".into(),
                ]);
            }
            "missions" => {
                let t = self.plan.run(self.r1, self.r2, self.mass, self.isp)?;
                v.extend([
                    format!("{} / {}", NAMES[self.plan.central], self.plan.kind).to_uppercase(),
                    format!("r₁     {:.0} km", self.r1),
                    format!("r₂     {:.0} km", self.r2),
                    format!("Δv₁  {:+.4} km/s", t.burn1_km_s),
                    format!("Δv₂  {:+.4} km/s", t.burn2_km_s),
                    format!("Δv₃  {:+.4} km/s", t.burn3_km_s),
                    format!("Transfer  {:.3} h", t.duration_s / 3600.),
                    format!("Wet mass {:.0} kg", self.mass),
                    format!("Isp      {:.0} s", self.isp),
                    format!("Propellant {:.2} kg", t.propellant_kg),
                ]);
            }
            "deep-space" => v.extend([
                "PLANCK SPECTRUM".into(),
                format!("T   {:.0} K", self.temperature),
                format!("Peak {:.1} nm", 2.897771955e6 / self.temperature),
                "Emission per wavelength".into(),
                "100–2200 nm".into(),
                "Peak-normalized".into(),
            ]),
            "transit" => {
                let f = &self.phenomena;
                v.extend([
                    "UNIFORM STELLAR DISK".into(),
                    format!("Rp/R★    {:.3}", f.radius_ratio),
                    format!("Impact b  {:.3} R★", f.impact),
                    format!("Offset x  {:.3} R★", f.phase),
                    format!(
                        "Flux     {:.6}",
                        super::phenomena::flux(f.radius_ratio, f.impact.hypot(f.phase))
                    ),
                    "No limb darkening".into(),
                ]);
            }
            "redshift" => {
                let f = &self.phenomena;
                let r = f.output("redshift");
                v.extend([
                    "STATIC EMITTER".into(),
                    format!("M    {:.3} M☉", f.solar_masses),
                    format!("r/rs   {:.4}", f.radial_ratio),
                    format!(
                        "rs   {:.3} km",
                        r["schwarzschild_radius_km"].as_f64().unwrap()
                    ),
                    format!(
                        "Clock ratio {:.6}",
                        r["static_clock_rate_at_infinity"].as_f64().unwrap()
                    ),
                    format!(
                        "Redshift z  {:.6}",
                        r["redshift_to_infinity"].as_f64().unwrap()
                    ),
                    "Observer at infinity".into(),
                ]);
            }
            _ => v.extend([
                "LORENTZ TRANSFORM".into(),
                format!("v/c    {:.5}", self.beta),
                format!("γ      {:.6}", gamma(self.beta)?),
                format!("L/L₀   {:.6}", 1. / gamma(self.beta)?),
                "Inertial observers".into(),
                "ct and x in light-seconds".into(),
            ]),
        }
        Ok(v)
    }
}
fn mark(s: &mut Scene, p: V, r: f64, c: [u8; 3], label: &str) {
    s.plate.as_mut().unwrap().marks.push(Mark {
        target: None,
        at: p,
        radius: r,
        color: c,
        label: label.into(),
    });
}
fn curve(s: &mut Scene, name: &str, v: Vec<V>, c: [u8; 3]) {
    if v.len() >= 2 {
        s.add(name, Mesh::curve(v), c);
    }
}
fn ball(s: &mut Scene, i: usize, p: V, r: f64, n: usize) -> usize {
    let id = s.add(NAMES[i], surface::sphere(n), COLORS[i]);
    s.objects[id].matrix = Matrix::trs(p, Q::default(), V(r, r, r));
    id
}
fn circle(s: &mut Scene, name: &str, r: f64, c: [u8; 3]) {
    curve(
        s,
        name,
        (0..=160)
            .map(|i| {
                let a = i as f64 * TAU / 160.;
                V(r * a.cos(), r * a.sin(), 0.)
            })
            .collect(),
        c,
    )
}
fn ecliptic(p: V) -> V {
    Q::axis(V(1., 0., 0.), -23.4392911_f64.to_radians()).rotate(p)
}
fn display(r: V, unit: f64, actual: bool) -> V {
    if actual {
        r * (1. / unit)
    } else {
        r.unit() * (r.norm() / unit).powf(0.44)
    }
}
fn parent(i: usize) -> usize {
    match i {
        4 => 3,
        11..=14 => 6,
        15 | 16 => 7,
        17 => 9,
        _ => 0,
    }
}
impl Session {
    fn solar(&self, s: &mut Scene) -> Result<String> {
        let focus = if self.system {
            if [3, 6, 7, 9].contains(&self.body) {
                self.body
            } else {
                parent(self.body)
            }
        } else {
            0
        };
        let center = query(focus, self.jd_tdb)?;
        let unit = if focus == 0 { AU } else { 1e6 };
        let d = |r| display(ecliptic(r), unit, self.actual_scale);
        for i in 0..NAMES.len() {
            if i != focus && parent(i) != focus {
                continue;
            }
            let st = query(i, self.jd_tdb)?;
            let r = st.position_km - center.position_km;
            let v = st.velocity_km_s - center.velocity_km_s;
            let p = d(r);
            let rad = if self.actual_scale {
                mean_radius(i) / unit
            } else if i == focus {
                if focus == 0 { 0.12 } else { 0.09 }
            } else {
                0.026 + 0.016 * (mean_radius(i) / 6000.).sqrt()
            };
            ball(s, i, p, rad, 24);
            mark(
                s,
                p + V(0., rad, 0.),
                0.,
                if i == self.body { BRASS } else { IVORY },
                NAMES[i],
            );
            s.plate.as_mut().unwrap().marks.last_mut().unwrap().target = Some(i);
            if i != focus {
                let (h, ev, _) = invariants(
                    State {
                        position_km: r,
                        velocity_km_s: v,
                    },
                    PHYSICAL[focus].gm_km3_s2 + PHYSICAL[i].gm_km3_s2,
                );
                let e = ev.norm();
                if e < 1. {
                    let x = ev.unit();
                    let y = h.unit().cross(x);
                    let parameter = h.dot(h) / (PHYSICAL[focus].gm_km3_s2 + PHYSICAL[i].gm_km3_s2);
                    curve(
                        s,
                        &format!("{} osculating ellipse", NAMES[i]),
                        (0..=160)
                            .map(|j| {
                                let a = TAU * j as f64 / 160.;
                                d((x * a.cos() + y * a.sin()) * (parameter / (1. + e * a.cos())))
                            })
                            .collect(),
                        if i == self.body {
                            [146, 121, 77]
                        } else {
                            [57, 76, 88]
                        },
                    );
                }
            }
        }
        Ok(if self.actual_scale {
            "True relative radii and distances · labels mark unresolved bodies"
        } else {
            "Exploration scale · radius ∝ distance⁰·⁴⁴ · enlarged bodies"
        }
        .to_owned()
            + "  /  osculating guides")
    }
    fn surface(&self, s: &mut Scene) -> Result<String> {
        let b = self.body;
        let st = query(b, self.jd_tdb)?;
        let solar = (query(0, self.jd_tdb)?.position_km - st.position_km).unit();
        let id = ball(s, b, V::default(), 1., 80);
        let spin = if b == 3 {
            sidereal(utc_jd(self.jd_tdb)).to_radians()
        } else {
            0.
        };
        let q = orientation(b, self.jd_tdb);
        let radii = PHYSICAL[b].radii_km;
        let axes = if b == 3 {
            V(1., 1., 1.)
        } else {
            V(1., radii[1] / radii[0], radii[2] / radii[0])
        };
        s.objects[id].matrix = Matrix::trs(V::default(), q, axes);
        let m = &s.objects[id].mesh;
        let colors = m
            .faces
            .iter()
            .map(|face| {
                let [a, bv, c] = face.map(|i| m.vertices[i]);
                let n = (a + bv + c).unit();
                let shade = if b == 0 {
                    1.
                } else {
                    0.10 + 0.90
                        * q.rotate(V(n.0 / axes.0, n.1 / axes.1, n.2 / axes.2).unit())
                            .dot(solar)
                            .max(0.)
                            .sqrt()
                };
                let base = COLORS[b];
                base.map(|k| (k as f64 * shade).round() as u8)
            })
            .collect();
        s.plate.as_mut().unwrap().face_colors.insert(id, colors);
        if b == 3 {
            s.plate.as_mut().unwrap().globe = Some(crate::visual::texture::Globe {
                id,
                map: &TEXTURE,
                meridian: spin,
                sun: solar,
            });
        }
        if b == 7 {
            for (j, (inner, outer, col)) in [
                (1.24, 1.52, [116, 111, 94]),
                (1.52, 1.95, [198, 183, 147]),
                (2.03, 2.27, [163, 151, 130]),
            ]
            .into_iter()
            .enumerate()
            {
                let m = surface::patch(128, 1, true, false, |u, v| {
                    let r = inner + (outer - inner) * v;
                    V(r * (TAU * u).cos(), r * (TAU * u).sin(), 0.)
                });
                let k = s.add(&format!("Ring band {}", j + 1), m, col);
                s.objects[k].double_sided = true;
                s.objects[k].matrix = Matrix::trs(V::default(), q, V(1., 1., 1.));
            }
        }
        Ok(match b {
            3 => "July 2004 Blue Marble composite · NASA Earth Observatory · geometric sunlight",
            7 => "A/B/C ring bands · NAIF secular pole · educational ring colours",
            _ => "NAIF reference ellipsoid · illustrative colour · geometric sunlight",
        }
        .into())
    }
    fn sky(&self, s: &mut Scene) -> Result<String> {
        let horizon = self.site.is_some();
        let project = |ra: f64, dec: f64| {
            if let Some([lat, lon]) = self.site {
                let (az, alt) = horizontal(ra, dec, lat, lon, self.jd_tdb);
                let r = 1. - alt / (PI / 2.);
                (alt >= 0.).then_some(V(-r * az.sin(), r * az.cos(), 0.))
            } else {
                Some(V((180. - ra) / 90., dec / 90., 0.))
            }
        };
        let ink = if self.red { [94, 49, 43] } else { [47, 66, 78] };
        if horizon {
            for r in [1., 2. / 3., 1. / 3.] {
                circle(s, "Altitude circle", r, ink)
            }
            for (p, label) in [
                (V(0., 0.97, 0.), "N"),
                (V(-0.99, 0., 0.), "E"),
                (V(0., -0.97, 0.), "S"),
                (V(0.98, 0., 0.), "W"),
                (V::default(), "Zenith"),
            ] {
                mark(s, p, 1., BRASS, label)
            }
        } else {
            for dec in [-90., -60., -30., 0., 30., 60., 90.] {
                curve(
                    s,
                    "Declination",
                    vec![V(-2., dec / 90., 0.), V(2., dec / 90., 0.)],
                    ink,
                )
            }
            for h in (0..=24).step_by(3) {
                let x = 2. - h as f64 / 6.;
                curve(s, "Right ascension", vec![V(x, -1., 0.), V(x, 1., 0.)], ink);
                mark(s, V(x, -0.98, 0.), 0., BRASS, &format!("{h}h"))
            }
        }
        // Ecliptic in the J2000 mean equator. Break the line at the map seam and horizon.
        let mut last = None;
        let mut line = Mesh::default();
        for i in 0..=360 {
            let p = Q::axis(V(1., 0., 0.), 23.4392911_f64.to_radians()).rotate(V(
                (i as f64).to_radians().cos(),
                (i as f64).to_radians().sin(),
                0.,
            ));
            let pos = project(
                p.1.atan2(p.0).to_degrees().rem_euclid(360.),
                p.2.asin().to_degrees(),
            );
            if let Some(v) = pos {
                let j = line.vertices.len();
                line.vertices.push(v);
                if let Some(k) = last
                    && (v - line.vertices[k]).norm() < 0.3
                {
                    line.lines.push([k, j])
                }
                last = Some(j)
            } else {
                last = None
            }
        }
        if !line.lines.is_empty() {
            s.add(
                "Ecliptic",
                line,
                if self.red {
                    [130, 65, 45]
                } else {
                    [132, 110, 71]
                },
            );
        }
        // Conventional naked-eye asterisms. Membership of the surrounding constellation
        // comes from the catalogue. These lines are chart guides.
        for ids in [
            &[54061, 53910, 58001, 59774, 54061][..],
            &[59774, 62956, 65378, 67301],
            &[25930, 26311, 26727],
            &[27989, 26727, 27366, 24436, 25930, 25336, 27989],
        ] {
            let mut chain = None;
            for hip in ids {
                let point = STARS
                    .iter()
                    .find(|st| st.0 == *hip)
                    .and_then(|st| project(st.3, st.4));
                if let (Some(a), Some(b)) = (chain, point)
                    && (b - a).norm() < 0.7
                {
                    curve(
                        s,
                        "Asterism guide",
                        vec![a, b],
                        if self.red {
                            [92, 50, 43]
                        } else {
                            [63, 93, 112]
                        },
                    );
                }
                chain = point;
            }
        }
        for (i, star) in STARS.iter().enumerate() {
            if let Some(p) = project(star.3, star.4) {
                let lum = (220. - 23. * star.5).clamp(85., 255.) as u8;
                let c = if self.red {
                    [lum, lum / 4, lum / 6]
                } else if i == self.star {
                    BRASS
                } else {
                    [lum.saturating_sub(12), lum, lum.saturating_add(12)]
                };
                mark(
                    s,
                    p,
                    (2.8 - 0.48 * star.5).max(0.5),
                    c,
                    if i == self.star || star.5 < 1.15 {
                        &star.1
                    } else {
                        ""
                    },
                );
                s.plate.as_mut().unwrap().marks.last_mut().unwrap().target = Some(i);
            }
        }
        for (dec, label) in [(90., "NCP"), (-90., "SCP")] {
            if let Some(p) = project(0., dec) {
                mark(s, p, 1., BLUE, label)
            }
        }
        if horizon {
            let points = (0..=360)
                .filter_map(|i| project(i as f64, 0.))
                .collect::<Vec<_>>();
            let mut equator = Mesh {
                vertices: points,
                ..Default::default()
            };
            equator.lines = (1..equator.vertices.len())
                .filter(|&i| (equator.vertices[i] - equator.vertices[i - 1]).norm() < 0.05)
                .map(|i| [i - 1, i])
                .collect();
            if !equator.lines.is_empty() {
                s.add("Celestial equator", equator, [66, 92, 115]);
            }
        }
        let earth = query(3, self.jd_tdb)?.position_km;
        for i in [0, 1, 2, 4, 5, 6, 7] {
            let v = (query(i, self.jd_tdb)?.position_km - earth).unit();
            if let Some(p) = project(
                v.1.atan2(v.0).to_degrees().rem_euclid(360.),
                v.2.asin().to_degrees(),
            ) {
                mark(s, p, 2.5, BRASS, NAMES[i]);
            }
        }
        Ok(if horizon {
            "Zenith-centred · east left · geometric horizon · UT1 ≈ UTC"
        } else {
            "Equatorial chart · right ascension increases left · brass curve is the ecliptic"
        }
        .into())
    }
    fn experiment(&self, s: &mut Scene) -> Result<String> {
        match self.topic.as_str() {
            "orbits" => {
                let e = &self.elements;
                let lim = if e.e < 1. {
                    PI
                } else {
                    (-1. / e.e).acos() - 0.25
                };
                curve(
                    s,
                    "Conic",
                    (0..=256)
                        .map(|i| {
                            e.state(-lim + 2. * lim * i as f64 / 256.).position_km * (1. / 10000.)
                        })
                        .collect(),
                    BLUE,
                );
                let st = e.state(e.anomaly.to_radians());
                let p = st.position_km * (1. / 10000.);
                ball(s, 3, V::default(), 0.6371, 32);
                mark(s, p, 4., BRASS, "Orbiter");
                curve(
                    s,
                    "Velocity direction",
                    vec![p, p + st.velocity_km_s.unit() * 0.35],
                    OLIVE,
                );
                Ok("r = p / (1 + e cos ν)   ·   geocentric two-body conic   ·   tangent shows velocity".into())
            }
            "gravity" => {
                let g = self.gravity()?;
                let radius = g
                    .bodies
                    .iter()
                    .map(|p| p.position_km.norm())
                    .fold(1., f64::max);
                for (i, (p, trail)) in g.bodies.iter().zip(g.trails).enumerate() {
                    let k = body(&p.name).unwrap_or(if i == 0 { 0 } else { 4 });
                    let pos = p.position_km * (1. / radius);
                    let id = ball(s, k, pos, if i == 0 { 0.04 } else { 0.025 }, 24);
                    s.objects[id].name = p.name.clone();
                    mark(s, pos, 0., IVORY, &p.name);
                    curve(
                        s,
                        "Integrated trail",
                        trail.into_iter().map(|x| x * (1. / radius)).collect(),
                        COLORS[k],
                    );
                }
                curve(
                    s,
                    "Separation",
                    g.bodies[0..2]
                        .iter()
                        .map(|p| p.position_km * (1. / radius))
                        .collect(),
                    [61, 78, 86],
                );
                mark(s, V::default(), 2., BRASS, "CM");
                Ok(if ["earth-moon","restricted","inner"].contains(&self.scenario.as_str()){"JPL initial states · isolated point masses · enlarged symbols"}else{"Idealized initial conditions · barycentric Newtonian integration · enlarged symbols"}.into())
            }
            "missions" => {
                let bi = self.plan.kind == "bielliptic";
                let plane = self.plan.kind == "plane-change";
                let unit = if bi {
                    self.plan.intermediate_km
                } else if plane {
                    self.r1
                } else {
                    self.r1.max(self.r2)
                };
                circle(s, "Initial orbit", self.r1 / unit, BLUE);
                ball(
                    s,
                    self.plan.central,
                    V::default(),
                    mean_radius(self.plan.central) / unit,
                    32,
                );
                if plane {
                    let q = Q::axis(V(1., 0., 0.), self.plan.turn_deg.to_radians());
                    curve(
                        s,
                        "Rotated plane",
                        (0..=160)
                            .map(|j| {
                                let a = TAU * j as f64 / 160.;
                                q.rotate(V(a.cos(), a.sin(), 0.))
                            })
                            .collect(),
                        BRASS,
                    );
                    mark(s, V(1., 0., 0.), 3., IVORY, "Shared node");
                    return Ok("Plane change at constant speed · Δv = 2v sin(Δi/2) · instantaneous impulse".into());
                }
                circle(s, "Destination orbit", self.r2 / unit, OLIVE);
                let arc = |x: f64, y: f64, start: f64| {
                    let e = (y - x) / (x + y);
                    let p = 2. * x * y / (x + y);
                    (0..=120)
                        .map(|j| {
                            let n = PI * j as f64 / 120.;
                            let a = n + start;
                            V(a.cos(), a.sin(), 0.) * (p / (unit * (1. + e * n.cos())))
                        })
                        .collect()
                };
                let far = if bi {
                    self.plan.intermediate_km
                } else {
                    self.r2
                };
                curve(s, "First transfer arc", arc(self.r1, far, 0.), BRASS);
                mark(s, V(self.r1 / unit, 0., 0.), 3., BRASS, "Burn 1");
                mark(s, V(-far / unit, 0., 0.), 3., BRASS, "Burn 2");
                if bi {
                    curve(s, "Second transfer arc", arc(far, self.r2, PI), IVORY);
                    mark(s, V(self.r2 / unit, 0., 0.), 3., IVORY, "Burn 3");
                }
                Ok(format!(
                    "{} transfer · circular coplanar endpoints · instantaneous tangential impulses",
                    self.plan.kind
                ))
            }
            "deep-space" => {
                let t = self.temperature;
                let l = 2.897771955e6 / t;
                let peak = blackbody(l, t);
                curve(
                    s,
                    "Spectrum",
                    (0..=420)
                        .map(|i| {
                            let w = 100. + 5. * i as f64;
                            V((w - 1100.) / 600., blackbody(w, t) / peak * 1.5, 0.)
                        })
                        .collect(),
                    BRASS,
                );
                curve(
                    s,
                    "Wavelength",
                    vec![V(-1.67, 0., 0.), V(1.84, 0., 0.)],
                    BLUE,
                );
                for w in [200, 500, 1000, 1500, 2000] {
                    mark(
                        s,
                        V((w as f64 - 1100.) / 600., 0., 0.),
                        1.,
                        IVORY,
                        &format!("{w} nm"),
                    )
                }
                mark(s, V((l - 1100.) / 600., 1.5, 0.), 3., BRASS, "Wien peak");
                Ok("Bλ = (2hc² / λ⁵) / [exp(hc / λkT) − 1]   ·   ideal thermal emitter".into())
            }
            "transit" => {
                let f = &self.phenomena;
                let scaled = |x: f64| {
                    let d = 1. - super::phenomena::flux(f.radius_ratio, f.impact.hypot(x));
                    V(x, 1. - d / f.radius_ratio.powi(2), 0.)
                };
                curve(
                    s,
                    "Transit light curve",
                    (0..=320).map(|i| scaled(i as f64 / 80. - 2.)).collect(),
                    BRASS,
                );
                curve(
                    s,
                    "Full stellar flux",
                    vec![V(-2., 1., 0.), V(2., 1., 0.)],
                    BLUE,
                );
                mark(s, scaled(f.phase), 3., IVORY, "Selected phase");
                mark(s, V(-2., 1., 0.), 0., IVORY, "F = 1");
                Ok("Uniform disks · straight projected chord · x in stellar radii · depth scaled by (Rp/R★)²".into())
            }
            "redshift" => {
                let f = &self.phenomena;
                let max = f.radial_ratio.max(12.);
                let loc = |r: f64| V(3. * r.ln() / max.ln(), (1. - 1. / r).sqrt(), 0.);
                curve(
                    s,
                    "Clock rate",
                    (0..=220).map(|j| loc(max.powf(j as f64 / 220.))).collect(),
                    BLUE,
                );
                curve(s, "Radius axis", vec![V::default(), V(3., 0., 0.)], OLIVE);
                for r in [1., 2., 4., 8.] {
                    mark(s, loc(r), 1., IVORY, &format!("{r} rs"))
                }
                mark(s, loc(f.radial_ratio), 4., BRASS, "Emitter");
                Ok("dτ/dt = √(1 − rs/r) · exterior Schwarzschild solution · logarithmic areal radius".into())
            }
            _ => {
                for (end, name, c) in [
                    (V(0., 1., 0.), "ct", IVORY),
                    (V(1., 0., 0.), "x", IVORY),
                    (V(1., 1., 0.), "light", BLUE),
                    (V(-1., 1., 0.), "light", BLUE),
                    (V(self.beta, 1., 0.), "ct prime", BRASS),
                    (V(1., self.beta, 0.), "x prime", OLIVE),
                ] {
                    curve(s, name, vec![V::default(), end], c);
                    mark(s, end, 1., c, name)
                }
                Ok("Minkowski diagram · x′ axis is t′ = 0 · light rays satisfy x = ±ct".into())
            }
        }
    }
}
