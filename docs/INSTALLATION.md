# Install the workstation

The primary tested target is Apple Silicon macOS. The local release archive contains bin/archimedes, SHA256SUMS, a CycloneDX software inventory, source credits and data manifests. Verify the outer SHA-256 against the acceptance receipt. After extracting the archive, run `shasum -a 256 -c SHA256SUMS` inside its top directory. Run `bin/archimedes doctor`, then `bin/archimedes --skip-intro`. For core-only use, the single executable can be copied to a user-owned directory on PATH. For optional neuroscience adapters keep the extracted directory intact and link its bin/archimedes onto PATH. [Neuroscience setup and local imports](NEUROSCIENCE.md#install-optional-packs)

From a source checkout use `cargo build --release --locked` and `cargo install --locked --path .`. Once all locked dependencies are cached these commands accept `--offline`. Normal use runs offline. RDKit, Gemmi, ngspice, the optional CAD conversion tools, Qiskit and a provider account are independent of basic installation.

For a reproducibility check use the compiler recorded in scripts/release-rustc.txt. Run scripts/build-release.sh in two clean copies of the same source. The script verifies the compiler and normalizes compilation paths. Use scripts/package-release.py with the resulting executable, a new archive name and its --source-commit. The archive is prepared locally. A registry release and a Homebrew formula require separate publication decisions.

Before upgrading, close running sessions and back up the research and configuration directories reported by doctor. The schema upgrade retains a pre-upgrade snapshot. Uninstall a copied executable by removing just that file. For a Cargo installation use `cargo uninstall archimedes`. Personal documents, recovery journals and the notebook database live outside the executable. [Data migration and recovery](UPGRADE.md)

For the certified 1.0.0 archive, compare the archive, executable and exact source/tag commit with its adjacent release.json and acceptance receipt. Use a separate temporary profile when testing a historical database. [1.0.0 certification](FINAL_CERTIFICATION.md)
