# AUTH-KRE-0018 — KRE-037 Modern CI, Code Quality and Supply-Chain Baseline

- **Authorization ID:** `AUTH-KRE-0018`
- **State:** `AUTHORIZED — ONE-TIME G3 CONSUMED AT PATCH DELIVERY; CI RERUN AND BRANCH PROTECTION PENDING`
- **Issue:** `KRE-037` — Implement modern CI, code quality and supply-chain checks
- **Authorizing human:** Human Project Owner, as identified in `docs/governance/intake.md`
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner explicitly confirmed the proposed Variant A G3 scope in the project conversation on `2026-12-15`. No durable GitHub issue/comment approval reference was supplied.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `1c19779acb812ed68cb0c4d7e3543ab106bd462577d6bced4eafdf456a350e01` (64-character SHA-256 Git object ID)
- **Change category:** `MODERNIZATION` (CI/build quality and supply-chain controls; no product behavior change)
- **Risk level:** `MEDIUM`
- **AI capability:** `L3 — Implementer`, limited to this authorization
- **Accepted ADRs:** ADR-0001/0002/0004 `ACCEPTED WITH CONDITIONS`; ADR-0003 `ACCEPTED`, under KRE-034

## 1. Authorized objective

Implement Variant A: one GitHub Actions workflow with independent jobs for build/test, code quality, dependency/licence/vulnerability audit, secret scanning and artifact metadata/provenance. Add deterministic tool pins, a fail-closed baseline suppression policy, local equivalents and documented CI status requirements. Keep Ubuntu 24.04 LTS x86_64 as the only executed platform target.

## 2. Permitted paths

New files:

- `.github/dependabot.yml`
- `.gitleaks.toml`
- `deny.toml`
- `docs/development/ci-quality-security.md`
- `docs/development/ci-suppression-policy.md`
- `docs/governance/task-authorizations/AUTH-KRE-0018-KRE-037-ci-baseline.md`
- `scripts/generate-build-metadata.py`

Existing files permitted for scoped updates:

- `.github/workflows/build.yml`
- `CMakeLists.txt`
- `docs/development/building.md`
- `docs/governance/gate-status.md`
- `docs/governance/task-authorizations/README.md`

No other path is authorized by this record. In particular, `AGENTS.md`, `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, CMake presets, application source, dependency versions, the provenance inventory and all legacy paths are protected from modification by this task.

## 3. Authorized technical baseline

- Build/test target: Ubuntu `24.04 LTS x86_64` only.
- Rust/Cargo `1.100.1`; Qt `6.12.1` (Core/Gui/Widgets); CXX-Qt `0.10.0`; CXX `1.0.176`.
- CMake `3.31.12`; Ninja `1.13.2`; GCC 13; C++17 for Qt/bridge code.
- cargo-deny `0.22.3`; cargo-cyclonedx `0.5.10`; Gitleaks CLI `8.30.1` with pinned Linux x86_64 SHA-256 `551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb`.
- GitHub Actions are pinned by full commit SHA: checkout `3d3c42e5aac5ba805825da76410c181273ba90b1`; install-qt `d325aaf2a8baeeda41ad0b5d39f84a6af9bcf005`; setup-rust-toolchain `166cdcfd11aee3cb47222f9ddb555ce30ddb9659`; upload-artifact `b7c566a772e6b6bfb58ed0dc250532a479d7789f`; download-artifact `018cc2cf5baa6db3ef3c5f8a56943fffe632ef53`; attest `59d89421af93a897026c735860bf21b6eb4f7b26`.
- CMake FetchContent sources remain pinned to CXX-Qt-CMake commit `64e63f560737b3b7f85ef8267c5918e4b8176d5a` and Corrosion commit `a1a1aaa057a5da656c06c3d8505b767a4e941709`.

## 4. Permitted tools, commands and tests

Permitted tools: local shell/container; Git; Python 3 standard library; Bash; `curl`; `sha256sum`; `tar`; Python `venv`/`pip` for the exact pinned CMake/Ninja wheels only; GitHub Actions workflow source/configuration; read-only GitHub repository inspection; official tool/vendor release metadata and documentation. No repository write API is authorized.

Permitted project checks:

```sh
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
cargo install cargo-deny --locked --version 0.22.3
cargo install cargo-cyclonedx --locked --version 0.5.10
cargo deny --locked --target x86_64-unknown-linux-gnu check advisories bans licenses sources
cargo cyclonedx --manifest-path crates/qt-bridge/Cargo.toml --format json --spec-version 1.5 --target x86_64-unknown-linux-gnu --license-strict --override-filename krecipes-modern-rust-sbom
git fetch --no-tags --unshallow origin "${GITHUB_REF}"
git rev-parse --show-object-format
git rev-parse HEAD
gitleaks git --config .gitleaks.toml --redact=100 --no-banner --exit-code 1 --log-opts="--full-history --diff-filter=tuxdb HEAD" .
python3 -m py_compile scripts/generate-build-metadata.py
git diff --check
```

Workflow support commands also include `python3 -m venv`, pinned `pip install --no-deps cmake==3.31.12 ninja==1.13.2`, `rustc --version --verbose`, `cargo --version`, `cmake --version`, `ninja --version`, `g++-13 --version`, `qmake -query QT_VERSION`, HTTPS download of the pinned Gitleaks 8.30.1 Linux x86_64 archive, `sha256sum --check --strict`, and `tar` creation/extraction of the tested binary archive. Git inspection is limited to `git fetch --no-tags --unshallow origin "${GITHUB_REF}"`, `git rev-parse --show-object-format`, `git rev-parse HEAD`, and read-only diff/status checks; it must not enumerate/fetch unrelated refs or tags.

Also permitted: YAML/TOML syntax validation, actionlint where available, synthetic-input tests for the metadata script, SHA-256 verification of the pinned Gitleaks archive, and a disposable patch-apply check against the exact captured baseline.

The vulnerability check may fetch the current RustSec advisory database. This is intentionally freshness-dependent; the audit executable, dependency graph and build toolchain remain pinned. Use synthetic data only. Project lockfile changes are not permitted; if Cargo requires a lock update, stop and request a separate task authorization.

## 5. Explicit exclusions

This authorization does **not** permit:

- edits to `AGENTS.md`, project permissions, gate definitions or approval requirements;
- edits to `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, CMake presets, product code, schemas, data formats or public interfaces;
- dependency version changes, lockfile regeneration or introducing new application/runtime dependencies;
- legacy source/assets import, copying, porting, redistribution, or access to real recipe/user data;
- running builds/tests against unsupported platforms or reporting untested platforms as passing;
- GitHub rulesets, branch protection, required-check settings, repository secrets, organization settings, environments or other GitHub settings writes;
- branch/tag creation, issue closure, commit, push, PR creation, merge, package publication or release;
- accessing private data, long-lived credentials or external services on behalf of the project;
- a G4 action of any kind.

