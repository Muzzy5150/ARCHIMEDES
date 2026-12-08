use crate::geometry::read_limited;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub x: i16,
    pub y: i16,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part {
    pub id: String,
    pub a: String,
    pub b: String,
    pub value: f64,
    pub control: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minus: Option<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Drive {
    Dc,
    Sine,
    Square,
    Triangle,
    Pulse,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circuit {
    pub version: u8,
    pub name: String,
    pub nodes: Vec<Node>,
    pub parts: Vec<Part>,
    pub drive: Drive,
    pub hz: f64,
    pub offset: f64,
    pub duty: f64,
    pub phase: f64,
    pub span: f64,
    pub samples: usize,
    pub probe: String,
}
pub fn number(s: &str) -> Result<f64> {
    if let Ok(v) = s.parse::<f64>() {
        ensure!(v.is_finite(), "Nonfinite number");
        return Ok(v);
    }
    let s = s.to_ascii_lowercase();
    for (suffix, scale) in [
        ("meg", 1e6),
        ("g", 1e9),
        ("k", 1e3),
        ("m", 1e-3),
        ("u", 1e-6),
        ("n", 1e-9),
        ("p", 1e-12),
    ] {
        if let Some(n) = s.strip_suffix(suffix) {
            let v = n.parse::<f64>()? * scale;
            ensure!(v.is_finite(), "Nonfinite value");
            return Ok(v);
        }
    }
    bail!("Expected a number or engineering prefix")
}
pub fn ident(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
impl Part {
    pub fn kind(&self) -> char {
        self.id.chars().next().unwrap_or('?').to_ascii_uppercase()
    }
}
impl Circuit {
    pub fn empty() -> Self {
        Self {
            version: 1,
            name: "Untitled".into(),
            nodes: vec![Node {
                id: "0".into(),
                x: 0,
                y: -3,
            }],
            parts: vec![],
            drive: Drive::Dc,
            hz: 100.,
            offset: 0.,
            duty: 0.5,
            phase: 0.,
            span: 0.025,
            samples: 256,
            probe: "0".into(),
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1 && self.name.len() <= 80 && !self.name.chars().any(char::is_control),
            "Invalid project version or title"
        );
        ensure!(
            self.parts.len() <= 32 && self.nodes.len() <= 16,
            "Limit is 32 branches and 16 nodes"
        );
        ensure!(
            (1e-3..=1e7).contains(&self.hz)
                && (1e-9..=10.).contains(&self.span)
                && (16..=2048).contains(&self.samples)
                && self.offset.abs() <= 1e5
                && self.phase.abs() <= 360.
                && (0.001..=0.999).contains(&self.duty),
            "Invalid acquisition parameters"
        );
        let mut ns = BTreeSet::new();
        for n in &self.nodes {
            ensure!(
                ident(&n.id)
                    && ns.insert(&n.id)
                    && n.x.unsigned_abs() <= 100
                    && n.y.unsigned_abs() <= 100,
                "Invalid or duplicate node, or schematic position outside grid"
            )
        }
        ensure!(
            ns.iter().any(|s| s.as_str() == "0") && ns.contains(&self.probe),
            "Missing ground or measurement node"
        );
        let mut ids = BTreeSet::new();
        for p in &self.parts {
            ensure!(
                ident(&p.id)
                    && p.id == p.id.to_ascii_uppercase()
                    && ids.insert(p.id.to_ascii_uppercase())
                    && ns.contains(&p.a)
                    && ns.contains(&p.b)
                    && p.a != p.b,
                "Invalid terminals or duplicate component"
            );
            let good = match p.kind() {
                'R' => (1e-3..=1e10).contains(&p.value),
                'C' | 'L' => (1e-12..=1e3).contains(&p.value),
                'V' | 'I' => p.value.abs() <= 1e5,
                'W' | 'O' => p.value == 0.,
                'D' | 'M' => (0.05..=10.).contains(&p.value),
                _ => false,
            };
            ensure!(good, "Unsupported model or value for {}", p.id);
            ensure!(
                if p.kind() == 'O' {
                    p.control.as_ref().is_some_and(|n| ns.contains(n))
                        && p.minus.as_ref().is_some_and(|n| ns.contains(n))
                        && p.control != p.minus
                } else if p.kind() == 'M' && p.minus.is_none() {
                    p.control.as_ref().is_some_and(|n| ns.contains(n))
                } else {
                    p.control.is_none() && p.minus.is_none()
                },
                "Invalid gate connection"
            );
        }
        Ok(())
    }
    pub fn node(&self, s: &str) -> Result<usize> {
        self.nodes
            .iter()
            .position(|n| n.id == s)
            .context("Unknown node")
    }
    pub fn signal(&self, t: f64) -> f64 {
        let u = (t * self.hz + self.phase / 360.).rem_euclid(1.);
        match self.drive {
            Drive::Dc => 1.,
            Drive::Sine => (std::f64::consts::TAU * u).sin(),
            Drive::Square => {
                if u < self.duty {
                    1.
                } else {
                    -1.
                }
            }
            Drive::Pulse => {
                if u < self.duty {
                    1.
                } else {
                    0.
                }
            }
            Drive::Triangle => 1. - 4. * (u - 0.5).abs(),
        }
    }
    pub fn add_node(&mut self, id: &str, x: i16, y: i16) {
        self.nodes.push(Node {
            id: id.into(),
            x,
            y,
        })
    }
    pub fn add(&mut self, id: &str, a: &str, b: &str, value: f64, control: Option<&str>) {
        self.parts.push(Part {
            id: id.to_ascii_uppercase(),
            a: a.into(),
            b: b.into(),
            value,
            control: control.map(str::to_owned),
            minus: None,
        })
    }
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = read_limited(path, 65536)?;
        let c: Self = if path.extension().is_some_and(|s| s == "cir") {
            Self::spice(std::str::from_utf8(&bytes)?)?
        } else {
            serde_json::from_slice(&bytes)?
        };
        c.validate()?;
        Ok(c)
    }
    pub fn spice(text: &str) -> Result<Self> {
        ensure!(
            text.len() <= 65536
                && text
                    .chars()
                    .all(|v| !v.is_control() || "\n\t\r".contains(v)),
            "Invalid netlist"
        );
        let mut lines = text.lines();
        let mut c = Self::empty();
        c.name = lines.next().context("Missing SPICE title")?.trim().into();
        let mut ended = false;
        for (i, line) in lines.enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('*') {
                continue;
            }
            ensure!(!ended, "Content after .end");
            if line.eq_ignore_ascii_case(".end") {
                ended = true;
                continue;
            }
            let folded = line.to_ascii_lowercase();
            let f: Vec<_> = folded.split_whitespace().collect();
            let kind = f[0].as_bytes()[0].to_ascii_uppercase();
            ensure!(
                f.len() == 4 && b"RCLVI".contains(&kind),
                "Unsupported SPICE statement on line {}",
                i + 2
            );
            for s in &f[1..3] {
                if c.node(s).is_err() {
                    let n = c.nodes.len() as i16;
                    ensure!(n < 16, "Too many nodes");
                    c.add_node(s, ((n - 1) % 4) * 4 - 5, 3 - ((n - 1) / 4) * 3)
                }
            }
            c.add(f[0], f[1], f[2], number(f[3])?, None);
            ensure!(c.parts.len() <= 32, "Too many components");
        }
        ensure!(ended, "Missing .end");
        if let Some(n) = c.nodes.last() {
            c.probe = n.id.clone()
        }
        c.validate()?;
        Ok(c)
    }
    pub fn netlist(&self) -> Result<String> {
        ensure!(
            self.drive == Drive::Dc
                && self.offset == 0.
                && self.parts.iter().all(|p| "RCLVI".contains(p.kind())),
            "SPICE subset supports linear DC-source projects only"
        );
        let unique: BTreeSet<_> = self
            .nodes
            .iter()
            .map(|n| n.id.to_ascii_lowercase())
            .collect();
        ensure!(
            unique.len() == self.nodes.len(),
            "SPICE would conflate case-sensitive node names"
        );
        let mut s = format!("{}\n", self.name);
        for p in &self.parts {
            s += &format!("{} {} {} {:.16e}\n", p.id, p.a, p.b, p.value)
        }
        Ok(s + ".end\n")
    }
}
pub const EXAMPLES: &[&str] = &[
    "lowpass",
    "divider",
    "ohm",
    "series",
    "parallel",
    "bridge",
    "rc",
    "rl",
    "rlc",
    "highpass",
    "bandpass",
    "rectifier",
    "fullwave",
    "follower",
    "inverting",
    "noninverting",
    "led",
    "switch",
];
pub fn principle(name: &str) -> (&'static str, &'static str, &'static str) {
    match name {
        "divider" | "series" => (
            "Vout = Vin R2/(R1+R2)",
            "The same current passes through the two resistors. The probe has infinite input resistance.",
            "OpenStax · University Physics 2, §10.3",
        ),
        "parallel" | "ohm" => (
            "I = V/R",
            "Sum the branch currents at the source. Each parallel branch sees the same terminal voltage.",
            "OpenStax · University Physics 2, §§10.2–3",
        ),
        "bridge" => (
            "Vprobe = Vs R2/(R1+R2) when balanced",
            "Equal arm ratios give zero bridge current. Changing one arm unbalances the two midpoints.",
            "OpenStax · University Physics 2, §10.3",
        ),
        "rc" | "lowpass" => (
            "τ = RC; H = 1/(1+jωRC)",
            "Charge builds while the source drives the capacitor through R. Its voltage is continuous at a finite source step.",
            "OpenStax · University Physics 2, §10.5",
        ),
        "rl" => (
            "τ = L/R; VL = Vs exp(−t/τ)",
            "Current through the inductor starts at zero. The probe measures the decaying inductor voltage.",
            "OpenStax · University Physics 2, §14.4",
        ),
        "highpass" => (
            "H = jωRC/(1+jωRC)",
            "The series capacitor blocks DC. The probe reads the resistor voltage.",
            "OpenStax · University Physics 2, §15.3",
        ),
        "rlc" | "bandpass" => (
            "f₀ = 1/(2π√LC)",
            "Opposing reactances cancel at resonance. The resistor voltage then equals the drive in this ideal series circuit.",
            "OpenStax · University Physics 2, §15.5",
        ),
        "follower" | "inverting" | "noninverting" => (
            "V+ = V−; I+ = I− = 0",
            "Ideal feedback constrains both inputs to equal potential. Gain is unity, −Rf/Rin or 1+Rf/Rg. Output rails and bandwidth are unlimited.",
            "Native ideal op-amp model v1",
        ),
        "rectifier" | "fullwave" | "led" => (
            "I ≈ (V−Vf)/Ron above threshold",
            "A piecewise-linear junction changes conductance at the specified forward knee. The model has finite reverse leakage.",
            "Native diode model v1",
        ),
        "switch" => (
            "VGS ≥ Vth → Ron = 10 Ω",
            "Gate bias selects a drain conductance. The pull-up resistor converts a change in current into an inverted output voltage.",
            "MIT 6.012 · MOS device, lecture 8",
        ),
        _ => (
            "Σ I = 0",
            "Independent sources, passive branches and ideal reference ground. Read polarities from the component terminals.",
            "Native MNA model v1",
        ),
    }
}
pub fn example(name: &str) -> Result<Circuit> {
    let mut c = Circuit::empty();
    if name == "blank" {
        return Ok(c);
    }
    ensure!(EXAMPLES.contains(&name), "Unknown circuit example");
    c.name = name.to_string();
    c.add_node("in", -5, 3);
    c.add_node("out", 4, 3);
    c.nodes[0].x = -1;
    c.add("V1", "in", "0", 5., None);
    c.add("R1", "in", "out", 1000., None);
    c.probe = "out".into();
    match name {
        "divider" | "series" => c.add("R2", "out", "0", 2000., None),
        "ohm" | "parallel" => {
            c.parts[1].b = "0".into();
            c.nodes.pop();
            c.probe = "in".into();
            if name == "parallel" {
                c.add("R2", "in", "0", 2000., None)
            }
        }
        "bridge" => {
            c.add_node("ref", -5, -2);
            c.add("R2", "out", "0", 1000., None);
            c.add("R3", "in", "ref", 1000., None);
            c.add("R4", "ref", "0", 1000., None);
            c.add("R5", "out", "ref", 1000., None)
        }
        "rc" | "lowpass" => {
            c.add("C1", "out", "0", 1e-6, None);
            c.span = 0.008;
            if name == "lowpass" {
                c.drive = Drive::Square;
                c.hz = 250.
            }
        }
        "rl" => {
            c.add("L1", "out", "0", 1., None);
            c.span = 0.008
        }
        "rlc" | "bandpass" => {
            c.parts[1].id = "L1".into();
            c.parts[1].value = 0.01;
            c.parts[1].b = "mid".into();
            c.add_node("mid", 0, 5);
            c.add("C1", "mid", "out", 1e-6, None);
            c.add("R1", "out", "0", 40., None);
            c.drive = Drive::Sine;
            c.hz = 1591.55;
            c.span = 0.003
        }
        "highpass" => {
            c.parts[1].id = "C1".into();
            c.parts[1].value = 1e-6;
            c.add("R1", "out", "0", 1000., None);
            c.drive = Drive::Sine
        }
        "fullwave" => {
            c.parts.truncate(1);
            c.add_node("return", 4, -3);
            c.parts[0].b = "return".into();
            c.add("D1", "in", "out", 0.65, None);
            c.add("D2", "return", "out", 0.65, None);
            c.add("D3", "0", "in", 0.65, None);
            c.add("D4", "0", "return", 0.65, None);
            c.add("R1", "out", "0", 1000., None);
            c.drive = Drive::Sine;
        }
        "follower" | "inverting" | "noninverting" => {
            c.parts.truncate(1);
            c.drive = Drive::Sine;
            let (plus, minus) = match name {
                "follower" => ("in", "out"),
                "inverting" => {
                    c.add_node("fb", 0, 0);
                    c.add("R1", "in", "fb", 1000., None);
                    c.add("R2", "out", "fb", 2000., None);
                    ("0", "fb")
                }
                _ => {
                    c.add_node("fb", 0, 0);
                    c.add("R1", "fb", "0", 1000., None);
                    c.add("R2", "out", "fb", 2000., None);
                    ("in", "fb")
                }
            };
            c.add("O1", "out", "0", 0., Some(plus));
            c.parts.last_mut().unwrap().minus = Some(minus.into());
        }
        "rectifier" => {
            c.parts[1].id = "D1".into();
            c.parts[1].value = 0.65;
            c.add("R1", "out", "0", 1000., None);
            c.drive = Drive::Sine
        }
        "led" => c.add("D1", "out", "0", 1.8, None),
        "switch" => {
            c.add_node("gate", -5, -2);
            c.add("V2", "gate", "0", 4., None);
            c.add("M1", "out", "0", 2., Some("gate"));
            c.drive = Drive::Pulse;
            c.hz = 100.;
            c.parts[0].id = "V3".into();
            c.parts[2].id = "V1".into()
        }
        _ => unreachable!(),
    };
    c.validate()?;
    Ok(c)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editable_formats() {
        for name in EXAMPLES {
            let c = example(name).unwrap();
            let text = serde_json::to_string(&c).unwrap();
            serde_json::from_str::<Circuit>(&text)
                .unwrap()
                .validate()
                .unwrap()
        }
        let c = example("divider").unwrap();
        assert_eq!(
            Circuit::spice(&c.netlist().unwrap()).unwrap().parts.len(),
            3
        );
        assert!(Circuit::spice("bad\n.include path\n.end").is_err());
        assert!(number("NaN").is_err());
        assert_eq!(number("1M").unwrap(), 0.001);
    }
}
