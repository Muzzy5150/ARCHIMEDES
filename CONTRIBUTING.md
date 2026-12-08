# Contributing

Build with stable Rust and run the checks in docs/ACCEPTANCE_MATRIX.md. Keep geometry independent of the terminal. Add a regression test before changing an established operation, and exercise the normal CLI or interactive path after changing input handling.

For historical additions, provide an original summary, identify the evidence for each claim and record image permissions separately from subject metadata. Update the manifest, status register and visual acceptance evidence when appropriate. Keep upstream reference checkouts separate from the Rust repository.

## Working on a laboratory

Start with the relevant model guide in docs. Put equations, units, supported input ranges and the numerical method in the model module. Keep camera motion and presentation out of model updates. Register the experiment in its laboratory's table, add its terminal and CLI routes, and confirm that its notebook capture preserves recorded values. Use an independently calculated case with a documented tolerance to detect regression. Run the reference suite for that laboratory, then the workspace checks.

Add historical articles to content/catalog.json with a stable identifier and credible sources. Use an existing atlas relation or add one with a stated scientific basis. Add an asset only after checking the individual source terms, attribution, edition and derivative permissions. Record its digest and reviewed conditions in the appropriate assets manifest and content/rights.json. Keep provenance attached to scene geometry and exported measurements.

For a new renderer model, build a bounded scene in the existing visual module, implement a textual inspector and test a camera transformation and a projection or export. For a CLI change, edit the Clap subcommand or laboratory parser and dispatch to the same model as the terminal. Test normal and invalid inputs, inspect --help, and update the shared guide. Keep optional tools and network access outside normal launch.

## Verifying a release

Use the acceptance report for the pinned baseline, independent comparison suites, terminal evidence and known blockers. Build from clean directories with scripts/build-release.sh. Assemble a private artifact with scripts/package-release.py and verify its checksums after extraction. Document any scientific or platform gate that could not be exercised. Review the [architecture](docs/ARCHITECTURE.md), [migration contract](docs/UPGRADE.md) and [conduct policy](CODE_OF_CONDUCT.md).
