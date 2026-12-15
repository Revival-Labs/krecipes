# CI Quality, Security and Supply-Chain Baseline

**Status:** `PROPOSED IMPLEMENTATION PATCH — G3 AUTHORIZED FOR KRE-037; CI RERUN AND BRANCH PROTECTION PENDING`

See [Building KRecipes Modern](building.md) for the application build commands and the [CI Baseline and Suppression Policy](ci-suppression-policy.md) for exception handling.

## Scope and platform boundary

The `Modern CI baseline` workflow is the required automation for independently authored Modern changes. It runs on pull requests targeting `main`, pushes to `main`, manual dispatches and a weekly schedule. The only build/test target is `Ubuntu 24.04 LTS x86_64`. Debian 12, Windows 11 and macOS 14.4+ are not executed or reported as passing.

## Required jobs

| Job ID | Required check | Responsibilities |
|---|---|---|
| `build-test` | Yes | Validate the locked Cargo graph, run Rust unit tests, configure/build the Qt 6 Widgets application with the pinned CMake/Ninja toolchain, run CTest, and archive and upload the tested Linux binary (the tar wrapper preserves its executable mode). |
| `code-quality` | Yes | Rust formatting and Clippy with warnings denied. The Qt bridge is compiled by the CMake build rather than standalone Clippy because its build integration is driven by CMake and the selected Qt SDK. |
| `privacy-baseline` | Yes | Scan production C++/Rust sources and the locked dependency graph for runtime network/telemetry integrations and unredacted logging sinks. |
| `dependency-audit` | Yes | Run cargo-deny advisories, bans, licence and source checks; generate the target Rust dependency SBOM with cargo-cyclonedx. |
| `secret-scan` | Yes | Scan the complete history reachable from the current checkout ref with Gitleaks, full redaction and no uploaded raw finding report; do not enumerate other refs or tags. |
| `artifact-metadata` | Yes | Run only after all required quality/security/build jobs succeed; combine the tested binary (downloaded from a tar archive that preserves its executable mode) and SBOM and generate a manifest plus SHA-256 checksums. |
| `attest-provenance` | Conditional | Generate a GitHub artifact attestation when the event has the token permissions required by GitHub. It is not a branch-protection required check and is skipped for fork and Dependabot pull requests. |

The required job identifiers are stable names for a future branch-protection ruleset. This patch does not configure GitHub branch protection or select repository settings. That remote operation requires separate authorization under KRE-034 `G2-COND-004`.

## Core privacy gate

The `privacy-baseline` job runs `python3 scripts/check-privacy-baseline.py` against first-party production C++/Rust sources and `Cargo.lock`. It rejects direct Qt/console/Rust logging sinks, known runtime network APIs, telemetry/crash-reporting SDKs and unapproved network/telemetry crates. The check is intentionally static and is not presented as a proof that every possible indirect runtime path is absent.

The `build-test` job compiles a dedicated Qt Core test executable. CTest invokes `scripts/test_privacy_log.py`, which sends synthetic recipe text and a synthetic local path through Qt warning/critical diagnostics and requires exact fixed output with no private canary values. The Qt message handler emits only fixed severity markers; the Rust panic hook discards the panic payload without emitting text.

`artifact-metadata` depends on `privacy-baseline` as well as build, code-quality, dependency-audit and secret-scan. A failed privacy check therefore prevents the provenance-ready CI artifact and downstream attestation jobs. GitHub branch protection is still disabled under the separately recorded repository-settings boundary; this workflow does not claim that GitHub prevents a direct push or merge.

## Deterministic inputs and changing vulnerability data

The workflow pins the Rust toolchain through `rust-toolchain.toml`, Qt `6.12.1`, CMake `3.31.12`, Ninja `1.13.2`, GCC 13, cargo-deny `0.22.3`, cargo-cyclonedx `0.5.10`, Gitleaks `8.30.1`, and third-party GitHub Actions by full commit SHA. CMake FetchContent inputs remain pinned to the immutable CXX-Qt-CMake and Corrosion commits already recorded in `CMakeLists.txt`.

The runner label is the supported GitHub-hosted `ubuntu-24.04` image. GitHub updates hosted runner images independently; CI records image identity and compiler/toolchain versions in metadata rather than claiming the image itself is immutable. The RustSec advisory database is refreshed during the vulnerability check. It is intentionally time-dependent so newly published advisories are not hidden by a stale, frozen database.

Every project Cargo command that validates or builds the workspace uses `--locked`. The SBOM job validates the graph with `cargo metadata --locked` before generation and checks that `Cargo.lock` is unchanged afterwards. This one-time authorized follow-up updates the CXX pin to `1.0.195` to fix `RUSTSEC-2026-0202` and adds exact `=0.1.0` versions to the two internal path dependencies. Regenerate and review `Cargo.lock` with Cargo `1.100.1` as documented in [Building KRecipes Modern](building.md); subsequent CI commands remain locked and CI must not rewrite the lockfile.

