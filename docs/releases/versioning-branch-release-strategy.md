# Branch, Version and GitHub Release Strategy

- **Status:** `PROPOSED — G2 NOT GRANTED`
- **Owner-selected protection model:** `A — Balanced` (selected 2026-12-14; detailed target-state mechanics remain proposed pending KRE-034 G2)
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
- If source redistribution is not cleared, publish no copied source or binary asset. A pointer-only release note may link to the canonical upstream location only after the owner separately approves that communication and its accuracy.

### Modern release channel

- Tags: `v0.x.x` during reconstruction, then `v1.x.x` after the 1.0 acceptance gate.
- Release title: `KRecipes Modern vX.Y.Z`.
- Release assets are built only from `main`, never from `legacy`.
- Each release contains release notes, the [owner-approved supported-platform matrix](../product/supported-platforms.md), NFR/compatibility notes, upgrade/migration notes, checksums, SPDX or CycloneDX SBOM, license notices, test summary and provenance/attestation where supported.
- For 1.0, Ubuntu 24.04 LTS x86_64 is the only officially supported desktop target. Debian 12, Windows 11, and macOS 14.4+ are build-tested only and MUST NOT be presented as officially supported platforms. See the [NFR baseline](../product/non-functional-requirements.md).
- Publish exactly the approved artifacts. Never move a published tag or replace an asset silently.

Git tags are repository-global, so the `legacy-` prefix is mandatory to avoid collisions and to prevent the legacy and modern version streams from being confused. The release workflow must validate the full version syntax, tag prefix, source branch and rights state before publishing. The `v*` and `legacy-v*` namespaces are disjoint; prefix checks alone are not a substitute for SemVer/original-tag validation.

## 3. Version policy

The modern product follows Semantic Versioning 2.0.0 with a deliberate pre-1.0 reconstruction phase:

- `0.1.0`: first independently usable vertical slice (recipe CRUD, core catalogues, local SQLite, basic browsing and verified backup/restore) for the first owner-approved desktop platform. KRE-075 tracks this release; KRE-076 is a prerequisite for core privacy/local-data security.
- `0.MINOR.PATCH`: initial development and feature-parity delivery after the first slice. Increment MINOR for a release-sized capability increment; increment PATCH for backwards-compatible fixes within the current 0.x line. Public APIs and internal data structures may evolve before 1.0, but user data must never be discarded without explicit migration and backup safeguards.
- `1.0.0`: first stable reconstruction release. It means the accepted 0.x functional-parity matrix is complete, legacy migration and backup/restore are verified, supported platforms and compatibility limits are published, and security/licensing/release gates are satisfied.
- `1.MINOR.0`: backward-compatible new functionality after 1.0.0.
- `1.MINOR.PATCH`: backward-compatible fixes after 1.0.0.
- A breaking public contract after 1.0 requires a major version decision; data migrations must remain explicit and recoverable.

Suggested 0.x waypoints in the product requirements are indicative, not a fixed schedule. Do not create a GitHub Release simply because a milestone was closed. A release must independently pass the version-specific acceptance criteria and G4 review. Later search, shopping/diet, interchange and historical database migration functionality is added in subsequent 0.x releases; no later feature is falsely represented as present in 0.1.0.

## 4. Branch and tag protection proposal — Option A (Balanced)

The Human Project Owner selected Option A (Balanced) on 2026-12-14. This records the selected protection model for KRE-029; it does not accept ADR-0004, grant G2/G3/G4, configure GitHub, or authorize a branch, tag or release operation. The detailed target-state policy remains `PROPOSED` until the Human Project Owner records the KRE-034 G2 decision.

Use GitHub Rulesets, with separate rulesets for branch and tag namespaces, as the proposed enforcement mechanism. GitHub documents rulesets as supporting branch and tag targeting, creation/update/deletion restrictions, pull-request requirements, status checks, force-push blocking and configurable bypass actors. Confirm repository-plan availability and the current GitHub UI/API behavior before any separately authorized configuration.

### `main` — modern development

The proposed `main` branch ruleset is:

- Require a pull request before merging; direct pushes are not the normal contribution path.
- Require **one** approving review from a person other than the most recent pusher.
- Dismiss stale approvals when the reviewed change is updated.
- Require all review conversations to be resolved.
- Require the repository's explicitly selected CI status checks to pass before merging. Do not guess or hard-code check names until the modern CI workflows and their stable status contexts are accepted.
- Block force pushes and restrict branch deletion.
- Configure no routine bypass actors. Any exceptional bypass must have separate written owner authorization, be recorded, and must not waive G4 for a public release.
- Do not require signed commits as part of this Balanced baseline.

