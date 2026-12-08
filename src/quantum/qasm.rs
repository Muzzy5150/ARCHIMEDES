use super::engine::{Circuit, Gate, MAX_GATES, Op};
use anyhow::{Context, Result, ensure};
use std::fmt::Write;
pub fn export(c: &Circuit) -> String {
    let n = c.qubits;
    let mut s = format!("OPENQASM 2.0;\ninclude \"qelib1.inc\";\nqreg q[{n}];\ncreg c[{n}];\n");
    for op in &c.ops {
        let args = op
            .wires
            .iter()
            .map(|w| format!("q[{w}]"))
            .collect::<Vec<_>>()
            .join(",");
        if op.gate == Gate::Measure {
            writeln!(s, "measure {args} -> c[{}];", op.wires[0]).unwrap()
        } else {
            let mut g = if op.gate == Gate::P {
                "u1"
            } else {
                op.gate.name()
            }
            .to_owned();
            if op.gate.angled() {
                write!(g, "({})", op.angle).unwrap()
            }
            writeln!(s, "{g} {args};").unwrap()
        }
    }
    s
}
fn index(s: &str, prefix: &str) -> Result<usize> {
    Ok(s.trim()
        .strip_prefix(prefix)
        .and_then(|v| v.strip_suffix(']'))
        .context("Unexpected register")?
        .parse()?)
}
fn angle(s: &str) -> Result<f64> {
    let pi = std::f64::consts::PI;
    match s {
        "pi" => Ok(pi),
        "-pi" => Ok(-pi),
        _ => {
            if let Some(v) = s.strip_prefix("pi/") {
                Ok(pi / v.parse::<f64>()?)
            } else {
                Ok(s.parse()?)
            }
        }
    }
}
pub fn import(text: &str) -> Result<Circuit> {
    ensure!(text.len() <= 262144, "QASM file too large");
    let src = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    ensure!(src.trim_end().ends_with(';'), "Missing final semicolon");
    let mut lines = src.trim().split_terminator(';').map(str::trim);
    ensure!(
        lines.next() == Some("OPENQASM 2.0") && lines.next() == Some("include \"qelib1.inc\""),
        "Expected OpenQASM 2 and qelib1.inc"
    );
    let n = index(lines.next().context("Missing qreg")?, "qreg q[")?;
    ensure!(
        index(lines.next().context("Missing creg")?, "creg c[")? == n,
        "Use matching q and c registers"
    );
    let mut c = Circuit::empty(n);
    for stmt in lines {
        ensure!(c.ops.len() < MAX_GATES, "Too many gates");
        let (name, args) = stmt
            .split_once(char::is_whitespace)
            .context("Invalid instruction")?;
        let (name, a) = if let Some((g, v)) = name.split_once('(') {
            (g, Some(angle(v.strip_suffix(')').context("Missing )")?)?))
        } else {
            (name, None)
        };
        let g = Gate::parse(name)?;
        ensure!(a.is_some() == g.angled(), "Unexpected or missing angle");
        let wires = if g == Gate::Measure {
            let (q, b) = args
                .split_once("->")
                .context("Expected measurement destination")?;
            let q = index(q, "q[")?;
            ensure!(
                q == index(b, "c[")?,
                "Only same-index measurements supported"
            );
            vec![q]
        } else {
            args.split(',')
                .map(|s| index(s, "q["))
                .collect::<Result<_>>()?
        };
        c.ops.push(Op {
            gate: g,
            wires,
            angle: a.unwrap_or(0.),
        })
    }
    c.validate()?;
    Ok(c)
}
