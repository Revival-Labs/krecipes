# EVIDENCE-0025 — Owner-Selected Immutable Modern Stack and Toolchain Validation

- **Evidence ID:** `EVIDENCE-0025`
- **Type:** `OFFICIAL_DOCUMENTATION / TECHNOLOGY_RESEARCH / TOOLCHAIN`
- **Capture date:** `2026-12-14`
- **Responsible reviewer:** AI-assisted documentation review under the one-time KRE-030 authorization; the Human Project Owner selected the baseline recorded in this evidence on `2026-12-14`.
- **Repository:** `Revival-Labs/krecipes`, branch `main`
- **Related records:** `KRE-027`, `KRE-028`, `KRE-030`, `KRE-033`, `KRE-034`, `ADR-0001`, `docs/product/supported-platforms.md`, `AUTH-KRE-0013`
- **Evidence status:** Source metadata and vendor requirements below are `CONFIRMED` as observed on the capture date. End-to-end KRecipes compatibility remains `UNKNOWN` / `NOT RUN`.

## 1. Purpose and boundary

This record validates the existence and declared minimum requirements of the exact tool versions selected by the Human Project Owner for the proposed **Rust + Qt 6 Widgets + CXX-Qt** stack. It also records the Qt vendor platform and licensing boundaries relevant to the owner-approved KRE-028 platform policy.

This is documentation research only. No tool was installed; no dependency was resolved; no application or sample project was configured, built, tested, benchmarked, packaged or executed. This evidence does not establish that Qt `6.12.1` and CXX-Qt `0.10.0` work together in KRecipes, nor that the selected compiler/toolchain builds the application on any platform.

## 2. Owner-selected exact version proposal

The Human Project Owner selected **Option A — Immutable baseline** on `2026-12-14`:

| Component | Exact selected proposal | Direct source observation | Assessment |
|---|---:|---|---|
| Rust toolchain | `1.100.1` | The official Rust release announcement identifies Rust `1.100.1` and its release date, `2026-11-27`. | `CONFIRMED` release exists; application compatibility `UNKNOWN`. |
| Qt | `6.12.1` | Qt's official announcement identifies Qt `6.12.1`, released `2026-11-24`, as a patch release in the Qt `6.12` LTS series. | `CONFIRMED` release exists; CXX-Qt integration `UNKNOWN`. |
| CXX-Qt | `0.10.0` | The upstream changelog identifies CXX-Qt `0.10.0`, released `2026-08-24`. | `CONFIRMED` release exists; selected Qt integration `UNKNOWN`. |
| CXX | `1.0.176` | CXX-Qt `0.10.0`'s Cargo manifest declares a CXX dependency requirement of `1.0.176`. Cargo semver resolution is not an immutable lock by itself. | `CONFIRMED` declared dependency requirement; exact project resolution `NOT CREATED`. |
| CMake | `3.31.12` | The official CMake release archive lists `3.31.12`. CXX-Qt `0.10.0` declares a minimum of `3.24`; Qt 6.12 requires CMake `3.25` or newer. | `CONFIRMED` release exists and exceeds the cited minimums; selected orchestration untested. |
| Ninja | `1.13.2` | The official Ninja release page identifies `v1.13.2`, dated `2026-11-20`. | `CONFIRMED` release exists; selected generator untested. |
| C++ language standard | `C++17` | CXX-Qt `0.10.0`'s pinned CMake source sets `CMAKE_CXX_STANDARD 17` and requires it. | `CONFIRMED` for native Qt/bridge code; it does not replace Rust as the domain/application language. |

The exact CXX `1.0.176` choice is a requirement for the future resolved dependency graph, to be verified in the future committed `Cargo.lock`. The project does not yet have an authorized application dependency manifest or lockfile. A future implementation must commit the complete lockfile and use `cargo --locked`; this evidence must not be read as if that lockfile already exists.

## 3. CXX-Qt compatibility observations

The CXX-Qt `v0.10.0` source establishes these facts:

- Its Cargo package declares `rust-version = "1.85.0"`; the selected Rust `1.100.1` is numerically newer than that declared minimum.
- Its CMake source declares `cmake_minimum_required(VERSION 3.24)`; Qt 6.12 requires CMake `3.25` or newer; the selected CMake `3.31.12` exceeds both declared minimums.
- The CMake source sets C++17 as the required C++ language standard.
- The Cargo package declares the Rust bridge dependency `cxx` with a semver requirement beginning at `1.0.176`; the future application lockfile must enforce the selected exact version.
- The build source describes using the same Qt installation for CMake discovery and the Qt build tools used by Cargo/CXX-Qt. The `QMAKE` path must resolve consistently to that selected Qt installation.

