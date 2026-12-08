//! Geometric ICRF states. Epochs are JD TDB, positions km and velocities km/s.
use crate::visual::math::V;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;
use time::{Date, Month, OffsetDateTime};

pub const START: f64 = 2461375.5;
pub const END: f64 = 2461406.5;
pub const DAY: f64 = 86400.;
pub const AU: f64 = 149597870.7;
pub const NAMES: [&str; 18] = [
    "Sun",
    "Mercury",
    "Venus",
    "Earth",
    "Moon",
    "Mars",
    "Jupiter",
    "Saturn",
    "Uranus",
    "Neptune",
    "Pluto",
    "Io",
    "Europa",
    "Ganymede",
    "Callisto",
    "Titan",
    "Enceladus",
    "Triton",
];
#[derive(Serialize, Deserialize)]
pub struct Physical {
    pub id: u32,
    pub name: String,
    pub gm_km3_s2: f64,
    pub radii_km: [f64; 3],
    pub pole_ra: [f64; 3],
    pub pole_dec: [f64; 3],
    pub meridian: [f64; 3],
}
pub static PHYSICAL: LazyLock<Vec<Physical>> = LazyLock::new(|| {
    serde_json::from_slice(include_bytes!("../../assets/astronomy/physical.json"))
        .expect("NAIF physical constants")
});
pub fn mean_radius(i: usize) -> f64 {
    PHYSICAL[i].radii_km.iter().product::<f64>().cbrt()
}
/// Body-fixed to ICRF, using the secular orientation coefficients only.
pub fn orientation(i: usize, jd: f64) -> crate::visual::math::Q {
    use crate::visual::math::Q;
    if i == 3 {
        return Q::axis(V(0., 0., 1.), sidereal(utc_jd(jd)).to_radians());
    }
    let p = &PHYSICAL[i];
    let d = jd - 2451545.;
    let t = d / 36525.;
    let poly = |c: [f64; 3], x: f64| c[0] + x * (c[1] + x * c[2]);
    let z = V(0., 0., 1.);
    Q::axis(z, poly(p.meridian, d).rem_euclid(360.).to_radians())
        .then(Q::axis(
            V(1., 0., 0.),
            (90. - poly(p.pole_dec, t)).to_radians(),
        ))
        .then(Q::axis(z, (90. + poly(p.pole_ra, t)).to_radians()))
}
pub const RAW: &[u8] = include_bytes!("../../assets/astronomy/vectors.bin");
pub const INFO: &str = include_str!("../../assets/astronomy/ephemeris.json");
pub static META: LazyLock<serde_json::Value> =
    LazyLock::new(|| serde_json::from_str(INFO).expect("bundled Horizons manifest"));
