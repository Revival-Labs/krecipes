# EVIDENCE-0003 — Upstream README and Build Requirements

- **Type:** `DOCUMENTATION`
- **Captured on:** `2026-12-13`
- **Source:** GitHub reference copy — <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README>
- **Reference revision:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical source comparison:** pending KDE Invent inspection

## Direct observations

The README in the GitHub reference copy states that:

- KRecipes is a recipe book for KDE;
- it requires KDE 4.4 or newer and Qt 4;
- its build dependencies include `kdelibs5-dev`, SQLite development packages, `libxml2-dev`, `libxslt1-dev`, and `libqtwebkit-dev` in the documented APT example;
- the build instructions use CMake followed by `make` and `make install`;
- the README describes test programs for importers and exporters;
- the README documents a CMake option `-DKDE4_BUILD_TESTS=ON` and `make test`;
- it describes optional MySQL and PostgreSQL test configurations;
- it documents SQLite 2 to SQLite 3 conversion through `--convert-sqlite3`.

## Limitations

The README is historical documentation from the GitHub reference copy. It has not yet been compared with the official KDE Invent copy. It does not prove that these dependencies remain obtainable, that the instructions work on a current operating system, or that all listed features behave as described in the canonical source. No build or test was attempted.

## Related records

- `EVIDENCE-0004` — build source inventory
- [Source manifest](../provenance/source-manifest.md)
- [Risk register](../governance/risk-register.md)
