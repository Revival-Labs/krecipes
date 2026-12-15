# Building KRecipes Modern

**Status:** Initial implementation baseline; a successful KRecipes build is not yet recorded.

## Pinned baseline

| Component | Pin | Purpose |
|---|---:|---|
| Rust / Cargo | `1.100.1` | Domain, application and bridge crates |
| Qt | `6.12.1` | Qt Core, Gui and Widgets only |
| CXX-Qt | `0.10.0` | Narrow Rust/QObject bridge |
| CXX | `1.0.176` | Rust/C++ ABI bridge |
| CXX-Qt CMake | commit `64e63f560737b3b7f85ef8267c5918e4b8176d5a` | CMake integration module |
| Corrosion | commit `a1a1aaa057a5da656c06c3d8505b767a4e941709` | Cargo-to-CMake integration |
| CMake | `3.31.12` | Native build orchestration |
| Ninja | `1.13.2` | Native build generator |
| C++ | `C++17` | Qt Widgets and generated/handwritten bridge only |

Ubuntu `24.04 LTS x86_64` is the first build target. Debian 12, Windows 11 and macOS 14.4+ remain build-tested policy rows only; this workflow does not claim results for them.

## Required host packages

On Ubuntu 24.04, provide the GCC 13 toolchain, Python 3 with `venv`, Git, and the Qt 6.12.1 desktop SDK (`qtbase`, including Core, Gui, Widgets and qmake). CMake and Ninja must be the exact versions above. The Qt installation used by CMake and by CXX-Qt must be the same installation.

The repository's GitHub Actions workflow provisions Qt 6.12.1 and installs the pinned CMake/Ninja binaries into a temporary Python virtual environment. Local developers may use the same tool versions from trusted vendor distributions or the official Qt installer.

## Verify toolchain identity

```sh
rustc --version --verbose
cargo --version
cmake --version
ninja --version
g++-13 --version
qmake --version
```

Set `CMAKE_PREFIX_PATH` to the Qt `6.12.1/gcc_64` installation root before configuring. Set `QMAKE` to the absolute `qmake` executable from that same root; CMake passes it explicitly to CXX-Qt so Cargo and CMake cannot silently select different Qt installations.

## Configure, build and test

```sh
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked

cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
```

`CMakePresets.json` selects Ninja, GCC 13, Release mode and the Qt prefix inherited from `CMAKE_PREFIX_PATH`. The CMake integration fetches CXX-Qt-CMake and Corrosion by immutable commit. `Cargo.lock` is a candidate resolution assembled from the pinned CXX-Qt v0.10.0 dependency graph and registry checksum records; it has not yet been accepted by Cargo 1.100.1. The first target-environment validation must run `cargo metadata --locked` and the commands above. If Cargo reports that the lock needs updating or has an invalid package/checksum reference, stop, regenerate the lock with Cargo 1.100.1, review the complete resulting graph and update the third-party register before build/CI acceptance.

## Architecture boundary

- `crates/domain` contains plain Rust domain identity/value types. It has no Qt, database or platform dependency.
- `crates/application` contains application-level startup behavior and depends only on the domain crate.
- `crates/qt-bridge` owns the narrow CXX-Qt QObject bridge. It exposes startup text only; it does not contain business rules or persistence.
- `src/qt` owns `QApplication`, `QMainWindow`, `QWidget`, layouts and labels. It is the only handwritten C++ UI surface in this bootstrap and uses C++17.

No SQLite store, migration adapter, importer/exporter, recipe data, network client, telemetry, account or external service is introduced by this shell.

## Licensing and distribution

New Modern application/source files use `GPL-3.0-or-later` with file-level SPDX metadata. Qt is used dynamically from the pinned SDK and only the Core/Gui/Widgets modules are requested. This is a build configuration, not a distribution-compliance conclusion. No package is produced. Before distributing any build, complete the exact direct/transitive/build-time dependency review, Qt module/plugin review, SPDX SBOM, notices, corresponding-source/relinking requirements and the applicable Qt LTS entitlement review under ADR-0001 and KRE-034.

## Current blockers and validation state

The captured repository baseline did not have a Rust toolchain, Cargo workspace, Qt SDK, CMake project or CI workflow. The implementation patch was prepared against `main` at `694634c142996a0cf506c8803b5b958500acf4b483dc669374b71da78cc35fd0`; Rust/Cargo and Qt build/test commands still need to run in the target environment. The current execution environment does not contain Rust/Cargo or Qt 6.12.1 and has CMake `3.31.6` / Ninja `1.12.1`, not the accepted pins.

KRE-035 is closed as an issue, but at the captured baseline GitHub reports `main` as unprotected and no repository rulesets. Do not merge this patch into `main` until the KRE-035 branch-protection policy is actually enforced. G4 remains separately required.
