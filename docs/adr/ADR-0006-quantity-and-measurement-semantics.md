# ADR-0006 — Quantity, Decimal Precision and Measurement Semantics

- **Status:** `ACCEPTED — G2 (2026-12-15)`
- **Decision date:** `2026-12-15`
- **Decision owner:** Human Project Owner
- **Approval reference:** The Human Project Owner's explicit approval of the Domain-first model and its associated domain proposals in the project conversation dated `2026-12-15`. No durable GitHub issue/comment reference was supplied.
- **Related issue:** `KRE-039` — Define and implement the modern domain model and invariants
- **Related decision:** [ADR-0005 — Recipe and Catalogue Domain Model](ADR-0005-recipe-and-catalogue-domain-model.md)

## Context

Recipe quantities, ranges, yields, ingredient properties and conversions must retain user-entered precision and must not depend on binary floating-point or implicit rounding. Units also have physical dimensions: a numeric factor alone is not sufficient to establish that two measurements are convertible. Ingredient-specific mass/volume relationships must not be mistaken for generic unit conversions.

## Decision

The Human Project Owner approves exact decimal quantity semantics and explicit measurement compatibility rules for the Modern domain.

### 1. Decimal representation

1. `Decimal` is represented as a signed base-10 coefficient and a decimal scale: `coefficient: i128`, `scale: u8`.
2. The accepted scale range is `0..=18`. Values outside this range are rejected rather than silently truncated.
3. The original scale is retained as entered or supplied. For example, `1.5` and `1.50` have the same numeric value but retain different declared precision for display and serialization.
4. Numeric comparison and equality are value-based across scales (`1.5 == 1.50` numerically); formatting/serialization retains the stored scale unless a caller explicitly requests a different presentation.
5. Arithmetic is checked for coefficient overflow. No operation silently wraps, saturates or falls back to `f64`/`f32`.
6. Rounding is never implicit. Any operation that cannot be represented exactly must return an explicit inexact/rounding outcome or require a caller-supplied precision and rounding mode.

### 2. Quantity and range

1. `Quantity` combines a `Decimal` with an explicit unit state. A missing unit is represented as an explicit `Unspecified` unit state, not as a fabricated default unit.
2. The amount of a recipe ingredient is modelled explicitly as one of `Unspecified`, `Exact(Quantity)`, `Range(QuantityRange)` or `ToTaste`.
3. `QuantityRange` contains lower and upper quantities with compatible unit states and requires `lower <= upper`.
4. Range endpoints are inclusive. Equal endpoints are valid and are numerically equivalent to an exact quantity, but the range representation is retained if it was explicitly supplied.
5. Zero is a valid numeric value where the specific domain field permits it. Negative recipe ingredient amounts and negative yields are rejected. The generic `Decimal` type itself remains signed for conversion offsets and other mathematical contexts.
6. `Unspecified`, `ToTaste`, exact zero and an exact positive quantity are distinct states. No sentinel or null overloading is permitted.

### 3. Unit identity and dimensions

1. `Unit` has a stable typed ID, a canonical symbol/name and a physical `Dimension`.
2. Unit identity is independent of localized display names and aliases. Aliases resolve to a canonical unit through an explicit catalogue/application operation.
3. Dimensions are explicit domain values (at minimum mass, volume, count, length, time and temperature); unsupported dimensions are not guessed.
4. A conversion between two units is valid only when their dimensions are compatible and an approved conversion definition exists.
5. Temperature conversions may use an affine transform (scale and offset); other ordinary linear conversions use a scale factor and zero offset.
6. Unit names, abbreviations or similar text are never sufficient evidence that two units are compatible.

### 4. Conversion definitions and execution

1. Conversion factors and offsets use exact rational values represented by integer numerator/denominator pairs; denominators must be positive and zero factors are rejected where they would collapse a unit.
2. A conversion is explicit and directional, with a mathematically defined inverse only where the transform is invertible.
3. Generic unit conversion does not cross physical dimensions. In particular, mass-to-volume conversion requires an ingredient-specific density/weight relationship and any relevant preparation context.
4. Ingredient-specific weight conversions are separate from generic `UnitConversion` and must reference the ingredient, source/target units and optional preparation method.
5. Conversion of a range converts both endpoints under the same approved rule and preserves their order.
6. If the exact result has a finite decimal representation within the supported scale, return it exactly. Otherwise report an inexact conversion unless the caller explicitly supplies a target scale and rounding mode.
7. Missing conversion definitions, incompatible dimensions, invalid factors, overflow and unsupported contextual conversions return typed errors. No conversion is guessed from unit names or magnitude.

### 5. Yield and ingredient properties

- `Yield` uses a non-negative decimal amount and an explicit yield type; a unit is required when the yield type is unit-bearing.
- `IngredientProperty` declares its semantic kind and measurement dimension/basis. A property value must use a compatible unit and a valid basis (for example, per stated mass/count basis).
- Missing property values remain missing/unknown as represented by their domain state; they are not coerced to zero.
- Calculated values must report whether they are exact, rounded or unavailable; this ADR does not authorize nutrition calculations or medical/health claims.

## Invariants and validation rules

| Rule | Required validation |
|---|---|
| Decimal scale | `scale <= 18`; reject overflow and malformed values |
| Quantity sign | Reject negative ingredient amounts and yields |
| Range | Compatible unit states and `lower <= upper` |
| Unit identity | Referenced unit exists before association is accepted |
| Dimension | Source and target dimensions must be compatible |
| Conversion factor | Denominator positive; factor valid and invertible where inverse is requested |
| Contextual conversion | Mass/volume conversion requires an ingredient-specific relationship |
| Rounding | No implicit rounding or binary floating-point fallback |
| Precision | Preserve input scale for display/serialization |
| Unknown values | Never coerce unknown/missing to numeric zero |

## Testing requirements

Synthetic unit tests must cover decimal parsing/formatting, scale preservation, numeric equality across scales, checked overflow, scale boundaries, exact arithmetic, range ordering, zero and negative-value policy, compatible/incompatible dimensions, linear and affine conversions, inverse conversions, finite and repeating decimal results, explicit rounding, ingredient-specific weight conversions, and missing conversion definitions. Tests must not use real recipe data.

## Serialization boundary

Domain serialization adapters must preserve the decimal coefficient/scale, explicit quantity mode, range endpoints, unit identity and conversion metadata. JSON/XML/database DTOs must be separate from the domain types. Deserialization must reject malformed scales, invalid ranges, incompatible dimensions and invalid conversion definitions before domain acceptance.

## Consequences

- User-entered quantity precision is explicit and survives round trips through approved serialization adapters.
- Conversion results are deterministic and never guessed or silently rounded.
- Ingredient-specific weight/density mappings do not contaminate the generic unit system.
- This ADR defines domain semantics, not a SQLite schema, migration mapping, UI formatting policy or full nutrition engine.
- Implementation requires a separate task-specific G3 authorization. This ADR does not authorize code changes, dependency installation, build/test execution, merge or release.

## Decision and gate effect

`ACCEPTED — G2 (2026-12-15)` by the Human Project Owner. This records quantity and measurement semantics only. It does not modify the aggregate KRE-034 decision, grant G3, alter G4, or authorize any activity beyond a separately approved task scope.
