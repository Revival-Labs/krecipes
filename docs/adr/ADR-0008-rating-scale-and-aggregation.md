# ADR-0008 — Recipe Rating Scale and Aggregation

- **Status:** `ACCEPTED — G2`
- **Decision date:** `2026-12-15`
- **Decision authority:** Human Project Owner
- **Related issue:** `KRE-045` — Recipe ratings and rater workflow
- **Baseline reviewed:** `main` at `dcb5083af2082cd9e477e346dcc3f249a0acfcbf7b1a79a12cec203e22d47028`
- **Related decisions:** ADR-0001, ADR-0002, ADR-0005, ADR-0006, ADR-0007
- **Approval reference:** The Human Project Owner selected scale Option A, aggregation Option A and UI scope Option A in the project conversation dated `2026-12-15`.

## Context

The accepted domain model already defines `Rating`, `RatingCriterion` and `RatingScore`, and the initial SQLite schema contains `ratings`, `rating_criteria` and `rating_scores`. The historical workflow is `CONFIRMED` by [AAR-0004](../aar/AAR-0004-user-workflows-and-import-export-formats.md) and [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md): the editor captures rater text, comments, named criteria and star values; the source exposes add/edit/remove and average/criterion search filtering. The rating model and persistence path are also described in [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md). The exact historical numeric bounds, equal-weight aggregation, empty-score behavior and rounding remain `UNKNOWN` / `RUNTIME-UNVERIFIED`. The choices below are accepted Modern target-state semantics and are not represented as historical facts.

The Human Project Owner selected the recommended five-star scale, equal-weight aggregation and a reusable stand-alone Qt dialog for this task.

## Decision

### 1. Scale and rating validity

1. A criterion score is an integer whole-star value from `1` through `5` inclusive.
2. A rating contains at least one criterion score.
3. A criterion may appear at most once in one rating.
4. A rating may score any subset of the available named criteria. A missing score is absent, not zero.
5. Criterion definitions have stable IDs and non-empty trimmed names. Names are unique under the SQLite `NOCASE` namespace.
6. Rater attribution text and comments are optional. A rater label is descriptive text, not an account, authenticated principal, unique identity or authorization boundary. Duplicate labels are allowed.

### 2. Recipe-level aggregation

1. For each rating, calculate the arithmetic mean of the criterion scores present in that rating.
2. Round that per-rating mean to two decimal places using integer `HALF_UP` rounding.
3. Calculate the recipe average as the arithmetic mean of those per-rating values. Every rating has equal weight regardless of how many criteria it supplied.
4. Round the recipe average to two decimal places using integer `HALF_UP` rounding.
5. Calculate each criterion average independently from the ratings that supplied that criterion, then round to two decimal places using integer `HALF_UP` rounding.
6. A recipe with no ratings has no numeric average (`None`), not `0.00`. Criteria with no supplied scores are omitted.

The stable public representation is integer hundredths of a star: `375` means `3.75`. Present averages are in the range `100..=500`. No floating-point number or SQLite `REAL`/`AVG()` value is part of the domain/search contract.

### 3. Rating lifecycle

1. Ratings belong to one recipe and own their criterion-score rows.
2. Creation, score writes and update metadata are one Unit-of-Work transaction.
3. Editing replaces the complete score set atomically and uses optimistic revision checking.
4. `created_at` is immutable. A successful edit updates `updated_at` and advances revision exactly once.
5. Removal requires the recipe ID, rating ID and expected revision. Score rows cascade with the rating.
6. Deleting a recipe continues to cascade its owned ratings. Recipe duplication continues not to copy ratings. Shared criterion definitions are not deleted with recipes or ratings.

### 4. UI boundary

Provide a reusable `RatingEditorDialog` with rater text, comment, named criteria, partial score selection, add-criterion, save/update and remove actions. The dialog emits a typed value payload; persistence and error handling are supplied by the embedding application workflow. This task does not invent a missing recipe editor or broaden KRE-043. The dialog is independently testable and ready to be hosted when a recipe-detail editor exists.

## Consequences

- The aggregation contract is deterministic and independent of query row order, locale and floating-point implementation.
- Search-facing averages use integer hundredths, with a distinct no-rating state.
- SQLite enforces the stored score range. A version-4 database containing a score outside `1..=5` or a rating with no criterion scores is not silently repaired; migration `0005` aborts transactionally and requires a separately approved data-handling decision.
- Each score is validated in the domain and checked again at the persistence boundary.
- The historical scale and runtime aggregation remain `RUNTIME-UNVERIFIED`; this ADR defines the accepted Modern target contract only.

## Gate effect

- `G1`: unchanged — `ACCEPTED WITH LIMITATIONS`.
- `G2`: this domain-specific decision is `ACCEPTED`; it does not revise the aggregate KRE-034 decision or unrelated ADRs.
- `G3`: implementation is separately authorized only by [AUTH-KRE-0029](../governance/task-authorizations/AUTH-KRE-0029-KRE-045-recipe-ratings.md).
- `G4`: unchanged — `NOT GRANTED`; this ADR does not authorize commit, merge, package or release.

The Human Project Owner's selections recorded above are the approval evidence for this ADR. No claim is made that the issue itself grants a gate.