#[derive(Clone, Copy, Debug, Serialize)]
pub struct State {
    pub position_km: V,
    pub velocity_km_s: V,
}
fn sample(raw: &[u8], n: usize, body: usize, i: usize) -> State {
    let at = (body * n + i) * 48;
    let val = |j: usize| f64::from_le_bytes(raw[at + j * 8..at + j * 8 + 8].try_into().unwrap());
    State {
        position_km: V(val(0), val(1), val(2)),
        velocity_km_s: V(val(3), val(4), val(5)),
    }
}
pub fn query(body: usize, jd: f64) -> Result<State> {
    ensure!(
        body < NAMES.len() && (START..=END).contains(&jd),
        "Outside bundled coverage: JD 2461375.5–2461406.5 TDB (December 2026)"
    );
    interpolate(RAW, 745, START, 3600., body, jd)
}
/// Caller supplies a verified rectangular table; enforce coverage on every query.
pub fn interpolate(
    raw: &[u8],
    count: usize,
    start: f64,
    step: f64,
    body: usize,
    jd: f64,
) -> Result<State> {
    ensure!(
        count >= 2
            && body < NAMES.len()
            && raw.len() == NAMES.len() * count * 48
            && (start..=start + (count - 1) as f64 * step / DAY).contains(&jd),
        "Epoch outside dataset coverage"
    );
    let hour = (jd - start) * (DAY / step);
    let i = (hour.floor() as usize).min(count - 2);
    let t = hour - i as f64;
    let a = sample(raw, count, body, i);
    let b = sample(raw, count, body, i + 1);
    let dp = b.position_km - a.position_km;
    let v = a.velocity_km_s;
    let w = b.velocity_km_s;
    Ok(State {
        position_km: a.position_km
            + dp * (t * t * (3. - 2. * t))
            + v * (step * t * (1. - t).powi(2))
            + w * (step * t * t * (t - 1.)),
        velocity_km_s: dp * (6. * t * (1. - t) / step)
            + v * ((1. - t) * (1. - 3. * t))
            + w * (t * (3. * t - 2.)),
    })
}
pub fn body(s: &str) -> Result<usize> {
    NAMES
        .iter()
        .position(|n| n.eq_ignore_ascii_case(s))
        .context("Unknown celestial body")
}
pub fn periodic_tt_offset(jd: f64) -> f64 {
    let g = (357.53 + 0.9856003 * (jd - 2451545.)).to_radians();
    0.001658 * g.sin() + 0.000014 * (2. * g).sin()
}
pub fn utc_to_tdb(utc: f64) -> Result<f64> {
    ensure!(
        (2457754.5..=2461406.5).contains(&utc),
        "UTC conversion covers 2017-01-01 to 2027-01-01 UTC"
    );
    let tt = utc + 69.184 / DAY;
    Ok(tt + periodic_tt_offset(tt) / DAY)
}
pub fn utc_jd(tdb: f64) -> f64 {
    tdb - (69.184 + periodic_tt_offset(tdb)) / DAY
}
pub fn epoch(s: &str) -> Result<f64> {
    if let Ok(n) = s.parse::<f64>() {
        ensure!(n.is_finite(), "Nonfinite epoch");
        return Ok(n);
    }
    let stamp = if s == "now" {
        OffsetDateTime::now_utc().unix_timestamp()
    } else {
        ensure!(s.is_ascii(), "Invalid date or UTC offset");
        let (s, offset) = if s.len() == 25 {
            let sign = match &s[19..20] {
                "+" => 1,
                "-" => -1,
                _ => anyhow::bail!("Use a numeric UTC offset"),
            };
            ensure!(&s[22..23] == ":", "Invalid UTC offset");
            let h = s[20..22].parse::<u8>()?;
            let m = s[23..].parse::<u8>()?;
            ensure!(
                h <= 14 && m < 60 && (h < 14 || m == 0),
                "Invalid UTC offset"
            );
            (&s[..19], sign * (i64::from(h) * 3600 + i64::from(m) * 60))
        } else {
            (s.strip_suffix('Z').unwrap_or(s), 0)
        };

        ensure!(
            s.is_ascii() && (s.len() == 10 || s.len() == 19),
            "Use YYYY-MM-DD or YYYY-MM-DDTHH:MM:SSZ (UTC), or a Julian date TDB"
        );
        ensure!(&s[4..5] == "-" && &s[7..8] == "-", "Invalid calendar date");
        let date = Date::from_calendar_date(
            s[..4].parse()?,
            Month::try_from(s[5..7].parse::<u8>()?)?,
            s[8..10].parse()?,
        )?;
        if s.len() == 10 {
            date.midnight()
        } else {
            ensure!(
                &s[10..11] == "T" && &s[13..14] == ":" && &s[16..17] == ":",
                "Invalid UTC time"
            );
            date.with_hms(s[11..13].parse()?, s[14..16].parse()?, s[17..19].parse()?)?
        }
        .assume_utc()
        .unix_timestamp()
            - offset
    };
    utc_to_tdb(2440587.5 + stamp as f64 / DAY)
}
pub fn utc_text(jd: f64) -> String {
    let t = OffsetDateTime::from_unix_timestamp(((utc_jd(jd) - 2440587.5) * DAY).round() as i64)
        .unwrap();
    format!(
        "{}-{:02}-{:02}  {:02}:{:02} UTC",
        t.year(),
        t.month() as u8,
        t.day(),
        t.hour(),
        t.minute()
    )
}
pub fn sidereal(utc: f64) -> f64 {
    let d = utc - 2451545.;
    let t = d / 36525.;
    (280.46061837 + 360.98564736629 * d + 0.000387933 * t * t - t.powi(3) / 38710000.)
        .rem_euclid(360.)
}
/// Mean J2000 equator to mean equator of date, IAU 1976 precession.
pub fn horizontal(ra: f64, dec: f64, lat: f64, lon: f64, jd: f64) -> (f64, f64) {
    let t = (jd - 2451545.) / 36525.;
    let arc = |s: f64| (s / 3600.).to_radians();
    let zeta = arc(2306.2181 * t + 0.30188 * t * t + 0.017998 * t.powi(3));
    let z = arc(2306.2181 * t + 1.09468 * t * t + 0.018203 * t.powi(3));
    let theta = arc(2004.3109 * t - 0.42665 * t * t - 0.041833 * t.powi(3));
    let (s, c) = (ra.to_radians() + zeta).sin_cos();
    let (sd, cd) = dec.to_radians().sin_cos();
    let a = cd * s;
    let b = theta.cos() * cd * c - theta.sin() * sd;
    let d = theta.sin() * cd * c + theta.cos() * sd;
    let h = (sidereal(utc_jd(jd)) + lon).to_radians() - (a.atan2(b) + z);
    let (sl, cl) = lat.to_radians().sin_cos();
    let cd = a.hypot(b);
    (
        (-cd * h.sin())
            .atan2(d * cl - cd * h.cos() * sl)
            .rem_euclid(std::f64::consts::TAU),
        (d * sl + cd * h.cos() * cl).clamp(-1., 1.).asin(),
    )
}
#[derive(Clone, Deserialize)]
pub struct Star(pub u32, pub String, pub String, pub f64, pub f64, pub f64);
pub static STARS: LazyLock<Vec<Star>> = LazyLock::new(|| {
    serde_json::from_slice(include_bytes!("../../assets/astronomy/bright-stars.json")).unwrap()
});
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vectors() {
        assert_eq!(RAW.len(), 18 * 745 * 48);
        assert!(query(18, START).is_err());
        assert!(query(0, END + 1e-5).is_err());
        assert_eq!(
            query(3, END).unwrap().position_km,
            sample(RAW, 745, 3, 744).position_km
        );
        let p = query(3, 2461379.125).unwrap();
        assert!(
            (p.position_km - V(45206150.20590832, 128047641.8316666, 55520090.89269154)).norm()
                < 0.001
        );
    }
    #[test]
    fn calendar() {
        let jd = epoch("2026-12-01").unwrap();
        assert!(((jd - START) * DAY - 69.184).abs() < 0.002);
        assert_eq!(utc_text(jd), "2026-12-01  00:00 UTC");
        assert!(epoch("2026-02-29").is_err());
        assert!(epoch("nan").is_err());
        assert_eq!(
            epoch("2026-12-04T22:30:00-08:00").unwrap(),
            epoch("2026-12-05T06:30:00Z").unwrap()
        );
        assert!(epoch("2026-12-04T22:30:00+19:01").is_err());
    }
}
