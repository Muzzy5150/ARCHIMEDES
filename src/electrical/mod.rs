pub mod circuit;
pub mod cpu;
pub mod field;
pub mod input;
pub mod instruments;
pub mod logic;
pub mod plate;
pub mod profile;
pub mod screen;
pub mod solver;
pub mod studio;
use anyhow::{Context, Result, bail, ensure};
use circuit::{Circuit, example, number};
use std::path::Path;
pub fn project(name: &str) -> Result<Circuit> {
    if circuit::EXAMPLES.contains(&name) || name == "blank" {
        example(name)
    } else {
        Circuit::load(Path::new(name))
    }
}
pub fn set(c: &mut Circuit, key: &str, value: &str) -> Result<()> {
    match key {
        "probe" => c.probe = value.into(),
        "hz" => c.hz = number(value)?,
        "span" => c.span = number(value)?,
        "samples" => c.samples = value.parse()?,
        "phase" => c.phase = number(value)?,
        "offset" => c.offset = number(value)?,
        "duty" => c.duty = number(value)?,
        "drive" => {
            c.drive = match value {
                "dc" => circuit::Drive::Dc,
                "sine" => circuit::Drive::Sine,
                "square" => circuit::Drive::Square,
                "pulse" => circuit::Drive::Pulse,
                "triangle" => circuit::Drive::Triangle,
                _ => bail!("Unknown waveform"),
            }
        }
        _ => {
            c.parts
                .iter_mut()
                .find(|p| p.id.eq_ignore_ascii_case(key))
                .context("Unknown part or parameter")?
                .value = number(value)?
        }
    };
    c.validate()
}
pub fn batch(args: &[String]) -> Result<bool> {
    let Some(cmd) = args.first() else {
        return Ok(false);
    };
    match cmd.as_str() {
        "field" => {
            ensure!(args.len() == 5, "field X_M Y_M Z_M CHARGE_NC");
            let (e, v) = field::dipole(
                crate::visual::math::V(number(&args[1])?, number(&args[2])?, number(&args[3])?),
                number(&args[4])?,
            )?;
            println!(
                "{}",
                serde_json::json!({"electric_field_N_C":[e.0,e.1,e.2],"potential_V":v,"reference":"zero potential at infinity","separation_m":1.})
            );
        }
        "benchmark" => profile::run()?,
        "assemble" | "run" => {
            ensure!(
                (2..=3).contains(&args.len()),
                "assemble PROGRAM or run PROGRAM [BUDGET]"
            );
            let p = cpu::assemble(&cpu::source(&args[1])?)?;
            if cmd == "assemble" {
                println!("{}", serde_json::to_string(&p)?)
            } else {
                let mut c = cpu::Cpu::new(p);
                c.run(
                    args.get(2).map(|v| v.parse()).transpose()?.unwrap_or(4096),
                    None,
                )?;
                println!("{}", c.report())
            }
        }
        "events" => {
            ensure!(args.len() == 3, "events NETWORK.json STIMULUS.json");
            let net: logic::Network = serde_json::from_slice(&crate::geometry::read_limited(
                Path::new(&args[1]),
                16384,
            )?)?;
            let input = serde_json::from_slice(&crate::geometry::read_limited(
                Path::new(&args[2]),
                16384,
            )?)?;
            println!("{}", serde_json::to_string(&net.sim(input)?)?);
        }
        "truth" | "timing" => {
            ensure!(args.len() == 2, "truth|timing adder|dff|FILE");
            let n = match args[1].as_str() {
                "adder" => logic::Network::example(false),
                "dff" => logic::Network::example(true),
                "counter" => logic::Network::counter(),
                "register" => logic::Network::register(),
                s => serde_json::from_slice(&crate::geometry::read_limited(Path::new(s), 16384)?)?,
            };
            if cmd == "truth" {
                println!("{}", serde_json::to_string(&n.table()?)?)
            } else {
                println!("{}", serde_json::to_string(&n.run()?)?)
            }
        }
        "solve" => {
            ensure!(args.len() >= 3, "solve dc|ac|transient PROJECT [KEY=VALUE]");
            let mut c = project(&args[2])?;
            for arg in &args[3..] {
                let (k, v) = arg.split_once('=').context("Expected KEY=VALUE")?;
                set(&mut c, k, v)?
            }
            let data = match args[1].as_str() {
                "fft" => {
                    serde_json::to_value(instruments::spectrum(&solver::transient(&c)?, true)?)?
                }
                "meter" => {
                    let t = solver::transient(&c)?;
                    serde_json::to_value(instruments::read(&t, &t.output_v))?
                }
                "dc" => serde_json::to_value(solver::dc(&c)?)?,
                "ac" => serde_json::to_value(solver::ac(&c)?)?,
                "transient" => serde_json::to_value(solver::transient(&c)?)?,
                _ => bail!("Unknown analysis"),
            };
            println!("{}", data);
        }
        "convert" => {
            ensure!(args.len() == 3, "convert PROJECT NEW-PATH");
            let c = project(&args[1])?;
            let data = if args[2].ends_with(".cir") {
                c.netlist()?.into_bytes()
            } else if args[2].ends_with(".json") {
                serde_json::to_vec_pretty(&c)?
            } else {
                bail!("Expected .cir or .json")
            };
            crate::geometry::atomic_write(Path::new(&args[2]), &data, false)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
