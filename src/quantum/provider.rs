//! IBM is an optional subprocess boundary. Local receipts and analysis work without Python.
use super::{
    engine::{Circuit, Gate, Noise},
    qasm, science,
};
use crate::{
    geometry::{atomic_write, read_limited},
    storage::Store,
};
use anyhow::{Context, Result, bail, ensure};
use rusqlite::{OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    io::{self, IsTerminal},
    path::Path,
    time::Duration,
};

pub fn crypto(mode: char, message: &str) -> Result<String> {
    crate::adapter::python(
        include_str!("../../tools/crypto.py"),
        &[&mode.to_string()],
        message.as_bytes(),
        "docs/QUANTUM.md",
    )
}
#[derive(Debug)]
struct ApprovalChanged;
impl std::fmt::Display for ApprovalChanged {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "Compilation, calibration or plan changed before dispatch. Review a new preparation.",
        )
    }
}
impl std::error::Error for ApprovalChanged {}
fn bridge(mut req: Value) -> Result<Value> {
    req["version"] = json!(1);
    let text=crate::adapter::python(include_str!("../../tools/provider.py"),&[],&serde_json::to_vec(&req)?,"docs/PROVIDER.md").map_err(|_|anyhow::anyhow!("IBM bridge unsuccessful. Check optional packages, credential, instance, operation and provider availability."))?;
    let envelope: Value = serde_json::from_str(&text).context("Invalid provider response")?;
    if let Some(code) = envelope["error"].as_str() {
        if code == "approval_changed" {
            return Err(ApprovalChanged.into());
        }
        bail!(
            "{}",
            match code {
                "no_unique_receipt" =>
                    "No unique matching job was found. Keep the intent unreconciled.",
                "approval_changed" =>
                    "Compilation, backend calibration or account plan changed. A new review is required.",
                "job_pending" =>
                    "Job is unfinished. Use status or watch before retrieving results.",
                "credential_missing" => "No IBM credential was supplied for the selected instance.",
                _ => "Provider reply rejected.",
            }
        );
    }
    ensure!(
        envelope["version"] == 1 && envelope["data"].is_object(),
        "Unexpected provider response"
    );
    Ok(envelope["data"].clone())
}
pub fn cached(s: &Store, key: &str) -> Result<Value> {
    let v: Option<String> =
        s.db.query_row("SELECT value FROM provider_cache WHERE key=?", [key], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(match v {
        Some(v) => serde_json::from_str(&v)?,
        None => Value::Null,
    })
}
fn cache(s: &Store, k: &str, v: &Value) -> Result<()> {
    s.db.execute("INSERT INTO provider_cache VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",params![k,v.to_string()])?;
    Ok(())
}
pub fn jobs(s: &Store) -> Result<Value> {
    let mut query=s.db.prepare("SELECT digest,job,backend,state,created,updated FROM (
        SELECT digest,job,backend,state,created,updated,rowid AS sequence FROM quantum_intent
        UNION ALL SELECT NULL,j.job,j.backend,CASE WHEN j.result IS NULL THEN 'LEGACY RECEIPT' ELSE 'RETRIEVED' END,NULL,NULL,j.rowid FROM hardware_job j
        WHERE NOT EXISTS(SELECT 1 FROM quantum_intent i WHERE i.job=j.job))
        ORDER BY created DESC, sequence DESC LIMIT 100")?;
    let rows=query.query_map([],|r|Ok(json!({"digest":r.get::<_,Option<String>>(0)?,"job":r.get::<_,Option<String>>(1)?,"backend":r.get::<_,String>(2)?,"state":r.get::<_,String>(3)?,"created":r.get::<_,Option<String>>(4)?,"updated":r.get::<_,Option<String>>(5)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!(rows))
}
pub fn selected_instance(s: &Store) -> Result<String> {
    let active = cached(s, "account")?;
    if active == false {
        bail!("Provider disconnected. Choose connect INSTANCE to reconnect")
    }
    let crn = active
        .as_str()
        .map(str::to_string)
        .or_else(|| std::env::var("IBM_QUANTUM_INSTANCE").ok())
        .context("Choose an existing instance CRN with hardware connect INSTANCE")?;
    valid_crn(&crn)?;
    Ok(crn)
}
fn valid_crn(v: &str) -> Result<()> {
    ensure!(
        v.starts_with("crn:")
            && (14..=454).contains(&v.len())
            && v.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":/._-".contains(&b)),
        "Expected an IBM Cloud instance CRN"
    );
    Ok(())
}
fn input(v: &str) -> Result<Circuit> {
    if science::STUDIES.iter().any(|s| s.0 == v) {
        return science::study(v);
    }
    let bytes = read_limited(Path::new(v), 262144)?;
    let c = if v.ends_with(".qasm") {
        qasm::import(std::str::from_utf8(&bytes)?)?
    } else {
        serde_json::from_slice(&bytes)?
    };
    c.validate()?;
    Ok(c)
}
fn approve(label: &str, phrase: &str) -> Result<()> {
    ensure!(
        io::stdin().is_terminal(),
        "Approval requires an interactive terminal"
    );
    eprintln!("{label}\nType {phrase}");
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    ensure!(line.trim() == phrase, "Approval declined");
    Ok(())
}
fn valid_id(v: &str) -> bool {
    (1..=128).contains(&v.len())
        && v.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
fn prep_args(args: &[String], fixture: bool) -> Result<(Value, Circuit)> {
    let start = if fixture { 1 } else { 2 };
    ensure!(
        args.len() > start && args.len() <= start + 3,
        "Expected circuit FILE or study, optional SHOTS and LEVEL"
    );
    let c = input(&args[start])?;
    let mut measured = 0usize;
    for op in &c.ops {
        if op.gate == Gate::Measure {
            let mask = 1 << op.wires[0];
            ensure!(
                measured & mask == 0,
                "Repeated readout is outside the hardware subset"
            );
            measured |= mask;
        } else {
            ensure!(
                measured == 0,
                "Hardware preparation supports terminal readout only; use the coherent teleportation study"
            );
        }
    }
    ensure!(
        measured == 0 || measured == (1 << c.qubits) - 1,
        "Explicit measurements must cover all logical wires"
    );
    let shots = args
        .get(start + 1)
        .map(|x| x.parse::<usize>())
        .transpose()?
        .unwrap_or(64);
    let level = args
        .get(start + 2)
        .map(|x| x.parse::<usize>())
        .transpose()?
        .unwrap_or(1);
    ensure!(
        (1..=256).contains(&shots) && level <= 3,
        "Use 1–256 shots and optimization level 0–3"
    );
    let req = json!({"action":if fixture{"fixture"}else{"prepare"},"backend":if fixture{"offline-reference"}else{&args[1]},"qasm":qasm::export(&c),"shots":shots,"optimization":level});
    Ok((req, c))
}
fn reserve(s: &Store, d: &str, tag: &str, crn: &str, b: &str, record: &Value) -> Result<()> {
    let n=s.db.execute("INSERT INTO quantum_intent(digest,tag,instance,backend,state,preparation) VALUES(?,?,?,?,'UNRECONCILED',?) ON CONFLICT DO NOTHING",params![d,tag,crn,b,record.to_string()])?;
    ensure!(
        n == 1,
        "An intent already exists for this exact submission. Inspect jobs or reconcile the receipt."
    );
    Ok(())
}
fn attach(s: &Store, tag: &str, id: &str, prep: &Value) -> Result<()> {
    ensure!(
        valid_id(id),
        "Invalid provider job identifier; intent retained for reconciliation"
    );
    let tx = s.db.unchecked_transaction()?;
    let existing: Option<String> =
        tx.query_row("SELECT job FROM quantum_intent WHERE tag=?", [tag], |r| {
            r.get(0)
        })?;
    ensure!(
        existing.as_deref().is_none_or(|old| old == id),
        "Reconciled job ID differs from the saved receipt"
    );
    tx.execute("UPDATE quantum_intent SET job=?1,state='SUBMITTED',updated=CURRENT_TIMESTAMP WHERE tag=?2 AND job IS NULL",params![id,tag])?;
    tx.execute(
        "INSERT INTO hardware_job(job,backend,circuit) VALUES(?,?,?) ON CONFLICT(job) DO NOTHING",
        params![
            id,
            prep["binding"]["backend"].as_str(),
            prep["circuit"].to_string()
        ],
    )?;
    tx.commit()?;
    Ok(())
}
fn fetch(s: &Store, id: &str, by_digest: bool) -> Result<(String, String, String, String, Value)> {
    let query = if by_digest {
        "SELECT digest,tag,instance,backend,preparation FROM quantum_intent WHERE digest=? ORDER BY rowid DESC LIMIT 1"
    } else {
        "SELECT digest,tag,instance,backend,preparation FROM quantum_intent WHERE job=?"
    };
    let (d, t, i, b, p): (String, String, String, String, String) =
        s.db.query_row(query, [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .context("Unknown local job or intent")?;
    Ok((d, t, i, b, serde_json::from_str(&p)?))
}
pub fn receipt(s: &Store, id: &str) -> Result<Value> {
    let body: String =
        s.db.query_row(
            "SELECT result FROM hardware_job WHERE job=? AND result IS NOT NULL",
            [id],
            |r| r.get(0),
        )
        .context("No saved measurement receipt")?;
    Ok(serde_json::from_str(&body)?)
}
pub fn hardware(s: &Store, args: &[String]) -> Result<Value> {
    let a = args.first().map(String::as_str).unwrap_or("doctor");
    let val = |i: usize| {
        args.get(i)
            .map(String::as_str)
            .context("Missing hardware command argument")
    };
    match a {
        "doctor" => Ok(
            json!({"provider":"IBM Quantum Compute","network":"offline","instance_selected":selected_instance(s).is_ok(),"installed_bridge":bridge(json!({"action":"doctor"})).unwrap_or(Value::Null),"environment_key_present":std::env::var_os("IBM_QUANTUM_TOKEN").is_some(),"bridge_version":1,"shot_limit":256,"physical_acceptance":"requires genuine completed job","dependencies":include_str!("../../tools/quantum-requirements.txt").lines().collect::<Vec<_>>()}),
        ),
        "jobs" => jobs(s),
        "studies" => Ok(json!(science::STUDIES)),
        "disconnect" => {
            cache(s, "account", &json!(false))?;
            Ok(json!({"connected":false}))
        }
        "configure" | "remove" => {
            let crn = val(1)?;
            valid_crn(crn)?;
            ensure!(
                io::stdin().is_terminal(),
                "Credential changes require a local terminal"
            );
            let response = bridge(json!({"action":a,"instance":crn}))?;
            cache(
                s,
                "account",
                &if a == "configure" {
                    json!(crn)
                } else {
                    json!(false)
                },
            )?;
            Ok(response)
        }
        "connect" | "list" | "backends" => {
            let crn = if a == "connect" && args.len() == 2 {
                val(1)?.to_string()
            } else {
                selected_instance(s)?
            };
            valid_crn(&crn)?;
            let r = bridge(json!({"action":"backends","instance":crn}))?;
            cache(s, "account", &json!(crn))?;
            cache(s, &format!("inventory:{crn}"), &r)?;
            Ok(r)
        }
        "topology" => {
            let crn = selected_instance(s)?;
            let backend = val(1)?;
            ensure!(valid_id(backend), "Invalid backend name");
            let r = bridge(json!({"action":a,"instance":crn,"backend":backend}))?;
            cache(s, &format!("topology:{crn}"), &r)?;
            Ok(r)
        }
        "fixture" | "prepare" | "validate" | "submit" => {
            if a == "submit" {
                ensure!(
                    io::stdin().is_terminal(),
                    "Approval requires an interactive terminal"
                );
                ensure!(args.len() >= 4, "Specify backend, circuit and shots");
            }
            let fixture = a == "fixture";
            let (mut req, c) = prep_args(args, fixture)?;
            if !fixture {
                req["instance"] = json!(selected_instance(s)?);
                ensure!(valid_id(val(1)?), "Invalid backend name");
            }
            let mut r = bridge(req.clone())?;
            let shots = req["shots"].as_u64().unwrap() as usize;
            r["comparison"] = science::compare(&c, shots, Noise::Bit(0.02), None)?;
            r["circuit"] = json!(c);
            let key = if fixture {
                "fixture".into()
            } else {
                format!("preparation:{}", selected_instance(s)?)
            };
            cache(s, &key, &r)?;
            if a != "submit" {
                return Ok(r);
            }
            let b = &r["binding"];
            let d = r["digest"].as_str().context("Missing preparation digest")?;
            ensure!(
                d.len() == 64 && d.bytes().all(|v| v.is_ascii_hexdigit()),
                "Invalid provider binding digest"
            );
            let crn = selected_instance(s)?;
            ensure!(
                b["instance"] == crn
                    && b["backend"] == req["backend"]
                    && b["shots"] == shots
                    && b["original_qasm"] == req["qasm"],
                "Provider preparation differs from request"
            );
            eprintln!(
                "Provider: IBM Quantum Compute\nInstance: {crn}\nBackend: {}\nLogical circuit SHA-256: {}\nBinding SHA-256: {d}\nQubits: {}  Depth (logical / ISA): {} / {}  Shots: {shots}\nMeasurement: {}\nPlan: {}  Reported usage: {}\nJob resource estimate and price unavailable; confirm limits on IBM before approval.",
                b["backend"],
                b["logical_digest"],
                c.qubits,
                b["original_depth"],
                b["depth"],
                b["final_readout"],
                b["plan"],
                r["usage"]
            );
            if b["plan"] != "open" {
                approve(
                    "This instance may incur a charge. Confirm paid use separately.",
                    &format!("ALLOW PAID {d}"),
                )?;
                req["paid_approval"] = json!(d);
            }
            approve(
                "Authorize exactly one physical submission.",
                &format!("SUBMIT {d}"),
            )?;
            ensure!(
                input(val(2)?)? == c && selected_instance(s)? == crn,
                "Circuit or selected instance changed since approval"
            );
            let tag = format!("archimedes-{:032x}", rand::random::<u128>());
            reserve(s, d, &tag, &crn, val(1)?, &r)?;
            req["action"] = json!("submit");
            req["approval"] = json!(d);
            req["tag"] = json!(tag);
            let submit=match bridge(req){
                Err(e) if e.is::<ApprovalChanged>()=>{s.db.execute("UPDATE quantum_intent SET state='FAILED',updated=CURRENT_TIMESTAMP WHERE tag=? AND job IS NULL",[&tag])?;return Err(e)}
                result=>result.context("Uncertain submission. Intent retained. Use reconcile DIGEST before taking further action")?
            };
            attach(
                s,
                &tag,
                submit["job"].as_str().context("Missing receipt")?,
                &r,
            )?;
            Ok(submit)
        }
        "reconcile" => {
            let (_, tag, instance, b, prep) = fetch(s, val(1)?, true)?;
            ensure!(
                selected_instance(s)? == instance,
                "Select original instance"
            );
            let r = bridge(json!({"action":a,"instance":instance,"backend":b,"tag":tag}))?;
            attach(s, &tag, r["job"].as_str().context("No job ID")?, &prep)?;
            Ok(r)
        }
        "status" if args.len() == 1 => jobs(s),
        "results" | "result" | "status" | "cancel" | "watch" => {
            let id = val(1)?;
            ensure!(valid_id(id), "Invalid job identifier");
            // Immutable locally retrieved evidence is available disconnected.
            if matches!(a, "result" | "results")
                && let Ok(r) = receipt(s, id)
            {
                return Ok(r);
            }
            let crn = selected_instance(s)?;
            let prep = match fetch(s, id, false) {
                Ok((_, _, i, _, p)) => {
                    ensure!(i == crn, "Select the receipt's original instance");
                    p
                }
                Err(_) => {
                    let (backend, c): (String, String) =
                        s.db.query_row(
                            "SELECT backend,circuit FROM hardware_job WHERE job=?",
                            [id],
                            |r| Ok((r.get(0)?, r.get(1)?)),
                        )
                        .context("Unknown saved job")?;
                    json!({"binding":{"backend":backend},"circuit":serde_json::from_str::<Circuit>(&c)?,"legacy":true})
                }
            };
            if a == "cancel" {
                approve("Request cancellation at IBM.", &format!("CANCEL {id}"))?;
            }
            let c: Circuit = serde_json::from_value(prep["circuit"].clone())?;
            c.validate()?;
            let action = match a {
                "result" => "results",
                "watch" => "status",
                _ => a,
            };
            let req = json!({"action":action,"job":id,"instance":crn,"backend":prep["binding"]["backend"],"raw_bits":c.qubits==1&&c.ops.len()==1&&c.ops[0].gate==Gate::H});
            let mut delay = 1;
            for attempt in 0..5 {
                let mut r = bridge(req.clone())?;
                ensure!(
                    r["job"] == id && r["backend"] == req["backend"],
                    "Provider receipt mismatch"
                );
                let state = r["status"].as_str().context("Missing job state")?;
                s.db.execute(
                    "UPDATE quantum_intent SET state=?,updated=CURRENT_TIMESTAMP WHERE job=?",
                    params![state, id],
                )?;
                if action == "results" {
                    ensure!(
                        r["origin"] == "PHYSICAL QUANTUM HARDWARE",
                        "Missing physical provenance"
                    );
                    let shots = prep["binding"]["shots"]
                        .as_u64()
                        .or_else(|| {
                            r["counts"]
                                .as_object()?
                                .values()
                                .try_fold(0u64, |acc, v| acc.checked_add(v.as_u64()?))
                        })
                        .context("Invalid shot count")?;
                    r["comparison"] = science::compare(
                        &c,
                        usize::try_from(shots)?,
                        Noise::Bit(0.02),
                        Some(&r["counts"]),
                    )?;
                    if let Some(bits) = r["raw_measurements"].as_array() {
                        ensure!(bits.len() == shots as usize, "Wrong ordered shot count");
                        let ones = bits.iter().filter(|x| x.as_str() == Some("1")).count();
                        ensure!(
                            r["counts"]["1"].as_u64().unwrap_or(0) == ones as u64,
                            "Counts and ordered shots disagree"
                        );
                        r["randomness"] = science::randomness(bits)?;
                    }
                    r["preparation"] = prep;
                    r["instance"] = json!(crn);
                    r["related_dossier"] = json!(118);
                    r["archimedes"] = json!(env!("CARGO_PKG_VERSION"));
                    s.db.execute(
                        "UPDATE hardware_job SET result=? WHERE job=?",
                        params![r.to_string(), id],
                    )?;
                    return Ok(r);
                }
                if a != "watch" || attempt == 4 || matches!(state, "DONE" | "ERROR" | "CANCELLED") {
                    return Ok(r);
                }
                std::thread::sleep(Duration::from_secs(delay));
                delay *= 2;
            }
            unreachable!()
        }
        "compare" => {
            let mode = |s: &str| -> Result<Noise> {
                let (name, x) = s.split_once('=').unwrap_or(("bit", s));
                let noise = match name {
                    "bit" => Noise::Bit(x.parse()?),
                    "phase" => Noise::Phase(x.parse()?),
                    _ => bail!("Use bit=P or phase=P"),
                };
                noise.validate()?;
                Ok(noise)
            };
            if let Some(id) = args.get(1)
                && let Ok(r) = receipt(s, id)
            {
                if let Some(v) = args.get(2) {
                    let c: Circuit = serde_json::from_value(r["preparation"]["circuit"].clone())?;
                    return science::compare(
                        &c,
                        r["comparison"]["shots"]
                            .as_u64()
                            .context("Missing expected shots")? as usize,
                        mode(v)?,
                        Some(&r["counts"]),
                    );
                }
                return Ok(r["comparison"].clone());
            }
            let c = input(args.get(1).map_or("bell", String::as_str))?;
            science::compare(
                &c,
                64,
                mode(args.get(2).map_or("0.02", String::as_str))?,
                None,
            )
        }
        "relaxation" => science::relaxation(val(1)?.parse()?, val(2)?.parse()?, val(3)?.parse()?),
        "variational" => science::variational(val(1)?.parse()?, val(2)?.parse()?, val(3)?.parse()?),
        "reconstruct" => {
            ensure!(args.len() == 7, "Supply X0 X1 Y0 Y1 Z0 Z1 counts");
            science::reconstruct([
                (val(1)?.parse()?, val(2)?.parse()?),
                (val(3)?.parse()?, val(4)?.parse()?),
                (val(5)?.parse()?, val(6)?.parse()?),
            ])
        }
        "witness" => science::witness(&receipt(s, val(1)?)?, &receipt(s, val(2)?)?),
        "tomography" => science::tomography(val(1)?.parse()?, val(2)?.parse()?, val(3)?.parse()?),
        "export" => {
            let id = val(1)?;
            let format = val(2)?;
            let path = Path::new(val(3)?);
            let r = if let Some(n) = id.strip_prefix("note-") {
                let (title, md, value): (String, String, String) = s.db.query_row(
                    "SELECT title,markdown,attachment FROM research WHERE id=?",
                    [n.parse::<i64>()?],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )?;
                let mut v: Value = serde_json::from_str(&value)?;
                ensure!(
                    v["comparison"].is_object(),
                    "Note has no measurement series"
                );
                v["notes"] = json!({"title":title,"markdown":md});
                v
            } else {
                receipt(s, id)?
            };
            export(&r, format, path)?;
            Ok(json!({"exported":format}))
        }
        _ => bail!(
            "Use doctor, configure, connect, disconnect, remove, backends, topology, fixture, prepare, submit, jobs, reconcile, status, watch, cancel, results, compare, studies, tomography or export"
        ),
    }
}
pub fn export(r: &Value, format: &str, path: &Path) -> Result<()> {
    let q = r["preparation"]
        .get("binding")
        .or_else(|| r.get("binding"))
        .unwrap_or(r);
    let comparison = &r["comparison"];
    let data = match format {
        "json" => serde_json::to_string_pretty(r)?,
        "qasm" => q["original_qasm"]
            .as_str()
            .context("Missing original circuit")?
            .to_string(),
        "csv" | "svg" => {
            let p = comparison["ideal_probability"]
                .as_array()
                .context("Missing comparison")?;
            let mut csv =
                String::from("outcome,ideal_probability,ideal_count,noisy_count,physical_count\n");
            let mut series = Vec::new();
            for (name, k) in [
                ("Ideal", "ideal_counts"),
                ("Noisy", "noisy_counts"),
                ("Physical", "physical_counts"),
            ] {
                if let Some(v) = comparison[k].as_array() {
                    series.push(crate::plot::Series {
                        name: name.into(),
                        data: v
                            .iter()
                            .enumerate()
                            .map(|(i, n)| (i as f64, n.as_f64().unwrap_or(0.)))
                            .collect(),
                    });
                }
            }
            for (i, v) in p.iter().enumerate() {
                csv += &format!(
                    "{i},{v},{},{},{}\n",
                    comparison["ideal_counts"][i],
                    comparison["noisy_counts"][i],
                    comparison["physical_counts"][i]
                );
            }
            if format == "csv" {
                csv
            } else {
                crate::plot::Plot {
                    x: "Outcome (integer)".into(),
                    y: "Shots".into(),
                    series,
                    scatter: true,
                }
                .svg(None)
            }
        }
        "md" => format!(
            "# Quantum measurement\n\nBackend {} · Job {} · Shots {}\n\nLogical circuit digest {}\n\nPhysical versus ideal distribution {}\n\nMeasurement basis {}. Marginal probabilities describe the chosen basis.\n",
            r["backend"],
            r["job"],
            q["shots"],
            q["logical_digest"],
            comparison["physical_vs_ideal"],
            comparison["basis"]
        ),
        _ => bail!("Use json, csv, qasm, svg or md"),
    };
    let data = if format == "md" {
        format!(
            "{data}\nOrigin {}\n\n{}\n\n{}\n",
            r["origin"],
            r["notes"]["title"].as_str().unwrap_or(""),
            r["notes"]["markdown"].as_str().unwrap_or("")
        )
    } else {
        data
    };
    atomic_write(path, data.as_bytes(), false)
}
pub fn local_record(c: &Circuit, noise: Noise, shots: usize) -> Result<Value> {
    let noise = if matches!(noise, Noise::Ideal) {
        Noise::Bit(0.02)
    } else {
        noise
    };
    let qasm = qasm::export(c);
    Ok(
        json!({"origin":"LOCAL SIMULATION","circuit":c,"original_qasm":qasm,"logical_digest":format!("{:x}",Sha256::digest(qasm.as_bytes())),"comparison":science::compare(c,shots,noise,None)?,"archimedes":env!("CARGO_PKG_VERSION"),"related_dossier":118}),
    )
}
