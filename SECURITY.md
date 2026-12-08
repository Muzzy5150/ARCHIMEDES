# Security

Treat local drawing files as untrusted numerical data. The native reader validates the version, payload size, primitive count and coordinates before applying a drawing. Asset decoding is limited to embedded files checked against the manifest. The archive contains editorial summaries and public references.

When reporting a defect, include the version, platform, terminal, observed behaviour and a minimal synthetic document when relevant. Omit credentials, personal data and unrelated project files. Use GitHub’s [private vulnerability reporting form](https://github.com/Muzzy5150/ARCHIMEDES/security/advisories/new) to share security-sensitive details.

Circuit input is capped at 256 KiB and validated before replacing the active model. QASM supports a fixed grammar and one built-in standard include. Python helpers are embedded project code. User notes, filenames and circuit data are never passed to a command shell. The optional IBM bridge accepts a key through a hidden terminal prompt backed by the operating system credential store, or from an explicitly configured environment. Hardware submission requires interactive approval bound to the compiled circuit, instance, backend and shots. Potentially billable use requires separate approval. An interrupted dispatch leaves a local record for reconciliation. Notebook exports and hardware receipts can contain a user’s private research.

CAD import checks native and XML size, geometry budgets, coordinate ranges and text controls. Plain SVG supports a fixed primitive and attribute subset. CairoSVG receives only vectors regenerated from validated geometry. DXF accepts a bounded planar subset and verifies extension geometry against the entity itself. Failed conversion leaves existing output intact.

## Release candidate assessment · December 2026

A repository-wide defensive review of the accepted 0.9 source reported two medium findings and one low finding. The new local profile uses owner-only access on Unix. CSV exports quote active spreadsheet text and retain signed numerical cells. Notebook and project exports require a new destination and fail safely on an existing file. Regression tests exercise the export paths. Existing copies, old backups and files deliberately moved outside the profile retain their own filesystem permissions.

| Boundary | Reviewed control or verification |
|---|---|
| CAD, SVG, DXF, meshes and chemistry | Bounded input, numerical and entity validation, restricted external converters, preserved source or explicit format errors. CAD readers and RDKit/Gemmi comparisons ran offline. A seeded set of XYZ documents exercised valid coordinates and invalid elements. |
| Scientific data, illustrations and archives | Embedded scientific files have pinned digests. Operator-installed vector files validate sizes, frames and grids. The collision viewer consumes a bounded derived record. It has no runtime ZIP extractor. External scientific data still require trust in their origin. |
| SPICE, logic and ARC16 | Constrained parsers, bounded array sizes, simulation budgets and explicit virtual memory. Independent circuit and processor tests passed. |
| Research, recovery and migration | Schema reservation, private verified backup, atomic commit, immutable historical payloads and new export destinations. An interrupted upgrade was killed and retried successfully. |
| Terminal, palette and processes | Typed commands dispatch into existing application functions. Imported printable strings are validated at domain boundaries. Optional tools use argument vectors. PTY tests cover normal exit, interruption and panic cleanup. |
| Provider and credentials | Separate online commands, native credential store or explicitly selected environment, fixed approval binding, persistent intents and receipt reconciliation. Tests used offline fixtures. |
| Supply chain | Locked dependency graph, Clippy, Cargo audit, cargo-deny advisories/bans/licenses/sources and redacted Gitleaks history scan. The archive includes an ARM64 CycloneDX inventory, individual notices and relevant third-party source. |

Tests cover supported input families and representative failure paths. Coverage-guided continuous fuzzing across all parsers, Windows filesystem semantics and a live provider dispatch remain outside this assessment. The Rust executable forbids unsafe code in its own crate. Native dependencies maintain their own safety boundaries. No release package should contain a personal notebook, credential, provider cache or developer profile. Synthetic QA profiles stay outside the installation package. [Release evidence](docs/RELEASE_1_0_ACCEPTANCE.md)

## Final certification changes

The SQLite writer and original backup reader open the canonical private directory with SQLite NOFOLLOW. Project database sidecars, configuration and journal directories receive file-type checks. CAD recovery accepts bounded journal identifiers, checks file type and treats stored paths as historical provenance. Recovered documents require the operator to choose a destination. Electrical recovery checks its directory and input type. The silicon compatibility reader recognizes only the bounded, digest-matched historic file and reads its own lattice parameter. Ordinary external crystallographic input retains the existing bounded parser. QA transport fixtures communicate through local pipes with synthetic identifiers.
