use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    fs::OpenOptions,
    io::{Read, Write},
    path::Path,
};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point(pub f64, pub f64);
impl Point {
    pub(crate) fn valid(self) -> bool {
        [self.0, self.1]
            .iter()
            .all(|x| x.is_finite() && x.abs() <= 1e9)
    }
    pub fn parse(s: &str) -> Result<Self> {
        let (x, y) = s.split_once(',').context("Use x,y coordinates")?;
        let p = Self(x.parse()?, y.parse()?);
        ensure!(
            p.valid(),
            "Coordinates must be finite and within ±1 billion"
        );
        Ok(p)
    }
}
pub fn read_limited(p: &Path, max: usize) -> Result<Vec<u8>> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK);
    }
    let f = options.open(p)?;
    ensure!(f.metadata()?.is_file(), "Expected a regular file");
    let mut bytes = Vec::new();
    f.take((max as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= max, "File exceeds size limit");
    Ok(bytes)
}
pub fn atomic(p: &Path, data: &[u8]) -> Result<()> {
    atomic_write(p, data, true)
}
pub fn atomic_write(p: &Path, data: &[u8], replace: bool) -> Result<()> {
    let dir = p
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
    tmp.write_all(data)?;
    tmp.as_file().sync_all()?;
    #[cfg(test)]
    if std::env::var_os("ARCHIMEDES_TEST_STOP_BEFORE_RENAME").as_deref() == Some(p.as_os_str()) {
        std::fs::write(p.with_extension("ready"), [])?;
        loop {
            std::thread::park();
        }
    }
    if replace {
        tmp.persist(p)?;
    } else {
        tmp.persist_noclobber(p)?;
    }
    Ok(())
}

#[cfg(test)]
mod interruption {
    use super::*;
    use crate::{cad::model::Drawing, storage::Store};
    use std::{
        fs,
        process::Command,
        time::{Duration, Instant},
    };

    #[test]
    fn committed_documents_survive_writer_termination() -> Result<()> {
        const KEY: &str = "ARCHIMEDES_TEST_STOP_BEFORE_RENAME";
        if let Some(target) = std::env::var_os(KEY) {
            let p = Path::new(&target);
            if p.extension().is_some_and(|x| x == "arc") {
                Drawing::default().save(p, true)?;
            } else {
                let parent = p.parent().unwrap();
                let mut store = Store::at(parent, parent)?;
                store.config.theme = "blueprint".into();
                store.save_config()?;
            }
            anyhow::bail!("Writer unexpectedly published fixture");
        }
        let tmp = tempfile::tempdir()?;
        let store = Store::at(tmp.path(), tmp.path())?;
        let files = [store.config_file.clone(), tmp.path().join("saved.arc")];
        drop(store);
        fs::write(&files[1], include_bytes!("../examples/cad/03-lever.arc"))?;
        for p in files {
            let original = fs::read(&p)?;
            let mut child = Command::new(std::env::current_exe()?)
                .args([
                    "--exact",
                    "geometry::interruption::committed_documents_survive_writer_termination",
                ])
                .env(KEY, &p)
                .spawn()?;
            let deadline = Instant::now() + Duration::from_secs(8);
            let marker = p.with_extension("ready");
            while !marker.exists() && Instant::now() < deadline && child.try_wait()?.is_none() {
                std::thread::sleep(Duration::from_millis(10));
            }
            let ready = marker.exists();
            let _ = child.kill();
            child.wait()?;
            ensure!(ready, "Writer failed to reach atomic publication boundary");
            assert_eq!(fs::read(&p)?, original);
            if p.extension().is_some_and(|x| x == "arc") {
                Drawing::load(&p)?;
            }
            Store::at(tmp.path(), tmp.path())?;
        }
        Ok(())
    }
}

#[cfg(all(test, unix))]
mod bounded_input_tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn import_checks_opened_file_and_exact_byte_limit() {
        let dir = tempfile::tempdir().unwrap();
        let regular = dir.path().join("model");
        let link = dir.path().join("selected");
        std::fs::write(&regular, b"1234").unwrap();
        symlink(&regular, &link).unwrap();
        assert_eq!(read_limited(&link, 4).unwrap(), b"1234");
        assert!(read_limited(&link, 3).is_err());
        assert!(read_limited(Path::new("/dev/null"), 4).is_err());
        assert!(read_limited(dir.path(), 4).is_err());
    }
}
