//! Optional local tables use the same interpolation as the embedded edition.
use super::data::{self, DAY, META, NAMES};
use crate::{
    geometry::{atomic_write, read_limited},
    storage::Store,
};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
const LIMIT: usize = 8 * 1024 * 1024;
fn clean_metadata(value: &Value) -> bool {
    let safe = |s: &str| s.len() <= 4096 && !s.chars().any(char::is_control);
    match value {
        Value::String(s) => safe(s),
        Value::Array(a) => a.iter().all(clean_metadata),
        Value::Object(m) => m.iter().all(|(k, v)| safe(k) && clean_metadata(v)),
        _ => true,
    }
}
struct Table<'a> {
    meta: Value,
    raw: &'a [u8],
    count: usize,
    start: f64,
    step: f64,
}
impl<'a> Table<'a> {
    fn checked(header: &[u8], raw: &'a [u8]) -> Result<Self> {
        ensure!(
            header.len() <= 65536 && raw.len() <= LIMIT,
            "Dataset exceeds size limit"
        );
        let m: Value = serde_json::from_slice(header)?;
        ensure!(
            clean_metadata(&m),
            "Control character or oversized metadata field"
        );
        let count = m["samples"].as_u64().context("Missing sample count")?;
        ensure!((2..=8192).contains(&count), "Invalid sample count");
        let count = count as usize;
        let step = m["step_seconds"].as_f64().context("Missing time step")?;
        let start = m["start_jd_tdb"].as_f64().context("Missing first epoch")?;
        let end = m["end_jd_tdb"].as_f64().context("Missing final epoch")?;
        ensure!(
            (1.0..=86400.).contains(&step)
                && (2e6..=3e6).contains(&start)
                && (end - start - (count - 1) as f64 * step / DAY).abs() < 1e-8,
            "Inconsistent epoch grid"
        );
        for key in [
            "version",
            "origin",
            "frame",
            "units",
            "corrections",
            "interpolation",
        ] {
            ensure!(m[key] == META[key], "Unsupported dataset convention: {key}")
        }
        let bodies = m["bodies"].as_array().context("Missing bodies")?;
        ensure!(bodies.len() == NAMES.len(), "Expected 18 bodies");
        for (i, b) in bodies.iter().enumerate() {
            ensure!(
                b["name"] == NAMES[i] && b["id"] == META["bodies"][i]["id"],
                "Unexpected body identifier or order"
            );
        }
        ensure!(
            m["source"]
                .as_str()
                .is_some_and(|x| x.starts_with("https://"))
                && m["retrieved_utc"].is_string(),
            "Missing retrieval provenance"
        );
        ensure!(
            raw.len() == count * NAMES.len() * 48
                && m["sha256"] == format!("{:x}", Sha256::digest(raw)),
            "Dataset length or SHA-256 mismatch"
        );
        ensure!(
            raw.as_chunks::<8>()
                .0
                .iter()
                .all(|x| f64::from_le_bytes(*x).abs() < 1e13),
            "Nonfinite or excessive vector component"
        );
        Ok(Self {
            meta: m,
            raw,
            count,
            start,
            step,
        })
    }
}
fn base() -> Result<PathBuf> {
    Ok(Store::dirs()?.data_local_dir().join("ephemerides"))
}
fn slot(name: &str) -> Result<PathBuf> {
    ensure!(
        !name.is_empty()
            && name.len() <= 48
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'),
        "Use a short alphanumeric dataset name"
    );
    Ok(base()?.join(format!("{name}.arcvec")))
}
/// Inspect one installed edition; epoch is always checked against that table.
pub fn inspect(args: &[String]) -> Result<Value> {
    let state = args.first().is_some_and(|s| s == "dataset-state");
    ensure!(
        args.len() == if state { 4 } else { 2 },
        "coverage NAME or dataset-state NAME BODY JD-TDB"
    );
    let bytes = read_limited(&slot(&args[1])?, LIMIT + 65540)?;
    let head = bytes.get(..4).context("Truncated local table")?;
    let n = u32::from_le_bytes(head.try_into()?) as usize;
    ensure!(n <= 65536 && n + 4 <= bytes.len(), "Invalid manifest size");
    let table = Table::checked(&bytes[4..4 + n], &bytes[n + 4..])?;
    Ok(if state {
        let i = data::body(&args[2])?;
        let jd = data::epoch(&args[3])?;
        let result = data::interpolate(table.raw, table.count, table.start, table.step, i, jd)?;
        serde_json::json!({"dataset":args[1],"mode":"IMPORTED EPHEMERIS","frame":"ICRF","origin":"SSB","jd_tdb":jd,"body":NAMES[i],"state":result,"sha256":table.meta["sha256"]})
    } else {
        table.meta
    })
}
pub fn command(args: &[String]) -> Result<bool> {
    match args.first().map(String::as_str) {
        Some("install-dataset") => {
            ensure!(args.len() == 3, "install-dataset NAME DIRECTORY");
            let p = Path::new(&args[2]);
            let meta = read_limited(&p.join("ephemeris.json"), 65536)?;
            let raw = read_limited(&p.join("vectors.bin"), LIMIT)?;
            Table::checked(&meta, &raw)?;
            let dest = slot(&args[1])?;
            fs::create_dir_all(base()?)?;
            let mut bytes = (meta.len() as u32).to_le_bytes().to_vec();
            bytes.extend(meta);
            bytes.extend(raw);
            atomic_write(&dest, &bytes, false)?;
            println!(
                "{}",
                serde_json::json!({"installed":args[1],"bytes":bytes.len()})
            );
        }
        Some("dataset-state" | "coverage") => {
            let state = args[0] == "dataset-state";
            ensure!(
                args.len() == if state { 4 } else { 2 },
                "coverage NAME or dataset-state NAME BODY JD-TDB"
            );
            println!("{}", serde_json::to_string_pretty(&inspect(args)?)?);
        }
        _ => return Ok(false),
    }
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_table() {
        let raw = data::RAW;
        assert!(Table::checked(data::INFO.as_bytes(), raw).is_ok());
        assert!(Table::checked(data::INFO.as_bytes(), &raw[48..]).is_err());
        let mut m = META.clone();
        m["frame"] = "ecliptic".into();
        assert!(Table::checked(m.to_string().as_bytes(), raw).is_err());
        assert!(slot("../table").is_err());
    }
}
