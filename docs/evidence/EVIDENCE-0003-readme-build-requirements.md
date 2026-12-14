# EVIDENCE-0003 — Upstream README and Build Requirements

- **Type:** `DOCUMENTATION`
- **Captured on:** `2026-12-13`
- **Source:** GitHub reference copy — <https://github.com/KDE/krecipes/blob/d67998d70c2544d4d869b636558d9283215757ad/README>
- **Reference revision:** `d67998d70c2544d4d869b636558d9283215757ad`
- **Canonical source comparison:** exact `master` commit and tree match confirmed for this snapshot; see [EVIDENCE-0014](EVIDENCE-0014-kde-invent-file-level-license-inventory.md)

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

The README is historical documentation from the GitHub reference copy. Its containing `master` tree matches the captured KDE Invent tree by commit and tree object ID for this exact snapshot (EVIDENCE-0014). It does not prove that these dependencies remain obtainable, that the instructions work on a current operating system, or that all listed features behave as described at runtime. No build or test was attempted.

## Related records

- `EVIDENCE-0004` — build source inventory
- [Source manifest](../provenance/source-manifest.md)
- [Risk register](../governance/risk-register.md)
