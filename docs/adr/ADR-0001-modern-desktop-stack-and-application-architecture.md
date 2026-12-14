# ADR-0001 — Modern Desktop Stack and Application Architecture

- **Status:** `PROPOSED — OWNER-SELECTED STACK; G2 NOT GRANTED`
- **Owner selection:** Rust + Qt 6 Widgets + CXX-Qt, recorded `2026-12-14`
- **Date:** `2026-12-14`
- **Decision owners:** Human Project Owner
- **Related:** G1-REVIEW-KRE-017, AAR-0001, AAR-0004, AAR-0006, EVIDENCE-0024, KRE-031
- **Target:** KRecipes Modern 0.x reconstruction line

## Context

The accepted As-Is baseline describes a single KDE4/Qt4 desktop process with a large statically linked C++ library and tightly coupled UI, domain and persistence concerns. The replacement must reconstruct recipe editing, catalogues, search, import/export, shopping, diet assistance, nutrition, ratings, backup and printing without retaining obsolete build/runtime dependencies.

The Human Project Owner selected Rust + Qt 6 Widgets + CXX-Qt on `2026-12-14`. This ADR records the selected direction as a proposal pending the required product-scope/NFR decisions and explicit G2 review. No prototype, Rust/Qt bridge integration, packaging, or compatibility test has been executed. The earlier C++/Qt recommendation in EVIDENCE-0024 is historical research and is superseded as the selected target direction; the underlying evidence is not rewritten.

## Decision proposal

Record the owner-selected native desktop, modular-monolith direction as follows:

- **Rust** owns the domain layer, application/use-case layer, business rules, validation, recipe and ingredient models, unit conversions, import/export orchestration, and infrastructure-facing application logic.
- **Qt 6 Widgets** provides the desktop presentation layer, including forms, tables, model/view, dialogs, settings, accessibility and printing.
- **CXX-Qt** is the explicit bridge between the Rust application layer and the Qt-based presentation layer. The bridge must remain narrow and must not become a second home for business rules.
- **SQLite** remains the proposed local-first store under ADR-0002; the Rust SQLite binding, schema and backup implementation are not selected by this ADR.
- **Build integration** must support the Rust and Qt/CXX-Qt toolchains. Cargo/CMake integration is a planning direction only; exact orchestration, generator and versions remain to be verified and pinned before implementation.

Keep the domain and application layers independent from Qt widgets and concrete database implementations. Do not require KDE Frameworks at runtime; optional KDE 6 desktop integration may be added behind adapters after the portable baseline works. Linux is the initial packaging target; Windows/macOS support and minimum OS versions are decided in the NFR matrix and must match the Qt supported-platform matrix.

Before G2 acceptance, verify the supported Qt 6 release line, CXX-Qt compatibility, Rust compiler/toolchain requirements, CMake/Cargo integration, platform matrix, module licenses and distribution obligations. Do not carry forward the earlier C++20 language selection by default. No crate, Qt patch, compiler, CMake, or Ninja version is pinned by this proposal.

## Alternatives considered

| Option | Benefits | Costs / reason not selected |
|---|---|---|
| **Rust + Qt 6 Widgets + CXX-Qt (owner-selected)** | Rust owns domain/application behavior; Qt Widgets provides a native desktop UI; the bridge keeps presentation and business logic separated | Adds a Rust/Qt integration boundary that must be validated and version-pinned; exact build orchestration and CXX-Qt compatibility remain open until G2/toolchain review |
| Qt 6 + C++20 + Widgets | Direct native Qt integration, mature model/view and desktop UI ecosystem | Not selected by the owner; would place domain/application logic in C++ rather than the selected Rust core |
| Tauri 2 + Rust + web UI | Small native shell, Rust backend, modern web UI stack | Adds webview behavior and a web UI instead of the selected Qt Widgets desktop presentation |
| Qt Quick/QML | Declarative, fluid responsive UI | Additional QML/state-management layer not required by the dense form/table parity workflows |
| Electron + TypeScript | Broad frontend ecosystem and fast frontend delivery | Larger runtime footprint and a web-first architecture without a demonstrated web product requirement |
| Preserve Qt4/KDE4 or only port old code | Closest source continuity | Retains obsolete dependency assumptions and inherited design/data integrity risks; not a modern independent reconstruction |

## Consequences

- Modern source is newly authored; do not import legacy source, images, icons, sample data or generated files.
- Rust unit tests must characterize domain and application behavior; bridge contract tests and Qt-facing tests must cover the CXX-Qt boundary before UI completion.
- A modular monolith is the default; no microservices or hosted backend in 0.x.
- Linux is the first-class CI/package target. Windows and macOS support must be confirmed in the product/platform requirements and then added to the supported matrix; the architecture should not introduce Linux-only dependencies.
- Third-party license obligations and Qt distribution model must be reviewed before packaging. Qt licensing is module-specific (including LGPL/GPL paths); the project must select a compliant distribution model and ship the corresponding notices/source/relinking materials where required.
- EVIDENCE-0024's Qt 6.12 LTS notes are historical technology research, not a selection of the Qt release line for this proposal. Select and verify the Qt 6 release line, CXX-Qt compatibility, licensing and actual support entitlements during G2/toolchain review.

## Acceptance

`PROPOSED — OWNER-SELECTED; G2 NOT GRANTED`. The owner's stack selection is recorded as a proposal, not as G2 acceptance. After KRE-027/KRE-028 and the applicable ADR review, the Human Project Owner must record `ACCEPT`, `ACCEPT WITH CONDITIONS`, or `REJECT` with a durable approval reference before this ADR becomes `ACCEPTED`. G3 remains separately required for every implementation task.
