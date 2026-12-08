use crate::geometry::{atomic, read_limited};
use anyhow::{Context, Result, ensure};
use directories::ProjectDirs;
use rusqlite::OptionalExtension;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const PHOTOS: [&[u8]; 17] = [
    include_bytes!("../assets/portraits/fetti.jpg"),
    include_bytes!("../assets/portraits/engraving.jpg"),
    include_bytes!("../assets/research/einstein.jpg"),
    include_bytes!("../assets/research/manuscript.jpg"),
    include_bytes!("../assets/research/voyager.jpg"),
    include_bytes!("../assets/research/robot.jpg"),
    include_bytes!("../assets/research/eniac.jpg"),
    include_bytes!("../assets/research/trap.jpg"),
    include_bytes!("../assets/research/tokamak.jpg"),
    include_bytes!("../assets/research/mechanicks.jpg"),
    include_bytes!("../assets/research/water-screw.jpg"),
    include_bytes!("../assets/research/quantum-readout.png"),
    include_bytes!("../assets/research/quantum-coherence.png"),
    include_bytes!("../assets/research/quantum-syndrome.png"),
    include_bytes!("../assets/astronomy/earthrise.jpg"),
    include_bytes!("../assets/electrical/mos-section.png"),
    include_bytes!("../assets/matter/curie.jpg"),
];
pub const THEMES: [&str; 5] = ["syracuse", "alexandria", "blueprint", "archive", "phosphor"];
#[derive(Deserialize, Serialize)]
pub struct Asset {
    pub id: String,
    pub filename: String,
    pub sha256: String,
    pub creator: String,
    pub date: String,
    pub license: String,
    pub source: String,
}
pub fn assets() -> Result<Vec<Asset>> {
    let v: Vec<Asset> = serde_json::from_str(include_str!("../assets/manifest.json"))?;
    ensure!(
        v.len() == PHOTOS.len() + crate::cad::examples::PREVIEWS.len() + 6,
        "Incomplete manifest"
    );
    for (a, b) in v.iter().zip(
        PHOTOS
            .into_iter()
            .chain(crate::cad::examples::PREVIEWS)
            .chain([include_bytes!("../examples/meshes/icosphere.obj").as_slice()])
            .chain([
                crate::astronomy::data::RAW,
                crate::astronomy::data::INFO.as_bytes(),
                include_bytes!("../assets/astronomy/bright-stars.json").as_slice(),
                include_bytes!("../assets/astronomy/earth.jpg").as_slice(),
                include_bytes!("../assets/astronomy/physical.json").as_slice(),
            ]),
    ) {
        ensure!(
            format!("{:x}", Sha256::digest(b)) == a.sha256,
            "Asset checksum mismatch"
        );
    }
    Ok(v)
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: usize,
    #[serde(default)]
    pub division: Option<usize>,
    #[serde(default)]
    pub related: Vec<usize>,
    #[serde(default)]
    pub figure: String,
    #[serde(default)]
    pub plate: Option<usize>,
    #[serde(default)]
    pub plate_caption: String,
    #[serde(default)]
    pub experiment: Option<String>,
    pub title: String,
    pub label: String,
    pub confidence: String,
    pub body: String,
    pub source: String,
    pub url: String,
}
#[derive(Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub version: u8,
    pub theme: String,
    pub down: char,
    pub up: char,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            version: 1,
            theme: "syracuse".into(),
            down: 'j',
            up: 'k',
        }
    }
}
impl Config {
    pub fn load(p: &Path) -> Result<Self> {
        let c: Self = if p.try_exists()? {
            serde_json::from_slice(&read_limited(p, 8192)?)?
        } else {
            Self::default()
        };
        ensure!(
            c.version == 1
                && THEMES.contains(&c.theme.as_str())
                && c.down != c.up
                && [c.down, c.up]
                    .iter()
                    .all(|k| k.is_ascii_alphabetic() && !"qbur".contains(*k)),
            "Invalid theme, version or navigation keys"
        );
        Ok(c)
    }
}
pub struct Store {
    pub root: PathBuf,
    pub config_file: PathBuf,
    pub config: Config,
    pub entries: Vec<Entry>,
    pub db: Connection,
}
const SCHEMA: i64 = 6;

