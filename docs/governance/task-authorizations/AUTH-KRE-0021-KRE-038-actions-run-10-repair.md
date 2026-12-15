# AUTH-KRE-0021 — KRE-038 Actions Run 10 Repair

- **Authorization ID:** `AUTH-KRE-0021`
- **State:** `AUTHORIZED — PATCH DELIVERED; LOCKFILE VALIDATION AND CI ACCEPTANCE PENDING`
- **Issue / task:** KRE-038 follow-up — resolve actionable failures in Actions run `49429389538`
- **Authorizing human:** Human Project Owner, as identified in `docs/governance/intake.md`
- **Date granted:** `2026-12-15`
- **Approval reference:** Direct instruction in the project conversation on `2026-12-15`: “Устрани и отдай файл .diff”, referring to Actions run `49429389538`.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `96c79356d4f4ce72011cb9cdc75b3c8ad69994381b879cd8c1fff786c6e6396e` (SHA-256 Git object format)
- **Change category:** `RECOVERY` / `MODERNIZATION`
- **Risk level:** `MEDIUM`
- **AI capability:** `L3 — Implementer`, limited to this authorization
- **Accepted ADRs:** ADR-0001/0002/0004 `ACCEPTED WITH CONDITIONS`; ADR-0003 `ACCEPTED`, under KRE-034

## 1. Objective

Repair the build-tool provisioning failure, remove the CXX security advisory by selecting the first fixed CXX release, and make the two internal path dependencies explicit for cargo-deny. Preserve pinned Qt, CMake, Ninja, Rust/Cargo, CXX-Qt and native build integration versions. Preserve the existing license policy until the Human Project Owner reviews the newly reported SPDX identifiers.

## 2. Scope and permitted paths

### In scope

- Replace the unavailable PyPI `cmake==3.31.12` installation with the official Kitware CMake 3.31.12 Linux x86_64 archive, verifying the published SHA-256 digest before extraction.
- Keep Ninja pinned to `1.13.2` and verify the installed CMake/Ninja versions in CI.
- Update the workspace CXX exact pin from `1.0.176` to `1.0.195`, the first release identified by `RUSTSEC-2026-0202` as containing its fix.
- Add exact package versions to the two internal path dependencies (`krecipes_domain` and `krecipes_application`) without changing their source paths or behavior.
- Regenerate `Cargo.lock` with the exact Cargo `1.100.1`, inspect the full dependency graph and validate it with `cargo metadata --locked`.
- Update build/CI documentation and this authorization register to record findings, changes and checks.

### Files permitted to change

- `.github/workflows/build.yml`
- `Cargo.toml`
- `Cargo.lock`
- `crates/application/Cargo.toml`
- `crates/qt-bridge/Cargo.toml`
- `docs/development/building.md`
- `docs/development/ci-quality-security.md`
- `docs/governance/task-authorizations/AUTH-KRE-0021-KRE-038-actions-run-10-repair.md`
- `docs/governance/task-authorizations/README.md`

No other path is authorized.

## 3. Preconditions and technical constraints

- Use Rust/Cargo `1.100.1` for the lockfile update and all validation.
- Preserve the direct pins for Rust/Cargo `1.100.1`, Qt `6.12.1`, CXX-Qt `0.10.0`, CXX-Qt build/lib `0.10.0`, CMake `3.31.12`, Ninja `1.13.2`, GCC 13 and the immutable CXX-Qt-CMake/Corrosion commits. The only approved dependency pin change is CXX `1.0.176` to `1.0.195`.
- Keep all Cargo build, validation, audit and SBOM commands locked after the explicit lockfile regeneration.
- Keep the Qt module set and target platform unchanged.
- Do not add `Zlib` or `Unicode-3.0` to `deny.toml`; do not add license clarifications, advisory ignores, ban suppressions or source exceptions under this authorization.
- Do not describe the dependency audit or CI run as green while either license remains rejected.

## 4. Permitted tools and commands

Permitted: local shell; Git for local inspection, diff and patch validation; Rust/Cargo `1.100.1`; Python 3; `curl`, `sha256sum`, `tar`; the official Kitware CMake `3.31.12` Linux x86_64 release archive; Ninja `1.13.2`; the existing pinned Qt `6.12.1` SDK; crates.io and RustSec package/advisory metadata.

Permitted commands include:

```sh
cargo --version
cargo update -p cxx --precise 1.0.195
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked
cargo deny --locked --target x86_64-unknown-linux-gnu check advisories bans licenses sources
cargo cyclonedx --manifest-path crates/qt-bridge/Cargo.toml --format json --spec-version 1.5 --target x86_64-unknown-linux-gnu --license-strict --override-filename krecipes-modern-rust-sbom
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
git diff --check
```

The CI workflow may be observed read-only. This authorization permits preparing and delivering a local `.diff` only; workflow reruns, branch creation, GitHub writes, commits, pushes and PR creation are excluded.

## 5. Explicit exclusions

- No changes to `deny.toml`, license allowlists or clarifications, `rust-toolchain.toml`, `CMakePresets.json`, Qt version/modules, CXX-Qt version, CMake/Ninja versions, GCC version, CMake integration pins or build presets.
- No product source, UI behavior, database, schema, recipe data, migration, import/export, legacy source/assets or platform-support policy changes.
- No changes to `AGENTS.md`, gate definitions, repository settings, secrets, issue state, branches, tags, commits, pushes, PRs, merge, package publication, release or G4 action.
- No claim that `Zlib` or `Unicode-3.0` has been accepted. A separate owner licensing decision and authorization are required before changing the allowlist.

## 6. Acceptance criteria

- [x] Record failures from Actions run `49429389538`.
- [x] Replace the unavailable PyPI CMake distribution with the checksum-verified official Kitware archive.
- [x] Update CXX pin to the first fixed release for `RUSTSEC-2026-0202`.
- [x] Add exact versions to the two internal path dependencies.
- [ ] Regenerate and review `Cargo.lock` with Cargo `1.100.1`; `cargo metadata --locked` passes.
- [ ] Formatting, Clippy, Rust unit tests, dependency advisories/bans and SBOM generation complete.
- [ ] Qt SDK provisioning, CMake configure/build and CTest pass on Ubuntu 24.04 x86_64.
- [ ] All required Actions jobs complete. The license job remains explicitly pending until separate owner approval for the rejected SPDX identifiers.

## 7. Execution status and limitations

The delivered patch contains the workflow, manifest and documentation changes. The lockfile has not been regenerated because this execution environment contains no `cargo` or `rustc` and cannot resolve external hosts. Run `cargo update -p cxx --precise 1.0.195` with the repository's pinned Cargo `1.100.1`, review the resulting `Cargo.lock`, and then run the locked validation commands above. No Cargo build, native build, test, audit, SBOM, Actions rerun or attestation is claimed as executed here.

The current license allowlist intentionally remains unchanged. `cargo deny` is expected to continue reporting `Zlib` and `Unicode-3.0` until the Human Project Owner completes a separate licensing review and authorizes any allowlist modification.

## 8. Gate effects and expiry

This is a one-time G3 authorization limited to the exact paths and commands listed above. It does not create standing G3 authority and does not authorize GitHub writes, commits, pushes, PRs, merge, release or G4. It expires on delivery of this patch, owner revocation or discovery of a scope conflict, whichever occurs first.
