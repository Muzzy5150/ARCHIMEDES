use super::{Lab, engine::*, qasm};
use anyhow::Result;
use num_complex::Complex64 as C;
use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2};
fn vector(c: &Circuit) -> Vec<C> {
    State::run(c, usize::MAX, 31, Noise::Ideal)
        .unwrap()
        .amplitudes
}
#[test]
fn known_algorithms() -> Result<()> {
    let bell = vector(&preset("bell")?.0);
    assert!((bell[0] - FRAC_1_SQRT_2).norm() < 1e-12 && (bell[3] - bell[0]).norm() < 1e-12);
    assert!((vector(&preset("grover")?.0)[3].norm_sqr() - 1.).abs() < 1e-12);
    for (i, a) in vector(&preset("qft")?.0).iter().enumerate() {
        assert!((*a - C::from_polar(0.5, i as f64 * FRAC_PI_2)).norm() < 1e-12)
    }
    let dj = vector(&preset("deutsch")?.0);
    assert!((dj[3].norm_sqr() + dj[7].norm_sqr() - 1.).abs() < 1e-12);
    for seed in 0..100 {
        let state = State::run(&preset("teleport")?.0, usize::MAX, seed, Noise::Ideal)?;
        let [x, y, z] = state.bloch(2);
        assert!(
            (x - 0.71f64.sin()).abs() < 1e-12
                && y.abs() < 1e-12
                && (z - 0.71f64.cos()).abs() < 1e-12
        );
    }
    let shor = vector(&preset("shor")?.0);
    for i in [2, 3, 8, 9] {
        assert!((shor[i].norm_sqr() - 0.25).abs() < 1e-12)
    }
    Ok(())
}
#[test]
fn all_unitaries_preserve_inner_products() -> Result<()> {
    use Gate::*;
    for gate in [H, X, Y, Z, S, T, Rx, Ry, Rz, P, Cx, Cz, Swap, Ccx] {
        let n = gate.arity();
        let mut columns = vec![];
        for basis in 0..1 << n {
            let mut c = Circuit::empty(n);
            for w in 0..n {
                if basis & (1 << w) != 0 {
                    c.append(X, &[w], 0.)
                }
            }
            c.append(
                gate,
                &(0..n).collect::<Vec<_>>(),
                if gate.angled() { 0.537 } else { 0. },
            );
            columns.push(vector(&c));
        }
        for (i, u) in columns.iter().enumerate() {
            for (j, v) in columns.iter().enumerate() {
                let dot: C = u.iter().zip(v).map(|(a, b)| a.conj() * b).sum();
                assert!((dot - f64::from(i == j)).norm() < 1e-12)
            }
        }
    }
    Ok(())
}
#[test]
fn reproducible_sampling_and_limits() -> Result<()> {
    let (mut c, _) = preset("bell")?;
    c.append(Gate::Measure, &[0], 0.);
    let h = histogram(&c, 3, 42, Noise::Ideal, 2048)?;
    assert_eq!(h, histogram(&c, 3, 42, Noise::Ideal, 2048)?);
    assert!(h[0].abs_diff(1024) < 100 && h[1] + h[2] == 0);
    let mut x = Circuit::empty(1);
    x.append(Gate::X, &[0], 0.);
    assert_eq!(histogram(&x, 1, 0, Noise::Bit(1.), 8)?, [8, 0]);
    assert!(Noise::Phase(f64::NAN).validate().is_err());
    let mut max = Circuit::empty(MAX_QUBITS);
    for _ in 0..MAX_GATES {
        max.append(Gate::H, &[0], 0.)
    }
    let v = vector(&max);
    assert!((v[0].norm() - 1.).abs() < 1e-12);
    assert!(histogram(&max, 256, 1, Noise::Bit(0.2), 4096).is_err());
    max.append(Gate::Z, &[1], 0.);
    assert!(max.validate().is_err());
    assert!(State::zero(MAX_QUBITS + 1, 1).is_err());
    Ok(())
}
#[test]
fn interchange_and_history() -> Result<()> {
    let mut l = Lab::new();
    l.insert("ry 0 0.5")?;
    let expected = l.circuit.clone();
    l.command("undo")?;
    l.command("redo")?;
    assert_eq!(l.circuit, expected);
    l.insert("measure 1")?;
    let text = qasm::export(&l.circuit);
    assert_eq!(qasm::import(&text)?, l.circuit);
    assert!(qasm::import(&(text + "unexpected q[0];")).is_err());
    let t = tempfile::tempdir()?;
    let path = t.path().join("test circuit.json");
    l.command(&format!("save {}", path.display()))?;
    l.command("new 3")?;
    l.command(&format!("load {}", path.display()))?;
    assert_eq!(l.circuit.ops.last().unwrap().gate, Gate::Measure);
    let before = l.circuit.clone();
    assert!(l.insert("cx 0 0").is_err());
    assert_eq!(l.circuit, before);
    Ok(())
}

#[test]
fn observations_keep_source_and_parameters() -> Result<()> {
    let mut lab = Lab::new();
    lab.select("random")?;
    lab.random("measurement")?;
    let sample = lab.observation.clone().unwrap();
    lab.command("seed 17")?;
    assert_eq!(sample["seed"], 7);
    assert_eq!(lab.observation, Some(sample.clone()));
    assert_eq!(sample["origin"], "LOCAL SIMULATION");
    lab.command("seed 7")?;
    lab.random("measurement")?;
    assert_eq!(lab.observation, Some(sample));
    lab.random("os")?;
    let sample = lab.observation.as_ref().unwrap();
    assert!(sample["seed"].is_null());
    assert_eq!(sample["origin"], "OS CRYPTOGRAPHIC RNG");
    lab.random("prng")?;
    assert_eq!(lab.observation.unwrap()["origin"], "CLASSICAL PRNG");
    Ok(())
}

#[test]
fn analytical_wave_models() -> Result<()> {
    let mut lab = Lab::new();
    lab.select("slits")?;
    let intensity = |x| super::view::wave(&lab, x);
    assert!((intensity(0.) - 1.).abs() < 1e-12);
    assert!(intensity(0.5).abs() < 1e-12);
    lab.select("tunnel")?;
    let transmission = |x| super::view::wave(&lab, x);
    assert_eq!(transmission(-1.), 1.);
    assert!((transmission(0.) - 1. / (0.5f64.sqrt().cosh()).powi(2)).abs() < 1e-12);
    assert!(transmission(1.) < transmission(0.));
    Ok(())
}