CXX-Qt provides a Rust/C++ interop layer and generated QObject-facing properties, signals, slots and invokables. The proposed Widgets architecture therefore keeps the Qt Widgets controls/layouts in C++ presentation code and exposes a narrow QObject-facing bridge to Rust application use cases. It does not assume a complete set of Rust bindings for the QWidget API or move domain rules into the C++ layer.

CXX-Qt's documentation and examples include QML-oriented integration. That fact does not force the KRecipes UI to use Qt Quick/QML; the selected target remains Qt Widgets. The precise C++ Widgets-to-Rust application bridge must be validated in a KRecipes-specific prototype under a separate G3 authorization.

**Limit:** satisfying package metadata minimums does not prove that the selected Rust, Qt, CXX-Qt, CXX, CMake, Ninja and native compiler combination configures, links or runs as one system. The complete integration claim remains `UNKNOWN` until tested.

## 4. Qt platform and KRE-028 support policy

Qt's official Qt `6.12` supported-platform pages list the following vendor environments relevant to the KRE-028 matrix:

| KRE-028 target | Qt vendor platform/toolchain observation | KRecipes policy (unchanged) |
|---|---|---|
| Ubuntu 24.04 LTS x86_64 | Qt lists Ubuntu 24.04 x86_64 with GCC 13.x. | Officially supported KRecipes 1.0 platform. |
| Debian 12 x86_64 | Qt lists Debian 12 x86_64 with GCC 12. | Build-tested only; no official 1.0 support commitment. |
| Windows 11 (CI runner architecture must be recorded) | Qt lists Windows 11 x86_64 with MSVC 2022. | Build-tested only; no official 1.0 support commitment. |
| macOS 14.4+ (CI runner architecture must be recorded) | Qt lists macOS 14.4+ with Xcode 16 / macOS 15 SDK or newer; Qt vendor lists x86_64, x86_64h and arm64 architectures. | Build-tested only; no official 1.0 support commitment. |

These are Qt vendor platform claims, not KRecipes results. The exact KRecipes runner image, architecture, compiler patch, SDK and Qt installation must be recorded for each future test. Qt's platform support can change between patch releases; any supported-platform review must use the exact pinned Qt release documentation.

The KRE-028 policy explicitly names x86_64 for Ubuntu and Debian, while requiring the actual Windows/macOS CI runner architectures to be recorded. Do not infer validated CXX-Qt or KRecipes bridge support for any architecture solely from Qt's vendor platform listing.

## 5. Licensing and LTS observations

- Qt licensing is module-specific. Qt Widgets is offered under commercial licensing and applicable free-software paths including LGPLv3 and GPLv2; the exact obligations depend on the selected Qt components, distribution model and applicable license terms.
- The initial KRecipes Qt dependency proposal is limited to Qt Core, Gui and Widgets. No QML/Quick, GPL-only or other optional Qt module is approved by this evidence.
- CXX-Qt `0.10.0` declares `MIT OR Apache-2.0`; its transitive Rust/C++ dependencies still require a complete dependency/license inventory before distribution.
- Qt announced the initial `6.12.1` patch release as available to open-source users. Qt release documentation states that immediate access to additional LTS patch-level releases is limited to commercial customers. Open-source availability of the initial patch release does not confer that commercial extended-LTS entitlement.
- The KRecipes new-code license, Qt distribution route, notices, source/relinking obligations, and any commercial support entitlement remain unresolved under `KRE-033`. Do not claim LGPL compliance, a commercial support entitlement, or a particular legal conclusion from this evidence alone.

## 6. Proposed build/toolchain plan

The proposed build orchestration is:

1. Pin Rust/Cargo `1.100.1` in a future `rust-toolchain.toml` or equivalent reproducible toolchain record.
2. Use Cargo for Rust domain, application and infrastructure crates. Commit the complete `Cargo.lock`, require exact CXX `1.0.176` resolution, and use `cargo --locked` for reproducible builds.
3. Install/locate only the selected Qt `6.12.1` Core, Gui and Widgets components. CMake must discover this exact Qt installation.
4. Use CXX-Qt `0.10.0` for the narrow QObject-facing bridge; ensure `QMAKE` and any Qt build utilities used by Cargo refer to the same Qt installation selected by CMake.
5. Use CMake `3.31.12` and Ninja `1.13.2` for the native build graph. Native Widgets and bridge code use C++17.
6. Record exact compiler, SDK, runner image and architecture for every platform build. Start with Ubuntu 24.04 LTS x86_64; perform Debian/Windows/macOS build-only rows as specified by KRE-028.
7. Complete module-level Qt licensing and third-party notices review under KRE-033 before producing distributable packages.

