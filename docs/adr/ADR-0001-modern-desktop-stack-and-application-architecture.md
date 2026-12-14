# ADR-0001 — Modern Desktop Stack and Application Architecture

- **Status:** `PROPOSED`
- **Date:** `2026-12-13`
- **Decision owners:** Human Project Owner
- **Related:** G1-REVIEW-KRE-017, AAR-0001, AAR-0004, AAR-0006, EVIDENCE-0024, KRE-031
- **Target:** KRecipes Modern 0.x reconstruction line

## Context

The accepted As-Is baseline describes a single KDE4/Qt4 desktop process with a large statically linked C++ library and tightly coupled UI, domain and persistence concerns. The replacement must reconstruct recipe editing, catalogues, search, import/export, shopping, diet assistance, nutrition, ratings, backup and printing without retaining obsolete build/runtime dependencies.

The project has not selected a target language or framework previously. This ADR is a first proposed selection; no prototype or compatibility test has been executed.

## Decision proposal

Adopt a native desktop, modular-monolith architecture using **C++20, the Qt 6.12 LTS line, Qt Widgets/model-view, CMake 3.25+ and Ninja**. Keep the domain and application layers independent from QWidget and database implementation details. Do not require KDE Frameworks at runtime; optional KDE 6 desktop integration may be added behind adapters after the portable baseline works. Linux is the first packaging target; Windows/macOS support and minimum OS versions are decided in the NFR matrix and must match the Qt supported-platform matrix.

At implementation kickoff, pin the latest approved Qt 6.12 patch, compiler, CMake/Ninja versions and dependency hashes in the toolchain record. Do not treat the five-year commercial LTS support schedule as a free Community Edition support entitlement. Select only modules whose license is compatible with the project's distribution model; avoid GPL-only add-on modules unless the owner explicitly approves the resulting license obligations. The open-source licensing and actual binary deployment/relinking obligations must be reviewed before packaging.

## Alternatives considered

| Option | Benefits | Costs / reason not preferred |
|---|---|---|
| Qt 6 + C++20 + Widgets | Native desktop UI, mature model/view and SQL layers, aligns with original C++ domain and desktop workflows, portable build ecosystem | Qt licensing/deployment obligations; old code cannot be mechanically ported; requires clean redesign |
| Tauri 2 + Rust + web UI | Small native shell, Rust backend, modern web UI stack | Adds JS/webview/Rust bridge and multiple webview behavior concerns; weaker fit for a direct desktop-native reconstruction and existing C++ domain history |
| Qt Quick/QML | Declarative, fluid responsive UI | Additional QML/state-management layer not required by the dense form/table parity workflows |
| Electron + TypeScript | Broad frontend ecosystem and fast UI delivery | Larger runtime footprint and a web-first architecture without a demonstrated web product requirement |
| Preserve Qt4/KDE4 or only port old code | Closest source continuity | Retains obsolete dependency assumptions and inherited design/data integrity risks; not a modern independent reconstruction |

## Consequences

- Modern source is newly authored; do not import legacy source, images, icons, sample data or generated files.
- Tests must characterize the domain and format behavior before UI completion.
- A modular monolith is the default; no microservices or hosted backend in 0.x.
- Linux is the first-class CI/package target. Windows and macOS support must be confirmed in the product/platform requirements and then added to the supported matrix; the architecture should not introduce Linux-only dependencies.
- Third-party license obligations and Qt distribution model must be reviewed before packaging. Qt licensing is module-specific (including LGPL/GPL paths); the project must select a compliant distribution model and ship the corresponding notices/source/relinking materials where required.
- The current official Qt 6.12 documentation identifies the line as LTS; its commercial maintenance entitlements must not be conflated with community release availability. Recheck at kickoff.

## Acceptance

`PROPOSED — G2 NOT GRANTED`. The Human Project Owner must record `ACCEPT`, `ACCEPT WITH CONDITIONS`, or `REJECT` and a durable approval reference before this ADR becomes `ACCEPTED`.
