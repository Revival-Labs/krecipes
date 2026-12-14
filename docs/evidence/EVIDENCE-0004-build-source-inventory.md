# EVIDENCE-0004 — Build Source Inventory

- **Type:** `SOURCE_CODE`
- **Captured on:** `2026-12-13`
- **Top-level source in GitHub reference copy:** <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/CMakeLists.txt>
- **Source build file in GitHub reference copy:** <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/src/CMakeLists.txt>
- **Reference revision:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical KDE Invent comparison:** exact `master` commit/tree match confirmed for this snapshot; see [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md)

## Direct observations

The top-level CMake file in the GitHub reference copy (whose captured `master` commit/tree matches the KDE Invent baseline at this snapshot; see EVIDENCE-0014):

- declares `cmake_minimum_required(VERSION 2.8.9)`;
- sets the project name to `krecipes`;
- requires KDE4 through `find_package(KDE4 REQUIRED)`;
- adds the `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes`, and `doc` subdirectories.

The GitHub copy's `src/CMakeLists.txt` groups source files into areas including:

- data transfer objects;
- SQLite, MySQL, and PostgreSQL database backends;
- database interfaces and data helpers;
- models;
- importers and exporters;
- threaded database queries;
- action handlers;
- widgets and dialogs;
- data blocks and validators;
- test programs, including import/export and data-block tests.

The same build file references Qt 4/KDE 4 build helpers and enables `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS` definitions in the inspected configuration.

## Interpretation limits

These are build-system groupings and declarations in the GitHub reference copy. They have not yet been compared with KDE Invent and do not by themselves prove runtime boundaries, dependency direction, object ownership, threading behavior, database transaction semantics, or which modules are active in every build configuration. Those questions require source-level tracing and additional evidence.

## Related records

- Initial AAR work is pending archaeology.
- `EVIDENCE-0003` — README and build requirements.
