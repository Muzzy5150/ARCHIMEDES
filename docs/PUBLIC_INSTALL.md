# Install ARCHIMEDES 1.1.0

The archive was built and tested on Apple Silicon macOS. Use Ghostty for native terminal images. The release runs with ordinary user privileges. For a clean command-line install, run this block in Ghostty. The final line opens the Discovery Atlas.

```sh
(
  set -eu
  work=$(mktemp -d)
  cd "$work"
  file=archimedes-1.1.0-aarch64-apple-darwin.tar.gz
  curl -fL "https://github.com/Muzzy5150/ARCHIMEDES/releases/download/v1.1.0/$file" -o "$file"
  printf '%s  %s\n' c6738ecdce80a0d8ab5f04bd0b6138353bddf0cf66dd4df9b62cf3007ad6d0ba "$file" | shasum -a 256 -c -
  tar -xzf "$file"
  cd archimedes-1.1.0-aarch64-apple-darwin
  shasum -a 256 -c SHA256SUMS >/dev/null
  bin/archimedes --version
  bin/archimedes doctor
  bin/archimedes --skip-intro
)
```

To keep the installation, extract the verified archive into a fresh version-specific directory such as `$HOME/.local/opt/archimedes-1.1.0-aarch64-apple-darwin`. Use its bin/archimedes directly or link it in a directory on PATH. For a first installation into the location above, use:

```sh
mkdir -p "$HOME/.local/bin"
ln -s "$HOME/.local/opt/archimedes-1.1.0-aarch64-apple-darwin/bin/archimedes" "$HOME/.local/bin/archimedes"
export PATH="$HOME/.local/bin:$PATH"
archimedes --version
```

The verified executable SHA-256 is `76cc018402ec17428202234666b061b8948b3f6b84ab20b417a080e307ab72ef`. The shell command `archimedes doctor` reports the storage and configuration locations. Existing releases and research profiles can coexist. Before upgrading, close active sessions, back up the locations reported by doctor, extract alongside the old version and verify the new executable before changing your launcher. To uninstall, remove the launcher you created and its version-specific software directory. Keep separately acquired scientific packs and your research profile. [Backup and recovery](UPGRADE.md)

## Build from source

```sh
git clone --branch v1.1.0 --depth 1 https://github.com/Muzzy5150/ARCHIMEDES.git
cd ARCHIMEDES
cargo build --release --locked
target/release/archimedes --skip-intro
```

The byte-reproduction procedure uses the compiler identified in scripts/release-rustc.txt and the Apple ARM64 target. Fetch the locked dependencies, then run `scripts/build-release.sh`. Compare `shasum -a 256 target/aarch64-apple-darwin/release/archimedes` with the installed executable digest above. Other compilers or profiles can produce different binaries.

## Scientific packs

Run `python3 scripts/neuro_packs.py list` in the extracted distribution, and `python3 scripts/neuro_packs.py inspect --edition flywire630` before acquiring data. Python 3.11+ is required for these management scripts. Each edition has its own conditions. The core remains available with no account or neuroscience dataset installed. [Acquisition, optional environment and offline imports](NEUROSCIENCE.md#install-optional-packs)
