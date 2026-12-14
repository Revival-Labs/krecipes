# Branch, Version and GitHub Release Strategy

- **Status:** `PROPOSED — G2 NOT GRANTED`
- **Applies to:** KRecipes Legacy and KRecipes Modern
- **Decision record:** [ADR-0004](../adr/ADR-0004-versioning-branches-and-release-channels.md)

## 1. Branch model

Use one GitHub repository with two long-lived product branches:

| Branch | Purpose | Mutability | Release source |
|---|---|---|---|
| `main` | KRecipes Modern — clean-room replacement implementation | Active development; protected branch | Modern releases `v0.x.x`, then `v1.x.x` |
| `legacy` | Exact historical KRecipes source line and preservation fixes only | Read-only after initial import; no modernization or feature work | Legacy releases `legacy-v<verified-upstream-version>` |

`main` is the default branch and owns the active issue plan, modern CI and current documentation. The `legacy` branch is deliberately isolated and must never be merged into `main`. No legacy source, asset, sample data or binary is to be copied into a public branch or release until the path-level rights review, provenance checks and a separate explicit import/distribution authorization are complete. Until that point, the private preservation bundle and the canonical KDE Invent repository remain the legacy source of truth; `legacy` branch creation is blocked, not simulated with an incomplete code copy.

The modern implementation must be independently authored from the accepted functional specification and public technical interfaces. Do not copy upstream source, artwork, sample recipes, data tables or generated files to bootstrap it. New assets must be original or carry a separately documented license.

## 2. Two GitHub Release channels

Publish two clearly separated GitHub Release lines in the same repository:

### Legacy release channel

- Tags: `legacy-v<exact-upstream-version>` only when the corresponding original tag/release is verified.
- Release title: `KRecipes Legacy <exact-upstream-version>`.
- Source: a commit on `legacy` that is byte/tree-identical to the verified upstream revision.
- No new synthetic legacy version numbers, backports, binaries or repackaged archives without provenance, rights review and G4 approval.
- If source redistribution is not cleared, publish no copied source or binary asset. A pointer-only release note may link to the canonical upstream location only after the owner approves that communication and its accuracy.

### Modern release channel

- Tags: `v0.x.x` during reconstruction, then `v1.x.x` after the 1.0 acceptance gate.
- Release title: `KRecipes Modern vX.Y.Z`.
- Release assets are built only from `main`, never from `legacy`.
- Each release contains release notes, supported-platform matrix, upgrade/migration notes, checksums, SPDX or CycloneDX SBOM, license notices, test summary and provenance/attestation where supported.
- Publish exactly the approved artifacts. Never move a published tag or replace an asset silently.

Git tags are repository-global, so the `legacy-` prefix is mandatory to avoid collisions and to prevent the legacy and modern version streams from being confused. The release workflow must verify the tag prefix and target branch before publishing.

## 3. Version policy

The modern product follows Semantic Versioning 2.0.0 with a deliberate pre-1.0 reconstruction phase:

- `0.1.0`: first independently usable vertical slice (recipe CRUD, core catalogues, local SQLite, basic browsing and verified backup/restore) for the first owner-approved desktop platform. KRE-075 tracks this release; KRE-076 is a prerequisite for core privacy/local-data security.
- `0.MINOR.PATCH`: initial development and feature-parity delivery after the first slice. Increment MINOR for a release-sized capability increment; increment PATCH for backwards-compatible fixes within the current 0.x line. Public APIs and internal data structures may evolve before 1.0, but user data must never be discarded without explicit migration and backup safeguards.
- `1.0.0`: first stable reconstruction release. It means the accepted 0.x functional-parity matrix is complete, legacy migration and backup/restore are verified, supported platforms and compatibility limits are published, and security/licensing/release gates are satisfied.
- `1.MINOR.0`: backward-compatible new functionality after 1.0.0.
- `1.MINOR.PATCH`: backward-compatible fixes after 1.0.0.
- A breaking public contract after 1.0 requires a major version decision; data migrations must remain explicit and recoverable.

Suggested 0.x waypoints in the product requirements are indicative, not a fixed schedule. Do not create a GitHub Release simply because a milestone was closed. A release must independently pass the version-specific acceptance criteria and G4 review. Later search, shopping/diet, interchange and historical database migration functionality is added in subsequent 0.x releases; no later feature is falsely represented as present in 0.1.0.

## 4. Release protection

- Protect `main`; require reviewed PRs, CI checks and signed/tagged release authorization.
- Protect `legacy`; disallow force-push and routine changes; verify every commit against the preserved upstream lineage.
- Use release workflows that reject `legacy-v*` tags not pointing at `legacy` and `v*` tags not pointing at `main`.
- Release assets must be immutable and include reproducible metadata, checksums and dependency/license disclosures.
- Legacy and modern release notes must state their different support status and must not imply that KRecipes Modern is an official KDE release or that the legacy line is maintained.
- Retain archived original upstream tags without rewriting their names where Git semantics and the source repository permit; if aliases are required, document the exact source tag mapping.

## 5. Gate dependencies

- G1 is accepted with limitations for the static source baseline.
- G2 must accept the target product/architecture and this branch/release policy before implementation architecture is treated as approved.
- G3 must authorize each implementation task.
- G4 must approve each public modern or legacy release independently.
- Legacy source publication has an additional rights/import authorization dependency; G1 or G2 does not satisfy it.
