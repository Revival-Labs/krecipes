# Revival Methodology Adoption Record

## Record status

- **Reference status:** `PINNED FOR REVIEW — REPRODUCIBLE COMMIT`
- **Formal adoption status:** `PENDING HUMAN PROJECT OWNER APPROVAL`
- **Review date:** `2026-12-13`
- **Formal adoption date:** `PENDING — no adoption approval is recorded`
- **Human Project Owner:** Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`), self-identified on `2026-12-13`
- **Human approver:** Nikolay Iankovich (`NYankovich`) for owner decisions recorded in this project
- **Approval reference:** owner identity confirmation in the project conversation dated `2026-12-13`; no durable GitHub issue/comment reference is present in the supplied archive
- **Account verification:** GitHub login and email were supplied by the owner; account-to-person linkage was not independently verified

This record pins the exact public methodology repository state inspected for KRE-002. The Human Project Owner identity is now recorded. Formal methodology adoption remains pending: the owner has not separately approved adoption of `0.1.0` at this commit, and the tag-versus-commit wording issue described below remains unresolved.

## Exact methodology revision

| Field | Value | Status / notes |
|---|---|---|
| Repository | <https://github.com/Revival-Engineering/revival-methodology> | `CONFIRMED` |
| Repository visibility | `public` | `CONFIRMED` from repository metadata |
| Default branch at observation | `main` | `CONFIRMED`; the branch name is not used as the durable pin |
| Methodology version | `0.1.0` | `CONFIRMED` as the initial baseline declared by the methodology README and VERSIONING document; not established as a tagged release |
| Release tag | `NONE OBSERVED` | The Git tags API returned an empty list on `2026-12-13` |
| GitHub Release | `NONE OBSERVED` | The GitHub releases API returned an empty list on `2026-12-13` |
| Commit SHA | `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` | `CONFIRMED`; immutable commit locator below |
| Tree SHA | `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e` | `CONFIRMED`; tree object reported by the pinned commit |
| Commit timestamp | `2026-12-13T07:34:44Z` | GitHub commit metadata |
| Commit signature | `UNSIGNED / NOT VERIFIED` | GitHub commit metadata reports `verified=false`, reason `unsigned` |
| Observed branch ref | `refs/heads/main` | Observed pointing to the commit above on `2026-12-13`; do not use this mutable ref as the project's pin |
| Review date | `2026-12-13` | Date of the read-only metadata and document inspection |
| Formal adoption date | `PENDING` | Must be recorded only after authorized human approval |

Immutable references:

- Commit: <https://github.com/Revival-Engineering/revival-methodology/commit/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c>
- Tree: <https://github.com/Revival-Engineering/revival-methodology/tree/29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e>
- README at the pinned commit: <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/README.md>
- VERSIONING at the pinned commit: <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/VERSIONING.md>

The methodology repository describes `0.1.0` as its initial repository baseline. Because no tag or GitHub Release was exposed by the read-only API checks, this record does not invent a tag or describe `0.1.0` as a tag-published release. The commit SHA and tree SHA make the reviewed content reproducible even though the release-tag question remains unresolved.

## Methodology source inconsistency

Two versioning instructions in the pinned methodology revision are not fully consistent:

- `README.md`, under **Version and adoption**, says that a project records the exact methodology tag **or commit** it adopts.
- `VERSIONING.md`, section 3, lists the adopted **release tag and commit hash** as required adoption-record fields.

The observed repository state has no Git tags and no GitHub Releases. A commit-only pin is reproducible and is allowed by the README wording, but does not satisfy the stricter literal wording in `VERSIONING.md`. This project does not silently waive that requirement. Formal adoption remains pending until the methodology repository owner clarifies the rule or publishes a release tag, and the Human Project Owner approves the project's adoption.

## Comparison with this project's records

The comparison below is against the exact commit and document paths linked in [EVIDENCE-0008](../evidence/EVIDENCE-0008-revival-methodology-revision.md). It distinguishes alignment from evidence gaps; a gap is not an approved deviation.

| Area | Methodology requirement | KRecipes project comparison | Result |
|---|---|---|---|
| Lifecycle | Ordered candidate, intake, preservation, archaeology, AAR baseline, recovery, assessment, design, implementation, validation, and maintenance/preservation stages; projects may pause or stop with reasons. | The project roadmap records the corresponding staged sequence and explicit blocked/not-started states. | `ALIGNED`; project-specific phase labels do not change the required sequence or gates. |
| Human gates | G0–G4 remain distinct: intake, As-Is baseline, architecture decision, task-specific implementation, and merge/release. | `AGENTS.md`, `docs/governance/gate-status.md`, and project planning records preserve G0–G4 and state that issues/milestones do not authorize work. | `ALIGNED`; no gate state is changed by this record. |
| Owner identity | `GOVERNANCE.md` requires a Human Project Owner to be identified before substantive investigation begins. | Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`) is now recorded in the intake and charter records based on direct owner self-identification. The supplied GitHub login has not been independently linked to the person by an external account-verification process. | `RECORDED — SELF-IDENTIFIED`; this closes the missing-identity gap for project documentation, without changing any approval gate. |
| Evidence Register | Stable IDs, source and immutable locator, precise location, direct observation, related claims/records, capture date and responsible person/tool, integrity details where practical, and limitations; claim statuses are fixed. | The project uses stable `EVIDENCE-*` IDs, source links, dates, observations, claim statuses, and limitations. Existing `EVIDENCE-0006` and `EVIDENCE-0007` do not identify a capture person/tool, so that provenance detail cannot be confirmed for those earlier entries. This new `EVIDENCE-0008` records the responsible inspection mechanism. | `PARTIALLY ALIGNED`; the missing attribution is an evidence-quality gap, not an approved deviation. Do not invent retrospective attribution. |
| AAR | AARs are descriptive, revision-scoped, evidence-linked records; acceptance requires human review and must not imply target architecture. | `docs/aar/README.md` keeps AARs descriptive, requires a specific source revision and Evidence Register links, and states that none is accepted. Its standard link is pinned to this commit by this change. | `ALIGNED AT REGISTER/PROCESS LEVEL`; no accepted AAR exists to assess for record-level conformance. |
| ADR | ADRs record material decisions, alternatives, consequences, and human approval; `ACCEPTED` does not replace G3 authorization. | `docs/adr/README.md` requires evidence/AAR links, alternatives, impact and rollback coverage, G2 approval, and separate G3 authorization. No ADR has been proposed or accepted. Its standard link is pinned to this commit by this change. | `ALIGNED AT PROCESS LEVEL`; no ADR exists to assess for record-level conformance. |
| Change control | Classify changes as `PRESERVATION`, `RECOVERY`, `MODERNIZATION`, `EVOLUTION`, or `DOCUMENTATION`; authorize, review, validate, and obtain G4 before merge/release. | `AGENTS.md` uses the same five categories and requires scoped task authorization, acceptance criteria, and separate merge/release approval. Project authorization templates add explicit file, command, network, and expiry constraints. | `ALIGNED`; project-specific constraints are additive safeguards. |
| AI governance | L0–L3 capability model; L3 is disabled by default and requires explicit task-specific Human Project Owner authorization. AI cannot approve ADRs, merge, or release. | `AGENTS.md` allows L0–L2 only within the current narrow scope, keeps L3 disabled, and prohibits implementation, execution, capture, and redistribution absent separate authorization. | `ALIGNED WITH STRICTER PROJECT CONSTRAINTS`; no organization-wide permission is weakened. |

## Project-specific deviations and extensions

- **Approved deviations from Revival Methodology:** `NONE`.
- **Requested or pending deviations:** `NONE`.
- **Additional project controls:** KRecipes-specific source-identity, licensing, privacy, untrusted-code, no-capture, and documentation-only restrictions are stricter project safeguards. They do not waive or weaken a methodology requirement.
- **Open compliance gaps, not deviations:** formal methodology adoption remains pending; earlier evidence entries omit a capture-person/tool field; no AAR or ADR has yet been accepted for record-level review. The owner-identity gap is closed in the current project records. No waiver is requested for any remaining gap.

## Adoption decision and required follow-up

Formal adoption is **not yet approved**. Before changing this record to `ADOPTED`:

1. Obtain an attributable owner approval for adopting version `0.1.0` at the exact commit SHA above.
2. Resolve the methodology's tag-versus-commit wording by recording an owner-approved interpretation or by updating this record to a newly published tag and commit.
3. Record the formal adoption date and approval reference.

Until then, use this record as the immutable review pin only. Do not treat it as approval to expand project scope, change a gate, perform source capture, execute code, or implement software.