Gitleaks must use the standalone CLI with full redaction and no raw finding artifact. Do not add a Gitleaks organization licence secret. Pass only `HEAD` as the Gitleaks revision using `--log-opts="--full-history --diff-filter=tuxdb HEAD"`; do not use the CLI default `--all` revision set, fetch other refs/tags, or inspect a future Legacy branch. Artifact attestation may use the GitHub OIDC token only within the scoped workflow job and with the documented minimum permissions.

## 6. Acceptance criteria and execution result

- [x] Add one workflow with independent required jobs for build/test, quality, dependency audit, secret scan and artifact metadata.
- [x] Pin direct GitHub Actions by full commit SHA and install scanner/audit tools at exact versions.
- [x] Add compiler warnings-as-errors for the independently authored native application target.
- [x] Add a narrow cargo-deny policy, no pre-approved suppressions, Gitleaks redaction and a local suppression policy.
- [x] Generate a Rust dependency SBOM, artifact manifest and SHA-256 checksums; configure conditional GitHub artifact attestation.
- [x] Document local equivalents and platform limits.
- [x] Preserve Cargo manifests/lockfile, Rust toolchain, application behavior and legacy exclusions.
- [ ] Run the updated workflow successfully on Ubuntu 24.04 x86_64.
- [ ] Verify actual branch protection and required status checks after a separate GitHub-settings authorization.

The task archive referenced by the owner was not present in the execution workspace. The patch was prepared from read-only GitHub API file contents at the stated `main` baseline. The current environment does not provide the pinned Rust/Cargo, Qt SDK, CMake/Ninja combination or Gitleaks runtime; accordingly, no application build, test, cargo-deny, CycloneDX or Gitleaks execution is claimed. Python syntax, configuration syntax and patch integrity were checked locally where available.

## 7. Gate effects and expiry

G1 remains `ACCEPTED WITH LIMITATIONS`; aggregate G2 remains `ACCEPTED WITH CONDITIONS`. This record grants one task-specific G3 for the listed KRE-037 paths only. It does not create standing G3 authority. G4 remains `NOT GRANTED`.

This one-time authorization is consumed by delivery of the scoped patch. A successful CI run must be observed after the patch is applied through the protected contribution process. GitHub branch protection must be configured in a separate authorization, with the repository plan/settings verified first. No commit, push, PR, merge, tag, package or release was performed or authorized by this record.
