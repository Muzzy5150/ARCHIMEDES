use crate::storage::Store;
use anyhow::{Context, Result, ensure};
use std::{
    io::Write,
    process::{Command, Stdio},
};
pub fn python(script: &str, args: &[&str], input: &[u8], guide: &str) -> Result<String> {
    let dirs = Store::dirs()?;
    let installed = dirs.data_local_dir().join("python/bin/python");
    let interpreter = std::env::var_os("ARCHIMEDES_PYTHON").unwrap_or_else(|| {
        if installed.is_file() {
            installed.into_os_string()
        } else {
            "python3".into()
        }
    });
    let mut child = Command::new(interpreter)
        .arg("-I")
        .arg("-c")
        .arg(script)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Python unavailable; see {guide}"))?;
    child
        .stdin
        .take()
        .context("Missing helper input")?
        .write_all(input)?;
    let out = child.wait_with_output()?;
    ensure!(
        out.status.success(),
        "{}; see {guide}",
        String::from_utf8_lossy(&out.stderr)
            .lines()
            .last()
            .unwrap_or("Helper failed")
    );
    Ok(String::from_utf8(out.stdout)?)
}