The KRE-038 CI follow-up explicitly updates the CXX pin to `1.0.195` to include the fix for `RUSTSEC-2026-0202`, and adds exact `=0.1.0` versions to the two internal path dependencies so cargo-deny does not interpret them as wildcard requirements. Regenerate and review `Cargo.lock` with Cargo `1.100.1` as documented in [Building KRecipes Modern](building.md), then keep all CI dependency commands locked. This is a one-time dependency update, not a workflow-time lockfile rewrite.

## Dependency and licence policy

`deny.toml` limits the graph to `x86_64-unknown-linux-gnu`, checks the current RustSec advisory database, rejects yanked crates, rejects wildcard requirements, rejects unknown registries and git sources, and accepts only the currently reviewed SPDX expressions `Apache-2.0`, `MIT` and the owner-selected `GPL-3.0-or-later`. Licence inference confidence must be at least `0.93`.

Multiple versions are currently warnings rather than blanket failures because the captured lock contains platform-specific Windows support crate versions that are not part of the only executed Linux target. The warnings must remain visible and be reviewed; no crate/version suppression is added by this patch. The cargo SBOM records the Rust dependency closure rooted at `krecipes_qt_bridge`. Qt SDK binaries, system packages, compiler and CMake integration sources are described separately in build metadata and remain subject to the full SBOM/licence closure and distribution review in `G2-COND-002`.

An accepted CI audit is not legal advice or a distribution clearance. A dependency with an unknown or unapproved licence fails until the Human Project Owner has reviewed and approved the exact package/version and the allowlist change has its own traceable rationale.

## Vulnerability scanning

The `dependency-audit` job uses cargo-deny `0.22.3` and the RustSec advisory database. The `ignore` array is empty. Vulnerability and unsound advisories are errors in the pinned cargo-deny release; yanked crates are explicitly denied. No ignored advisory or yanked version is pre-approved.

## Secret scanning and log handling

The `secret-scan` job fetches the complete history reachable from the current checkout ref only and invokes Gitleaks CLI `8.30.1`. It does not enumerate other branches or tags, preserving the Modern/Legacy repository boundary. The downloaded Linux x86_64 archive is checked against the pinned SHA-256 digest before execution. `--redact=100` is mandatory; verbose output and raw report artifacts are prohibited. The workflow does not require repository, organization or personal secrets. GitHub's short-lived `GITHUB_TOKEN` is available only through the Actions runtime and is not echoed or placed in artifacts. Artifact attestation uses GitHub OIDC rather than a long-lived signing secret.

The Gitleaks Action is not used because the action's published usage requires a separate licence secret for organization repositories. The standalone CLI provides the required secret scan without adding that secret to the repository.

## Artifact metadata and attestations

The metadata job runs only after every required quality/security/build job passes. It creates:

- `artifact-manifest.json`, containing source/repository/ref/event/run identity, runner identity, target, tool versions, file sizes and SHA-256 digests;
- `SHA256SUMS`, covering the binary, Rust SBOM and toolchain/build-dependency metadata;
- `toolchain.json` and `build-dependencies.json`, recording exact versions and immutable integration/action identities.

The final bundle is uploaded as a 14-day Actions artifact and is not published as a GitHub Release or package. The attestation job is enabled for push, manual and scheduled runs and same-repository PRs; fork PRs and Dependabot pull requests do not receive the attestation step; only same-repository trusted PRs and non-PR repository events are eligible. This conditional attestation is not a claim that a fork artifact has verified provenance.

## Local equivalents

From the repository root, with the exact Ubuntu 24.04 x86_64 toolchain installed:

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

if [ "$(git rev-parse --is-shallow-repository)" = "true" ]; then
  current_branch="$(git symbolic-ref --quiet --short HEAD)" || {
    echo "Use a named local branch when fetching current-ref history for Gitleaks." >&2
    exit 2
  }
  git fetch --no-tags --unshallow origin "refs/heads/${current_branch}"
fi
gitleaks git --config .gitleaks.toml --redact=100 --no-banner --exit-code 1 --log-opts="--full-history --diff-filter=tuxdb HEAD" .

python3 scripts/generate-build-metadata.py \
  --binary build/linux-ci/krecipes-modern \
  --sbom crates/qt-bridge/krecipes-modern-rust-sbom.json \
  --output-dir build/ci-artifacts