This is a plan only. No `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `CMakeLists.txt`, CI workflow, package manifest or application source file is created by KRE-030.

## 7. Source locators and capture details

All online pages below were reviewed on `2026-12-14`. Mutable documentation is cited with its access date; immutable release/tag source is pinned where available.

| Source | Immutable / primary locator | Direct use |
|---|---|---|
| Rust 1.100.1 release | [Rust 1.100.1 announcement](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) | Exact Rust release identity and date. |
| Qt 6.12.1 release | [Qt 6.12.1 released](https://www.qt.io/blog/qt-6.12.1-released) | Exact Qt patch release identity and date. |
| Qt 6.12 supported platforms | [Qt for Linux](https://doc.qt.io/qt-6.12/linux.html); [Qt for Windows](https://doc.qt.io/qt-6.12/windows.html); [Qt for macOS](https://doc.qt.io/qt-6.12/macos.html) | Vendor OS/compiler/SDK matrix; mutable docs reviewed 2026-12-14. |
| Qt module licensing | [Qt 6.12 licensing](https://doc.qt.io/qt-6.12/licensing.html); [Qt Widgets module](https://doc.qt.io/qt-6.12/qtwidgets-index.html) | Module license options and obligations; legal applicability not decided. |
| Qt LTS support | [Qt 6.12 release policy](https://doc.qt.io/qt-6.12/qt-releases.html); [Qt LTS](https://www.qt.io/development/qt-framework/qt-lts) | Distinguishes initial open-source patch availability from commercial extended LTS entitlement. |
| CXX-Qt release | [CXX-Qt v0.10.0 changelog](https://github.com/KDAB/cxx-qt/blob/v0.10.0/CHANGELOG.md) | Release identity and date. |
| CXX-Qt package metadata | [CXX-Qt v0.10.0 Cargo.toml](https://github.com/KDAB/cxx-qt/blob/v0.10.0/crates/cxx-qt/Cargo.toml) | Rust minimum, CXX dependency requirement and license declaration. |
| CXX-Qt CMake requirements | [CXX-Qt v0.10.0 CMakeLists.txt](https://github.com/KDAB/cxx-qt/blob/v0.10.0/CMakeLists.txt); [Qt 6.12 build-system changes](https://doc.qt.io/qt-6.12/whatsnew612.html) | CMake minimums, C++17 requirement and Qt/Cargo build-tool integration. |
| CXX-Qt bridge model | [CXX-Qt introduction](https://kdab.github.io/cxx-qt/book/) | Generated QObject and Rust/C++ interop model; does not establish the KRecipes Widgets bridge implementation. |
| CMake 3.31.12 | [CMake 3.31.12 download archive](https://cmake.org/download/); [CMake 3.31 release notes](https://cmake.org/cmake/help/v3.31/release/3.31.html) | Exact release existence and release notes. |
| Ninja 1.13.2 | [Ninja v1.13.2 release](https://github.com/ninja-build/ninja/releases/tag/v1.13.2) | Exact release identity and date. |

## 8. Limitations and unresolved claims

- `CONFIRMED`: selected release versions exist and the cited upstream metadata declares the recorded minimum Rust/CMake/C++ requirements.
- `CONFIRMED`: Qt's vendor matrix lists the cited KRE-028 OS/compiler/SDK environments for Qt 6.12.
- `INFERRED`: the selected pins satisfy the cited individual minimum version declarations where they can be compared numerically.
- `UNKNOWN`: the full KRecipes CXX-Qt `0.10.0` + Qt `6.12.1` integration; no KRecipes prototype or build was run.
- `UNKNOWN`: successful builds on Ubuntu, Debian, Windows or macOS; no CI runner was used.
- `UNKNOWN`: KRecipes Qt distribution compliance, new-code license compatibility, and extended LTS entitlement; KRE-033 must decide.
- `UNKNOWN`: exact transitive dependency lock resolution and license inventory; no Cargo project manifest or lockfile was created.
- `NOT AUTHORIZED`: dependency installation, build/test/runtime execution, package creation, application source changes, merge, or release.

Do not promote any `UNKNOWN` item to `CONFIRMED` without new evidence and the applicable task-specific authorization.