A pull-request approval and passing CI checks are merge controls; neither constitutes a G4 release approval.

### `legacy` — historical preservation

- Do not create or populate `legacy` until path-level rights review, provenance verification and a separate explicit import/distribution authorization are complete.
- After an authorized import, protect the exact `legacy` branch with updates restricted to a separately authorized preservation operation; block force pushes and deletion.
- Do not permit modernization, feature development or routine commits on `legacy`.
- Do not open or merge a pull request that brings `legacy` history or content into `main`. The product lines remain separate; no merge direction is permitted between them.
- An exception for a preservation correction requires its own task-specific authorization and must not be treated as standing write access.

### Release tag namespaces

Create separate tag rulesets:

| Ruleset | Target pattern | Permitted creation | Update/deletion policy | Release source |
|---|---|---|---|---|
| Modern release tags | `v*` | Approved release automation after a per-release G4 approval | Restrict updates and deletions; block force pushes | `main` only |
| Legacy release tags | `legacy-v*` | Approved release automation only after rights/provenance clearance and a per-release G4 approval | Restrict updates and deletions; block force pushes | Rights-cleared `legacy` only |

The patterns are distinct and cannot collide by prefix. The release workflow must additionally validate modern tags as `v<SemVer>` and legacy tags as `legacy-v<verified-original-version>`; a matching glob alone is insufficient. Neither tag namespace may be used to publish an artifact from the other product line.

For both tag rulesets, enable restrictions on creation, update and deletion, and block force pushes. If a dedicated release GitHub App is later approved, it may be the sole tag-creation bypass actor; do not grant routine human or team bypass access. Until that app and a G4-enforcing release workflow are separately authorized and validated, tag creation remains blocked. The workflow must verify a recorded per-release G4 approval and, for Legacy, the rights/provenance authorization before creating the tag or publishing the Release.

Do not create a tag or GitHub Release as part of this documentation task. A later release requires its own G4 review and approval, including the applicable rights gate for legacy artifacts.

## 5. Legacy-rights fallback procedure

If path-level rights, provenance, or import/distribution authorization is missing, denied, incomplete or ambiguous:

1. **Fail closed.** Do not create or populate the public `legacy` branch. Do not create `legacy-v*` tags or a Legacy GitHub Release.
2. **Do not publish legacy material.** Do not attach copied source, artwork, translations, sample recipes, binaries, repackaged archives or other upstream-derived assets. A checksum, SBOM or attribution notice does not itself grant publication rights.
3. **Preserve the private record.** Retain the owner-held private preservation bundle and the canonical KDE Invent locator as the historical record, subject to their existing access and retention restrictions. Do not mirror or expose the bundle through this repository.
4. **Record the blocker.** Keep unresolved paths/material marked `UNKNOWN` or with the applicable evidence-backed status in the rights/provenance registers. Do not describe an unreviewed item as cleared.
5. **Keep Modern independent.** Continue only with independently authored Modern work from accepted requirements and public technical interfaces. Do not copy uncleared source, assets, examples or generated material into `main`.
6. **Require new approvals before reconsideration.** Complete a path-level rights and provenance review, obtain a separate explicit import/distribution authorization naming the permitted material and destination, and obtain a separate G4 review for each proposed public release.
7. **Use no-publication as the outcome.** If clearance is not obtained, record the Legacy outcome as `NO PUBLICATION — RIGHTS NOT CLEARED`. A pointer-only announcement or release note is also withheld unless the owner separately approves its wording, destination and publication.

This fallback does not authorize access to real recipe data, migration, external service operation, import, redistribution, merge or release.

## 6. Gate dependencies

- G1 is accepted with limitations for the static source baseline.
- G2 must accept the target product/architecture and this branch/release policy before implementation architecture is treated as approved. KRE-034 is the required G2 record; ADR-0004 remains `PROPOSED` until then.
- G3 must authorize each implementation task independently, naming its scope, files, tools, commands, tests and exclusions.
- G4 must approve each public modern or legacy release independently.
- Legacy source publication has an additional rights/import authorization dependency; G1 or G2 does not satisfy it.

## 7. GitHub documentation references

The proposed rules above use GitHub's documented ruleset capabilities. Re-check the current documentation and repository plan before any future configuration:

- [Available rules for rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)
- [Creating rulesets for a repository](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/creating-rulesets-for-a-repository)
- [About rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)

Documentation reviewed on `2026-12-14`. No GitHub ruleset was created or changed for KRE-029.
