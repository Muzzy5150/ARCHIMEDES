use crate::{matter::data, storage};
use anyhow::{Context, Result};
use serde_json::{Value, json};
use std::sync::LazyLock;

static RIGHTS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../content/rights.json")).expect("asset inventory")
});
pub fn inventory(id: Option<&str>) -> Result<Value> {
    storage::assets()?;
    let assets: Vec<Value> = serde_json::from_str(include_str!("../assets/manifest.json"))?;
    let mut records = vec![];
    for item in RIGHTS.iter() {
        let key = item["id"].as_str().context("Missing dataset identifier")?;
        if id.is_some_and(|i| !i.eq_ignore_ascii_case(key)) {
            continue;
        }
        let source = if let Ok(meta) = data::meta(key) {
            data::raw(key)?;
            meta
        } else {
            assets
                .iter()
                .find(|v| v["id"] == key)
                .context("Missing asset record")?
        };
        anyhow::ensure!(
            source["sha256"] == item["sha256"],
            "Manifest disagreement for {key}"
        );
        records.push(json!({"item":item,"provenance":source,"integrity":"VERIFIED"}));
    }
    anyhow::ensure!(!records.is_empty(), "Unknown dataset or asset");
    Ok(
        json!({"embedded_bytes":records.iter().filter_map(|r|r["item"]["bytes"].as_u64()).sum::<u64>(),"records":records}),
    )
}
