# ARCHIMEDES 1.0 readiness

The accepted 0.8.0 tag identifies the electrical release. Version 0.9.0 adds a matter source to the existing study type and keeps the existing terminal lifecycle, CPU rasterizer, CAD and circuit solvers, archive index and SQLite research tables. Older studies retain their original source variants. The new optional beam material field defaults to absent. The immediate integration task for 1.0 is reproducible movement between these workspaces.

## Workstation review

| Workspace | Verified foundation | Remaining acceptance or engineering work |
|---|---|---|
| Drafting Studio and mathematics | Bounded geometry primitives, dimensioned documents, precision and external CAD checks, mathematical experiments | Exercise conversions on other platforms. Document unsupported CAD entities and tolerances at import. Improve discoverability of plots at small terminal sizes. |
| Mechanical Workshop | Fourteen analytical models, beam modulus transfer and provenance in a captured run | Evaluate units and material orientation together. Separate a sourced material from a later user parameter override. Expand measured-component reference cases. |
| Visualization | Shared CPU raster, native Kitty, character fallback, mesh interchange, cached paused frames | Track peak memory and presentation latency at extreme supported terminal sizes. Review picking accuracy for thin lines, small atoms and overlapping surfaces. |
| Quantum and cryptography | State-vector reference comparisons, local experiments, provider safeguards and bounded simulations | Physical IBM acceptance remains outstanding. Preserve explicit review and submission boundaries. Document fourth-party changes to SDKs and commercial service availability separately from local releases. |
| Astronomy | Pinned geometric ephemerides, catalog stars, gravity and sky-coordinate checks | Extend temporal and observational coverage deliberately. Add a measured stellar spectrum with documented redistribution rights. Separate source errors from approximation and display errors. |
| Electrical, digital and ARC16 | Eighteen analog experiments, acquisition, FFT, logic, virtual processor and assembler | Broaden measured circuit comparisons, nonlinear convergence coverage and the documented SPICE subset. Verify device-to-logic navigation in compact layouts. |
| Matter | Sourced structures, fitted backbones, analytical states, cubic geometry, decay and two real collider data products | Extend chemically meaningful edits and multi-conformer support, reciprocal-space/intensity calculations, measured spectra coverage, energy conservation sweeps and invariant-mass sample analysis. Retain model and dataset editions in each study. |
| Archive, gallery and notebooks | Searchable sourced dossiers, local image plates, model snapshots and camera restoration | Test migration against representative copies of long-lived databases, improve screen-reader descriptions of plates, and make historical results available alongside a newly computed copy. |

## Acceptance gates

- **Platforms and accessibility.** The native evidence here covers macOS on Apple Silicon with Ghostty. Test Linux and Windows PTYs, terminal recovery, monochrome, high contrast, keyboard-only navigation, assistive technology, non-US keyboards, small geometry and high-DPI images. Provide text equivalents for plotted quantities, uncertainty and source classification.
- **Performance.** Establish per-host baselines for numerical computation, scene construction, raster, protocol setup, terminal flush, idle CPU and peak memory. Investigate regressions outside measurement noise. Keep the shared renderer and existing scientific model interfaces intact while measuring.
- **Security.** Review archive expansion, parser budgets, Unicode display controls, file path handling, spreadsheet formula interpretation, deserialization of old studies, bounded edits and cancellation before extending formats. Include independent malformed-file fixtures and dependency/license audit results in the release record.
- **Data rights.** Keep raw/processed SHA-256 digests, per-item citations, license text or terms URLs and retrieval dates. A new edition requires an explicit import into a staging directory, a diff of identifiers/units/uncertainties, independent reader tests and curator review. Keep old editions resolvable for archived studies. NIST ASD redistribution permission and terms for future COD/PDB/PDG additions require individual review. Preserve source-specific terms when distributing a binary.
- **Documentation and packaging.** Reconcile CLI help, working shortcuts and offline installation instructions. Produce checksummed architecture-specific binaries, a dependency and scientific-data notice bundle, a backup/restore guide and an uninstall path. Verify a fresh installation and an in-place upgrade using copies of existing work. Separate optional chemistry/CAD/quantum reference environments from runtime requirements.
- **Unified home screen.** Keep the workstation index and established command names. Offer a scale-organized experiment index, recent notebooks and a source-aware search. A selected study should show its physical units, model class, data edition, supported exports and linked workspaces.
- **Public repository preparation.** Check the entire history for credentials, local paths, personal notebooks and restricted material. Revisit the historical evidence and data rights, verify third-party notices and document vulnerability reporting. Public hosting, signed artifacts and hardware acceptance require separate release decisions.

## Scope decision

Prioritize repeatability, access to source data, consistent notebook export and cross-platform recovery before another expansion in model count. General chemical prediction, full crystallographic refinement, unrestricted event loaders and production force fields require separate implementation and reference programs.
