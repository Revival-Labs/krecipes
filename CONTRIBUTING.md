# Contributing to KRecipes Modern

KRecipes Modern is an independently authored, local-first desktop application. Contributions must follow `AGENTS.md`, the [clean-room development protocol](docs/governance/clean-room-development-protocol.md), the [approved-input ledger](docs/provenance/approved-input-ledger.md), and the applicable task authorization.

## Clean-room and provenance requirements

- Use only documents and technical references recorded in the approved-input ledger for the authorized purpose.
- Do not inspect, copy, translate, port or adapt historical KRecipes source, generated code, tests, fixtures, artwork, sample recipes, databases or private preservation bundles.
- Declare prior exposure to historical source or assets before accepting an implementation task. Stop and report possible contamination or unclear provenance.
- Use synthetic data only. Do not use real recipe collections, user backups, production databases or personal data.
- Every contribution must identify its author, approved-input IDs, provenance, source exposure and intended file-level SPDX licence.

## Code and licence rules

New Modern application/source code is licensed under `GPL-3.0-or-later`. Preserve the file-level SPDX headers. The code licence does not apply by implication to documentation, artwork, fixtures, datasets or third-party components. Do not add a dependency, Qt module, plugin, asset or generated file without recording its exact version/source, licence and purpose in the third-party register and obtaining the applicable review.

Contributions must include a Developer Certificate of Origin 1.1 sign-off (`git commit -s`) when committed by the contributor. DCO sign-off does not replace provenance review or grant rights in third-party material. Follow REUSE Specification 3.3 for file-level copyright and licence metadata.

## Architecture boundaries

- Rust owns domain and application behavior.
- Qt 6 Widgets owns the desktop presentation layer.
- CXX-Qt is a narrow QObject bridge; it is not a general Rust binding for QWidget APIs.
- C++17 is limited to Qt Widgets and bridge code.
- Keep domain/application crates independent of Qt and concrete storage implementations.
- Do not add SQLite schemas, migrations, data import/export, telemetry, networking or external services in this bootstrap task.

## Development checks

Use the exact tool versions in `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `CMakeLists.txt` and `CMakePresets.json`. Follow [the build guide](docs/development/building.md). Do not float tool or dependency versions; dependency changes require review of the full affected graph and licensing obligations.

## Pull requests and gates

Every contribution requires an explicit scope and applicable task authorization. A passing CI run or PR approval is not G4. Do not merge, create tags or publish releases without the required separate owner G4 review and approval. The `legacy` branch remains absent until path-level rights clearance and a separate source-import authorization are recorded.
