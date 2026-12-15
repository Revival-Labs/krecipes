# AUTH-KRE-0020 — KRE-038 CI Prerequisite Repairs

- **Authorization ID:** `AUTH-KRE-0020`
- **State:** `AUTHORIZED — PARTIALLY EXECUTED; LOCKFILE REGENERATION AND CI VALIDATION PENDING`
- **Issue / task:** KRE-038 follow-up — resolve blocking failures in Actions run `49424487980`
- **Authorizing human:** Human Project Owner, as identified in `docs/governance/intake.md`
- **Date granted:** `2026-12-15`
- **Approval reference:** Direct instruction in the project conversation on `2026-12-15`: “Устрани все проблемы”, referring to Actions run `49424487980`.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `873f7edf648e9822d905265b8cec8963384a35e7ff461a2604a9bc2c925598bd` (SHA-256 Git object format)
- **Change category:** `RECOVERY` / `MODERNIZATION` (reproducible dependency lock resolution and CI SDK selection)
- **Risk level:** `MEDIUM`
- **AI capability:** `L3 — Implementer`, limited to this authorization
- **Accepted ADRs:** ADR-0001/0002/0004 `ACCEPTED WITH CONDITIONS`; ADR-0003 `ACCEPTED`, under KRE-034

## 1. Objective

Remove the blockers observed in Actions run `49424487980` without weakening reproducibility, changing approved toolchain versions, adding application dependencies, or changing project support policy.

## 2. Scope and permitted paths

### In scope

- Regenerate `Cargo.lock` with the exact Rust/Cargo `1.100.1` selected by `rust-toolchain.toml`, using the unchanged workspace manifests and dependency pins.
- Validate the generated graph with `cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu` and inspect the resulting transitive dependency/license changes.
- Correct the Qt 6.12.1 Linux x86_64 architecture input in the CI workflow to `linux_gcc_64`.
- Correct the corresponding Qt installation path in build documentation.
- Record the run findings, changes and validation status in CI/build/desktop-shell documentation and this authorization register.

### Files permitted to change

- `Cargo.lock`
- `.github/workflows/build.yml`
- `docs/development/building.md`
- `docs/development/ci-quality-security.md`
- `docs/development/desktop-shell.md`
- `docs/governance/task-authorizations/AUTH-KRE-0020-KRE-038-ci-prerequisite-repairs.md`
- `docs/governance/task-authorizations/README.md`

No other path is authorized.

## 3. Preconditions and technical constraints

- Use Rust/Cargo `1.100.1`; do not use a system Cargo of a different version to produce the lockfile.
- Keep `Cargo.toml` and all crate manifests byte-for-byte unchanged. No direct or transitive dependency may be added by editing a manifest.
- Retain exact direct pins: CXX `1.0.176`, CXX-Qt `0.10.0`, CXX-Qt build/lib `0.10.0`; retain Qt `6.12.1`, CMake `3.31.12`, Ninja `1.13.2`, and the existing immutable CXX-Qt-CMake/Corrosion commits.
- Keep every build/quality/audit Cargo command locked after lockfile generation. Do not remove `--locked` to make CI green.
- Do not add a license exception, cargo-deny suppression, advisory ignore, yanked-version allowance, or secret-scan suppression.
- The Qt workflow target remains Ubuntu `24.04` x86_64 and Qt Core/Gui/Widgets only. The architecture identifier must match the Qt 6.12 Linux x64 SDK layout: `linux_gcc_64`.

## 4. Permitted tools, network and commands

Permitted: local shell/container; Git for local inspection, diff and patch validation; Rust/Cargo `1.100.1`; Python 3 standard library; CMake `3.31.12`; Ninja `1.13.2`; Qt `6.12.1`; official Rust/Qt package metadata; crates.io; the existing pinned GitHub Actions workflow and existing pinned build-system sources. Network access is restricted to resolving dependencies from crates.io and obtaining the pinned Qt SDK / existing pinned build inputs required by the commands below.

Permitted commands:

```sh
cargo --version
rustc --version --verbose
cargo generate-lockfile
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked
cargo install cargo-deny --locked --version 0.22.3
cargo install cargo-cyclonedx --locked --version 0.5.10
cargo deny --locked --target x86_64-unknown-linux-gnu check advisories bans licenses sources
cargo cyclonedx --manifest-path crates/qt-bridge/Cargo.toml --format json --spec-version 1.5 --target x86_64-unknown-linux-gnu --license-strict --override-filename krecipes-modern-rust-sbom
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

The existing GitHub Actions workflow may be observed read-only. Workflow re-runs, branch creation, GitHub content writes, commits, pushes and PR creation are not included.

## 5. Explicit exclusions

- No changes to `Cargo.toml`, crate manifests, `rust-toolchain.toml`, CMake presets, CMake/Corrosion/CXX-Qt source pins, compiler/tool versions, or Qt module set.
- No application/domain/bridge source changes, SQL/SQLite/schema/data-format changes, real recipe data, migration, import/export, legacy source/assets, production databases or external services.
- No changes to `AGENTS.md`, gate definitions, project permissions, GitHub settings/rulesets/branch protection/secrets, issue state, branches, tags, commits, pushes, PRs, merge, package publication, release, or G4 action.
- No CI step that silently regenerates `Cargo.lock`; the lockfile must be committed as an explicit reviewed artifact by the repository owner.

## 6. Acceptance criteria

- [x] Record the exact failure causes from Actions run `49424487980`.
- [x] Correct `arch: linux_gcc_64` in the Qt 6.12.1 Linux x86_64 provisioning input.
- [x] Correct the documented Qt SDK path to `6.12.1/linux_gcc_64`.
- [ ] Regenerate `Cargo.lock` with Cargo `1.100.1` without changing manifests and review the transitive graph.
- [ ] `cargo metadata --locked`, Rust formatting, Clippy and Rust unit tests pass.
- [ ] Cargo-deny and CycloneDX complete successfully with no unreviewed exceptions.
- [ ] Qt SDK provisioning succeeds; CMake configure/build and CTest pass on Ubuntu 24.04 x86_64.
- [ ] A new GitHub Actions run completes all required jobs, including artifact metadata; provenance attestation runs where the event permissions allow it.

## 7. Execution status and limitations

The Qt architecture correction and documentation updates are prepared in the delivered diff. The lockfile has intentionally not been hand-edited. This execution workspace has no `cargo` or `rustc`, does not contain the pinned Rust toolchain or Qt SDK, and cannot resolve outbound hostnames for Rust/Qt package sources. Therefore `cargo generate-lockfile`, Cargo validation, native build/tests, audit/SBOM generation and a new Actions run are `NOT RUN`.

The task is only partially executed. Do not report the CI baseline as green or the run's blockers as fully removed until the remaining unchecked criteria have actual logs/artifacts.

## 8. Gate effects and expiry

This authorization grants one one-time G3 scope for the files and commands listed above. It does not create standing G3 authority and does not authorize GitHub writes, commit, push, PR, merge, release or G4. It expires on delivery of this scoped patch, owner revocation, or discovery of a scope conflict, whichever occurs first.
