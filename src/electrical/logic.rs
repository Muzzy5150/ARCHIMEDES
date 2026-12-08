use super::circuit::ident;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Bit {
    Zero,
    One,
    X,
    Z,
}
impl Bit {
    pub fn digit(self) -> char {
        match self {
            Self::Zero => '0',
            Self::One => '1',
            Self::X => 'X',
            Self::Z => 'Z',
        }
    }
    fn from_bool(v: bool) -> Self {
        if v { Self::One } else { Self::Zero }
    }
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, PartialEq)]
pub enum Gate {
    Not,
    Buf,
    And,
    Or,
    Xor,
    Nand,
    Nor,
    Xnor,
    Mux,
    Dff,
    Dffr,
}
impl Gate {
    pub fn parse(s: &str) -> Result<Self> {
        Ok(match s.to_ascii_uppercase().as_str() {
            "NOT" => Self::Not,
            "BUF" => Self::Buf,
            "AND" => Self::And,
            "OR" => Self::Or,
            "XOR" => Self::Xor,
            "NAND" => Self::Nand,
            "NOR" => Self::Nor,
            "XNOR" => Self::Xnor,
            "MUX" => Self::Mux,
            "DFF" => Self::Dff,
            "DFFR" => Self::Dffr,
            _ => bail!("Unknown logic gate"),
        })
    }
    pub fn arity(self) -> usize {
        match self {
            Self::Buf | Self::Not => 1,
            Self::Mux | Self::Dffr => 3,
            _ => 2,
        }
    }
    fn eval(self, v: &[Bit]) -> Bit {
        use Bit::*;
        let inv = |b| match b {
            One => Zero,
            Zero => One,
            _ => X,
        };
        match self {
            Self::Buf => v[0],
            Self::Not => inv(v[0]),
            Self::Mux => match v[0] {
                Zero => v[1],
                One => v[2],
                _ if v[1] == v[2] => v[1],
                _ => X,
            },
            Self::And | Self::Nand | Self::Or | Self::Nor => {
                let and = matches!(self, Self::And | Self::Nand);
                let dominant = Bit::from_bool(!and);
                let val = if v.contains(&dominant) {
                    dominant
                } else if v.iter().all(|b| matches!(b, Zero | One)) {
                    inv(dominant)
                } else {
                    X
                };
                if matches!(self, Self::Nor | Self::Nand) {
                    inv(val)
                } else {
                    val
                }
            }
            Self::Xor | Self::Xnor => {
                if v.iter().all(|b| matches!(b, Zero | One)) {
                    Bit::from_bool((v[0] != v[1]) ^ (self == Self::Xnor))
                } else {
                    X
                }
            }
            Self::Dff | Self::Dffr => unreachable!(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub out: String,
    pub gate: Gate,
    pub inputs: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Network {
    pub inputs: Vec<String>,
    pub gates: Vec<Link>,
    pub delay: u16,
}
pub type Values = BTreeMap<String, Bit>;
#[derive(Clone, Serialize)]
pub struct Event {
    pub tick: u16,
    pub signals: Values,
}
impl Network {
    pub fn blank() -> Self {
        Self {
            inputs: vec!["A".into(), "B".into(), "C".into()],
            gates: vec![],
            delay: 1,
        }
    }
    pub fn gate(&mut self, out: &str, gate: Gate, args: &[&str]) {
        self.gates.push(Link {
            out: out.into(),
            gate,
            inputs: args.iter().map(|s| s.to_string()).collect(),
        })
    }
    pub fn example(seq: bool) -> Self {
        let mut n = Self::blank();
        if seq {
            n.inputs = vec!["D".into(), "CLK".into()];
            n.gate("Q", Gate::Dff, &["D", "CLK"])
        } else {
            n.gate("P", Gate::Xor, &["A", "B"]);
            n.gate("G", Gate::And, &["A", "B"]);
            n.gate("SUM", Gate::Xor, &["P", "C"]);
            n.gate("H", Gate::And, &["P", "C"]);
            n.gate("CARRY", Gate::Or, &["G", "H"])
        }
        n
    }
    pub fn counter() -> Self {
        let mut n = Self::blank();
        n.inputs = vec!["RST".into(), "CLK".into()];
        n.gate("T0", Gate::Not, &["Q0"]);
        n.gate("T1", Gate::Xor, &["Q0", "Q1"]);
        n.gate("Q0", Gate::Dffr, &["T0", "CLK", "RST"]);
        n.gate("Q1", Gate::Dffr, &["T1", "CLK", "RST"]);
        n
    }
    pub fn register() -> Self {
        let mut n = Self::blank();
        n.inputs = vec!["D0".into(), "D1".into(), "CLK".into()];
        n.gate("Q0", Gate::Dff, &["D0", "CLK"]);
        n.gate("Q1", Gate::Dff, &["D1", "CLK"]);
        n
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.inputs.is_empty()
                && self.inputs.len() <= 4
                && self.gates.len() <= 32
                && (1..=8).contains(&self.delay),
            "Logic size or delay outside limits"
        );
        let mut known = BTreeSet::new();
        for n in self.inputs.iter().chain(self.gates.iter().map(|g| &g.out)) {
            ensure!(
                ident(n) && known.insert(n.clone()),
                "Duplicate or invalid signal"
            )
        }
        for g in &self.gates {
            ensure!(
                g.inputs.len() == g.gate.arity() && g.inputs.iter().all(|n| known.contains(n)),
                "Invalid ports on {}",
                g.out
            )
        }
        let mut done: BTreeSet<_> = self.inputs.iter().cloned().collect();
        done.extend(
            self.gates
                .iter()
                .filter(|g| matches!(g.gate, Gate::Dff | Gate::Dffr))
                .map(|g| g.out.clone()),
        );
        for _ in 0..self.gates.len() {
            for g in &self.gates {
                if g.inputs.iter().all(|s| done.contains(s)) {
                    done.insert(g.out.clone());
                }
            }
        }
        ensure!(
            done.len() == known.len(),
            "Combinational feedback is unsupported"
        );
        Ok(())
    }
    pub fn sim(&self, stimulus: Vec<(u16, Values)>) -> Result<Vec<Event>> {
        self.validate()?;
        let mut values: Values = self
            .inputs
            .iter()
            .chain(self.gates.iter().map(|g| &g.out))
            .map(|n| (n.clone(), Bit::X))
            .collect();
        let mut q: BTreeMap<u16, Values> = BTreeMap::new();
        ensure!(stimulus.len() <= 64, "Stimulus limit");
        for (t, row) in stimulus {
            ensure!(
                t <= 8192 && row.keys().all(|k| self.inputs.contains(k)),
                "Invalid stimulus"
            );
            q.entry(t).or_default().extend(row);
        }
        let mut history = vec![];
        let mut count = 0;
        while let Some((tick, changes)) = q.pop_first() {
            count += changes.len();
            ensure!(count <= 8192, "Digital event budget exhausted");
            let old = values.clone();
            values.extend(changes);
            for g in &self.gates {
                if !history.is_empty() && g.inputs.iter().all(|s| values[s] == old[s]) {
                    continue;
                }
                let v: Vec<_> = g.inputs.iter().map(|s| values[s]).collect();
                let result = if matches!(g.gate, Gate::Dff | Gate::Dffr) {
                    if old[&g.inputs[1]] != Bit::Zero || v[1] != Bit::One {
                        continue;
                    }
                    if g.gate == Gate::Dffr && v[2] != Bit::Zero {
                        if v[2] == Bit::One { Bit::Zero } else { Bit::X }
                    } else if v[0] == Bit::Z {
                        Bit::X
                    } else {
                        v[0]
                    }
                } else {
                    g.gate.eval(&v)
                };
                q.entry(tick.checked_add(self.delay).context("Logic time limit")?)
                    .or_default()
                    .insert(g.out.clone(), result);
            }
            if values != old || history.is_empty() {
                history.push(Event {
                    tick,
                    signals: values.clone(),
                })
            }
        }
        Ok(history)
    }
    pub fn run(&self) -> Result<Vec<Event>> {
        self.validate()?;
        if self.inputs == ["RST", "CLK"] {
            let mut seq = vec![];
            for t in 0..18 {
                seq.push((
                    t * 4 * self.delay,
                    BTreeMap::from([
                        ("RST".into(), Bit::from_bool(t < 2)),
                        ("CLK".into(), Bit::from_bool(t % 2 == 1)),
                    ]),
                ))
            }
            return self.sim(seq);
        }
        let rows = 1usize << self.inputs.len();
        let separation = (self.gates.len() as u16 + 1) * self.delay + 1;
        let stimuli = (0..rows)
            .map(|i| {
                (
                    i as u16 * separation,
                    self.inputs
                        .iter()
                        .enumerate()
                        .map(|(j, n)| {
                            (
                                n.clone(),
                                Bit::from_bool((i >> (self.inputs.len() - 1 - j)) & 1 == 1),
                            )
                        })
                        .collect(),
                )
            })
            .collect();
        self.sim(stimuli)
    }
    pub fn table(&self) -> Result<Vec<Values>> {
        self.validate()?;
        ensure!(
            !self
                .gates
                .iter()
                .any(|g| matches!(g.gate, Gate::Dff | Gate::Dffr)),
            "Sequential circuits use timing diagrams"
        );
        let mut rows = vec![];
        for i in 0..1 << self.inputs.len() {
            let v = self
                .inputs
                .iter()
                .enumerate()
                .map(|(j, n)| {
                    (
                        n.clone(),
                        Bit::from_bool(i >> (self.inputs.len() - 1 - j) & 1 == 1),
                    )
                })
                .collect();
            rows.push(
                self.sim(vec![(0, v)])?
                    .pop()
                    .context("Empty event history")?
                    .signals,
            )
        }
        Ok(rows)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhaustive() {
        for (i, v) in Network::example(false).table().unwrap().iter().enumerate() {
            let ones = i.count_ones();
            assert_eq!(v["SUM"], Bit::from_bool(ones % 2 == 1));
            assert_eq!(v["CARRY"], Bit::from_bool(ones >= 2))
        }
        let d = Network::example(true).run().unwrap();
        assert_eq!(d.last().unwrap().signals["Q"], Bit::One);
        let mut n = Network::blank();
        n.gate("Q", Gate::Not, &["Q"]);
        assert!(n.run().is_err());
        assert_eq!(Gate::And.eval(&[Bit::Z, Bit::Zero]), Bit::Zero);
    }
}
