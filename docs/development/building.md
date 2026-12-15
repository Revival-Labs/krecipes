# Building KRecipes Modern

**Status:** Initial implementation baseline; a successful KRecipes build is not yet recorded.

For the automated build, quality and supply-chain checks, see [CI Quality, Security and Supply-Chain Baseline](ci-quality-security.md). The exception process is defined in the [CI Baseline and Suppression Policy](ci-suppression-policy.md).

For the native shell, navigation, preferences, themes and smoke-test procedure, see [Modern Desktop Shell](desktop-shell.md). The P2 cross-platform launch matrix and its current evidence status are recorded there.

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

Ubuntu `24.04 LTS x86_64` is the only official build/test target. Debian 12, Windows 11 and macOS 14.4+ remain policy rows only; this workflow does not claim results for them.

## Required host packages

On Ubuntu 24.04, provide the GCC 13 toolchain, Python 3 with `venv`, Git, `curl`, `tar`, `sha256sum`, and the Qt 6.12.1 desktop SDK (`qtbase`, including Core, Gui, Widgets and qmake). CMake and Ninja must be the exact versions above. The Qt installation used by CMake and by CXX-Qt must be the same installation.

The GitHub Actions workflow provisions Qt 6.12.1 and installs the pinned CMake/Ninja binaries into a temporary Python virtual environment. Local developers may use the same tool versions from trusted vendor distributions or the official Qt installer.

## Verify toolchain identity

```sh
rustc --version --verbose
cargo --version
cmake --version
ninja --version
g++-13 --version
qmake -query QT_VERSION
```

Set `CMAKE_PREFIX_PATH` to the Qt `6.12.1/linux_gcc_64` installation root before configuring. Set `QMAKE` to the absolute `qmake` executable from that same root; CMake passes it explicitly to CXX-Qt so Cargo and CMake cannot silently select different Qt installations.

## Configure, build and test

```sh
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu
cargo fmt --all -- --check
cargo clippy --workspace --exclude krecipes_qt_bridge --all-targets --locked -- -D warnings
cargo test --workspace --exclude krecipes_qt_bridge --locked

cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
```

`CMakePresets.json` selects Ninja, GCC 13, Release mode and the Qt prefix inherited from `CMAKE_PREFIX_PATH`. The CMake integration fetches CXX-Qt-CMake and Corrosion by immutable commit. `Cargo.lock` must validate under Cargo 1.100.1; every command that resolves project dependencies must keep it unchanged. If Cargo reports that the lock needs updating or has an invalid package/checksum reference, stop, do not regenerate it under this task, and obtain separate owner authorization for a dependency-resolution task.

The native `krecipes-modern` target uses `-Wall -Wextra -Wpedantic` and treats compiler warnings as errors. The policy applies to independently authored native application code, not to fetched build-system dependencies or generated third-party sources. Rust formatting and Clippy apply to the domain/application crates; the Qt bridge is compiled by the CMake build with its pinned SDK.

## Dependency, licence and vulnerability checks

Install the exact audit tools without modifying the project manifests or lockfile:

```sh
cargo install cargo-deny --locked --version 0.22.3
cargo install cargo-cyclonedx --locked --version 0.5.10

cargo deny --locked --target x86_64-unknown-linux-gnu check advisories bans licenses sources
cargo cyclonedx \
  --manifest-path crates/qt-bridge/Cargo.toml \
  --format json \
  --spec-version 1.5 \
  --target x86_64-unknown-linux-gnu \
  --license-strict \
  --override-filename krecipes-modern-rust-sbom
```

The SBOM is written next to the Qt bridge manifest as `crates/qt-bridge/krecipes-modern-rust-sbom.json`. The bridge crate depends on the application crate, which depends on the domain crate, so the target SBOM contains the Cargo dependency closure for the Modern Rust bridge. It does not enumerate Qt SDK binaries, GCC, CMake/Ninja, or the GitHub runner image. Those are recorded separately in `build-dependencies.json` and `toolchain.json`; this metadata is not a substitute for the complete Qt/system dependency and distribution review required by KRE-034 `G2-COND-002`.

