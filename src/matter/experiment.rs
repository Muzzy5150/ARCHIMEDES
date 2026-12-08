// Bounded independent trajectories with explicit model units.
use super::plate::ball;
use crate::visual::{
    math::V,
    mesh::{BLUE, BRASS, Mesh, OLIVE, Scene},
};
use anyhow::{Result, bail, ensure};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
#[derive(Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub kind: String,
    pub step: u32,
    pub seed: u64,
    pub count: usize,
    pub scale: f64,
}
pub struct Frame {
    pub report: Value,
    positions: Vec<V>,
    extent: f64,
    pub readout: Vec<String>,
}
impl Experiment {
    pub fn new(kind: &str) -> Self {
        Self {
            kind: kind.into(),
            step: 0,
            seed: 17,
            count: 32,
            scale: match kind {
                "thermo" => 300.,
                "nuclear" => 10.,
                _ => 0.5,
            },
        }
    }
    pub fn evaluate(&self) -> Result<Frame> {
        ensure!(
            self.step <= 4096 && (2..=64).contains(&self.count),
            "Maximum 4096 steps and 64 particles"
        );
        let mut rng = ChaCha8Rng::seed_from_u64(self.seed);
        match self.kind.as_str() {
            "dynamics" => {
                let dt = self.scale;
                ensure!((0.01..=2.).contains(&dt), "Time step requires 0.01–2 fs");
                // Two equal masses. The relative displacement obeys μu'' = -ku.
                let k = 1.;
                let mu = 6.;
                let conv = 0.009648533215665328;
                let acc = |u: f64| -conv * k * u / mu;
                let mut u = 0.2;
                let mut v = 0.;
                for _ in 0..self.step {
                    v += 0.5 * dt * acc(u);
                    u += v * dt;
                    v += 0.5 * dt * acc(u);
                }
                let ke = 0.5 * mu * v * v / conv;
                let pe = 0.5 * k * u * u;
                let energy = ke + pe;
                let time = dt * f64::from(self.step);
                let analytic = 0.2 * (time * (k * conv / mu).sqrt()).cos();
                let x = (1.5 + u) * 0.5;
                Ok(Frame {
                    report: json!({"model":"velocity Verlet 1.0","classification":"NUMERICAL SIMULATION","particle_mass_u":12,"rest_length_angstrom":1.5,"k_eV_per_angstrom2":k,"time_fs":time,"step_fs":dt,"displacement_angstrom":u,"analytical_angstrom":analytic,"kinetic_eV":ke,"potential_eV":pe,"total_eV":energy,"drift_eV":energy-0.02}),
                    positions: vec![V(-x, 0., 0.), V(x, 0., 0.)],
                    extent: 1.5,
                    readout: vec![
                        format!("t = {time:.2} fs"),
                        format!("r = {:.5} Å", 2. * x),
                        format!("K = {ke:.6} eV"),
                        format!("U = {pe:.6} eV"),
                        format!("ΔE = {:.2e} eV", energy - 0.02),
                        "Two 12 u masses".into(),
                        "Velocity Verlet".into(),
                    ],
                })
            }
            "thermo" => {
                let temp = self.scale;
                ensure!(
                    (1.0..=3000.).contains(&temp),
                    "Temperature requires 1–3000 K"
                );
                let kb = 1.380649e-23;
                let mass = 39.948 * 1.66053906660e-27;
                let length = 10.;
                let time = self.step as f64 * 0.1;
                let sigma = (kb * temp / mass).sqrt();
                let mut energy = 0.;
                let mut pos = Vec::new();
                let mut speeds = vec![];
                for _ in 0..self.count {
                    let mut component = || {
                        let v = sigma
                            * (-2. * (1. - rng.r#gen::<f64>()).ln()).sqrt()
                            * (std::f64::consts::TAU * rng.r#gen::<f64>()).cos();
                        let start = length * rng.r#gen::<f64>();
                        let s = (start + v * time * 0.001).rem_euclid(2. * length);
                        (length - (s - length).abs(), v)
                    };
                    let (x, vx) = component();
                    let (y, vy) = component();
                    let (z, vz) = component();
                    let v2 = vx * vx + vy * vy + vz * vz;
                    energy += 0.5 * mass * v2;
                    speeds.push(v2.sqrt());
                    pos.push(V(x, y, z));
                }
                let n = self.count as f64;
                let measured = 2. * energy / (3. * n * kb);
                let pressure = n * kb * temp / 1e-24;
                Ok(Frame {
                    report: json!({"model":"ideal noninteracting particles, specular walls, v1","classification":"NUMERICAL SIMULATION","box_nm":length,"volume_m3":1e-24,"mass_kg":mass,"seed":self.seed,"count":self.count,"target_K":temp,"kinetic_temperature_K":measured,"ideal_pressure_Pa":pressure,"kinetic_J":energy,"time_ps":time,"speeds_m_per_s":speeds}),
                    positions: pos,
                    extent: length,
                    readout: vec![
                        format!("N = {}", self.count),
                        format!("t = {time:.2} ps"),
                        format!("Setpoint {temp:.1} K"),
                        format!("Kinetic  {measured:.1} K"),
                        format!("Ideal P {pressure:.0} Pa"),
                        "10 nm reflecting cube".into(),
                        "Maxwell initial speeds".into(),
                    ],
                })
            }
            "nuclear" => {
                let half = self.scale;
                ensure!(
                    (0.1..=10000.).contains(&half),
                    "Half-life requires 0.1–10000 s"
                );
                let t = f64::from(self.step) * 0.1;
                let rate = std::f64::consts::LN_2 / half;
                let mut pos = vec![];
                for i in 0..self.count {
                    let lifetime = -(1. - rng.r#gen::<f64>()).ln() / rate;
                    if lifetime > t {
                        pos.push(V((i % 4) as f64, ((i / 4) % 4) as f64, (i / 16) as f64));
                    }
                }
                let expected = self.count as f64 * (-rate * t).exp();
                Ok(Frame {
                    report: json!({"model":"independent exponential lifetimes v1","classification":"NUMERICAL SIMULATION","time_s":t,"half_life_s":half,"seed":self.seed,"initial":self.count,"remaining":pos.len(),"expected":expected,"expected_activity_Bq":expected*rate}),
                    extent: 4.,
                    readout: vec![
                        format!("t = {t:.1} s"),
                        format!("t½ = {half:.1} s"),
                        format!("Remaining  {}", pos.len()),
                        format!("Expectation {expected:.2}"),
                        format!("Activity {:.3} Bq", expected * rate),
                        "Independent lifetimes".into(),
                        "Positions schematic".into(),
                    ],
                    positions: pos,
                })
            }
            _ => bail!("Unknown particle simulation"),
        }
    }
    pub fn draw(&self, s: &mut Scene) -> Result<String> {
        let frame = self.evaluate()?;
        if self.kind == "dynamics" {
            s.add("Harmonic bond", Mesh::curve(frame.positions.clone()), BRASS);
        } else {
            let l = frame.extent;
            for i in 0..8 {
                let corner =
                    |k: usize| V((k & 1) as f64, ((k >> 1) & 1) as f64, ((k >> 2) & 1) as f64) * l;
                for axis in [1, 2, 4] {
                    if i & axis == 0 {
                        s.add(
                            "Boundary",
                            Mesh::curve(vec![corner(i), corner(i | axis)]),
                            OLIVE,
                        );
                    }
                }
            }
        }
        for (i, p) in frame.positions.iter().enumerate() {
            ball(
                s,
                &format!("Site {}", i + 1),
                *p,
                frame.extent * 0.035,
                BLUE,
            );
        }
        Ok(format!(
            "NUMERICAL SIMULATION   ·   {}   ·   Space run/pause   . step   0 reset",
            frame.readout.join("  ·  ")
        ))
    }
}
