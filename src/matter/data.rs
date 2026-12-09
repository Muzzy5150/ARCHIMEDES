use anyhow::{Context, Result, ensure};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;
pub static MANIFEST: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/matter/manifest.json"))
        .expect("dataset manifest")
});
pub static ELEMENTS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/matter/elements.json")).expect("elements")
});
pub static PARTICLES: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/matter/particles.json")).expect("PDG records")
});
pub static WEIGHTS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/matter/weights.json")).expect("weights")
});
pub fn meta(id: &str) -> Result<&'static Value> {
    MANIFEST
        .iter()
        .find(|m| m["id"] == id)
        .context("Unknown dataset")
}
pub fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
macro_rules! files { ($($id:literal),*) => {pub fn raw(id:&str)->Result<&'static str>{let s=match id{
$($id=>include_str!(concat!("../../assets/matter/ccd/",$id,".sdf")),)*
"BodyParts-4"=>include_str!("../../assets/matter/life/bodyparts.json"),
"QIBA-1C-grid"=>include_str!("../../assets/matter/life/qiba-grid.json"),
"QIBA-1C-mask"=>include_str!("../../assets/matter/life/qiba-mask.json"),
"RIDER-MR-grid"=>include_str!("../../assets/matter/life/rider-mr.json"),
"Trial-register-2"=>include_str!("../../assets/matter/life/trial-index.json"),
"CCR-S1-grid"=>include_str!("../../assets/matter/life/ccr-ct.json"),
"life-compounds"=>include_str!("../../assets/matter/life/compounds.json"),
"MCF7-TM-48h"=>include_str!("../../assets/matter/life/mcf7.json"),
"3RFM-coordinates"=>include_str!("../../assets/matter/life/3rfm-sites.pdb"),
"life-activity-37"=>include_str!("../../assets/matter/life/activity-37.json"),
"life-assays"=>include_str!("../../assets/matter/life/assays.json"),
"MIT100-V5"=>include_str!("../../assets/matter/life/ecg-v5.json"),
"life-ecg"=>include_str!("../../assets/matter/life/ecg.json"),
"3RFM"=>include_str!("../../assets/matter/life/pocket.json"),
"1BNA"=>include_str!("../../assets/matter/1BNA.pdb"),
"1CRN"=>include_str!("../../assets/matter/1CRN.pdb"),
"PDG-2024"=>include_str!("../../assets/matter/particles.json"),
"MP-149"=>include_str!("../../assets/matter/mp-149.cif"),
"Si-100"=>include_str!("../../assets/matter/silicon.json"),
"CMS-300"=>include_str!("../../assets/matter/diphoton.json"),
"CMS-301"=>include_str!("../../assets/matter/dimuon.csv"),
"elements"=>include_str!("../../assets/matter/elements.json"),
"weights"=>include_str!("../../assets/matter/weights.json"),
_=>anyhow::bail!("Unknown dataset")};ensure!(meta(id)?["sha256"]==digest(s),"Dataset digest mismatch");Ok(s)}};}
files!(
    "AIN", "TYL", "ASC", "IBP", "CFF", "HOH", "OXY", "CO2", "EOH", "BNZ", "BGC", "GLY", "ALA",
    "URA", "NH3", "ADN"
);
pub fn element(s: &str) -> Result<usize> {
    ELEMENTS
        .iter()
        .position(|e| {
            ["name", "symbol"]
                .iter()
                .any(|k| e[k].as_str().is_some_and(|v| v.eq_ignore_ascii_case(s)))
                || e["number"]
                    .as_u64()
                    .is_some_and(|n| s.parse::<u64>() == Ok(n))
        })
        .context("Unknown element")
}

pub const SILICON: &str = include_str!("../../assets/matter/mp-149.cif");
static RETIRED_SILICON: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/matter/retired-silicon.json"))
        .expect("retired dataset metadata")
});
pub fn silicon_source(raw: &str) -> Option<&'static Value> {
    if raw == SILICON {
        return meta("MP-149").ok();
    }
    (Some(raw.len() as u64) == RETIRED_SILICON["bytes"].as_u64()
        && RETIRED_SILICON["sha256"] == digest(raw))
    .then_some(&RETIRED_SILICON)
}
