# AAR-0001 — Build System and Dependency Surface

- **Record status:** `DRAFT INPUT — NOT ACCEPTED — NOT A COMPLETE G1 AS-IS BASELINE`
- **Baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Evidence:** [EVIDENCE-0015](../evidence/EVIDENCE-0015-build-system-toolchain-dependencies.md)
- **Detailed inventory:** [dependency inventory](../provenance/dependency-inventory.md)
- **Open questions:** [unresolved build questions](../provenance/unresolved-build-questions.md)

## Purpose and scope

This draft records what the captured source build files declare about the historical build system, compiler/toolchain evidence, dependency surface, generated sources, conditional targets, tests and installation. It is strictly descriptive. It does not select a target toolchain or claim that the source can be configured or built on a present-day system.

## Observed build model

The root CMake project declares a minimum CMake version of `2.8.9`, project name `krecipes`, and a required `KDE4` package. It includes KDE4 CMake defaults/macros and adds the `src`, `icons`, `pics`, `data`, `layouts`, `mimetypes` and `doc` subdirectories. The `src` build creates a static `krecipescommon` library and the `krecipes` executable; a `nukedb` utility is conditionally built when `BUILD_NUKEDB` is true.

The source build uses Qt4 and KDE4 helpers for UI files, Qt resources, D-Bus adaptors, app icons and KDE handbook generation. It defines `QT3_SUPPORT` and `QT3_SUPPORT_WARNINGS`, reflecting a Qt3 compatibility surface within the Qt4-era application. It does not declare a compiler version or C++ language standard.

## Dependency boundaries

The main build requires KDE4, LibXml2 and LibXslt. It links KDECore, KDE3Support, QtSql, QtWebKit and KDE WebKit; the main executable additionally links KHTML and KDEUI. MIME integration requires SharedMimeInfo `0.20` or newer. D-Bus interfaces are generated from XML definitions and the application registers objects on the session bus.

The SQL source includes SQLite, MySQL and PostgreSQL backend implementations. Runtime driver identifiers are `QSQLITE`, `QMYSQL3` and `QPSQL7`; plugin availability is checked through Qt SQL at runtime. Backup/restore helpers invoke external database client programs. These services/plugins/clients are not equivalent to CMake link dependencies and should not be treated as mandatory for every installation profile.

Test-only links include QtTest. MySQL/PostgreSQL-specific test paths are controlled by options defaulting to `OFF`. The README gives a historical APT package example and command sequence, but it does not supply a version-locked package manifest.

## Evidence-backed unknowns

- Compiler family/version and required C++ language standard are not stated.
- Exact Qt4 and KDE4 minor/patch versions are not pinned; the README only documents KDE 4.4+ and Qt4.
- Exact versions for LibXml2, LibXslt, SharedMimeInfo, SQL plugins, SQL clients and servers are not pinned (except SharedMimeInfo minimum `0.20` and CMake minimum `2.8.9`).
- Current availability/compatibility of KDE4, Qt3Support, Qt WebKit, KDE WebKit, KHTML and legacy SQL driver plugin names is not established.
- The source does not provide a complete package lock, SBOM, supported operating-system matrix, compiler matrix or historical CI build matrix.

## Limitations and review state

All statements are source-level observations or clearly marked inferences/unknowns. No build configuration, compiler, generator, script, installer, dependency installation, build, or test was run. This draft is not an accepted AAR and does not change G1. It must be reviewed with the other AAR inputs and contradictions before any G1 decision.
