# Historical persistence compatibility

The accepted source trees were exported by tag and built with their own locked dependencies. Their compiled executables wrote the fixtures through their terminal and provider entry points in temporary profiles with network access denied. Alternate baseline tags for 0.3 through 0.7 point at the same commits. The separate 1.0 RC2 evidence commit changes documentation and screenshots. Full commit IDs are in each fixture's records.json.

| Release and source | Persisted format introduced or changed | Destination / verification |
|---|---|---|
| Phase 1 · 5633c48 | SQLite 1 article FTS, recent and bookmark IDs. Config v1 theme and up/down keys. Native drawing v1 in a single recovery.arc. | Verified pre-upgrade backup, schema 6, recovered legacy geometry, saved a new drawing, old recovery bytes preserved. |
| 0.2 · 97fb2aa | SQL 2 remapped catalogue identifiers and retired one item. SQL 3 added books, research FTS, attachments, hardware_job receipts. SQL 4 added research bookmarks. Single drawing recovery continued. | Writer output at accepted schema 4. The SQL 2 and SQL 3 DDL fixtures come from revisions 18cef82 and aa6573b. Genuine Bell capture, mock job and stored result preserved. |
| 0.3 · 8bc4bbd | CAD drawing v2, journal envelope v1 per tab, camera, stable entity IDs, styles, dimensions, current layer and cad_recent. | Two separately recovered documents including a missing original file. Compared entities, IDs and layers. Recovery requires an explicit output path. |
| 0.4 · 82edf7b | Mechanical run parameters, measured outputs, generated assembly and annotated CAD snapshots. | Captured beam with its original outputs and production writer. Preserved SQL rows and reopened native documents. |
| 0.5 · 1106ea8 | SQLite 5 provider_cache and quantum_intent with instance, backend, circuit, bound preparation, receipt, state and duplicate prevention. | Exercised genuine writer with a synthetic transport. Prepared, submitted, queued, running, done, failed, cancelled and uncertain histories preserved. |
| 0.6 · 990dcca | Versioned scientific scene attachments, preview and camera framing. | Production assembly attached, compared as stored and later reopening covered by the 0.9 replay suite. |
| 0.7 · 00e3b42 | Astronomical observer, state-vector edition, source and scene parameters in the existing study envelope. Local named ephemeris cache. | Real solar study preserved. Existing independent table import and bounded state queries ran again. |
| 0.8 · be0b90e | Circuit project v1, per-document electrical-recovery JSON, scope, logic and ARC16 snapshots. | Modified divider restored through electrical recovery and exported with full project equality. Research snapshots preserved. |
| 0.9 · 6b0c995 | Molecular and crystal source bytes, classification, digests and measurements in scene/beam attachments. | Actual caffeine, original format fixtures for nine laboratories and private historical silicon replay. |
| 1.0 RC2 · c48dae7 | SQLite 6 index by book, revisioned article index and workstation_state containing tour position and recent search. | Current-schema reopen is idempotent and retains state, project records and source editions. |

The fixture generator is in tests/fixture_tools. User rows, timestamps and numerical attachments are produced by the historical executables. To keep fixtures small, the generator removes the bundled article search cache, vacuums a consistent database, then compresses it. Absolute temporary paths are normalized to an intentionally unavailable fixture location. All generated documents and profile state belong to tests. Reopening historical data has no provider configuration requirement.

## Recovery and configuration

Launch flags control animation, reduced motion and rendering. Historical config v1 did not serialize those options. Recent CAD paths live in SQLite. Scientific display parameters live in individual studies. Separate job and instance information lives in the provider tables. Missing v1 fields take their documented defaults. Unknown keys, invalid navigation characters, malformed JSON and future versions produce a diagnostic and preserve the input file.

Release tests interrupt the actual config and CAD writers between synchronizing a temporary file and publishing its rename. Restart reads the previous complete version. Another test kills a migration while a reader prevents commit, compares all original provider rows and retries twice. Future SQLite schemas are refused without modification. Older executables cannot be used for an in-place downgrade after schema 6. Use the pre-upgrade snapshot in a separate profile. CAD undo history and paused in-memory edits predating the latest journal write were never persisted.

## Provider boundary

Prepared bindings are cache entries. Interactive approval is transient. An approval with no durable reservation has no restart state. Once reserved, an unacknowledged dispatch is UNRECONCILED and retains its digest. A restart never promotes a cached approval into permission to send a job. The historical integration used mock-only identifiers and a transport process with no socket implementation. Mock completion receipts retain the historical schema's required origin field and a fixture marker. They carry no physical measurement. Existing safeguards test fresh approval, changed digest, paid-plan checks, resource limits and unresolved duplicate suppression.