`cargo deny` uses the current RustSec advisory database. The tool version and dependency graph are pinned; advisory data intentionally stays current, so vulnerability results may change between runs. The configuration contains no advisory ignores or licence exceptions. Unknown licences, unapproved sources, yanked crates and known advisories fail the required check. Duplicate versions are reported as warnings until the current platform-specific duplicates are reviewed; no duplicate suppression is pre-populated.

## Secret scanning

The CI job uses the official Gitleaks CLI `8.30.1` and verifies the Linux x86_64 release archive against its published SHA-256 digest before execution. The Gitleaks GitHub Action is deliberately not used: its current documentation requires an additional licence secret for organization repositories. The CLI avoids that secret and keeps the scan local to the runner.

Reproduce the CI scan against the current checkout ref only. Fetch its ancestry without tags or other refs when the checkout is shallow:

```sh
if [ "$(git rev-parse --is-shallow-repository)" = "true" ]; then
  current_branch="$(git symbolic-ref --quiet --short HEAD)" || {
    echo "Use a named local branch when fetching current-ref history for Gitleaks." >&2
    exit 2
  }
  git fetch --no-tags --unshallow origin "refs/heads/${current_branch}"
fi
gitleaks git --config .gitleaks.toml --redact=100 --no-banner --exit-code 1 --log-opts="--full-history --diff-filter=tuxdb HEAD" .
```

Do not enable verbose output, write an unredacted report, or put raw findings into an issue or build artifact. The initial suppression baseline is empty. The workflow passes `HEAD` explicitly through `--log-opts` and does not use Gitleaks' default `--all` revision set; a future `legacy` branch or unrelated tag is outside this scan scope.

## Build metadata and provenance

After all required jobs pass, CI combines the tested Linux binary and the Rust SBOM and creates:

- `artifact-manifest.json` — source commit, workflow run, target, toolchain identity, file sizes and SHA-256 digests;
- `SHA256SUMS` — SHA-256 checksums for the binary, SBOM and toolchain/build-dependency metadata;
- `toolchain.json` and `build-dependencies.json` — captured tool versions and immutable integration/action identities.

The resulting 14-day GitHub Actions artifact is a CI validation artifact, not a release package. GitHub Artifact Attestations are created only where the triggering event has the required token permissions (pushes, manual/scheduled runs and same-repository PRs). Attestation is not a release or G4 approval. It is skipped for fork pull requests and Dependabot pull requests because those events do not have the same trusted OIDC permission model. No tag, Release, package publication or branch-protection change is performed by this workflow.

## Current validation state

The repository's `main` baseline for this patch is `1c19779acb812ed68cb0c4d7e3543ab106bd462577d6bced4eafdf456a350e01`. The previous CI run failed during checkout before any build or test step executed. The repository uses 64-character SHA-256 Git object IDs; the old workflow used `actions/checkout` v4. The v6.0.3 changelog records a SHA-256 repository checkout fix, and this patch pins `actions/checkout` v7.0.1 by full commit SHA. The checkout-version mismatch is the leading explanation for the observed failure (`INFERRED`), not a confirmed diagnosis until a new Actions run succeeds.

The source archive mentioned in the task was not present in the current execution workspace. The patch was therefore prepared against the live GitHub `main` file contents at the baseline SHA above. No local working-tree status could be inspected. No Rust, CMake, Qt, Cargo-deny, CycloneDX or Gitleaks runtime checks are claimed as executed in this environment. A successful CI run is still required before build acceptance can be claimed.

KRE-035 is closed as an issue, but GitHub currently reports `main` as unprotected. Branch protection and required status checks are not configured by this patch; a separate authorization is required under `G2-COND-004`. Do not merge this patch until branch protection is actually enforced and the separate G4 review is complete.
