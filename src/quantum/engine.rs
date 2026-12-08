use anyhow::{Context, Result, bail, ensure};
use num_complex::Complex64 as C;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_4};

pub const MAX_QUBITS: usize = 10;
pub const MAX_GATES: usize = 256;
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gate {
    X,
    Y,
    Z,
    H,
    S,
    T,
    Rx,
    Ry,
    Rz,
    P,
    Cx,
    Cz,
    Swap,
    Ccx,
    Measure,
}
impl Gate {
    pub fn name(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
            Self::H => "h",
            Self::S => "s",
            Self::T => "t",
            Self::Rx => "rx",
            Self::Ry => "ry",
            Self::Rz => "rz",
            Self::P => "p",
            Self::Cx => "cx",
            Self::Cz => "cz",
            Self::Swap => "swap",
            Self::Ccx => "ccx",
            Self::Measure => "measure",
        }
    }
    pub fn parse(s: &str) -> Result<Self> {
        serde_json::from_value(serde_json::Value::String(
            match s {
                "cnot" => "cx",
                "toffoli" => "ccx",
                "m" => "measure",
                "u1" => "p",
                x => x,
            }
            .into(),
        ))
        .context("Unknown gate")
    }
    pub fn arity(self) -> usize {
        match self {
            Self::Cx | Self::Cz | Self::Swap => 2,
            Self::Ccx => 3,
            _ => 1,
        }
    }
    pub fn angled(self) -> bool {
        matches!(self, Self::Rx | Self::Ry | Self::Rz | Self::P)
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Op {
    pub gate: Gate,
    pub wires: Vec<usize>,
    pub angle: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Circuit {
    pub version: u8,
    pub qubits: usize,
    pub ops: Vec<Op>,
}
impl Circuit {
    pub fn empty(n: usize) -> Self {
        Self {
            version: 1,
            qubits: n,
            ops: vec![],
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1
                && (1..=MAX_QUBITS).contains(&self.qubits)
                && self.ops.len() <= MAX_GATES,
            "Limit: 1–10 qubits and 256 gates, format version 1"
        );
        for op in &self.ops {
            ensure!(
                op.wires.len() == op.gate.arity()
                    && op
                        .wires
                        .iter()
                        .enumerate()
                        .all(|(i, w)| *w < self.qubits && !op.wires[..i].contains(w)),
                "Gate needs distinct in-range wires"
            );
            ensure!(
                op.angle.is_finite() && (op.gate.angled() || op.angle == 0.),
                "Invalid angle"
            );
        }
        Ok(())
    }
    pub fn append(&mut self, g: Gate, w: &[usize], angle: f64) {
        self.ops.push(Op {
            gate: g,
            wires: w.to_vec(),
            angle,
        })
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Noise {
    Ideal,
    Bit(f64),
    Phase(f64),
}
impl Noise {
    pub fn validate(self) -> Result<()> {
        if let Self::Bit(p) | Self::Phase(p) = self {
            ensure!(
                (0.0..=1.0).contains(&p),
                "Noise probability must be in [0,1]"
            )
        }
        Ok(())
    }
}
pub struct State {
    pub amplitudes: Vec<C>,
    pub measured: Vec<Option<bool>>,
    rng: ChaCha8Rng,
}
impl State {
    pub fn zero(n: usize, seed: u64) -> Result<Self> {
        ensure!((1..=MAX_QUBITS).contains(&n), "Invalid qubit count");
        let mut a = vec![C::default(); 1 << n];
        a[0].re = 1.;
        Ok(Self {
            amplitudes: a,
            measured: vec![None; n],
            rng: ChaCha8Rng::seed_from_u64(seed),
        })
    }
    fn matrix(&mut self, wire: usize, controls: usize, m: [C; 4]) {
        let bit = 1 << wire;
        for (base, chunk) in self.amplitudes.chunks_exact_mut(2 * bit).enumerate() {
            for i in 0..bit {
                if (base * 2 * bit + i) & controls != controls {
                    continue;
                }
                let (a, b) = (chunk[i], chunk[i + bit]);
                chunk[i] = m[0] * a + m[1] * b;
                chunk[i + bit] = m[2] * a + m[3] * b;
            }
        }
    }
    fn measure(&mut self, w: usize) {
        let mask = 1 << w;
        let mut weight = [0., 0.];
        for (i, a) in self.amplitudes.iter().enumerate() {
            weight[usize::from(i & mask != 0)] += a.norm_sqr()
        }
        let one = self.rng.r#gen::<f64>() * (weight[0] + weight[1]) >= weight[0];
        let norm = weight[usize::from(one)].sqrt();
        for (i, a) in self.amplitudes.iter_mut().enumerate() {
            if (i & mask != 0) == one {
                *a /= norm
            } else {
                *a = C::default()
            }
        }
        self.measured[w] = Some(one);
    }
    fn apply(&mut self, op: &Op) {
        use Gate::*;
        let g = op.gate;
        let w = &op.wires;
        let z = C::new(0., 0.);
        let u = C::new(1., 0.);
        let i = C::i();
        let phase = |a| C::from_polar(1., a);
        let (s, c) = (op.angle / 2.).sin_cos();
        if g == Measure {
            return self.measure(w[0]);
        }
        if g == Swap {
            let (a, b) = (1 << w[0], 1 << w[1]);
            for j in 0..self.amplitudes.len() {
                if j & a != 0 && j & b == 0 {
                    self.amplitudes.swap(j, j ^ a ^ b)
                }
            }
            return;
        }
        let m = match g {
            X | Cx | Ccx => [z, u, u, z],
            Y => [z, -i, i, z],
            Z | Cz => [u, z, z, -u],
            H => [u, u, u, -u].map(|v| v * FRAC_1_SQRT_2),
            S | T | P => [
                u,
                z,
                z,
                phase(match g {
                    S => FRAC_PI_2,
                    T => FRAC_PI_4,
                    _ => op.angle,
                }),
            ],
            Rx => [u * c, -i * s, -i * s, u * c],
            Ry => [u * c, -u * s, u * s, u * c],
            Rz => [phase(-op.angle / 2.), z, z, phase(op.angle / 2.)],
            Swap | Measure => unreachable!(),
        };
        let (target, controls) = w.split_last().unwrap();
        self.matrix(
            *target,
            controls.iter().fold(0, |mask, k| mask | (1 << k)),
            m,
        )
    }
    pub fn run(c: &Circuit, steps: usize, seed: u64, noise: Noise) -> Result<Self> {
        c.validate()?;
        noise.validate()?;
        let mut s = Self::zero(c.qubits, seed)?;
        for op in c.ops.iter().take(steps) {
            s.apply(op);
            if op.gate != Gate::Measure {
                let (g, p) = match noise {
                    Noise::Ideal => continue,
                    Noise::Bit(p) => (Gate::X, p),
                    Noise::Phase(p) => (Gate::Z, p),
                };
                for &w in &op.wires {
                    if s.rng.gen_bool(p) {
                        s.apply(&Op {
                            gate: g,
                            wires: vec![w],
                            angle: 0.,
                        })
                    }
                }
            }
        }
        Ok(s)
    }
    pub fn bloch(&self, w: usize) -> [f64; 3] {
        let mask = 1 << w;
        let (mut z, mut coherence) = (0., C::default());
        for (i, &a) in self.amplitudes.iter().enumerate() {
            if i & mask == 0 {
                let b = self.amplitudes[i | mask];
                z += a.norm_sqr() - b.norm_sqr();
                coherence += a.conj() * b;
            }
        }
        [2. * coherence.re, 2. * coherence.im, z]
    }
    fn draw(&mut self) -> usize {
        let mut u = self.rng.r#gen::<f64>();
        let mut last = 0;
        for (i, a) in self.amplitudes.iter().enumerate() {
            let p = a.norm_sqr();
            if p > 0. {
                last = i;
                u -= p;
                if u < 0. {
                    return i;
                }
            }
        }
        last
    }
}
pub fn histogram(
    c: &Circuit,
    steps: usize,
    seed: u64,
    noise: Noise,
    shots: usize,
) -> Result<Vec<usize>> {
    c.validate()?;
    ensure!((1..=4096).contains(&shots), "Use 1–4096 shots");
    let steps = steps.min(c.ops.len());
    let multi =
        !matches!(noise, Noise::Ideal) || c.ops[..steps].iter().any(|op| op.gate == Gate::Measure);
    let mut counts = vec![0; 1 << c.qubits];
    if multi {
        ensure!(
            shots * (steps + 1) * counts.len() <= 16_777_216,
            "Trajectory work limit exceeded; reduce shots"
        );
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        for _ in 0..shots {
            let mut s = State::run(c, steps, rng.r#gen(), noise)?;
            counts[s.draw()] += 1
        }
    } else {
        let mut s = State::run(c, steps, seed, noise)?;
        for _ in 0..shots {
            counts[s.draw()] += 1
        }
    }
    Ok(counts)
}
pub fn operation(text: &str) -> Result<Op> {
    let mut parts = text.split_whitespace();
    let gate = Gate::parse(parts.next().context("Missing gate")?)?;
    let args = parts.collect::<Vec<_>>();
    ensure!(
        args.len() == gate.arity() + usize::from(gate.angled()),
        "Use gate WIRE... [angle in radians]"
    );
    let wires = args[..gate.arity()]
        .iter()
        .map(|v| v.parse())
        .collect::<Result<Vec<_>, _>>()?;
    let angle = if gate.angled() {
        args[gate.arity()].parse()?
    } else {
        0.
    };
    Ok(Op { gate, wires, angle })
}
pub fn preset(name: &str) -> Result<(Circuit, &'static str)> {
    use Gate::*;
    let n = match name {
        "bell" | "grover" | "qft" => 2,
        "deutsch" | "teleport" => 3,
        "shor" => 5,
        "circuit" | "bloch" => 1,
        _ => bail!("Unknown circuit"),
    };
    let mut c = Circuit::empty(n);
    let mut add = |g, w: &[usize], a| c.append(g, w, a);
    let info = match name {
        "bell" => {
            add(H, &[0], 0.);
            add(Cx, &[0, 1], 0.);
            "Bell pair · Φ+ = (|00⟩ + |11⟩)/√2. Each reduced qubit is maximally mixed."
        }
        "grover" => {
            for w in 0..2 {
                add(H, &[w], 0.)
            }
            add(Cz, &[0, 1], 0.);
            for w in 0..2 {
                add(H, &[w], 0.);
                add(X, &[w], 0.)
            }
            add(Cz, &[0, 1], 0.);
            for w in 0..2 {
                add(X, &[w], 0.);
                add(H, &[w], 0.)
            }
            "Grover · one oracle query marks 11 among four inputs. Diffusion amplifies it. General query cost O(√N)."
        }
        "deutsch" => {
            add(X, &[2], 0.);
            for w in 0..3 {
                add(H, &[w], 0.)
            }
            add(Cx, &[0, 2], 0.);
            add(Cx, &[1, 2], 0.);
            for w in 0..2 {
                add(H, &[w], 0.)
            }
            "Deutsch–Jozsa · parity oracle f(x)=x₀⊕x₁ is balanced. One query yields nonzero input bits; the promise excludes other functions."
        }
        "qft" => {
            add(X, &[0], 0.);
            add(H, &[1], 0.);
            add(P, &[1], FRAC_PI_4);
            add(Cx, &[0, 1], 0.);
            add(P, &[1], -FRAC_PI_4);
            add(Cx, &[0, 1], 0.);
            add(P, &[0], FRAC_PI_4);
            add(H, &[0], 0.);
            add(Swap, &[0, 1], 0.);
            "QFT · transform |01⟩ into equal magnitudes and successive quarter-turn phases. Exact n-wire circuit uses O(n²) gates."
        }
        "teleport" => {
            add(Ry, &[0], 0.71);
            add(H, &[1], 0.);
            add(Cx, &[1, 2], 0.);
            add(Cx, &[0, 1], 0.);
            add(H, &[0], 0.);
            add(Measure, &[0], 0.);
            add(Measure, &[1], 0.);
            add(Cx, &[1, 2], 0.);
            add(Cz, &[0, 2], 0.);
            "Teleportation · receiver q2 recovers Ry(0.71)|0⟩. Collapsed control wires encode the two classical correction bits."
        }
        "shor" => {
            add(X, &[1], 0.);
            add(H, &[0], 0.);
            for (a, b) in [(1, 3), (2, 4)] {
                add(Cx, &[b, a], 0.);
                add(Ccx, &[0, a, b], 0.);
                add(Cx, &[b, a], 0.)
            }
            add(H, &[0], 0.);
            "Order finding · N=15, a=4. Controlled two-bit rotation implements ×4 mod 15. Phase ½ gives r=2; gcd(4±1,15)=3,5. Compiled one-bit demonstration."
        }
        "bloch" => {
            add(Ry, &[0], 1.15);
            add(Rz, &[0], 0.7);
            "Bloch coordinates · x+iy=2ρ₁₀, z=ρ₀₀−ρ₁₁. A shorter vector denotes a mixed reduced state."
        }
        _ => "Circuit editor · select a wire and insert gates. The register begins in |0…0⟩.",
    };
    Ok((c, info))
}
