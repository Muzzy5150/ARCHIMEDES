//! Analytical models. SI unless a parameter explicitly names a different unit.
use crate::geometry::Point;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    f64::consts::{PI, TAU},
};

pub const DT: f64 = 1. / 60.;
pub const MAX_STEP: u32 = 36_000;
pub const G: f64 = 9.80665;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Lever,
    Pulley,
    Gears,
    Screw,
    Buoyancy,
    Hydraulics,
    Linkage,
    Fourbar,
    Cam,
    Eccentric,
    Beam,
    Robotics,
    Columns,
    Control,
}
pub const KINDS: [Kind; 14] = [
    Kind::Lever,
    Kind::Pulley,
    Kind::Gears,
    Kind::Screw,
    Kind::Buoyancy,
    Kind::Hydraulics,
    Kind::Linkage,
    Kind::Fourbar,
    Kind::Cam,
    Kind::Eccentric,
    Kind::Beam,
    Kind::Robotics,
    Kind::Columns,
    Kind::Control,
];
// Parameter name, unit, initial value, closed lower and upper bounds.
pub type Param = (&'static str, &'static str, f64, f64, f64);
impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Lever => "lever",
            Self::Pulley => "pulley",
            Self::Gears => "gears",
            Self::Screw => "screw",
            Self::Buoyancy => "buoyancy",
            Self::Hydraulics => "hydraulics",
            Self::Linkage => "linkage",
            Self::Fourbar => "fourbar",
            Self::Cam => "cam",
            Self::Eccentric => "eccentric",
            Self::Beam => "beam",
            Self::Robotics => "robotics",
            Self::Columns => "columns",
            Self::Control => "control",
        }
    }
    pub fn from_name(name: &str) -> Result<Self> {
        <Self as clap::ValueEnum>::from_str(name, true).map_err(anyhow::Error::msg)
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Lever => "Lever equilibrium",
            Self::Pulley => "Compound pulley",
            Self::Gears => "Spur gear transmission",
            Self::Screw => "Water screw",
            Self::Buoyancy => "Floating equilibrium",
            Self::Hydraulics => "Communicating pistons",
            Self::Linkage => "Slider and crank",
            Self::Fourbar => "Four-bar linkage",
            Self::Cam => "Harmonic cam",
            Self::Eccentric => "Rotating eccentric",
            Self::Beam => "Elastic beam",
            Self::Robotics => "Planar articulated arm",
            Self::Columns => "Communicating columns",
            Self::Control => "Closed-loop motor",
        }
    }
    pub fn dossier(self) -> usize {
        match self {
            Self::Lever | Self::Pulley => 111,
            Self::Gears => 112,
            Self::Screw | Self::Buoyancy | Self::Hydraulics => 113,
            Self::Beam => 114,
            Self::Columns => 113,
            Self::Control | Self::Robotics => 116,
            _ => 115,
        }
    }
    pub fn theory(self) -> (&'static str, &'static str) {
        match self {
            Self::Columns => (
                "p₁ + ρgh₁ = p₂ + ρgh₂;   A₁h₁ + A₂h₂ = constant",
                "Connected vertical columns with uniform cross sections and one incompressible liquid. Slowly varying left surface pressure; inertia and capillarity omitted. Both free surfaces remain above the connection.",
            ),
            Self::Control => (
                "Jω′ = u − bω − τload;   u = Kp e + Ki ∫e dt − Kd dω/dt",
                "Sampled PID at 60 Hz. Held torque drives a viscous rotor. Each held interval is integrated analytically. Torque saturation uses conditional integration; derivative of speed is filtered over 0.1 s. Aggressive gain settings can oscillate.",
            ),
            Self::Lever => (
                "M = Σ (x − x₀) Fᵧ;  MA = |a/b|",
                "Rigid horizontal massless beam. Upward force is positive. A fixed pin balances vertical force; a nonzero net moment requires an external restraint.",
            ),
            Self::Pulley => (
                "W = mg;  F_req = W/(η n);  Δy = Δs/n",
                "A single reeved block with n vertical supporting strands. Prescribed reciprocating rope travel. Efficiency describes lifting losses; force margin compares with the steady lifting requirement.",
            ),
            Self::Gears => (
                "d = mz;  ω₂/ω₁ = −z₁/z₂;  |T₂| = η |T₁ ω₁/ω₂|",
                "External spur gears with equal module and pressure angle. Fixed shafts and steady speed. Efficiency applies per mesh. Root transitions are schematic; no strength or tolerance analysis.",
            ),
            Self::Screw => (
                "Q = π(D²−d²) p n f cos(β) / 4",
                "Annular swept volume per turn times inlet fill fraction and an illustrative inclination factor. This teaching estimate omits leakage, pocket geometry and free-surface dynamics.",
            ),
            Self::Buoyancy => (
                "Vdisp = min(m/ρ, V);  B = ρgVdisp",
                "Uniform prismatic body in still liquid. Light bodies start at equilibrium. A heavy body starts immersed at rest and falls without drag to a floor two body heights below it; impact is perfectly inelastic. This is an ideal transient.",
            ),
            Self::Hydraulics => (
                "p = F₁/A₁;  F₂ = pA₂;  A₁Δx₁ = A₂Δx₂;  Δp = ρgh",
                "Connected incompressible liquid. Piston force transfer at equal datum. Depth gives a separate hydrostatic gauge pressure. Prescribed piston stroke, no leakage or inertia.",
            ),
            Self::Linkage => (
                "x = r cos θ + √(l² − r² sin² θ)",
                "In-line slider, right-hand assembly branch and constant crank speed. Rod length must exceed crank radius.",
            ),
            Self::Fourbar => (
                "|C−B| = b; |C−D| = c; v·r = 0 for each rigid bar",
                "Closed planar chain. Branch sets the signed circle intersection. Only complete nonsingular crank revolutions are accepted.",
            ),
            Self::Cam => (
                "s = h(1 − cos θ)/2; v = hω sin θ/2",
                "Ideal radial knife-edge follower with harmonic lift. Contact is prescribed. No spring, acceleration limit or roller compensation.",
            ),
            Self::Eccentric => (
                "s = e cos θ; v = −eω sin θ; a = −eω² cos θ",
                "A circular eccentric drives a translating flat follower. Displacement is relative to mean height; contact is imposed.",
            ),
            Self::Beam => (
                "EI y″ = −M (downward y); V = dM/dx; σmax = |Mmax| c/I",
                "Euler–Bernoulli beam, uniform EI, linear elasticity. Case 1 simple/central point; 2 simple/uniform; 3 cantilever/tip point; 4 cantilever/uniform. Downward deflection positive. Small-deflection limit L/20.",
            ),
            Self::Robotics => (
                "x + iy = Σ Lⱼ exp(i Σ qₖ);  cos q₂ = (r²−L₁²−L₂²)/(2L₁L₂)",
                "Two or three rigid planar revolute links. Joint limits are ±170°. The optional sinusoidal base excitation is prescribed. IK uses elbow branch ±1 and a specified tool heading for three links.",
            ),
        }
    }
    pub fn params(self) -> &'static [Param] {
        match self {
            Self::Columns => &[
                ("area1", "cm2", 4., 0.2, 80.),
                ("area2", "cm2", 8., 0.2, 80.),
                ("height", "m", 0.4, 0.02, 2.),
                ("pressure", "Pa", 800., 0., 5000.),
                ("density", "kg/m3", 1000., 100., 2000.),
                ("rpm", "rpm", 8., 0., 40.),
            ],
            Self::Control => &[
                ("target", "rad/s", 6., -40., 40.),
                ("inertia", "kg m2", 0.5, 0.05, 4.),
                ("drag", "N m s", 0.4, 0.05, 4.),
                ("kp", "N m s", 2., 0., 20.),
                ("ki", "N m", 1.5, 0., 30.),
                ("kd", "N m s2", 0.08, 0., 1.),
                ("limit", "N m", 12., 0.5, 50.),
                ("load", "N m", 0.5, -10., 10.),
            ],
            Self::Lever => &[
                ("fulcrum", "m", 0., -10., 10.),
                ("effort_x", "m", -0.4, -10., 10.),
                ("load_x", "m", 0.8, -10., 10.),
                ("effort", "N", -20., -1e4, 1e4),
                ("load", "N", 10., 0.01, 1e4),
                ("extra_x", "m", 0.6, -10., 10.),
                ("extra", "N", 0., -1e4, 1e4),
            ],
            Self::Pulley => &[
                ("strands", "count", 4., 1., 12.),
                ("mass", "kg", 10., 0.01, 1000.),
                ("force", "N", 30., 0., 1e5),
                ("efficiency", "1", 0.9, 0.05, 1.),
                ("travel", "m", 1., 0.01, 4.),
                ("rpm", "rpm", 10., 0., 120.),
            ],
            Self::Gears => &[
                ("driver", "teeth", 20., 18., 80.),
                ("driven", "teeth", 40., 18., 80.),
                ("module", "mm", 2., 0.1, 20.),
                ("pressure", "deg", 20., 18., 25.),
                ("rpm", "rpm", 12., -300., 300.),
                ("torque", "N m", 2., 0., 1000.),
                ("efficiency", "1", 0.95, 0.05, 1.),
                ("train", "case", 1., 1., 3.),
                ("third", "teeth", 24., 18., 80.),
                ("fourth", "teeth", 36., 18., 80.),
            ],
            Self::Screw => &[
                ("diameter", "m", 0.4, 0.02, 4.),
                ("shaft", "m", 0.1, 0.001, 3.),
                ("pitch", "m", 0.25, 0.01, 2.),
                ("incline", "deg", 30., 5., 65.),
                ("fill", "1", 0.5, 0., 1.),
                ("rpm", "rpm", 20., 0., 120.),
            ],
            Self::Buoyancy => &[
                ("mass", "kg", 0.6, 0.001, 1000.),
                ("volume", "L", 1., 0.01, 100.),
                ("density", "kg/m3", 1000., 100., 2000.),
            ],
            Self::Hydraulics => &[
                ("area1", "cm2", 4., 0.5, 100.),
                ("area2", "cm2", 20., 0.5, 100.),
                ("force", "N", 100., 0., 1e4),
                ("depth", "m", 1., 0., 20.),
                ("density", "kg/m3", 1000., 100., 2000.),
                ("stroke", "mm", 10., 0.1, 40.),
                ("rpm", "rpm", 12., 0., 120.),
            ],
            Self::Linkage => &[
                ("crank", "mm", 25., 1., 200.),
                ("rod", "mm", 85., 2., 500.),
                ("angle", "deg", 25., -360., 360.),
                ("rpm", "rpm", 12., -120., 120.),
            ],
            Self::Fourbar => &[
                ("crank", "mm", 20., 1., 200.),
                ("coupler", "mm", 75., 1., 300.),
                ("rocker", "mm", 60., 1., 300.),
                ("ground", "mm", 80., 1., 300.),
                ("branch", "sign", 1., -1., 1.),
                ("angle", "deg", 25., -360., 360.),
                ("rpm", "rpm", 10., -120., 120.),
            ],
            Self::Cam | Self::Eccentric => &[
                ("radius", "mm", 35., 3., 200.),
                ("lift", "mm", 12., 0.1, 100.),
                ("angle", "deg", 30., -360., 360.),
                ("rpm", "rpm", 12., -120., 120.),
            ],
            Self::Beam => &[
                ("case", "case", 1., 1., 4.),
                ("span", "m", 2., 0.05, 20.),
                ("load", "N", 100., 0.1, 1e6),
                ("uniform", "N/m", 100., 0.1, 1e6),
                ("modulus", "GPa", 200., 0.1, 500.),
                ("inertia", "cm4", 16., 0.01, 1e5),
                ("fiber", "mm", 20., 0.1, 500.),
                ("station", "L", 0.5, 0., 1.),
            ],
            Self::Robotics => &[
                ("links", "count", 2., 2., 3.),
                ("l1", "mm", 80., 1., 300.),
                ("l2", "mm", 60., 1., 300.),
                ("l3", "mm", 35., 1., 300.),
                ("q1", "deg", 30., -170., 170.),
                ("q2", "deg", 55., -170., 170.),
                ("q3", "deg", -25., -170., 170.),
                ("sweep", "deg", 15., 0., 90.),
                ("rpm", "rpm", 8., 0., 60.),
            ],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<serde_json::Value>,
    pub kind: Kind,
    pub params: BTreeMap<String, f64>,
    pub step: u32,
}
#[derive(Clone, Debug, Serialize)]
pub struct Reading {
    pub name: &'static str,
    pub unit: &'static str,
    pub value: f64,
}
pub type Readings = Vec<Reading>;
fn read(name: &'static str, unit: &'static str, value: f64) -> Reading {
    Reading { name, unit, value }
}
impl Run {
    pub fn new(kind: Kind) -> Self {
        Self {
            kind,
            material: None,
            params: kind
                .params()
                .iter()
                .map(|&(k, _, v, _, _)| (k.into(), v))
                .collect(),
            step: 0,
        }
    }
    pub fn p(&self, k: &str) -> f64 {
        self.params[k]
    }
    pub fn time(&self) -> f64 {
        self.step as f64 * DT
    }
    pub fn set(&mut self, args: &str) -> Result<()> {
        let mut next = self.clone();
        for t in args.split_whitespace() {
            let (k, v) = t.split_once('=').context("Use name=value")?;
            *next.params.get_mut(k).context("Unknown parameter")? = v.parse()?;
        }
        if self.kind == Kind::Beam && next.p("modulus") != self.p("modulus") {
            next.material = None;
        }
        next.step = 0;
        next.validate()?;
        *self = next;
        Ok(())
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.step <= MAX_STEP && self.params.len() == self.kind.params().len(),
            "Run exceeds time or parameter limits"
        );
        for &(k, unit, _, lo, hi) in self.kind.params() {
            let v = *self.params.get(k).context("Missing parameter")?;
            ensure!((lo..=hi).contains(&v), "{k} range {lo} to {hi} {unit}");
            if ["case", "count", "teeth", "sign"].contains(&unit) {
                ensure!(v.fract() == 0., "{k} requires an integer");
            }
        }
        let p = |k| self.p(k);
        match self.kind {
            Kind::Columns => ensure!(
                p("height")
                    > p("area2") / (p("area1") + p("area2")) * p("pressure") / (G * p("density")),
                "Applied head would drain the left column"
            ),
            Kind::Lever => ensure!(
                (p("effort_x") - p("fulcrum")).abs() > 1e-6
                    && (p("load_x") - p("fulcrum")).abs() > 1e-6
                    && (p("effort_x") - p("load_x")).abs() > 1e-6,
                "Separate fulcrum, effort and load"
            ),
            Kind::Gears => {
                let min = 2. / p("pressure").to_radians().sin().powi(2);
                for k in ["driver", "driven", "third", "fourth"] {
                    ensure!(
                        p(k) >= min.ceil() || p("train") == 1. && ["third", "fourth"].contains(&k),
                        "Tooth count below standard full-depth undercut criterion"
                    );
                }
            }
            Kind::Screw => ensure!(
                p("shaft") < p("diameter"),
                "Shaft must fit inside the screw"
            ),
            Kind::Linkage => ensure!(p("rod") > p("crank") + 1e-6, "Rod must exceed crank radius"),
            Kind::Fourbar => {
                let (a, b, c, d) = (p("crank"), p("coupler"), p("rocker"), p("ground"));
                ensure!(
                    p("branch").abs() == 1.
                        && (d - a).abs() > (b - c).abs() + 1e-4
                        && d + a < b + c - 1e-4,
                    "Choose branch ±1 and lengths permitting a nonsingular full revolution"
                );
            }
            Kind::Eccentric => ensure!(
                p("lift") < p("radius"),
                "Eccentric offset must be within the disk"
            ),
            Kind::Beam => ensure!(
                self.beam_max().1 <= p("span") / 20.,
                "Deflection exceeds the small-deflection teaching range L/20"
            ),
            Kind::Robotics => ensure!(
                p("q1").abs() + p("sweep") <= 170.,
                "Base trajectory exceeds joint limits"
            ),
            _ => {}
        }
        Ok(())
    }
    pub fn omega(&self) -> f64 {
        self.p("rpm") * TAU / 60.
    }
    pub fn angle(&self, t: f64) -> f64 {
        self.params.get("angle").copied().unwrap_or(0.).to_radians() + self.omega() * t
    }
    pub fn beam_at(&self, x: f64) -> (f64, f64, f64) {
        let l = self.p("span");
        let f = self.p("load");
        let w = self.p("uniform");
        let ei = self.p("modulus") * 1e9 * self.p("inertia") * 1e-8;
        match self.p("case") as u8 {
            1 => {
                let u = x.min(l - x);
                (
                    if x < l / 2. { f / 2. } else { -f / 2. },
                    f * u / 2.,
                    f * u * (3. * l * l - 4. * u * u) / (48. * ei),
                )
            }
            2 => (
                w * (l / 2. - x),
                w * x * (l - x) / 2.,
                w * x * (l.powi(3) - 2. * l * x * x + x.powi(3)) / (24. * ei),
            ),
            3 => (f, -f * (l - x), f * x * x * (3. * l - x) / (6. * ei)),
            _ => (
                w * (l - x),
                -w * (l - x).powi(2) / 2.,
                w * x * x * (6. * l * l - 4. * l * x + x * x) / (24. * ei),
            ),
        }
    }
    pub fn beam_max(&self) -> (f64, f64) {
        let l = self.p("span");
        if self.p("case") <= 2. {
            let (_, m, y) = self.beam_at(l / 2.);
            (m, y)
        } else {
            (self.beam_at(0.).1.abs(), self.beam_at(l).2)
        }
    }
    pub fn joints(&self, t: f64) -> Vec<Point> {
        let mut pts = vec![Point(0., 0.)];
        let mut q = 0.;
        for (i, (a, l)) in [("q1", "l1"), ("q2", "l2"), ("q3", "l3")]
            .into_iter()
            .take(self.p("links") as usize)
            .enumerate()
        {
            q += (self.p(a)
                + if i == 0 {
                    self.p("sweep") * (self.omega() * t).sin()
                } else {
                    0.
                })
            .to_radians();
            pts.push(pts.last().unwrap().plus(Point::polar(self.p(l), q)));
        }
        pts
    }
    pub fn ik(&mut self, x: f64, y: f64, branch: f64, heading: f64) -> Result<()> {
        ensure!(
            self.kind == Kind::Robotics
                && branch.abs() == 1.
                && [x, y, heading].iter().all(|x| x.is_finite()),
            "ik X_MM Y_MM ±1 HEADING_DEG"
        );
        let p = Point(x, y);
        let target = if self.p("links") == 3. {
            p.minus(Point::polar(self.p("l3"), heading.to_radians()))
        } else {
            p
        };
        let (a, b) = (self.p("l1"), self.p("l2"));
        let c = (target.dot(target) - a * a - b * b) / (2. * a * b);
        ensure!(c.abs() <= 1. + 1e-12, "Unreachable target");
        ensure!(target.norm() > 1e-8, "Singular folded arm");
        let q2 = branch * c.clamp(-1., 1.).acos();
        let q1 = target.angle() - (b * q2.sin()).atan2(a + b * q2.cos());
        let wrap = |v: f64| (v + 180.).rem_euclid(360.) - 180.;
        let mut args = format!(
            "sweep=0 q1={} q2={}",
            wrap(q1.to_degrees()),
            q2.to_degrees()
        );
        if self.p("links") == 3. {
            args += &format!(" q3={}", wrap(heading - (q1 + q2).to_degrees()));
        }
        self.set(&args)
    }
    // Moving coupler-rocker joint, with velocity and acceleration from the two differentiated length constraints.
    pub fn fourbar(&self, t: f64) -> (Point, Point, Point, Point) {
        let omega = self.omega();
        let b = Point::polar(self.p("crank"), self.angle(t));
        let d = Point(self.p("ground"), 0.);
        let bd = d.minus(b);
        let h = bd.norm();
        let n = bd.unit();
        let r = self.p("coupler");
        let s = self.p("rocker");
        let u = (h * h + r * r - s * s) / (2. * h);
        let c = b.plus(n.times(u)).plus(
            n.normal()
                .times(self.p("branch") * ((r - u) * (r + u)).max(0.).sqrt()),
        );
        let (v, w) = (c.minus(b), c.minus(d));
        let vb = b.normal().times(omega);
        let ab = b.times(-omega * omega);
        let solve =
            |a: f64, b: f64| Point(a * w.1 - b * v.1, b * v.0 - a * w.0).times(1. / v.cross(w));
        let vc = solve(v.dot(vb), 0.);
        let rel = vc.minus(vb);
        let ac = solve(v.dot(ab) - rel.dot(rel), -vc.dot(vc));
        (b, c, vc, ac)
    }
    pub fn gear_ratio(&self) -> f64 {
        let pair = self.p("driver") / self.p("driven");
        match self.p("train") as u8 {
            1 => -pair,
            2 => pair,
            _ => pair * self.p("third") / self.p("fourth"),
        }
    }
    pub fn readings(&self, t: f64) -> Readings {
        let p = |k| self.p(k);
        match self.kind {
            Kind::Lever => {
                let a = p("effort_x") - p("fulcrum");
                let b = p("load_x") - p("fulcrum");
                let extra = (p("extra_x") - p("fulcrum")) * p("extra");
                let class = if a * b < 0. {
                    1.
                } else if a.abs() > b.abs() {
                    2.
                } else {
                    3.
                };
                vec![
                    read("net moment", "N m", a * p("effort") - b * p("load") + extra),
                    read("effort moment", "N m", a * p("effort")),
                    read("load moment", "N m", -b * p("load")),
                    read("extra moment", "N m", extra),
                    read("balance effort", "N", (b * p("load") - extra) / a),
                    read("ideal advantage", "1", (a / b).abs()),
                    read("lever class", "1", class),
                    read("pin reaction", "N", p("load") - p("effort") - p("extra")),
                ]
            }
            Kind::Pulley => {
                let n = p("strands");
                let w = G * p("mass");
                let travel = p("travel") * (1. - self.angle(t).cos()) / 2.;
                vec![
                    read("block lift", "m", travel / n),
                    read("rope travel", "m", travel),
                    read("required effort", "N", w / (p("efficiency") * n)),
                    read("ideal effort", "N", w / n),
                    read("force margin", "N", p("force") - w / (p("efficiency") * n)),
                    read("ideal advantage", "1", n),
                ]
            }
            Kind::Gears => {
                let r = self.gear_ratio();
                let meshes = if p("train") == 1. { 1 } else { 2 };
                let eta = p("efficiency").powi(meshes);
                let pitch = |k| p("module") * p(k);
                let first = if p("train") == 2. { "third" } else { "driven" };
                vec![
                    read("output angle", "deg", (self.omega() * r * t).to_degrees()),
                    read("output speed", "rpm", p("rpm") * r),
                    read(
                        "output torque magnitude",
                        "N m",
                        p("torque") * eta / r.abs(),
                    ),
                    read("signed speed ratio", "1", r),
                    read("first centres", "mm", (pitch("driver") + pitch(first)) / 2.),
                    read("driver pitch diameter", "mm", pitch("driver")),
                    read("driven pitch diameter", "mm", pitch("driven")),
                    read("transmission efficiency", "1", eta),
                ]
            }
            Kind::Screw => {
                let v = PI * (p("diameter").powi(2) - p("shaft").powi(2)) * p("pitch") / 4.;
                let q = v * p("rpm") / 60. * p("fill") * p("incline").to_radians().cos();
                vec![
                    read("delivered volume", "L", q * t * 1000.),
                    read("estimated flow", "L/s", q * 1000.),
                    read("swept volume per turn", "L", v * 1000.),
                    read("shaft angle", "deg", self.angle(t).to_degrees()),
                ]
            }
            Kind::Control => {
                super::control::samples(self, &[(t / DT).round().clamp(0., MAX_STEP as f64) as u32])
                    .pop()
                    .unwrap()
            }
            Kind::Columns => {
                let dp = p("pressure") * (1. - self.angle(t).cos()) / 2.;
                let dz = dp / (G * p("density"));
                let sum = p("area1") + p("area2");
                let left = p("height") - dz * p("area2") / sum;
                let right = p("height") + dz * p("area1") / sum;
                vec![
                    read("left surface", "m", left),
                    read("right surface", "m", right),
                    read("surface pressure", "Pa", dp),
                    read("bottom gauge", "Pa", G * p("density") * right),
                ]
            }
            Kind::Buoyancy => {
                let v = p("volume") / 1000.;
                let disp = v.min(p("mass") / p("density"));
                let b = disp * p("density") * G;
                let g = (G - b / p("mass")).max(0.);
                let floor = 2. * v.cbrt();
                let fall = (0.5 * g * t * t).min(floor);
                let speed = if fall < floor { g * t } else { 0. };
                let support = if fall >= floor { g * p("mass") } else { 0. };
                vec![
                    read("displaced volume", "L", disp * 1000.),
                    read("buoyant force", "N", b),
                    read("weight", "N", G * p("mass")),
                    read("net vertical force", "N", b + support - G * p("mass")),
                    read("object density", "kg/m3", p("mass") / v),
                    read("immersed fraction", "1", disp / v),
                    read("downward travel", "m", fall),
                    read("sinking speed", "m/s", speed),
                    read("floor reaction", "N", support),
                ]
            }
            Kind::Hydraulics => {
                let x = p("stroke") * (1. - self.angle(t).cos()) / 2.;
                let pressure = p("force") / (p("area1") * 1e-4);
                vec![
                    read("output stroke", "mm", x * p("area1") / p("area2")),
                    read("input stroke", "mm", x),
                    read("output force", "N", pressure * p("area2") * 1e-4),
                    read("piston gauge pressure", "Pa", pressure),
                    read("hydrostatic gauge", "Pa", p("density") * G * p("depth")),
                ]
            }
            Kind::Linkage | Kind::Cam | Kind::Eccentric => {
                let ang = self.angle(t);
                let (s, c) = ang.sin_cos();
                let w = self.omega();
                let (x, v, a) = match self.kind {
                    Kind::Linkage => {
                        let r = p("crank");
                        let z = (p("rod").powi(2) - (r * s).powi(2)).sqrt();
                        let f = r * r * s * c;
                        (
                            r * c + z,
                            -r * s - f / z,
                            -r * c - r * r * (c * c - s * s) / z - f * f / z.powi(3),
                        )
                    }
                    Kind::Cam => {
                        let h = p("lift") / 2.;
                        (h * (1. - c), h * s, h * c)
                    }
                    _ => (p("lift") * c, -p("lift") * s, -p("lift") * c),
                };
                vec![
                    read("displacement", "mm", x),
                    read("velocity", "mm/s", v * w),
                    read("acceleration", "mm/s2", a * w * w),
                    read("shaft angle", "deg", ang.to_degrees()),
                ]
            }
            Kind::Fourbar => {
                let (_, c, v, a) = self.fourbar(t);
                vec![
                    read("coupler X", "mm", c.0),
                    read("coupler Y", "mm", c.1),
                    read("velocity X", "mm/s", v.0),
                    read("velocity Y", "mm/s", v.1),
                    read("acceleration X", "mm/s2", a.0),
                    read("acceleration Y", "mm/s2", a.1),
                ]
            }
            Kind::Beam => {
                let l = p("span");
                let case = p("case") as u8;
                let (m, y) = self.beam_max();
                let (v, mx, yx) = self.beam_at(l * p("station"));
                let total = if case.is_multiple_of(2) {
                    p("uniform") * l
                } else {
                    p("load")
                };
                let left = if case <= 2 { total / 2. } else { total };
                vec![
                    read("peak deflection", "mm", y * 1000.),
                    read(
                        "peak stress",
                        "MPa",
                        m * p("fiber") * 1e-3 / (p("inertia") * 1e-8) / 1e6,
                    ),
                    read("left reaction", "N", left),
                    read("right reaction", "N", total - left),
                    read("support moment", "N m", if case > 2 { m } else { 0. }),
                    read("station shear", "N", v),
                    read("station moment", "N m", mx),
                    read("station deflection", "mm", yx * 1000.),
                ]
            }
            Kind::Robotics => {
                let joints = self.joints(t);
                let end = joints.last().unwrap();
                let w = self.p("sweep").to_radians() * self.omega() * (self.omega() * t).cos();
                vec![
                    read("tool X", "mm", end.0),
                    read("tool Y", "mm", end.1),
                    read("velocity X", "mm/s", -end.1 * w),
                    read("velocity Y", "mm/s", end.0 * w),
                    read("elbow sin q2", "1", p("q2").to_radians().sin()),
                ]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-7 * (1. + b.abs()), "{a} != {b}");
    }
    #[test]
    fn static_and_power() {
        let mut r = Run::new(Kind::Lever);
        close(r.readings(0.)[0].value, 0.);
        r.set("fulcrum=0 effort_x=2 load_x=1 effort=5 load=10")
            .unwrap();
        close(r.readings(0.)[6].value, 2.);
        let r = Run::new(Kind::Pulley);
        let v = r.readings(1.5);
        close(v[0].value * 4., v[1].value);
        close(v[2].value * 4. * 0.9, 10. * G);
        let mut r = Run::new(Kind::Gears);
        for (train, rho) in [(1, -0.5), (2, 0.5), (3, 1. / 3.)] {
            r.set(&format!("train={train}")).unwrap();
            let v = r.readings(0.);
            close(v[3].value, rho);
            close(v[2].value * v[1].value.abs(), 24. * v[7].value);
        }
    }
    #[test]
    fn fluids() {
        let r = Run::new(Kind::Hydraulics);
        let v = r.readings(1.);
        close(v[2].value, 500.);
        close(v[0].value * 20., 4. * v[1].value);
        close(v[4].value, 9806.65);
        let mut r = Run::new(Kind::Buoyancy);
        close(r.readings(0.)[0].value, 0.6);
        r.set("mass=2").unwrap();
        close(r.readings(0.)[3].value, -G);
        let mut r = Run::new(Kind::Screw);
        r.set("fill=0").unwrap();
        close(r.readings(12.)[0].value, 0.);
    }
    #[test]
    fn differential_constraints() {
        for kind in [Kind::Linkage, Kind::Fourbar, Kind::Eccentric, Kind::Cam] {
            let r = Run::new(kind);
            let h = 1e-5;
            let t = 0.7;
            let col = if kind == Kind::Fourbar { 2 } else { 1 };
            let (a, b, c) = (r.readings(t - h), r.readings(t), r.readings(t + h));
            close((c[0].value - a[0].value) / (2. * h), b[col].value);
            close((c[col].value - a[col].value) / (2. * h), b[2 * col].value);
        }
    }
    #[test]
    fn closed_form_beams() {
        let mut r = Run::new(Kind::Beam);
        for (case, factor) in [(1, 1. / 48.), (2, 5. / 384.), (3, 1. / 3.), (4, 1. / 8.)] {
            r.set(&format!("case={case}")).unwrap();
            let l = r.p("span");
            let expected =
                100. * l.powi(if case % 2 == 0 { 4 } else { 3 }) / (200e9 * 16e-8) * factor;
            close(r.beam_max().1, expected);
            close(r.beam_at(0.).2, 0.);
            let v = r.readings(0.);
            close(
                v[2].value + v[3].value,
                if case % 2 == 0 { 200. } else { 100. },
            );
        }
    }
    #[test]
    fn arm_roundtrip_and_limits() {
        let mut r = Run::new(Kind::Robotics);
        for links in [2, 3] {
            r.set(&format!("links={links}")).unwrap();
            r.ik(85., 70., 1., 35.).unwrap();
            let p = *r.joints(0.).last().unwrap();
            close(p.0, 85.);
            close(p.1, 70.);
        }
        let before = r.clone();
        assert!(r.ik(9000., 10., 1., 0.).is_err());
        assert_eq!(r, before);
        for kind in KINDS {
            let mut run = Run::new(kind);
            run.advance(MAX_STEP).unwrap();
            run.validate().unwrap();
            assert!(run.advance(1).is_err());
            assert!(run.set("nope=NaN").is_err());
            let record = run.record().unwrap();
            let restored: Run = serde_json::from_value(record["run"].clone()).unwrap();
            assert_eq!(restored, run);
            assert!(kind.title().len() > 3);
            assert_eq!(Kind::from_name(kind.key()).unwrap(), kind);
        }
    }
}
