# As-Is Architecture Records

AARs describe KRecipes as discovered at a specific preserved source revision. They must remain descriptive and evidence-backed; target-state proposals belong in ADRs.

## Current state

No AAR has been accepted. The existing records are source-revision-scoped draft inputs and are not sufficient to approve a complete As-Is architecture.

## Planned concerns for investigation

Create separate records only after source tracing supports them. Candidate concerns include:

- system context and user workflows;
- application startup and runtime composition;
- module boundaries and dependency directions;
- import/export formats and transformations;
- user interface structure and state flow;
- build, packaging, localization, and resource loading;
- tests and test fixture architecture.

The draft build-system input is [AAR-0001](AAR-0001-build-system-and-dependencies.md). It is source-revision-scoped and remains unaccepted pending the G1 review; it is not an authorization to configure or execute the build. The source-tree and component-map input is [AAR-0002](AAR-0002-source-tree-and-component-map.md); it is also a draft, and its logical groupings must not be mistaken for separate runtime services. The recipe data model and persistence input is [AAR-0003](AAR-0003-data-model-and-persistence.md); it documents the in-memory model, three SQL adapters, schema versioning, migration behavior, and preservation risks. The user-workflow and import/export input is [AAR-0004](AAR-0004-user-workflows-and-import-export-formats.md); it maps documented and source-confirmed UI paths, importer/exporter entry points, format mappings, data-loss limitations, and the narrow scope of existing test-source coverage. It remains a static investigation draft; no runtime behavior or round-trip guarantee is accepted. The test and historical-project inventory is [AAR-0005](AAR-0005-test-and-historical-project-inventory.md); it records the 19 source-declared test groups, fixture metadata, test setup dependencies, destructive and file-output side effects, historical TODO/BUGS notes, release history, and unexecuted commands. It remains `DRAFT`; every test is `NOT RUN`, and the documented historical issues are not current confirmed defects.

These are investigation topics, not confirmed architectural components. Mark absent or inapplicable areas explicitly rather than filling gaps with assumptions.

## Naming

Use `AAR-0001-<short-topic>.md` and the [AAR standard](https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/aar-standard.md). Every material claim must link to the Evidence Register and identify the exact baseline revision.
