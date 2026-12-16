# KRE-045 — Recipe ratings and rater workflow

- **Decision:** [ADR-0008 — Rating Scale and Aggregation](../adr/ADR-0008-rating-scale-and-aggregation.md)
- **Authorization:** [AUTH-KRE-0029](../governance/task-authorizations/AUTH-KRE-0029-KRE-045-recipe-ratings.md)
- **Storage baseline:** SQLite schema version `5`, append-only migration `0005_rating_workflow`.
- **Data rule:** use synthetic fixtures only. Do not open or migrate a real recipe collection under this task.

## Rating record

A rating belongs to exactly one recipe and has a stable `RatingId`. It contains optional free-text rater attribution, an optional comment and one or more criterion scores. A rater label is not an account, principal, unique key or authentication mechanism. Repeated labels are permitted; an absent label remains absent.

`RatingCriterion` is a shared named definition with a stable `RatingCriterionId`. The same criterion may be used by multiple ratings and recipes. A rating may include only a subset of the available criteria. Criterion names are non-empty, trimmed and unique under the SQLite `NOCASE` namespace; the application rejects duplicate names before writing.

## Scale and validation

Every criterion score is an integer whole-star value from `1` through `5` inclusive. Fractional values, `0`, negative values and values above `5` are invalid. A rating must contain at least one score, and the same criterion cannot appear twice in one rating. Unknown criterion IDs are rejected before persistence and reinforced by the SQLite foreign key.

The rater label and comment are optional. The editor keeps both separate from scoring; neither field is used in aggregation. No user account is required to create, edit or remove a rating.

## Aggregation rules

Aggregates use only stored scores and are computed with integer arithmetic. No `float`, SQLite `REAL` or database `AVG()` is used.

1. For each rating, calculate the arithmetic mean of that rating's present criterion scores.
2. Round that per-rating mean to two decimal places using `HALF_UP`.
3. Give every rating equal weight and calculate the arithmetic mean of its rounded per-rating value.
4. Round the recipe-level result to two decimal places using `HALF_UP`.
5. Calculate each criterion mean independently using only ratings that contain that criterion, then round it to two decimal places using `HALF_UP`.

Missing criterion scores do not contribute zero. A recipe with no ratings has `rating_count = 0` and `average_hundredths = None`; it is not assigned a zero-star average. A criterion with no submitted scores is omitted from the aggregate.

The stable output representation is integer hundredths of a star: `375` represents `3.75`, `500` represents `5.00`. The range is `100..=500` for any present average. This representation sorts and compares exactly and is suitable for later SQL or in-memory search predicates without floating-point drift.

Example: rating A contains Taste `4` and Texture `5`, so its mean is `4.50`. Rating B contains only Taste `3`, so its mean is `3.00`. The recipe average is `(4.50 + 3.00) / 2 = 3.75`. Taste averages `3.50` from two samples; Texture averages `5.00` from one sample.

## Editing, removal and concurrency

- New ratings receive a new ID, creation/update timestamps and revision `1` inside one Unit-of-Work transaction.
- Editing replaces the rating header and its complete score set in one transaction. The expected revision must match; stale updates return a conflict and leave the rating unchanged.
- `created_at` is immutable. A successful edit updates `updated_at` and advances the revision exactly once.
- Removing a rating requires its recipe ID and current revision. The rating and its scores are deleted atomically.
- Deleting a recipe continues to cascade its owned ratings and scores; shared criterion definitions are not deleted.
- Recipe duplication continues to exclude ratings.

## Persistence and migration

The `0005_rating_workflow` migration does not rewrite migrations `0001`–`0004`. It adds rating update metadata and rebuilds `rating_scores` with a `CHECK(score BETWEEN 1 AND 5)` constraint. The migration scans the old values first and verifies that every rating already has at least one score. If any existing value is outside the accepted scale or a rating is scoreless, the migration aborts transactionally; there is no implicit clamp or data-loss policy. The Human Project Owner must decide separately how to handle any real database that fails this precondition.

The repository allocates rating and criterion IDs using the existing transaction-scoped `id_sequences` mechanism. Ratings are read in deterministic `created_at, id` order; criterion aggregates are returned in ascending criterion-ID order.

## UI boundary

`RatingEditorDialog` is a reusable Qt Widgets component. It supports free-text rater attribution, an optional comment, named criteria, optional per-criterion selection, add-criterion interaction, save/update and remove actions. Its save signal emits a typed Qt value payload; existing criteria carry their non-zero IDs, while new criteria carry a null ID and an explicit `is_new_criterion` flag. The embedding recipe editor is responsible for translating the payload to `RatingUseCases` and displaying persistence errors.

The current library page remains a placeholder and this task does not invent or implement the missing KRE-043 recipe editor. Consequently, the dialog is delivered as an independently testable component, ready to be hosted by a future recipe-detail workflow; it is not claimed to be wired into a live recipe editing screen.

## Validation status

Domain and persistence tests use generated synthetic recipes, raters and criteria only. UI tests run with `QT_QPA_PLATFORM=offscreen`. Commands not executed because their pinned toolchain or offline cache is unavailable must be reported as `NOT RUN`; do not install dependencies or access a real database to complete this task.
