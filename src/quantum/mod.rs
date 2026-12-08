pub mod engine;
pub mod qasm;
use crate::geometry::{atomic, read_limited};
use anyhow::{Context, Result, bail, ensure};
use engine::{Circuit, Gate, Noise, State, histogram, operation, preset};
use rand::{RngCore, SeedableRng};
use std::{collections::VecDeque, path::Path};

pub struct Lab {
    pub circuit: Circuit,
    pub state: State,
    pub step: usize,
    pub wire: usize,
    pub seed: u64,
    pub noise: Noise,
    pub shots: usize,
    pub counts: Vec<usize>,
    pub view: String,
    pub title: String,
    pub info: String,
    pub rotation: f64,
    pub parameter: f64,
    pub output: String,
    pub observation: Option<serde_json::Value>,
    undo: VecDeque<Circuit>,
    redo: Vec<Circuit>,
}
impl Lab {
    pub fn new() -> Self {
        let (c, i) = preset("bell").unwrap();
        let step = c.ops.len();
        Self {
            state: State::run(&c, step, 7, Noise::Ideal).unwrap(),
            circuit: c,
            step,
            wire: 0,
            seed: 7,
            noise: Noise::Ideal,
            shots: 256,
            counts: vec![],
            view: "circuit".into(),
            title: "Bell pair".into(),
            info: i.into(),
            rotation: 0.55,
            parameter: 1.,
            output: String::new(),
            observation: None,
            undo: VecDeque::new(),
            redo: vec![],
        }
    }
    pub fn refresh(&mut self) -> Result<()> {
        self.step = self.step.min(self.circuit.ops.len());
        self.wire = self.wire.min(self.circuit.qubits - 1);
        self.state = State::run(&self.circuit, self.step, self.seed, self.noise)?;
        self.counts.clear();
        Ok(())
    }
    fn replace(&mut self, c: Circuit) -> Result<()> {
        c.validate()?;
        if self.undo.len() == 32 {
            self.undo.pop_front();
        }
        self.undo.push_back(std::mem::replace(&mut self.circuit, c));
        self.redo.clear();
        self.step = self.circuit.ops.len();
        self.title = "Circuit study".into();
        self.info="Coordinate q0 is the least significant bit. Select a wire, then insert a gate at the highlighted boundary.".into();
        self.refresh()
    }
    pub fn select(&mut self, name: &str) -> Result<()> {
        if ["random", "crypto", "hardware", "slits", "tunnel"].contains(&name) {
            self.view = name.into();
            self.output.clear();
            self.observation = None;
            return Ok(());
        }
        let (c, info) = preset(name)?;
        self.replace(c)?;
        self.title = name.to_uppercase();
        self.info = info.into();
        self.view = if name == "bloch" { "bloch" } else { "circuit" }.into();
        Ok(())
    }
    pub fn load_study(&mut self, c: Circuit, name: &str) -> Result<()> {
        self.replace(c)?;
        self.title = name.into();
        self.info = science::STUDIES
            .iter()
            .find(|v| v.0 == name)
            .map_or("", |v| v.2)
            .into();
        Ok(())
    }
    pub fn move_step(&mut self, by: isize) -> Result<()> {
        self.step = self
            .step
            .saturating_add_signed(by)
            .min(self.circuit.ops.len());
        self.refresh()
    }
    pub fn sample(&mut self) -> Result<()> {
        self.counts = histogram(&self.circuit, self.step, self.seed, self.noise, self.shots)?;
        Ok(())
    }
    pub fn insert(&mut self, s: &str) -> Result<()> {
        let mut c = self.circuit.clone();
        c.ops.insert(self.step, operation(s)?);
        let at = self.step + 1;
        self.replace(c)?;
        self.step = at;
        self.refresh()
    }
    pub fn random(&mut self, mode: &str) -> Result<()> {
        let result = match mode {
            "os" => {
                let mut b = [0; 8];
                rand::rngs::OsRng.try_fill_bytes(&mut b)?;
                u64::from_le_bytes(b)
            }
            "prng" => rand_chacha::ChaCha8Rng::seed_from_u64(self.seed).next_u64(),
            "measurement" => {
                let mut c = Circuit::empty(1);
                c.append(Gate::H, &[0], 0.);
                c.append(Gate::Measure, &[0], 0.);
                let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(self.seed);
                let mut value = 0;
                for _ in 0..64 {
                    value = (value << 1)
                        | u64::from(
                            State::run(&c, 2, rng.next_u64(), Noise::Ideal)?.measured[0]
                                == Some(true),
                        )
                }
                value
            }
            _ => bail!("Choose os, prng or measurement"),
        };
        self.output = format!(
            "{}\n\n{result:016X}\n\n{}",
            match mode {
                "os" => "OPERATING-SYSTEM CRYPTOGRAPHIC RNG",
                "prng" => "CLASSICAL PSEUDORANDOM · ChaCha8",
                _ => "LOCAL SIMULATION · 64 Hadamard measurements",
            },
            if mode == "os" {
                "Fresh OS entropy"
            } else {
                "Reproducible with the current seed"
            }
        );
        self.observation = Some(serde_json::json!({
            "origin": match mode { "os" => "OS CRYPTOGRAPHIC RNG", "prng" => "CLASSICAL PRNG", _ => "LOCAL SIMULATION" },
            "source": mode, "engine": if mode == "measurement" { "archimedes-statevector-v1" } else if mode == "os" { "OsRng" } else { "ChaCha8Rng" },
            "seed": (mode != "os").then_some(self.seed), "sample_hex": format!("{result:016X}")
        }));
        Ok(())
    }
    pub fn command(&mut self, s: &str) -> Result<()> {
        let (cmd, arg) = s.split_once(' ').unwrap_or((s, ""));
        match cmd {
            "gate" => self.insert(arg)?,
            "new" => self.replace(Circuit::empty(arg.parse()?))?,
            "delete" => {
                ensure!(self.step > 0, "Cursor is before the first gate");
                let mut c = self.circuit.clone();
                let at = self.step - 1;
                c.ops.remove(at);
                self.replace(c)?;
                self.step = at;
                self.refresh()?
            }
            "undo" | "redo" => {
                let c = if cmd == "undo" {
                    self.undo.pop_back()
                } else {
                    self.redo.pop()
                }
                .context("No edit available")?;
                let old = std::mem::replace(&mut self.circuit, c);
                if cmd == "undo" {
                    self.redo.push(old)
                } else {
                    self.undo.push_back(old)
                }
                self.step = self.circuit.ops.len();
                self.info = "Restored circuit revision".into();
                self.refresh()?
            }
            "seed" => {
                self.seed = arg.parse()?;
                self.refresh()?
            }
            "shots" => {
                let n = arg.parse()?;
                ensure!((1..=4096).contains(&n), "1–4096 shots");
                let counts = histogram(&self.circuit, self.step, self.seed, self.noise, n)?;
                self.shots = n;
                self.counts = counts
            }
            "noise" => {
                let noise = if arg == "ideal" {
                    Noise::Ideal
                } else {
                    let (kind, p) = arg.split_once(' ').context("noise bit|phase probability")?;
                    match kind {
                        "bit" => Noise::Bit(p.parse()?),
                        "phase" => Noise::Phase(p.parse()?),
                        _ => bail!("Unknown noise channel"),
                    }
                };
                noise.validate()?;
                self.noise = noise;
                self.refresh()?
            }
            "save" => atomic(Path::new(arg), &serde_json::to_vec_pretty(&self.circuit)?)?,
            "load" => self.replace(serde_json::from_slice(&read_limited(
                Path::new(arg),
                262144,
            )?)?)?,
            "export" => atomic(Path::new(arg), qasm::export(&self.circuit).as_bytes())?,
            "import" => self.replace(qasm::import(std::str::from_utf8(&read_limited(
                Path::new(arg),
                262144,
            )?)?)?)?,
            "sample" => self.sample()?,
            "run" => {
                self.step = self.circuit.ops.len();
                self.refresh()?;
                self.sample()?
            }
            "reset" => {
                self.step = 0;
                self.refresh()?
            }
            "random" => self.random(arg)?,
            "experiment" => self.select(arg)?,
            "sphere" => self.view = "bloch".into(),
            "wires" => self.view = "circuit".into(),
            _ => bail!("Unknown quantum command; press F1 for controls"),
        };
        Ok(())
    }
    pub fn record(&self) -> serde_json::Value {
        serde_json::json!({"origin":"LOCAL SIMULATION","engine":"archimedes-statevector-v1","circuit":self.circuit,"qubit_order":"q0 least significant","steps":self.step,"seed":self.seed,"noise":self.noise,"amplitudes":self.state.amplitudes.iter().map(|a|[a.re,a.im]).collect::<Vec<_>>(),"measurement_register":self.state.measured,"shots":self.counts.iter().sum::<usize>(),"counts":self.counts})
    }
}
pub mod control;
pub mod information;
pub mod provider;
pub mod science;
#[cfg(test)]
mod tests;
pub mod view;
