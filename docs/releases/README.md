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
- The two lines must never be merged or confused. Each release has its own title, notes, provenance, asset manifest and G4 approval. The first modern release target is `v0.1.0`, a deliberately limited but usable recipe CRUD/catalogue/backup slice tracked by KRE-075; later 0.x releases add parity features incrementally.
- The legacy branch must not contain copied source until path-level rights clearance and a separate explicit import/distribution authorization are recorded.
- If clearance is not obtained, preserve the private bundle and canonical upstream locator; do not publish a copied source branch or binary.

The rights-gated legacy Release workflow is tracked by KRE-073; the first historic release or a documented no-publication outcome is tracked by KRE-074. The first modern `v0.1.0` release is tracked by KRE-075, with core local-data security prerequisites in KRE-076. Neither issue bypasses legal clearance or per-release G4 approval.