```

The local Gitleaks CLI must be `8.30.1` and must match the pinned official Linux x86_64 release SHA-256 when reproducing the Ubuntu job. Local metadata generation probes the installed toolchain, rejects version mismatches, and refuses to emit a Linux x86_64 artifact manifest from an unsupported host.

## Required-check enforcement status

The required job names are documented, but GitHub branch protection is currently disabled on `main`. The CI workflow alone does not enforce required checks. A separate owner-authorized repository-settings task must configure branch protection/rulesets after confirming the applicable GitHub plan and settings support. Until that is done, the `branch-protected` acceptance criterion remains open.

## Incident analysis: Actions run 49424487980

The run for commit `873f7edf648e9822d905265b8cec8963384a35e7ff461a2604a9bc2c925598bd` (`2026-12-14T23:57:44Z`) completed with the following outcomes:

| Job | Result | Finding |
|---|---|---|
| `secret-scan` | `PASS` | Gitleaks completed successfully; no scanner failure was reported. |
| `code-quality` | `FAIL` | `cargo metadata --locked` refused to update the provisional `Cargo.lock`; formatting and Clippy were skipped. |
| `dependency-audit` | `FAIL` | The same lockfile validation failed before cargo-deny or CycloneDX ran. |
| `build-test` | `FAIL` | Qt provisioning failed before Rust/CMake build or CTest. The action was passed the obsolete Linux architecture identifier `gcc_64`; Qt 6.7+ Linux x64 uses `linux_gcc_64`. |
| `artifact-metadata` | `SKIPPED` | Its required build, quality and audit jobs did not pass. |
| `attest-provenance` | `SKIPPED` | The metadata job did not produce an artifact bundle. |

The Qt architecture input is corrected in the follow-up CI repair patch and the local build documentation now names `6.12.1/linux_gcc_64`. Qt version, modules and dependency pins are unchanged.

The Cargo lockfile is explicitly marked as a candidate and has not passed validation under the pinned Cargo `1.100.1`. It must be regenerated from the existing workspace manifests with that exact Cargo version, then validated with `cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu`. The manifests and dependency declarations must remain unchanged; review the regenerated transitive graph and retain the audit/SBOM gates. Do not remove `--locked`, silently rewrite the lock during CI, or hand-edit checksums/dependency edges.

The execution workspace used to prepare this follow-up does not contain `cargo`/`rustc`, the pinned Qt SDK, or outbound access to crates.io/static.rust-lang.org. Therefore the Qt action input fix is prepared, but Cargo lock regeneration, pinned native build, the three Linux tests, and CI rerun remain `NOT RUN`. No successful build, audit, SBOM, artifact, or attestation is claimed from this patch.

## Incident analysis: Actions run 49429389538

The run for commit `96c79356d4f4ce72011cb9cdc75b3c8ad69994381b879cd8c1fff786c6e6396e` (`2026-12-15T00:28:40Z`) completed with the following outcomes:

| Job | Result | Finding |
|---|---|---|
| `secret-scan` | `PASS` | Gitleaks completed successfully. |
| `code-quality` | `PASS` | Locked Cargo metadata, `cargo fmt --check`, and Clippy all passed. |
| `build-test` | `FAIL` | Qt 6.12.1 provisioning passed; the job stopped because PyPI has no `cmake==3.31.12` distribution. Rust tests, CMake configure/build, CTest and the binary archive step were skipped. |
| `dependency-audit` | `FAIL` | `cxx 1.0.176` is affected by `RUSTSEC-2026-0202`; cargo-deny also reports wildcard path dependencies for the application/domain and Qt-bridge/application edges, and rejects `Zlib` and `Unicode-3.0` under the current license allowlist. SBOM generation was skipped. |
| `artifact-metadata` | `SKIPPED` | Required build, quality and audit jobs did not all pass. |
| `attest-provenance` | `SKIPPED` | No provenance-ready artifact bundle was produced. |

This follow-up downloads the official Kitware CMake 3.31.12 Linux x86_64 archive and verifies its SHA-256 digest before adding it to `PATH`; Ninja remains pinned to `1.13.2`. It also updates the direct CXX pin to `1.0.195` (the first fixed release for `RUSTSEC-2026-0202`) and declares the exact versions of the two internal path dependencies. `Cargo.lock` must be regenerated and reviewed with the pinned Cargo 1.100.1 using the command in `building.md`; that operation was not run while preparing this patch because this environment has no Rust/Cargo installation and cannot resolve external hosts.

The `Zlib` and `Unicode-3.0` license rejections are deliberately not suppressed or allowlisted by this patch. They require a separate explicit Human Project Owner licensing decision. Until that review is recorded and the allowlist is amended under a separate authorization, the `dependency-audit` job is expected to remain red at the license check even after the CXX advisory and wildcard findings are resolved. No successful build, native test, SBOM, artifact-metadata job or provenance attestation is claimed from this patch.
