# ADR-0001 — Modern Desktop Stack and Application Architecture

- **Status:** `PROPOSED — OWNER-SELECTED STACK; G2 NOT GRANTED`
- **Status:** `PROPOSED — OWNER-SELECTED STACK AND IMMUTABLE VERSION BASELINE; G2 NOT GRANTED`
- **Owner selection:** Rust + Qt 6 Widgets + CXX-Qt; Option A immutable version baseline, recorded `2026-12-14`
- **Date:** `2026-12-14`
- **Decision owners:** Human Project Owner
- **Related:** G1-REVIEW-KRE-017, AAR-0001, AAR-0004, AAR-0006, EVIDENCE-0024, EVIDENCE-0025, KRE-027, KRE-028, KRE-030, KRE-031, KRE-034
- **Target:** KRecipes Modern 0.x reconstruction line

## Context

The accepted As-Is baseline describes a single KDE4/Qt4 desktop process with a large statically linked C++ library and tightly coupled UI, domain and persistence concerns. The replacement must reconstruct recipe editing, catalogues, search, import/export, shopping, diet assistance, nutrition, ratings, backup and printing without retaining obsolete build/runtime dependencies.

The Human Project Owner selected Rust + Qt 6 Widgets + CXX-Qt on `2026-12-14`. On `2026-12-14`, the owner selected **Option A — Immutable baseline** for the exact proposed toolchain versions recorded below. This ADR records both choices as an owner-selected proposal pending the unresolved KRE-027 functional dispositions and explicit G2 review under KRE-034. No KRecipes prototype, Rust/Qt bridge integration, application build, packaging, or compatibility test has been executed. The earlier C++/Qt recommendation in EVIDENCE-0024 is historical research and is superseded as the selected target direction; the underlying evidence is not rewritten.

## Decision proposal

Record the owner-selected native desktop, modular-monolith direction as follows:

- **Rust** owns the domain layer, application/use-case layer, business rules, validation, recipe and ingredient models, unit conversions, import/export orchestration, and infrastructure-facing application logic.
- **Qt 6 Widgets** provides the desktop presentation layer, including forms, tables, model/view, dialogs, settings, accessibility and printing.
- **CXX-Qt** is the explicit, narrow bridge between Rust application objects and the Qt Widgets presentation layer. Use generated QObject-facing properties, signals, slots and invokables where required; keep all business rules in Rust. Qt Widgets controls and layouts remain ordinary C++ presentation code. CXX-Qt is not treated as a complete set of Rust bindings for the QWidget API.
- **SQLite** remains the proposed local-first store under ADR-0002; the Rust SQLite binding, schema and backup implementation are not selected by this ADR.
- **Build integration** uses Cargo for Rust components and CMake + Ninja for the native Qt/CXX-Qt build. CMake must discover the selected Qt installation, and the Qt build tools used by Cargo/CXX-Qt must resolve to that same installation. Exact integration remains to be demonstrated by a separately authorized G3 prototype.

Keep the domain and application layers independent from Qt widgets and concrete database implementations. Do not require KDE Frameworks at runtime; optional KDE 6 desktop integration may be added behind adapters after the portable baseline works. Linux is the initial packaging target; Windows/macOS support and minimum OS versions are decided in the NFR matrix and must match the Qt supported-platform matrix.

### Immutable version baseline — owner-selected proposal

The Human Project Owner selected Option A on `2026-12-14`. The following exact versions form the proposed immutable baseline for KRecipes Modern 0.x:

| Component | Exact proposed pin | Role / policy |
|---|---:|---|
| Rust toolchain | `1.100.1` | Exact compiler and Cargo toolchain; record in a future `rust-toolchain.toml` and use the bundled Cargo. |
| Qt | `6.12.1` | Exact Qt patch release; required initial modules are limited to Qt Core, Gui and Widgets. |
| CXX-Qt | `0.10.0` | Exact Rust/Qt bridge release. |
| CXX | `1.0.176` | Exact bridge crate dependency to be resolved in the future committed `Cargo.lock`; application builds must use `cargo --locked`. |
| CMake | `3.31.12` | Exact native build-system version. |
| Ninja | `1.13.2` | Exact native build generator. |
| C++ language standard | `C++17` | Native Qt Widgets and generated/handwritten bridge code only. Rust remains the domain/application language; C++20 is not selected as the application language. |

This is a proposed immutable baseline, not evidence that these tools are installed or that KRecipes builds with them. Version numbers must not float to `latest`, `stable`, `6.12.x`, or an unbounded semver range. The future implementation manifests/toolchain records must pin exact versions and checksums where available; the future `Cargo.lock` must capture the full dependency graph and be enforced with `cargo --locked`. This documentation task does not create manifests, lockfiles, toolchain files, CI configuration, or application code.

After G2 acceptance, changing any pin requires an explicit ADR amendment and a recorded compatibility, security, licensing and platform review. Security updates are not silently blocked, but they must follow that same controlled change process rather than mutate the baseline invisibly.

### Compatibility and platform boundary

