# Releases

No Revival Engineering release of KRecipes exists or is authorized.

Do not publish packages, binaries, containers, update feeds, or release announcements until provenance, licensing, security, compatibility, validation, and G4 approval requirements are satisfied. Clearly distinguish any future revival release from historical upstream KRecipes releases.

## Historical upstream procedure (not a current release authorization)

The pinned upstream source contains a `RELEASE-PROCEDURE` that describes version-header update, tarball generation through external `releaseme.rb` tooling (`kdelibs4` branch), manual tarball uploads, a bugs.kde.org version update request, a kde-apps.org announcement, and mailing-list notifications. This is recorded as historical source documentation in [AAR-0001](../aar/AAR-0001-build-system-and-dependencies.md) and [EVIDENCE-0023](../evidence/EVIDENCE-0023-build-integration-packaging-verification.md).

The procedure does not pin the release-tool revision or the resulting archive checksum/signature and does not establish that the referenced infrastructure or process remains available. It is not adopted as the KRecipes Revival release process and grants no permission to invoke the tool, create/upload artifacts, or publish announcements. No Revival Engineering package or release has been built or validated.

## Two independent GitHub Release channels

The proposed release model is defined in [Branch, Version and GitHub Release Strategy](versioning-branch-release-strategy.md) and ADR-0004.

- Modern releases originate from `main`: `v0.x.x` for reconstruction and `v1.x.x` after parity acceptance.
- Legacy releases originate from the immutable, rights-gated `legacy` branch: `legacy-v<exact-upstream-version>` only when an original release is verified and redistribution is authorized.
- Modern release titles use `KRecipes Modern vX.Y.Z`; Legacy release titles use `KRecipes Legacy <exact-upstream-version>`. The tag namespaces are disjoint; each release must also pass full version/source validation.
- The two lines must never be merged or confused. Each release has its own title, notes, provenance, asset manifest and G4 approval. The first modern release target is `v0.1.0`, a deliberately limited but usable recipe CRUD/catalogue/backup slice tracked by KRE-075; later 0.x releases add parity features incrementally.
- The legacy branch must not contain copied source until path-level rights clearance and a separate explicit import/distribution authorization are recorded.
- If clearance is not obtained, preserve the private bundle and canonical upstream locator; do not publish a copied source branch or binary. Record the outcome as `NO PUBLICATION — RIGHTS NOT CLEARED`. Pointer-only public communications also need separate owner approval.

## Branch and tag protection

The Human Project Owner selected the `A — Balanced` protection proposal for KRE-029 on `2026-12-14`. The target-state mechanics remain `PROPOSED` until the KRE-034 G2 record; no GitHub settings have been changed.

- `main`: pull requests required; one independent approval; stale approvals dismissed; conversations resolved; selected CI checks required; force pushes and deletion blocked; no routine bypass actors.
- `legacy`: no creation/import until rights and import authorization are complete; read-only after authorized import; no routine updates, force pushes or deletion; no cross-line merge into `main`.
- Tags: separate `v*` and `legacy-v*` rulesets; restrict tag updates/deletions and block force pushes. Modern tags must point to `main`; Legacy tags must point to a rights-cleared `legacy` commit.
- Every public release remains independently G4-gated. Legacy additionally requires its path-level rights/provenance clearance and explicit import/distribution authorization.

See the [detailed branch, version and release policy](versioning-branch-release-strategy.md), including the fail-closed rights fallback and official GitHub Rulesets references.

The rights-gated legacy Release workflow is tracked by KRE-073; the first historic release or a documented no-publication outcome is tracked by KRE-074. The first modern `v0.1.0` release is tracked by KRE-075, with core local-data security prerequisites in KRE-076. Neither issue bypasses legal clearance or per-release G4 approval.
