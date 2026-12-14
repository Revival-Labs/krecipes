# Revival Methodology Adoption Record

## Record status

- **Reference status:** `PINNED AND FORMALLY ADOPTED — PROJECT-SCOPED COMMIT-ONLY DEVIATION`
- **Formal adoption status:** `ADOPTED — OPTION B APPROVED`
- **Review date:** `2026-12-13`
- **Formal adoption date:** `2026-12-14`
- **Human Project Owner:** Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`), self-identified on `2026-12-13`
- **Human approver:** Nikolay Iankovich (`NYankovich`) for owner decisions recorded in this project
- **Approval reference:** explicit Human Project Owner selection of `Option B` in the project conversation dated `2026-12-14`; no durable GitHub issue/comment reference is present in the supplied archive
- **Account verification:** GitHub login and email were supplied by the owner; account-to-person linkage was not independently verified

This record pins the exact public methodology repository state inspected for KRE-002. On `2026-12-14`, the Human Project Owner explicitly selected Option B: adopt the immutable commit-only revision for KRecipes and approve a project-scoped deviation from the stricter release-tag-and-commit wording in `VERSIONING.md`. Formal adoption is therefore recorded as `ADOPTED` for this project only. The upstream wording discrepancy remains visible and unchanged; no upstream tag or release is asserted, and the methodology repository has not been modified.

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
| Formal adoption date | `2026-12-14` | `CONFIRMED` as the date of the owner's explicit Option B decision recorded in this project conversation |

Immutable references:

- Commit: <https://github.com/Revival-Engineering/revival-methodology/commit/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c>
- Tree: <https://github.com/Revival-Engineering/revival-methodology/tree/29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e>
- README at the pinned commit: <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/README.md>
- VERSIONING at the pinned commit: <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/VERSIONING.md>

The methodology repository describes `0.1.0` as its initial repository baseline. The read-only API checks recorded on `2026-12-13` returned no Git tag and no GitHub Release. This record does not invent a tag or describe `0.1.0` as a tag-published release. The commit SHA and tree SHA make the adopted content reproducible. The owner has accepted the missing tag as a KRecipes-only deviation; this does not resolve or amend the upstream methodology wording.

## Methodology source inconsistency

Two versioning instructions in the pinned methodology revision are not fully consistent:

- `README.md`, under **Version and adoption**, says that a project records the exact methodology tag **or commit** it adopts.
- `VERSIONING.md`, section 3, lists the adopted **release tag and commit hash** as required adoption-record fields.

The observed repository state had no Git tags and no GitHub Releases in the `2026-12-13` API observations. A commit-only pin is reproducible and is allowed by the README wording, but does not satisfy the stricter literal wording in `VERSIONING.md`. On `2026-12-14`, the Human Project Owner explicitly approved Option B and accepted this mismatch as a project-scoped KRecipes deviation. This is an attributable project decision, not an upstream clarification, waiver, amendment, or change to Revival Methodology. No tag is fabricated and no moving branch reference is used.

## Comparison with this project's records

The comparison below is against the exact commit and document paths linked in [EVIDENCE-0008](../evidence/EVIDENCE-0008-revival-methodology-revision.md). It distinguishes alignment from evidence gaps; a gap is not an approved deviation.

| Area | Methodology requirement | KRecipes project comparison | Result |
|---|---|---|---|
| Lifecycle | Ordered candidate, intake, preservation, archaeology, AAR baseline, recovery, assessment, design, implementation, validation, and maintenance/preservation stages; projects may pause or stop with reasons. | The project roadmap records the corresponding staged sequence and explicit blocked/not-started states. | `ALIGNED`; project-specific phase labels do not change the required sequence or gates. |
| Human gates | G0–G4 remain distinct: intake, As-Is baseline, architecture decision, task-specific implementation, and merge/release. | `AGENTS.md`, `docs/governance/gate-status.md`, and project planning records preserve G0–G4 and state that issues/milestones do not authorize work. | `ALIGNED`; no gate state is changed by this record. |
| Owner identity | `GOVERNANCE.md` requires a Human Project Owner to be identified before substantive investigation begins. | Nikolay Iankovich (`NYankovich`; `n.yankovich@mail.ru`) is now recorded in the intake and charter records based on direct owner self-identification. The supplied GitHub login has not been independently linked to the person by an external account-verification process. | `RECORDED — SELF-IDENTIFIED`; this closes the missing-identity gap for project documentation, without changing any approval gate. |
| Evidence Register | Stable IDs, source and immutable locator, precise location, direct observation, related claims/records, capture date and responsible person/tool, integrity details where practical, and limitations; claim statuses are fixed. | The project uses stable `EVIDENCE-*` IDs, source links, dates, observations, claim statuses, and limitations. Existing `EVIDENCE-0006` and `EVIDENCE-0007` do not identify a capture person/tool, so that provenance detail cannot be confirmed for those earlier entries. This new `EVIDENCE-0008` records the responsible inspection mechanism. | `PARTIALLY ALIGNED`; the missing attribution is an evidence-quality gap, not an approved deviation. Do not invent retrospective attribution. |
| AAR | AARs are descriptive, revision-scoped, evidence-linked records; acceptance requires human review and must not imply target architecture. | `docs/aar/README.md` keeps AARs descriptive, requires a specific source revision and Evidence Register links, and states that none is accepted. Its standard link is pinned to this commit by this change. | `ALIGNED AT REGISTER/PROCESS LEVEL`; no accepted AAR exists to assess for record-level conformance. |
| ADR | ADRs record material decisions, alternatives, consequences, and human approval; `ACCEPTED` does not replace G3 authorization. | `docs/adr/README.md` requires evidence/AAR links, alternatives, impact and rollback coverage, G2 approval, and separate G3 authorization. ADR-0001 through ADR-0004 are proposed; none is accepted. Its standard link is pinned to this commit by this change. | `ALIGNED AT PROCESS LEVEL`; proposed ADRs have not yet been accepted for record-level conformance. |
| Change control | Classify changes as `PRESERVATION`, `RECOVERY`, `MODERNIZATION`, `EVOLUTION`, or `DOCUMENTATION`; authorize, review, validate, and obtain G4 before merge/release. | `AGENTS.md` uses the same five categories and requires scoped task authorization, acceptance criteria, and separate merge/release approval. Project authorization templates add explicit file, command, network, and expiry constraints. | `ALIGNED`; project-specific constraints are additive safeguards. |
| AI governance | L0–L3 capability model; L3 is disabled by default and requires explicit task-specific Human Project Owner authorization. AI cannot approve ADRs, merge, or release. | `AGENTS.md` allows L0–L2 only within the current narrow scope, keeps L3 disabled, and prohibits implementation, execution, capture, and redistribution absent separate authorization. | `ALIGNED WITH STRICTER PROJECT CONSTRAINTS`; no organization-wide permission is weakened. |

## Project-specific deviations and extensions

- **Approved deviations from Revival Methodology:** one KRecipes-only commit-only adoption deviation, approved by the Human Project Owner on `2026-12-14` (Option B).
- **Requested or pending deviations:** `NONE`.
- **Additional project controls:** KRecipes-specific source-identity, licensing, privacy, untrusted-code, no-capture, and documentation-only restrictions are stricter project safeguards. They do not waive or weaken a methodology requirement.
- **Scope and effect of the approved deviation:** KRecipes records methodology version `0.1.0` using the exact commit and tree SHAs above, without a release tag. The deviation is limited to this project's adoption record and does not amend the upstream standard, waive any other methodology requirement, or authorize source import, implementation, merge, or release. A future upstream tag does not silently change this pin; any repin requires a separately recorded owner decision.
+- **Open compliance gaps, not deviations:** earlier evidence entries omit a capture-person/tool field; no AAR or ADR has yet been accepted for record-level review. The owner-identity gap is closed in the current project records. No waiver is requested for any remaining gap.

## Adoption decision

The Human Project Owner approved **Option B — project-scoped commit-only deviation** on `2026-12-14`. Revival Methodology `0.1.0` at commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` and tree `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e` is formally adopted by KRecipes under that explicit deviation.

The approval is attributable to the Human Project Owner's explicit `Option B` response in the project conversation dated `2026-12-14`. No GitHub issue/comment URL was supplied in the archive; this conversation reference is not represented as a remote approval record.

This adoption decision changes no G1, G2, G3, or G4 state. It does not authorize implementation, source capture, code execution, data access, merge, or release. No other project or user may rely on this KRecipes-only deviation.
