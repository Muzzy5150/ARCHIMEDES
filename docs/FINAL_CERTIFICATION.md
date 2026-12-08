# Workstation release certification

The local artifacts have a release.json binding the version, source commit, architecture, toolchain and dataset digests. A separate acceptance receipt records the build and native checks, archive and binary SHA-256. Earlier checkpoint results remain in the [RC2 report](RELEASE_1_0_ACCEPTANCE.md).

The silicon edition is Materials Project mp-149, CC BY 4.0. Its two-atom primitive cell yields a 5.443702372939 Å conventional cube. Gemmi independently expands the 227 origin-choice-1 site into eight positions. The edge inferred from the source primitive volume differs by 1.8×10⁻¹³ Å. Geometric diffraction was checked for 111, 220 and 400. The previously distributed Wyckoff/AMCSD CIF remains identifiable by its historical digest. Local studies retain the original source bytes, measurements and attribution. [Crystal guide](CRYSTAL_DATA.md) · [Item-level rights](ASSET_LICENSES.md)

The [historical compatibility matrix](HISTORICAL_COMPATIBILITY.md) covers the released formats, fixture origins and interruption tests. The [security assessment](../SECURITY.md) records profile and recovery boundaries. Optional physical IBM execution remains unverified. Secondary terminal and operating-system coverage retains the limits recorded in the RC2 report.

## Candidate and final evidence

The accepted rc.3 source and tag resolve to `68ab47797cca4cfbd2689274b5cce07919402d9e`. Both clean candidate archives hashed to `49829773494f2c27cb5e0636c8d4e5265ea59de11ca64178cbd81f4368395751`. Its 362 archive members verified. A genuine rc.2 notebook reopened at the original 5.4307 Å, with identical raw source, site order, material fields and original record. The Ghostty export contained both editions under their original dataset identifiers. The two affected views were recaptured from the installed rc.3 binary. The 22-subject gallery and 61-second recording retain their rc.2 provenance. [Silicon](screenshots/certification/silicon.png) · [Replicated cell](screenshots/certification/replication.png)

The exact final source commit is recorded in release.json alongside the archive and resolves from the local v1.0.0 tag after certification. The adjacent evidence directory contains the final native captures, test logs, security assessment, packaging verification and certification receipt. An external receipt can bind the final commit and archive without modifying the tested checkout.

| Gate | rc.3 verification |
|---|---|
| Offline regression | 78 Rust tests, two optimized profiling tests and 13 offline Python unittest suites. A separate Qiskit comparison exercised all 30 circuits at the established 2×10⁻¹² tolerance. The panic PTY case runs inside Cargo. |
| Scientific references | Gemmi expanded eight Si sites. RDKit matched coordinates to machine output precision. Maximum CMS mass discrepancy was 0.00081549 GeV/c² against the rounded dataset. The JPL held-out position discrepancy was 0.847573 km, ERFA altitude differed by 0.000584 arcsec, and ngspice RC differed by 0.007163 V at 1,024 samples. Mechanical and CAD reference suites passed. |
| Defensive review | Local source review of c48dae7..68ab477, SQLite integrity checks on 12 stored databases, Cargo audit, Cargo deny and Gitleaks. The optional security service could not resolve the worktree. Its automated scan has no receipt. |
| Installation | Offline clean install, rc.2 upgrade with a real test notebook, and isolated uninstall preserving the database. Matched the installed executable to both independent builds. |
| Native acceptance | Actual Ghostty startup, Atlas, keyboard search, Data Manager, computed and historical silicon, project export, native graphics, reduced motion, explicit CPU stepping and terminal restoration on Apple Silicon. |

## Distribution boundaries

The binary package contains the attributed adapted Materials Project structure and a small historical identity record. The original CIF first appears in commit 6b0c995, reachable through v0.9.0 and v1.0.0-rc.2. Their executables and earlier local archives retain the original data. Archived screenshots and recordings remain evidence of the versions that produced them. The complete private Git history is unsuitable for public distribution.

For a future public source export, start from an independently reviewed tree snapshot without .git. Include approved source, examples, data, license texts and notices. Exclude historical review archives, private profiles and unreviewed historical media. Verify every included digest, scan for retired source bytes in plain and compressed content, rebuild and run the same scientific tests from the snapshot. Initialize a new repository only after explicit publication authorization. The local repository and all old tags remain intact.
