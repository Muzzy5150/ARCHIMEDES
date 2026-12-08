pub mod control;
pub mod data;
pub(crate) mod datasets;
pub mod gravity;
pub mod mission;
pub mod phenomena;
mod photos;
pub mod physics;
pub mod report;
pub mod station;
use anyhow::{Result, ensure};
pub fn batch(args: &[String]) -> Result<bool> {
    if datasets::command(args)? {
        return Ok(true);
    }
    match args.first().map(String::as_str) {
        Some("calculate") => {
            let mut s = station::Session {
                topic: args
                    .get(1)
                    .ok_or_else(|| anyhow::anyhow!("calculate TOPIC [key=value]"))?
                    .clone(),
                ..Default::default()
            };
            for arg in &args[2..] {
                let (k, v) = arg
                    .split_once('=')
                    .ok_or_else(|| anyhow::anyhow!("Use key=value"))?;
                s.set(k, v)?;
            }
            println!("{}", report::record(&s)?);
        }
        Some("benchmark" | "render") => {
            ensure!(args.len() >= 2, "Supply an observatory plate");
            let mut values = args.to_vec();
            values[1] = format!("observatory/{}", values[1]);
            return crate::visual::batch(&values);
        }
        Some("datasets") => println!("{}", serde_json::to_string_pretty(&*data::META)?),
        Some("state") => {
            ensure!(args.len() == 3, "astronomy state BODY UTC-or-JD-TDB");
            let i = data::body(&args[1])?;
            let jd = data::epoch(&args[2])?;
            let s = data::query(i, jd)?;
            println!(
                "{}",
                serde_json::json!({"mode":"SOURCED EPHEMERIS","name":data::NAMES[i],"jd_tdb":jd,"frame":"ICRF","origin":"SSB","state":s,"sha256":data::META["sha256"]})
            );
        }
        _ => return Ok(false),
    };
    Ok(true)
}
#[cfg(test)]
mod profiles {
    use super::*;
    #[test]
    #[ignore = "release profiling on the operator's host"]
    fn profile_observatory() {
        use std::hint::black_box;
        use std::time::Instant;
        let start = Instant::now();
        for i in 0..200_000 {
            black_box(data::query(i % 18, data::START + (i % 743) as f64 / 24. + 0.016).unwrap());
        }
        println!(
            "200000 in-memory Hermite state queries: {:.2} ns/query",
            start.elapsed().as_nanos() as f64 / 200000.
        );
        for name in gravity::PRESETS {
            let bodies = gravity::initial(name, 2461380.).unwrap();
            let t = Instant::now();
            for _ in 0..20 {
                black_box(gravity::solve(bodies.clone(), 1000, 300.).unwrap());
            }
            println!(
                "{name}, 1000 velocity Verlet steps: {:.4} ms/run",
                t.elapsed().as_secs_f64() * 50.
            );
        }
    }
}
