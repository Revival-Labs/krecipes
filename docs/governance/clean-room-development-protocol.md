# Clean-Room Development Protocol

**Status:** `OWNER-ACCEPTED — G2 ACCEPTED WITH CONDITIONS (2026-12-14)`
**Decision reference:** [KRE-033 owner decision record](KRE-033-owner-decision-record.md)
**Effective boundary:** Independently authored Modern line; no legacy source import is authorized.

## 1. Purpose and limitation

This protocol establishes auditable engineering boundaries between historical KRecipes research and the independently authored Modern implementation. It is designed to reduce copying, porting, provenance ambiguity, and accidental exposure to restricted source material.

A clean-room process is an engineering control, not a legal safe harbor, a determination that any particular use is lawful, or a guarantee that independently written work cannot infringe third-party rights. It does not cure missing licences, authorize reverse engineering where otherwise restricted, or replace legal review.

## 2. Two-contour operating model

### Contour A — Legacy research and evidence

A separately authorized research role may inspect a specifically identified public legacy snapshot or owner-preserved material only within the scope of its task authorization. The research role may produce factual requirements and evidence summaries, but must not copy source expressions, code fragments, tests, generated output, images, icons, sample recipes, or other protected material into the Modern implementation workspace.

Every research task must record the exact input repository/ref/commit/tree, the authorization that permitted access, inspected path scope, and resulting evidence/document identifiers. A task may not expand its inspection scope by inference.

### Contour B — Modern implementation

Modern implementers work only from an approved-input allowlist. They must not be granted access to the legacy source tree, private preservation bundle, legacy source mirrors, generated-source directories, historical fixture payloads, or unreviewed screenshots/artwork. If a person has materially inspected restricted legacy source, that exposure must be declared and considered during task assignment and review; access to the Modern implementation role is not automatic.

## 3. Approved-input allowlist

Before a requirement or technical specification is supplied to Modern implementers, an owner-designated reviewer must enter it in an approved-input ledger containing:

- stable document/evidence ID and title;
- exact revision, commit, or content digest;
- source and access classification;
- the permitted purpose and implementation tasks;
- any licence, attribution, or redistribution conditions;
- reviewer and approval date;
- superseding or withdrawn revision, when applicable.

Potential inputs include owner-approved requirements, accepted ADRs, the approved non-functional baseline, original Modern architecture documents, and independently authored factual evidence summaries. A document is not approved merely because it exists in the repository. Any unresolved legal or provenance issue keeps it out of the allowlist.

The exact allowlist is a living record. No implementer may rely on an unlisted document, screenshot, issue attachment, external archive, or verbal instruction as a substitute for an approved input.

## 4. Prohibited copying and porting

The Modern line must not copy, translate, mechanically transform, or port any legacy:

- source code, snippets, declarations, comments, patches, or commit diffs;
- generated source, generated bindings, build output, or code templates;
- tests, test names/structures where they reproduce protected expression, fixtures, golden files, or test databases;
- icons, logos, screenshots, illustrations, layout assets, or other artwork;
- sample recipes, historical databases, exports, or other data payloads;
- bundled third-party files or dependencies from the legacy tree.

Reimplementation must be based on approved behavioural requirements and independently documented interface/format specifications, not by translating old functions or reproducing old source structure. A compatible user-visible function or public interchange format does not authorize copying its implementation or test payload.

## 5. Original fixtures, sample data, and artwork

All Modern fixtures and sample content must be newly authored or generated from documented synthetic rules. They must not be derived by editing, renaming, paraphrasing, or transforming historical sample recipes or user data.

Each fixture set must include a provenance note identifying its author, purpose, generation method, source inputs, date, and file-level licence. Recipe names, ingredients, quantities, instructions, nutrition values, and images should be synthetic and should not reproduce a recognizable historical or private user record. No real user recipe database or private backup may be used.

Artwork, icons, screenshots, diagrams, and promotional assets must be independently created or obtained under a documented licence that permits the intended use. No legacy KRecipes artwork or KDE logo may be reused without separate, file-specific rights approval. A source file's presence in a public repository or screenshot is not an asset licence.

The code licence selected by KRE-033 does not automatically determine the licence for documentation, artwork, fixtures, or data. Those categories require explicit file-level licence and rightsholder metadata before publication.

## 6. Contributor provenance declarations

For each code, test, fixture, artwork, documentation, or generated-code contribution, the contributor must declare:

1. whether they have accessed historical KRecipes source, generated output, legacy tests, screenshots, artwork, sample data, or private user data;
2. the exact source/revision and scope of any such exposure, or an explicit statement of no such exposure;
3. the approved specification/input IDs used for the contribution;
4. whether any code, test, fixture, image, model, or text was copied, adapted, translated, generated from, or supplied by another source;
5. the contribution's original author(s), rightsholder basis, and intended SPDX licence expression;
6. the identity/version and input provenance of any code-generation tool or generated artifact.

Contributions must use a Developer Certificate of Origin (DCO) 1.1 sign-off and REUSE-compatible SPDX metadata as adopted by the project. A DCO sign-off records a contributor's certification; it is not a substitute for inspecting provenance, does not transfer third-party rights, and does not cure copied or unlicensed material.

## 7. Independent review and contamination response

Every contribution must receive provenance review before acceptance. The reviewer checks the declaration, approved-input ledger, file-level notices, code/test/asset diffs, generated output declarations, and dependency additions. The review result and any exception must be recorded with the contribution.

If a reviewer identifies likely legacy copying, unexplained source exposure, provenance gaps, an unknown licence, or use of unapproved input:

1. stop review/acceptance of the affected contribution;
2. quarantine the affected files and do not merge or publish them;
3. record the suspected source, exposure, affected paths, and investigation outcome;
4. obtain rights-holder/legal review where necessary;
5. where the issue cannot be cleared, replace the contribution through independent authorship by a contributor who has not been exposed to the suspect material;
6. retain the incident and disposition in the provenance record.

No undocumented exception may be approved by an AI agent, a code reviewer, or an implementation contributor. Any exception requires an explicit Human Project Owner decision and, where rights are at issue, appropriate legal/rights-holder support.

## 8. Required audit artifacts

Before Modern implementation begins, the project should maintain:

- an approved-input ledger with exact revisions/digests;
- a per-contributor exposure/provenance declaration;
- file-level SPDX/copyright metadata and licence texts;
- provenance notes for fixtures and artwork;
- review records for code generation and dependency additions;
- an incident log for suspected contamination;
- an SPDX SBOM for each resolved distribution candidate.

The DCO 1.1 and REUSE Specification 3.3 are the selected baseline references for contributor certification and per-file licence metadata. They are complementary controls, not proof of clean-room status.

## 9. Gate boundaries

This protocol does not authorize source inspection beyond an existing task authorization, source import, application implementation, dependency installation, build/test/runtime execution, database access, user-data migration, external service use, branch creation, merge, or release. Each later activity requires its own applicable authorization and gate decision. Legacy publication remains independently rights-blocked.

## 10. References

- [Developer Certificate of Origin 1.1](https://developercertificate.org/)
- [REUSE Specification 3.3](https://reuse.software/spec-3.3/)
- [KRE-033 owner decision record](KRE-033-owner-decision-record.md)
- [Legacy publication disposition](../provenance/legacy-publication-disposition.md)
- [New-code licensing policy](../provenance/new-code-licensing-policy.md)
