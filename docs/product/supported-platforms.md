# KRecipes Modern — Supported Platform Policy

- **Document status:** `OWNER-APPROVED PLATFORM BASELINE — 2026-12-14`
- **Issue:** KRE-028
- **Policy:** Linux-first; Windows and macOS are build-tested only for the initial 1.0 support baseline.
- **Dependency:** KRE-027 remains `PLANNED`; KRE-028 must not be marked fully closed until that dependency is resolved.
- **Related requirements:** [Non-Functional Requirements](non-functional-requirements.md), [NFR Acceptance Matrix](../validation/nfr-acceptance-matrix.md).

## 1. Support classes

The terms below have distinct meanings:

- **Officially supported:** the project commits to release packaging, installation/use documentation, core-workflow regression coverage, and defect triage for the named OS/version/architecture. Only rows explicitly marked official receive this status.
- **Build-tested:** CI or an owner-authorized build environment must demonstrate that the selected source revision compiles/links for the named OS. This does not promise a supported installer, a release package, complete runtime/feature testing, or user support.
- **Not supported:** the platform is outside the approved 1.0 validation and support commitment. A successful ad hoc build does not change this status.

## 2. Approved 1.0 platform matrix

| Platform | Minimum OS version | Architecture | 1.0 status | Commitment |
|---|---|---|---|---|
| Ubuntu Linux | Ubuntu 24.04 LTS | x86_64 | `OFFICIALLY SUPPORTED` | Official Linux release target. Release packaging, install/use documentation, core-workflow tests, and support/defect triage are required. |
| Debian Linux | Debian 12 | x86_64 | `BUILD-TESTED — BEST EFFORT` | Build verification only. No official Debian release package or full support commitment is implied. |
| Microsoft Windows | Windows 11 | CI runner architecture must be recorded | `BUILD-TESTED ONLY` | Build/compile verification only. No official Windows 1.0 package or runtime-support commitment. |
| Apple macOS | macOS 14.4 or later | CI runner architecture must be recorded | `BUILD-TESTED ONLY` | Build/compile verification only. No official macOS 1.0 package or runtime-support commitment. |

Linux distributions other than the named Ubuntu and Debian rows are not officially supported by this 1.0 baseline. Debian's build-tested status is best-effort only; it is not equivalent to Ubuntu's official support status.

## 3. Platform boundary and version caveats

1. Ubuntu 24.04 LTS x86_64 is the only official 1.0 desktop support target in this policy.
2. Windows 11 and macOS 14.4+ are required build-test targets, not first-class 1.0 release targets. Windows/macOS installer, upgrade/uninstall, runtime parity, accessibility, and support obligations are explicitly deferred.
3. Debian 12 is an additional best-effort build-test target only.
4. The architecture and build matrix MUST record the actual CI runner image, architecture, Qt version, C++ compiler, Rust toolchain, CMake version, CXX-Qt version, and build result. This platform policy does not pin those tool versions.
5. The minimum OS versions are owner-approved policy floors, not proof of compatibility with an as-yet-unselected Qt minor/patch release or toolchain. Before G2, the selected Qt/CXX-Qt/compiler combination MUST be checked against every required platform row. If a required combination raises the OS floor or drops a row, the owner must explicitly approve the change; the support floor MUST NOT be silently changed.
6. Build-tested status is established only by a successful build for the recorded platform/architecture. It MUST NOT be described as official support based solely on CI compilation.

## 4. Packaging and release policy

For the 1.0 baseline:

- Official desktop release packaging targets Ubuntu 24.04 LTS x86_64.
- Debian 12 may be used for best-effort build verification; official packaging is not required.
- Windows and macOS may receive CI build artifacts for verification, but official installer publication and user-support commitments are out of scope.
- Flatpak or native Ubuntu packaging choice, package signing details, update mechanism, and release artifact formats remain subject to the relevant ADR/G2 and release authorization.
- No platform row authorizes a public package, merge, or release. Each release remains subject to separate G4 review and approval.

## 5. Display and input baseline

The official Ubuntu target MUST satisfy the NFR requirements for:

- a 1024 × 768 logical workspace;
- 100%, 125%, 150%, and 200% display scaling;
- resizable application windows and dialogs;
- mouse and keyboard operation;
- keyboard-only access to all primary workflows;
- visible focus, meaningful accessibility semantics, and applicable contrast requirements;
- manual screen-reader verification with Orca.

The Windows/macOS build-test rows do not imply that these runtime accessibility and display requirements have already passed on those operating systems.

## 6. Change control

Adding an officially supported OS, distribution, OS version, or CPU architecture requires an explicit owner-approved support-matrix change with:

- a named OS/version/architecture;
- reproducible CI/build evidence;
- runtime and packaging test scope;
- installation, update, and recovery expectations;
- accessibility and data-path verification;
- ongoing maintenance and support ownership.

A successful local build, dependency claim, or issue completion does not by itself add a supported platform. Platform-policy changes do not authorize implementation, merge, or release; the applicable G2/G3/G4 gates remain separate.
