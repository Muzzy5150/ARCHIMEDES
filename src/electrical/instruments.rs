use super::solver::Trace;
use anyhow::{Result, ensure};
use num_complex::Complex64 as Z;
use serde::Serialize;
#[derive(Clone, Serialize)]
pub struct Reading {
    pub min_v: f64,
    pub max_v: f64,
    pub peak_to_peak_v: f64,
    pub rms_v: f64,
    pub mean_v: f64,
    pub period_s: Option<f64>,
    pub frequency_hz: Option<f64>,
}
pub fn edges(t: &Trace, signal: &[f64], level: f64, rising: bool) -> Vec<f64> {
    signal
        .windows(2)
        .enumerate()
        .filter_map(|(i, v)| {
            let cross = if rising {
                v[0] < level && v[1] >= level
            } else {
                v[0] > level && v[1] <= level
            };
            cross.then(|| {
                t.time_s[i] + (level - v[0]) / (v[1] - v[0]) * (t.time_s[i + 1] - t.time_s[i])
            })
        })
        .collect()
}
pub fn read(t: &Trace, signal: &[f64]) -> Reading {
    let n = signal.len() as f64;
    let lo = signal.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = signal.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let times = edges(t, signal, (hi + lo) * 0.5, true);
    let period =
        (times.len() >= 2).then(|| (times[times.len() - 1] - times[0]) / (times.len() - 1) as f64);
    Reading {
        min_v: lo,
        max_v: hi,
        peak_to_peak_v: hi - lo,
        rms_v: (signal.iter().map(|x| x * x).sum::<f64>() / n).sqrt(),
        mean_v: signal.iter().sum::<f64>() / n,
        period_s: period,
        frequency_hz: period.map(|v| 1. / v),
    }
}
pub fn phase_lag(t: &Trace) -> Option<f64> {
    let a = read(t, &t.input_v);
    let b = read(t, &t.output_v);
    let (period, other) = (a.period_s?, b.period_s?);
    if (period - other).abs() > 0.01 * period {
        return None;
    }
    let ac = edges(t, &t.input_v, (a.min_v + a.max_v) / 2., true);
    let bc = edges(t, &t.output_v, (b.min_v + b.max_v) / 2., true);
    Some(((bc.last()? - ac.last()?) / period * 360. + 180.).rem_euclid(360.) - 180.)
}
#[derive(Clone, Serialize)]
pub struct Bin {
    pub hz: f64,
    pub peak_v: f64,
}
pub fn spectrum(t: &Trace, hann: bool) -> Result<Vec<Bin>> {
    let n = t.output_v.len();
    ensure!(
        n.is_power_of_two() && (16..=2048).contains(&n),
        "FFT requires 16–2048 samples in powers of two"
    );
    let dt = t.time_s[1] - t.time_s[0];
    let mut a = vec![Z::default(); n];
    let mut gain = 0.;
    for (i, v) in t.output_v.iter().enumerate() {
        let w = if hann {
            0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos()
        } else {
            1.
        };
        gain += w;
        let reverse = i.reverse_bits() >> (usize::BITS - n.ilog2());
        a[reverse] = Z::from(v * w);
    }
    let mut len = 2;
    while len <= n {
        let root = Z::from_polar(1., -std::f64::consts::TAU / len as f64);
        for chunk in a.chunks_mut(len) {
            let mut factor = Z::from(1.);
            let (l, r) = chunk.split_at_mut(len / 2);
            for (left, right) in l.iter_mut().zip(r) {
                let t = factor * *right;
                *right = *left - t;
                *left += t;
                factor *= root
            }
        }
        len *= 2;
    }
    Ok(a[..=n / 2]
        .iter()
        .enumerate()
        .map(|(k, v)| Bin {
            hz: k as f64 / (n as f64 * dt),
            peak_v: v.norm() / gain * if k == 0 || k == n / 2 { 1. } else { 2. },
        })
        .collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coherent_and_alias() {
        for k in [5, 59] {
            let n = 64;
            let mut t = Trace::default();
            for i in 0..n {
                t.time_s.push(i as f64 / 64.);
                t.output_v
                    .push(2. + 3. * (std::f64::consts::TAU * (i * k) as f64 / 64.).sin())
            }
            for w in [true, false] {
                let f = spectrum(&t, w).unwrap();
                assert!((f[5].peak_v - 3.).abs() < 1e-12);
                assert!((f[0].peak_v - 2.).abs() < 1e-12);
            }
            assert!((read(&t, &t.output_v).rms_v - 8.5f64.sqrt()).abs() < 1e-13)
        }
    }
}
