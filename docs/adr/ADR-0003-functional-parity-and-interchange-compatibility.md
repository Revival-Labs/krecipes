# ADR-0003 — Functional Parity and Interchange Compatibility Policy

- **Status:** `PROPOSED`
- **Date:** `2026-12-13`
- **Decision owners:** Human Project Owner
- **Related:** AAR-0003, AAR-0004, AAR-0006, EVIDENCE-0018, EVIDENCE-0019, EVIDENCE-0021, KRE-027, KRE-033, KRE-054–059

## Context

The As-Is records identify recipe CRUD, ingredients/substitutes/groups, catalogues, unit conversion, search, ratings, nutrition/property calculations, shopping lists, diet/menu generation, ingredient matching, backup/restore, printing and multiple interchange formats. They also document lossiness and incomplete historical test coverage. Runtime behavior was never experimentally verified. The source also declares MySQL/PostgreSQL operational adapters and a D-Bus interface; their runtime use and external consumers are unknown, so their disposition is an explicit part of the functional-scope decision rather than a silent omission.

## Decision proposal

Define parity as preservation of the historical **user tasks and data meaning**, not byte-for-byte reproduction of implementation or defects. The product requirements in `docs/product/functional-parity-spec.md` are the traceable requirements source.

Priority:
1. Native `.kreml` and compressed `.kre` import/export with the highest feasible fidelity.
2. Recipe CRUD, catalogues, search, ratings, shopping, diet/menu suggestions, ingredient matching, properties/nutrition, backup/restore and printing.
3. Historical visible interchange formats: MX2, Meal-Master, RecipeML, Rezkonv, MXP import, NYC Generic import, plain text, HTML/web book and clipboard.
4. Explicitly decide whether live MySQL/PostgreSQL database adapters and the historical D-Bus interface are required for parity, should be replaced by a safer modern equivalent, or may be retired. Record evidence and owner rationale; do not infer actual external use from declarations alone.
5. CookML remains a compatibility candidate because the old exporter was compiled but not normally exposed in the user-facing UI; include it only after confirming the product requirement.

All formats must publish a field-level mapping matrix and warn before known lossy exports. Golden fixtures must test every supported field, encoding, malformed inputs and version behavior. Native format round-trip is a release blocker; external dialect coverage is reported per format.

Saved shopping lists are proposed as a quality improvement because historical persistence is not established by the As-Is evidence. This behavior must be explicitly approved as target-state scope at G2; it must not be described as confirmed legacy behavior.

## Consequences

- No claim of historical runtime parity until new acceptance tests define and pass the behavior.
- Do not reproduce known destructive migration/restore behavior or partial-import surprises.
- Nutrition and diet suggestions require completeness labels and a non-medical disclaimer.
- Unsupported fields must be preserved or reported; silent data loss is unacceptable.
- Database backup/restore remains distinct from recipe interchange.
- No complete 1.0 parity claim is allowed while FR-018 (database backend compatibility) or FR-019 (D-Bus/local automation compatibility) lacks an explicit owner-approved disposition.

## Acceptance

`PROPOSED — G2 NOT GRANTED`. The Human Project Owner must explicitly accept or reject this ADR.
