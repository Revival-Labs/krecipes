# Initial Candidate Screening — KRecipes

- **Assessment ID:** `ASSESSMENT-KRE-0001`
- **Date:** `2026-12-13`
- **Status:** `ACCEPTED FOR DOCUMENTATION-ONLY INTAKE`
- **Evidence:** `EVIDENCE-0001` through `EVIDENCE-0005`

## Screening summary

KRecipes is a suitable first pilot for the Revival Methodology because its public source and historical build documentation are discoverable, KDE explicitly marks the application as unmaintained, and its visible source build configuration exposes several interacting areas: persistence backends, data models, import/export, UI components, and tests.

The project is sufficiently bounded for a controlled initial investigation while still exercising preservation, licensing, data-model, and legacy build concerns.

## Preliminary suitability

| Criterion | Initial finding | Status |
|---|---|---|
| Historical identity | KDE recipe manager with a documented feature set | `CONFIRMED` from KDE catalogue |
| Maintenance status | KDE catalogue marks it unmaintained | `CONFIRMED` from KDE catalogue |
| Public source availability | KDE organization repository is public | `CONFIRMED` |
| Source history | Public Git history and multiple historical branches are visible | `CONFIRMED`; completeness not assessed |
| Technical complexity | C++/KDE4/Qt4 build with persistence, import/export, UI, and tests | `CONFIRMED` as build-source groupings; runtime architecture not yet assessed |
| Reproducible build | Unknown on current systems | `UNKNOWN`; no build attempted |
| Data migration safety | Unknown | `UNKNOWN`; no database behavior tested |
| License clarity | Mixed license signals; file-level scope unresolved | `INFERRED` as a risk; audit required |

## Recommendation

Proceed with a documentation-only intake and then request explicit authorization for source preservation and deeper archaeology. Do not start modernization, choose a replacement stack, or announce a revived release at this stage.

## Decision boundary

This screening accepts KRecipes as the first Revival Engineering intake project. It does not declare the original architecture understood, the source fully preserved, the software buildable, or the project ready for implementation.
