# ADR-0004 — Versioning, Legacy/Modern Branches and GitHub Release Channels

- **Status:** `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)`
- **Date:** `2026-12-13`
- **Decision owners:** Human Project Owner
- **Related:** KRE-029, KRE-034, KRE-036, KRE-066, KRE-070, KRE-073, KRE-074, KRE-075, KRE-076, EVIDENCE-0024

## Context

The project must preserve the historic application separately while developing an independent modern reconstruction. The modern line is expected to ship through the 0.x series before stable 1.x evolution. Legacy source/assets have unresolved redistribution rights.

## Decision proposal

Use one repository with:
- `main` — modern application, active development and default branch.
- `legacy` — immutable upstream-derived preservation line, created/populated only after path-level rights review and separate source-import/distribution authorization.

Publish two GitHub Release channels:
- Legacy tags `legacy-v<exact-upstream-version>`, only for independently verified historical releases.
- Modern tags `v0.x.x` through reconstruction, then `v1.x.x` after the 1.0 readiness gate.
- Legacy release titles `KRecipes Legacy <exact-upstream-version>` and Modern release titles `KRecipes Modern vX.Y.Z`.

Never merge `legacy` into `main`. No synthetic legacy version numbers. If rights are not cleared, do not publish copied legacy source/binaries; keep the preserved private bundle and canonical upstream locator as the authoritative legacy record. Record the terminal fallback as `NO PUBLICATION — RIGHTS NOT CLEARED`; pointer-only public communication also requires separate owner approval.

Use SemVer 2.0.0 for the modern line. `1.0.0` is the first stable reconstruction with accepted parity and data-safety evidence; new backward-compatible functionality after that is `1.y.0`, fixes are `1.y.z`.

The Human Project Owner selected the `A — Balanced` branch-protection proposal for KRE-029 on `2026-12-14`: one independent pull-request approval on `main`, required selected CI checks, stale-approval dismissal, resolved review conversations, force-push/deletion protection, no routine bypass actors, and a rights-gated, read-only `legacy` line after authorized import. The detailed proposal is recorded in [the branch/version/release strategy](../releases/versioning-branch-release-strategy.md).

KRE-034 accepts this branch/version/release policy with conditions at G2. This decision does not configure GitHub, authorize implementation, create a branch/tag, or approve a release.

## Consequences

- GitHub tags are repository-global; the `legacy-` prefix avoids collisions and branch confusion.
- Legacy and modern releases have distinct names, templates, checks and support statements.
- Each public release has immutable assets, checksums, SBOM, licensing notices and G4 approval.
- The legacy release workflow is fail-closed and cannot publish without a path-level rights/provenance approval manifest; modern release delivery is independent.
- G2 acceptance of this ADR does not authorize branch import, source redistribution, merge or release.

## Acceptance

`ACCEPTED WITH CONDITIONS — G2 (2026-12-14)`, as recorded in [the aggregate G2 decision](../governance/G2-DECISION-KRE-034.md). Conditions: verify GitHub ruleset/plan capabilities before separately authorized settings changes; preserve the no-merge boundary; do not create or populate `legacy` until path-level rights and a separate import authorization are complete; require independent G4 approval for each release. No branch, ruleset, tag or release operation is authorized here.
