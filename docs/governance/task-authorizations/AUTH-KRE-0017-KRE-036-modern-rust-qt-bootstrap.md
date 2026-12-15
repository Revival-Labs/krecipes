# AUTH-KRE-0017 — KRE-036 Modern Rust + Qt 6 Widgets Bootstrap

- **Authorization ID:** `AUTH-KRE-0017`
- **State:** `PARTIALLY EXECUTED — ONE-TIME G3 CONSUMED AT PATCH DELIVERY; BUILD ACCEPTANCE PENDING`
- **Issue:** `KRE-036` — Bootstrap the clean modern Rust + Qt 6 Widgets desktop application
- **Authorizing human:** Human Project Owner
- **Date granted:** `2026-12-14`
- **Approval reference:** Explicit confirmation in the project conversation on `2026-12-14` of Option A (Ubuntu 24.04 x86_64 first) and the one-time G3 authorization in the stated scope. No GitHub issue/comment approval reference was supplied.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `694634c142996a0cf506c8803b5b958500acf4b483dc669374b71da78cc35fd0`
- **Change category:** `MODERNIZATION`
- **Risk level:** `MEDIUM`
- **AI capability:** `L3 — Implementer`, limited to this authorization
- **Accepted ADRs:** ADR-0001/0002/0004 `ACCEPTED WITH CONDITIONS`; ADR-0003 `ACCEPTED`, under KRE-034

## 1. Authorized objective

Prepare the independently authored Modern desktop application bootstrap for Ubuntu 24.04 LTS x86_64 using the exact ADR-0001 stack. Keep Rust domain/application code independent from Qt, use CXX-Qt as a narrow QObject bridge, and keep Qt Widgets presentation code in C++17. Include reproducible build presets, a pinned dependency manifest/lock candidate, build instructions, clean-room/provenance records and a Linux CI workflow.

## 2. Permitted paths

New files:

- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`
- `CMakeLists.txt`, `CMakePresets.json`, `.editorconfig`, `.gitignore`
- `crates/domain/**`, `crates/application/**`, `crates/qt-bridge/**`, `src/qt/**`
- `.github/workflows/build.yml`, `.github/CODEOWNERS`
- `LICENSE`, `CONTRIBUTING.md`
- `docs/development/building.md`
- `docs/provenance/approved-input-ledger.md`
- this authorization record

Existing files permitted for scoped updates:

- `README.md`, `LICENSES.md`
- `.github/PULL_REQUEST_TEMPLATE.md`
- `docs/governance/KRE-033-owner-decision-record.md`
- `docs/governance/clean-room-development-protocol.md`
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/README.md`
- `docs/architecture/target-architecture.md`
- `docs/provenance/third-party-material-register.md`
- `.github/project-plan/plan.json`

No other path is authorized by this record.

## 3. Pinned technical baseline

- Rust/Cargo `1.100.1`; workspace MSRV `1.88` because the selected `qt-build-utils` build dependency uses `which 8.0.0`.
- Qt `6.12.1`, modules Core/Gui/Widgets only.
- CXX-Qt `0.10.0`; CXX `1.0.176`.
- CMake `3.31.12`; Ninja `1.13.2`; C++17 for Qt/bridge only.
- CXX-Qt-CMake commit `64e63f560737b3b7f85ef8267c5918e4b8176d5a` and Corrosion commit `a1a1aaa057a5da656c06c3d8505b767a4e941709`.
- Ubuntu `24.04 LTS x86_64` is the first build/CI target. Debian 12, Windows 11 and macOS 14.4+ results are not implied.

## 4. Permitted tools, network and commands

Permitted: local Git/shell/Python standard library; Rust/Cargo `1.100.1`; CMake `3.31.12`; Ninja `1.13.2`; Qt `6.12.1` SDK; official Rust/Qt documentation and package sources; crates.io; pinned public CXX-Qt/CMake/Corrosion repositories; GitHub Actions configuration.

Permitted checks:

```sh
rustc --version --verbose
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked
cmake --version
ninja --version
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

Use synthetic-only data. The bootstrap does not create or open a database.

## 5. Explicit exclusions

This authorization does not permit:

- editing `AGENTS.md`, gate definitions, repository permissions or approval policy;
- any change to a `legacy` branch/tree, source import, source mirroring, porting, redistribution or use of uncleared upstream assets/data/tests/generated files;
- real recipe data, user backups, production databases or migration;
- SQLite schema, persistence, import/export, network, telemetry, account or external-service implementation;
- Qt modules beyond Core/Gui/Widgets, QML/Quick, KDE Frameworks or a hosted backend;
- GitHub settings/rulesets/branch protection writes, branch or tag creation, GitHub issue closure, commit, push or PR creation;
- merge, package publication, tag or release, or any G4 action.

`main` was observed unprotected at the captured baseline despite KRE-035 being closed. This task prepares a patch only; do not merge/apply it to `main` until the KRE-035 protection policy is actually enforced and the separate G4 review is complete.

## 6. Acceptance criteria and execution result

- [x] Add an independently authored Rust domain/application shell and a narrow CXX-Qt QObject bridge.
- [x] Add the native Qt 6 Widgets window, CMake/Ninja presets, exact toolchain declarations and pinned CI workflow.
- [x] Record approved inputs, clean-room boundaries, code licence and build dependency identities.
- [x] Preserve legacy and user-data exclusions; do not modify `AGENTS.md`.
- [ ] Validate `Cargo.lock` with `cargo metadata --locked` / `cargo check --locked` using Rust `1.100.1`.
- [ ] Run Rust formatting, Clippy and unit tests.
- [ ] Configure/build with CMake `3.31.12`, Ninja `1.13.2`, Qt `6.12.1` and run the CTest smoke test.
- [ ] Obtain a successful Ubuntu 24.04 x86_64 GitHub Actions run after owner applies the patch through the protected contribution process.

The available execution environment had no `rustc`, Cargo or Qt SDK; it had CMake `3.31.6` and Ninja `1.12.1`, not the accepted versions. The current repository archive was not available locally, and network access from the shell was unavailable. Consequently, no Rust/CMake/Qt build or test is claimed. The delivered Cargo lock candidate is explicitly marked for validation by Cargo before it is treated as a reproducible resolved graph.

## 7. Gate effects and expiry

G1 remains `ACCEPTED WITH LIMITATIONS`; aggregate G2 remains `ACCEPTED WITH CONDITIONS`. This record grants one task-specific G3 for the listed KRE-036 paths only. It does not change or grant standing/global G3 authority. G4 remains `NOT GRANTED`; no commit, push, PR, merge, package or release was performed or authorized.

This one-time authorization is consumed by delivery of the scoped implementation patch. Any additional file, dependency, platform, build/test or configuration work outside the exact listed paths/commands requires a new authorization. The owner may revoke it by a recorded governance decision.