/// An existing entry inside a private profile must have the expected file type.
pub fn check_profile_entry(path: &Path, directory: bool) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) => ensure!(
            if directory {
                meta.is_dir()
            } else {
                meta.is_file()
            },
            "Invalid profile entry: expected a regular file or directory, symbolic links are unsupported"
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
        Err(e) => return Err(e.into()),
    }
    Ok(())
}

fn backup_collection(root: &Path, version: i64) -> Result<()> {
    // The caller holds the writer reservation. A separate reader sees the committed
    // snapshot, including WAL pages, while VACUUM INTO constructs a portable copy.
    let original = Connection::open_with_flags(
        root.canonicalize()?.join("collection.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    let tmp = tempfile::NamedTempFile::new_in(root.canonicalize()?)?;
    original.execute(
        "VACUUM INTO ?1",
        [tmp.path().to_str().context("Invalid backup path")?],
    )?;
    let snapshot =
        Connection::open_with_flags(tmp.path(), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let status: String = snapshot.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    let old: i64 = snapshot.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    ensure!(
        status == "ok" && old == version,
        "Pre-upgrade backup failed integrity verification"
    );
    drop(snapshot);
    tmp.as_file().sync_all()?;
    let suffix = tmp
        .path()
        .file_name()
        .context("Missing temporary name")?
        .to_string_lossy();
    let destination = root.join(format!("collection-before-v{version}-{suffix}.sqlite"));
    tmp.persist_noclobber(destination)?;
    #[cfg(unix)]
    std::fs::File::open(root)?.sync_all()?;
    Ok(())
}

impl Store {
    pub fn dirs() -> Result<ProjectDirs> {
        ProjectDirs::from("org", "Archimedes", "archimedes").context("Home directory unavailable")
    }
    pub fn open() -> Result<Self> {
        let dirs = Self::dirs()?;
        let root = dirs.data_local_dir();
        let config = dirs.config_dir();
        Self::at(root, config)
    }
    pub fn at(root: &Path, config: &Path) -> Result<Self> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(root)?;
            ensure!(
                root.symlink_metadata()?.is_dir(),
                "Application data path must be a directory"
            );
            fs::set_permissions(root, fs::Permissions::from_mode(0o700))?;
        }
        #[cfg(not(unix))]
        fs::create_dir_all(root)?;
        check_profile_entry(root, true)?;
        check_profile_entry(config, true)?;
        fs::create_dir_all(config)?;
        let config_file = config.join("workstation.json");
        check_profile_entry(&config_file, false)?;
        let config = Config::load(&config_file)?;
        if !config_file.try_exists()? {
            atomic(&config_file, &serde_json::to_vec_pretty(&config)?)?;
        }
        for name in [
            "collection.sqlite",
            "collection.sqlite-journal",
            "collection.sqlite-wal",
            "collection.sqlite-shm",
        ] {
            check_profile_entry(&root.join(name), false)?;
        }
        let mut db = Connection::open_with_flags(
            root.canonicalize()?.join("collection.sqlite"),
            rusqlite::OpenFlags::default() | rusqlite::OpenFlags::SQLITE_OPEN_NOFOLLOW,
        )?;
        let entries: Vec<Entry> = serde_json::from_str(include_str!("../content/catalog.json"))?;
        // Acquire the writer reservation before reading the migration version.
        // A deferred read transaction cannot wait to upgrade behind another writer.
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let version: i64 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        ensure!(
            (0..=SCHEMA).contains(&version),
            "Unsupported collection schema {version}; this version reads through {SCHEMA}. Use the matching application or restore a backup into a separate profile."
        );
        if version == 0 {
            let tables: i64 =
                tx.query_row("SELECT count(*) FROM sqlite_master", [], |r| r.get(0))?;
            ensure!(
                tables == 0,
                "Unversioned nonempty database; original left untouched"
            );
        } else if version < SCHEMA {
            backup_collection(root, version)
                .context("Cannot preserve the original collection before migration")?;
        }
        if version == 0 {
            tx.execute_batch("CREATE VIRTUAL TABLE article USING fts5(title,body,source); CREATE TABLE bookmark(id INTEGER PRIMARY KEY); CREATE TABLE recent(id INTEGER PRIMARY KEY, opened INTEGER); PRAGMA user_version=1;")?;
        }
        if version < 2 {
            tx.execute_batch("DELETE FROM bookmark WHERE id=3; DELETE FROM recent WHERE id=3; PRAGMA user_version=2;")?;
        }
        if version < 3 {
            tx.execute_batch("CREATE TABLE IF NOT EXISTS research(id INTEGER PRIMARY KEY,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,book TEXT,title TEXT,tags TEXT,markdown TEXT,origin TEXT,attachment TEXT,article INTEGER);CREATE VIRTUAL TABLE IF NOT EXISTS research_fts USING fts5(book,title,tags,markdown);CREATE TABLE IF NOT EXISTS hardware_job(job TEXT PRIMARY KEY,backend TEXT,circuit TEXT,result TEXT); PRAGMA user_version=3;")?;
        }
        if version < 4 {
            tx.execute_batch("CREATE TABLE IF NOT EXISTS research_bookmark(id INTEGER PRIMARY KEY REFERENCES research(id)); PRAGMA user_version=4;")?;
        }
        if version < 5 {
            tx.execute_batch("CREATE TABLE IF NOT EXISTS provider_cache(key TEXT PRIMARY KEY,value TEXT NOT NULL);
                CREATE TABLE IF NOT EXISTS quantum_intent(digest TEXT NOT NULL,tag TEXT PRIMARY KEY,instance TEXT NOT NULL,backend TEXT NOT NULL,job TEXT UNIQUE,state TEXT NOT NULL,preparation TEXT NOT NULL,created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
                CREATE UNIQUE INDEX IF NOT EXISTS pending_quantum_digest ON quantum_intent(digest) WHERE state NOT IN ('DONE','ERROR','CANCELLED','CANCELED','FAILED','COMPLETED');
                PRAGMA user_version=5;")?;
        }
        if version < 6 {
            tx.execute_batch("CREATE TABLE IF NOT EXISTS workstation_state(key TEXT PRIMARY KEY, value TEXT NOT NULL);
                CREATE INDEX IF NOT EXISTS research_by_book ON research(book,id);
                PRAGMA user_version=6;")?;
            let status: String = tx.query_row("PRAGMA quick_check", [], |r| r.get(0))?;
            ensure!(
                status == "ok",
                "Collection migration failed integrity verification"
            );
        }
        let digest = format!(
            "{:x}",
            Sha256::digest(include_bytes!("../content/catalog.json"))
        );
        let current = tx
            .query_row(
                "SELECT value FROM workstation_state WHERE key='catalog-digest'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()?;
        if version != SCHEMA || current.as_ref() != Some(&digest) {
            tx.execute("DELETE FROM article", [])?;
            for e in &entries {
                tx.execute(
                    "INSERT INTO article(rowid,title,body,source) VALUES (?1,?2,?3,?4)",
                    params![
                        e.id as i64,
                        e.title,
                        format!("{}\n{}\n{}\n{}", e.label, e.body, e.figure, e.plate_caption),
                        e.source
                    ],
                )?;
            }
            tx.execute(
                "INSERT OR REPLACE INTO workstation_state VALUES ('catalog-digest',?1)",
                [digest],
            )?;
        }
        tx.commit()?;
        Ok(Self {
            root: root.to_owned(),
            config_file,
            config,
            entries,
            db,
        })
    }
    pub fn save_config(&self) -> Result<()> {
        atomic(&self.config_file, &serde_json::to_vec_pretty(&self.config)?)
    }
    pub fn search(&self, q: &str) -> Result<Vec<usize>> {
        let mut st = self
            .db
            .prepare("SELECT rowid FROM article WHERE article MATCH ?1 ORDER BY rank")?;
        let terms = q
            .split_whitespace()
            .map(|w| format!("\"{}\"*", w.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" AND ");
        if terms.is_empty() {
            return Ok(vec![]);
        }
        let ids = st
            .query_map([terms], |r| r.get::<_, u32>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(self.positions(ids))
    }
    fn positions(&self, ids: Vec<u32>) -> Vec<usize> {
        ids.into_iter()
            .filter_map(|id| self.entries.iter().position(|e| e.id == id as usize))
            .collect()
    }
    pub fn visit(&self, id: usize) -> Result<()> {
        self.db.execute("INSERT OR REPLACE INTO recent VALUES (?1,(SELECT coalesce(max(opened),0)+1 FROM recent))",[self.entries[id].id as i64])?;
        Ok(())
    }
    pub fn bookmark(&self, id: usize) -> Result<bool> {
        if self.db.execute(
            "DELETE FROM bookmark WHERE id=?1",
            [self.entries[id].id as i64],
        )? != 0
        {
            return Ok(false);
        }
        self.db.execute(
            "INSERT INTO bookmark VALUES (?1)",
            [self.entries[id].id as i64],
        )?;
        Ok(true)
    }
    pub fn list(&self, recent: bool) -> Result<Vec<usize>> {
        let mut s = self.db.prepare(if recent {
            "SELECT id FROM recent ORDER BY opened DESC"
        } else {
            "SELECT id FROM bookmark ORDER BY id"
        })?;
        let ids = s
            .query_map([], |r| r.get::<_, u32>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(self.positions(ids))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simultaneous_startup_indexes_one_catalogue() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let start = std::sync::Barrier::new(8);
        std::thread::scope(|threads| {
            let workers = (0..8)
                .map(|_| {
                    threads.spawn(|| -> Result<()> {
                        start.wait();
                        let store = Store::at(dir.path(), dir.path())?;
                        assert!(store.search("entanglement")?.contains(&3));
                        Ok(())
                    })
                })
                .collect::<Vec<_>>();
            for worker in workers {
                worker.join().unwrap()?;
            }
            Ok(())
        })
    }
    #[test]
    fn scientific_migration_preserves_other_records() -> Result<()> {
        let t = tempfile::tempdir()?;
        let s = Store::at(t.path(), t.path())?;
        s.db.execute_batch("PRAGMA user_version=1; INSERT INTO bookmark VALUES(3),(4);INSERT INTO recent VALUES(3,1),(0,2);INSERT INTO article(rowid,title,body,source) VALUES(3,'retiredfixture','','');")?;
        drop(s);
        let s = Store::at(t.path(), t.path())?;
        assert_eq!(s.list(false)?, [4]);
        assert_eq!(s.list(true)?, [0]);
        assert!(s.search("retiredfixture")?.is_empty());
        assert!(s.search("Bell correlations")?.contains(&3));
        Ok(())
    }
    #[test]
    fn collection() {
        let t = tempfile::tempdir().unwrap();
        let s = Store::at(t.path(), t.path()).unwrap();
        assert_eq!(s.search("floating bodies").unwrap(), [1]);
        s.visit(1).unwrap();
        assert!(s.bookmark(1).unwrap());
        drop(s);
        let s = Store::at(t.path(), t.path()).unwrap();
        assert_eq!(s.list(false).unwrap(), [1]);
        assert_eq!(s.list(true).unwrap(), [1]);
        assert!(assets().is_ok());
        atomic(&s.config_file, b"broken").unwrap();
        assert!(Config::load(&s.config_file).is_err())
    }
}
