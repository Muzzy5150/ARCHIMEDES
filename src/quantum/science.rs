//! Measurement-domain statistics and small, analytically soluble reference experiments.
use super::engine::{Circuit, Gate, Noise, State, histogram, preset};
use anyhow::{Result, bail, ensure};
use serde_json::{Value, json};

pub const STUDIES: &[(&str, &str, &str)] = &[
    (
        "hadamard",
        "Single-qubit readout",
        "H|0⟩ gives equal Z-basis probabilities.",
    ),
    (
        "bell",
        "Bell correlations",
        "Only 00 and 11 occur ideally. Z populations alone cannot distinguish a coherent pair from a mixture.",
    ),
    (
        "ghz",
        "Three-qubit GHZ",
        "000 and 111 each have probability ½ in Z.",
    ),
    (
        "teleportation",
        "Coherent teleportation",
        "Deferred measurement and coherent corrections transfer Ry(0.71)|0⟩ to q2. Its Z=1 probability is sin²(0.355).",
    ),
    (
        "grover",
        "Marked-item search",
        "One phase query and diffusion put the two-wire register in 11.",
    ),
    (
        "qft",
        "Fourier phases",
        "The transform of |01⟩ has four equal Z populations with different phases.",
    ),
    (
        "basis-x",
        "Bell pair in the X basis",
        "Apply H to both wires before readout. XX parity is +1 for Φ+. Joint XX and ZZ correlations constrain a separable-state witness.",
    ),
    (
        "interference",
        "Single-wire interference",
        "H, Z, H changes constructive interference from the 0 port to the 1 port.",
    ),
    (
        "readout",
        "Zero-state readout",
        "A zero preparation gives the combined preparation/readout error frequency. A single run cannot separate the two mechanisms.",
    ),
    (
        "syndrome",
        "Bit-flip detection",
        "Encode |1⟩ as 111, inject X on q1, and read adjacent parities on q3 and q4. Both syndromes equal one.",
    ),
    (
        "repetition",
        "Bit-flip correction",
        "A three-wire repetition code with one injected bit flip restores the encoded logical bit after decoding and majority correction.",
    ),
    (
        "basis-y",
        "Bell pair in the Y basis",
        "S† then H on both wires measures YY. Φ+ has odd parity.",
    ),
];
pub fn study(name: &str) -> Result<Circuit> {
    use Gate::*;
    if matches!(name, "bell" | "grover" | "qft") {
        return Ok(preset(name)?.0);
    }
    let n = match name {
        "ghz" | "teleportation" | "repetition" => 3,
        "basis-x" | "basis-y" => 2,
        "syndrome" => 5,
        "hadamard" | "interference" | "readout" => 1,
        _ => bail!("Unknown hardware study"),
    };
    let mut c = Circuit::empty(n);
    let mut gate = |g, w: &[usize]| c.append(g, w, 0.);
    match name {
        "ghz" => {
            gate(H, &[0]);
            gate(Cx, &[0, 1]);
            gate(Cx, &[1, 2])
        }
        "basis-x" | "basis-y" => {
            gate(H, &[0]);
            gate(Cx, &[0, 1]);
            for w in 0..2 {
                if name == "basis-y" {
                    for _ in 0..3 {
                        gate(S, &[w])
                    }
                }
                gate(H, &[w]);
            }
        }
        "teleportation" => {
            let mut c = preset("teleport")?.0;
            c.ops.retain(|op| op.gate != Measure);
            return Ok(c);
        }
        "syndrome" | "repetition" => {
            gate(X, &[0]);
            gate(Cx, &[0, 1]);
            gate(Cx, &[0, 2]);
            gate(X, &[1]);
            if n == 5 {
                for (a, b) in [(0, 3), (1, 3), (1, 4), (2, 4)] {
                    gate(Cx, &[a, b]);
                }
            } else {
                gate(Cx, &[0, 1]);
                gate(Cx, &[0, 2]);
                gate(Ccx, &[1, 2, 0]);
            }
        }
        "hadamard" => gate(H, &[0]),
        "interference" => {
            gate(H, &[0]);
            gate(Z, &[0]);
            gate(H, &[0]);
        }
        "readout" => {}
        _ => unreachable!(),
    }
    Ok(c)
}
pub fn compare(c: &Circuit, shots: usize, noise: Noise, observed: Option<&Value>) -> Result<Value> {
    ensure!((1..=4096).contains(&shots), "Invalid sample size");
    let mut unitary = c.clone();
    while unitary
        .ops
        .last()
        .is_some_and(|op| op.gate == Gate::Measure)
    {
        unitary.ops.pop();
    }
    let seed = 7;
    let sampled = histogram(&unitary, unitary.ops.len(), seed, Noise::Ideal, shots)?;
    let exact = unitary.ops.iter().all(|o| o.gate != Gate::Measure);
    let ideal: Vec<f64> = if exact {
        State::run(&unitary, unitary.ops.len(), seed, Noise::Ideal)?
            .amplitudes
            .iter()
            .map(|v| v.norm_sqr())
            .collect()
    } else {
        sampled.iter().map(|v| *v as f64 / shots as f64).collect()
    };
    let noisy = histogram(&unitary, unitary.ops.len(), seed, noise, shots)?;
    let mut reply = json!({"ideal_probability_method":if exact{"Born probabilities"}else{"seeded trajectories with intermediate readout"},"ideal_probability":ideal,"ideal_counts":sampled,"noisy_counts":noisy,"noise":noise,"seed":seed,"shots":shots,"physical_counts":null,"basis":"terminal computational basis (q0 is least significant)"});
    if let Some(counts) = observed {
        let mut bins = vec![0u64; ideal.len()];
        for (k, v) in counts
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("Invalid counts"))?
        {
            ensure!(
                k.len() == c.qubits && k.bytes().all(|x| matches!(x, b'0' | b'1')),
                "Invalid measurement label"
            );
            let count = v
                .as_u64()
                .filter(|&x| x <= shots as u64)
                .ok_or_else(|| anyhow::anyhow!("Invalid count"))?;
            bins[usize::from_str_radix(k, 2)?] = count;
        }
        ensure!(
            bins.iter().sum::<u64>() == shots as u64,
            "Shot total differs from receipt"
        );
        let p: Vec<_> = bins.iter().map(|&v| v as f64 / shots as f64).collect();
        let distances = |reference: &[f64]| {
            json!({"total_variation":0.5*p.iter().zip(reference).map(|(a,b)|(a-b).abs()).sum::<f64>(),
 "hellinger":(0.5*p.iter().zip(reference).map(|(a,b)|(a.sqrt()-b.sqrt()).powi(2)).sum::<f64>()).sqrt()})
        };
        let noisy_p: Vec<_> = noisy.iter().map(|&v| v as f64 / shots as f64).collect();
        reply["physical_counts"] = json!(bins);
        reply["physical_probability"] = json!(p);
        reply["physical_vs_ideal"] = distances(&ideal);
        reply["physical_vs_noisy_sample"] = distances(&noisy_p);
        reply["wilson95_marginal"] = json!(p.iter().map(|&v| wilson(v, shots)).collect::<Vec<_>>());
        reply["parity_expectation"] = json!(
            p.iter()
                .enumerate()
                .map(|(i, v)| if i.count_ones() % 2 == 0 { *v } else { -*v })
                .sum::<f64>()
        );
    }
    Ok(reply)
}
fn wilson(p: f64, n: usize) -> [f64; 2] {
    let n = n as f64;
    let z = 1.959963984540054;
    let d = 1. + z * z / n;
    let m = (p + z * z / (2. * n)) / d;
    let h = z / d * (p * (1. - p) / n + z * z / (4. * n * n)).sqrt();
    [(m - h).max(0.), (m + h).min(1.)]
}
pub fn randomness(bits: &[Value]) -> Result<Value> {
    ensure!(
        !bits.is_empty() && bits.len() <= 4096,
        "Invalid ordered sample length"
    );
    let x: Vec<_> = bits
        .iter()
        .map(|v| match v.as_str() {
            Some("0") => Ok(0.),
            Some("1") => Ok(1.),
            _ => bail!("Invalid shot bit"),
        })
        .collect::<Result<_>>()?;
    let p = x.iter().sum::<f64>() / x.len() as f64;
    let denom = x.iter().map(|v| (v - p).powi(2)).sum::<f64>();
    let lag =
        (denom > 0.).then(|| x.windows(2).map(|w| (w[0] - p) * (w[1] - p)).sum::<f64>() / denom);
    let entropy = [p, 1. - p]
        .iter()
        .filter(|&&v| v > 0.)
        .map(|v| -v * v.log2())
        .sum::<f64>();
    Ok(
        json!({"one_frequency":p,"bias":p-0.5,"runs":1+x.windows(2).filter(|w|w[0]!=w[1]).count(),"lag1_sample_autocorrelation":lag,"iid_plugin_shannon_bits":entropy,"assumption":"stationary independent Bernoulli trials; descriptive only"}),
    )
}
pub fn tomography(x: f64, y: f64, z: f64) -> Result<Value> {
    let norm = x * x + y * y + z * z;
    ensure!(
        norm.is_finite() && norm <= 1. + 1e-12,
        "Expectations must specify a physical single-qubit state"
    );
    Ok(
        json!({"origin":"ANALYTICAL RECONSTRUCTION","bloch":[x,y,z],"density_matrix_re_im":[[[(1.+z)/2.,0.],[x/2.,-y/2.]],[[x/2.,y/2.],[(1.-z)/2.,0.]]],"purity":(1.+norm)/2.}),
    )
}
/// Finite-shot Pauli tomography. Project the empirical vector onto the physical Bloch ball.
pub fn reconstruct(counts: [(u32, u32); 3]) -> Result<Value> {
    let mut raw = [0.; 3];
    let mut intervals = Vec::new();
    for (i, (zero, one)) in counts.into_iter().enumerate() {
        let n = u64::from(zero) + u64::from(one);
        ensure!(
            (1..=1_000_000).contains(&n),
            "Each basis needs 1–1000000 samples"
        );
        let p = f64::from(zero) / n as f64;
        raw[i] = 2. * p - 1.;
        intervals.push(wilson(p, n as usize).map(|x| 2. * x - 1.));
    }
    let len = raw.iter().map(|x| x * x).sum::<f64>().sqrt().max(1.);
    let mut r = tomography(raw[0] / len, raw[1] / len, raw[2] / len)?;
    r["raw_expectations"] = json!(raw);
    r["marginal_wilson95"] = json!(intervals);
    r["basis_counts_zero_one"] = json!(counts);
    r["fit"] =
        json!("unweighted Euclidean projection onto the Bloch ball; independent X,Y,Z ensembles");
    Ok(r)
}
pub fn relaxation(t: f64, t1: f64, t2: f64) -> Result<Value> {
    ensure!(
        t.is_finite()
            && t >= 0.
            && t1.is_finite()
            && t1 > 0.
            && t2.is_finite()
            && t2 > 0.
            && t2 * 0.5 <= t1,
        "Use nonnegative time and 0 < T2 ≤ 2 T1"
    );
    let mut r = tomography((-t / t2).exp(), 0., -(-t / t1).exp_m1())?;
    r["initial_state"] = json!("|+>");
    r["model"] = json!("zero-temperature relaxation and independent exponential dephasing");
    r["time_us"] = json!(t);
    r["t1_us"] = json!(t1);
    r["t2_us"] = json!(t2);
    Ok(r)
}
pub fn variational(theta: f64, hop: f64, bias: f64) -> Result<Value> {
    ensure!(
        theta.is_finite()
            && theta.abs() <= 360.
            && hop.is_finite()
            && (0.0..=10.).contains(&hop)
            && bias.is_finite()
            && bias.abs() <= 10.,
        "Use θ within ±360°, coupling 0–10 eV and bias within ±10 eV"
    );
    let mut c = Circuit::empty(1);
    c.append(Gate::Ry, &[0], theta.to_radians());
    let [x, _, z] = State::run(&c, 1, 7, Noise::Ideal)?.bloch(0);
    Ok(
        json!({"origin":"LOCAL SIMULATION","model":"illustrative one-electron two-orbital Hamiltonian","hamiltonian_eV":[[-1.,-hop],[-hop,-1.+bias]],"theta_degrees":theta,"expectation_eV":-1.+bias*(1.-z)/2.-hop*x,"ground_eV":-1.+bias/2.-hop.hypot(bias/2.),"optimal_theta_degrees":(2.*hop).atan2(bias).to_degrees(),"circuit":c,"assumptions":"orthonormal localized orbitals; chosen matrix elements; no nuclear repulsion or ab initio integrals"}),
    )
}
pub fn witness(zz: &Value, xx: &Value) -> Result<Value> {
    for (r, kind) in [(zz, "bell"), (xx, "basis-x")] {
        let c: Circuit = serde_json::from_value(r["preparation"]["circuit"].clone())?;
        ensure!(
            c == study(kind)? && r["origin"] == "PHYSICAL QUANTUM HARDWARE",
            "Requires a verified Bell Z receipt followed by a Bell X receipt"
        );
    }
    ensure!(
        zz["backend"] == xx["backend"]
            && zz["instance"] == xx["instance"]
            && zz["job"] != xx["job"],
        "Use two distinct jobs on the same backend and instance"
    );
    let lower = |r: &Value| -> Result<f64> {
        let e = r["comparison"]["parity_expectation"]
            .as_f64()
            .ok_or_else(|| anyhow::anyhow!("Parity unavailable"))?;
        let n = r["comparison"]["shots"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or_else(|| anyhow::anyhow!("Shots unavailable"))?;
        Ok((e - (2. * 40_f64.ln() / n as f64).sqrt()).max(-1.))
    };
    let l = (lower(zz)? + lower(xx)?) * 0.5;
    Ok(
        json!({"phi_plus_overlap_lower95":l.max(0.),"separability_threshold":0.5,"witness_exceeds_threshold":l>0.5,"jobs":[zz["job"],xx["job"]],"assumptions":"fixed preparation across independent shots and calibrated local X and Z measurements; simultaneous one-sided Hoeffding bounds"}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distributions_and_mixed_states() -> Result<()> {
        for &(k, _, _) in STUDIES {
            study(k)?.validate()?;
        }
        let c = study("bell")?;
        let s = compare(&c, 64, Noise::Bit(0.02), Some(&json!({"00":32,"11":32})))?;
        assert!(s["physical_vs_ideal"]["hellinger"].as_f64().unwrap() < 1e-14);
        assert!(compare(&c, 64, Noise::Ideal, Some(&json!({"1":64}))).is_err());
        assert_eq!(tomography(0., 0., 0.)?["purity"], 0.5);
        assert!(tomography(1., 1., 1.).is_err());
        assert_eq!(
            randomness(&[json!("1"), json!("0"), json!("1")])?["runs"],
            3
        );
        Ok(())
    }
}