EVIDENCE-0025 records official vendor requirements and release facts. They establish that the selected tool versions meet the stated minimum Rust/CMake/C++ requirements and that Qt 6.12 lists the KRE-028 platform rows; they do **not** establish a successful KRecipes build or prove the CXX-Qt 0.10.0 + Qt 6.12.1 combination. That integration remains `UNKNOWN` / `NOT RUN` until a narrowly scoped G3 prototype and matrix validation are approved.

The CXX-Qt 0.10.0 source declares CMake 3.24 as its minimum and requires C++17; Qt 6.12 requires CMake 3.25 or newer. The selected CMake 3.31.12 exceeds both declared minima. CXX-Qt metadata declares Rust 1.85.0 as the minimum and depends on CXX `1.0.176`; the selected Rust 1.100.1 exceeds that minimum. These are dependency metadata checks, not an end-to-end KRecipes compatibility result.

Do not infer the KRecipes support promise from Qt's own platform list. The owner-approved KRE-028 policy remains: Ubuntu 24.04 LTS x86_64 is the only officially supported KRecipes 1.0 platform; Debian 12 x86_64, Windows 11 and macOS 14.4+ remain build-tested only; record the actual Windows/macOS CI runner architectures as required by KRE-028. The KRE-028 policy explicitly fixes Ubuntu and Debian at x86_64 while requiring the actual Windows/macOS runner architectures to be recorded; make no additional architecture-support claim without an approved matrix and validation.

### Licensing and LTS boundary

The initial Qt dependency set is limited to Qt Core, Gui and Widgets. Qt module licensing must be checked module by module. The Qt 6.12.1 initial patch release is available to open-source users, but extended LTS patch-level maintenance/support entitlements must not be inferred from open-source availability; additional LTS patch releases may be restricted to commercial customers. The project has not selected a Qt commercial entitlement or the KRecipes new-code license. KRE-033 must resolve the compatible project license, Qt distribution obligations, third-party notices and any required source/relinking materials before packaging or publication. Do not add QML/Quick, GPL-only or other optional Qt modules without a separate module-level license review.

## Alternatives considered

| Option | Benefits | Costs / reason not selected |
|---|---|---|
| **Rust + Qt 6 Widgets + CXX-Qt (owner-selected)** | Rust owns domain/application behavior; Qt Widgets provides a native desktop UI; a narrow QObject bridge keeps presentation and business logic separated | Requires a C++ Widgets presentation/bridge layer and a validated Rust/Qt integration; the exact proposed pins are recorded, but KRecipes integration remains unbuilt and unverified pending G3 |
| Qt 6 + C++20 + Widgets | Direct native Qt integration, mature model/view and desktop UI ecosystem | Not selected by the owner; would place domain/application logic in C++ rather than the selected Rust core |
| Tauri 2 + Rust + web UI | Small native shell, Rust backend, modern web UI stack | Adds webview behavior and a web UI instead of the selected Qt Widgets desktop presentation |
| Qt Quick/QML | Declarative, fluid responsive UI; its QML integration is prominent in CXX-Qt examples | Adds a different UI composition/state model and a QML layer not required by the dense form/table parity workflows; not selected for the initial Widgets UI |
| Electron + TypeScript | Broad frontend ecosystem and fast frontend delivery | Larger runtime footprint and a web-first architecture without a demonstrated web product requirement |
| Preserve Qt4/KDE4 or only port old code | Closest source continuity | Retains obsolete dependency assumptions and inherited design/data integrity risks; not a modern independent reconstruction |

## Consequences

- Modern source is newly authored; do not import legacy source, images, icons, sample data or generated files.
- Rust unit tests must characterize domain and application behavior; bridge contract tests and Qt-facing tests must cover the CXX-Qt boundary before UI completion.
- A modular monolith is the default; no microservices or hosted backend in 0.x.
- Linux is the first-class CI/package target. Windows and macOS support must be confirmed in the product/platform requirements and then added to the supported matrix; the architecture should not introduce Linux-only dependencies.
- Third-party license obligations and Qt distribution model must be reviewed before packaging. Qt licensing is module-specific (including LGPL/GPL paths); the project must select a compliant distribution model and ship the corresponding notices/source/relinking materials where required.
- The immutable version proposal is recorded in EVIDENCE-0025 and must not be interpreted as G2 acceptance or proof of a working build. The earlier EVIDENCE-0024 recommendation remains a historical record, not the selected architecture. Keep the Qt licensing/LTS entitlement review open under KRE-033.

## Acceptance

`PROPOSED — OWNER-SELECTED STACK AND IMMUTABLE VERSION BASELINE; G2 NOT GRANTED`. The owner's stack and Option A version-policy selections are recorded as proposals, not as G2 acceptance. KRE-027 remains an open dependency for FR-018/FR-019; KRE-028 has an owner-approved NFR/platform baseline. Under KRE-034, the Human Project Owner must record `ACCEPT`, `ACCEPT WITH CONDITIONS`, or `REJECT` for the material architecture decisions with a durable approval reference before this ADR becomes `ACCEPTED`. G3 remains separately required for every implementation task.
