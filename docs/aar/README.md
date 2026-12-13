# As-Is Architecture Records

AARs describe KRecipes as discovered at a specific preserved source revision. They must remain descriptive and evidence-backed; target-state proposals belong in ADRs.

## Current state

No AAR has been accepted. The initial evidence set is a screening baseline only and is not sufficient to approve a complete As-Is architecture.

## Planned concerns for investigation

Create separate records only after source tracing supports them. Candidate concerns include:

- system context and user workflows;
- application startup and runtime composition;
- module boundaries and dependency directions;
- domain/data model for recipes, ingredients, quantities, units, categories, and related entities;
- database abstraction and persistence backends;
- import/export formats and transformations;
- user interface structure and state flow;
- build, packaging, localization, and resource loading;
- tests and test fixture architecture.

These are investigation topics, not confirmed architectural components. Mark absent or inapplicable areas explicitly rather than filling gaps with assumptions.

## Naming

Use `AAR-0001-<short-topic>.md` and the [AAR standard](https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/aar-standard.md). Every material claim must link to the Evidence Register and identify the exact baseline revision.
