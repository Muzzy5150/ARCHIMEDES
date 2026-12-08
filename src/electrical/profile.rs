use super::{circuit::*, cpu, instruments, logic, plate, solver};
use anyhow::Result;
use serde_json::json;
use std::{hint::black_box, time::Instant};
fn median<T>(mut f: impl FnMut() -> Result<T>, batch: usize) -> Result<f64> {
    let mut v = vec![];
    for _ in 0..11 {
        let now = Instant::now();
        for _ in 0..batch {
            black_box(f()?);
        }
        v.push(now.elapsed().as_secs_f64() * 1e6 / batch as f64)
    }
    v.sort_by(f64::total_cmp);
    Ok(v[5])
}
pub fn run() -> Result<()> {
    let c = example("lowpass")?;
    let bytes = serde_json::to_vec(&c)?;
    let dc = median(|| solver::dc(&c), 200)?;
    let tran = median(|| solver::transient(&c), 20)?;
    let sweep = median(|| solver::ac(&c), 20)?;
    let load = median(
        || {
            let c: Circuit = serde_json::from_slice(&bytes)?;
            c.validate()?;
            Ok(c)
        },
        200,
    )?;
    let t = solver::transient(&c)?;
    let fft = median(|| instruments::spectrum(&t, true), 200)?;
    let render = median(
        || Ok(plate::scope(&t, plate::Scope::default(), 1000, 500).image()),
        5,
    )?;
    let n = logic::Network::example(false);
    let commits = n.run()?.len();
    let logic = median(|| n.run(), 100)?;
    let program = cpu::assemble("MOV R0,0\nloop: ADD R0,1\nJMP loop")?;
    let processor = median(
        || {
            let mut machine = cpu::Cpu::new(program.clone());
            machine.run(4096, None)?;
            Ok(machine)
        },
        20,
    )?;
    println!(
        "{}",
        json!({"units":"median microseconds per operation, 11 batches","circuit":"lowpass","components":c.parts.len(),"nodes":c.nodes.len(),"samples":t.time_s.len(),"json_decode_validate_us":load,"dc_us":dc,"transient_us":tran,"transient_samples_s":t.time_s.len()as f64*1e6/tran,"ac_121_frequencies_us":sweep,"hann_fft_us":fft,"scope_1000x500_raster_us":render,"logic_trace_us":logic,"digital_changed_timestamps_per_second":commits as f64*1e6/logic,"cpu_retired_instructions_s":4096e6/processor})
    );
    Ok(())
}
