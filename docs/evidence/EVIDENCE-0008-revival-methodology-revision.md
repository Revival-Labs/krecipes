# EVIDENCE-0008 — Revival Methodology Revision and Adoption Comparison

- **Type:** `HISTORY` / `DOCUMENTATION`
- **Observed on:** `2026-12-13`
- **Captured by:** AI-assisted read-only inspection using the GitHub repository connector
- **Repository:** <https://github.com/Revival-Engineering/revival-methodology>
- **Repository metadata API:** <https://api.github.com/repos/Revival-Engineering/revival-methodology>
- **Default-branch endpoint:** <https://api.github.com/repos/Revival-Engineering/revival-methodology/branches/main>
- **Tag-ref endpoint:** <https://api.github.com/repos/Revival-Engineering/revival-methodology/git/matching-refs/tags/>
- **Release endpoint:** <https://api.github.com/repos/Revival-Engineering/revival-methodology/releases?per_page=100>
- **Scope:** read-only revision, publication-state, and standard-document inspection for KRE-002

## Repository and revision identity — `CONFIRMED`

GitHub repository metadata reported:

- repository `Revival-Engineering/revival-methodology`;
- public visibility;
- default branch `main`;
- repository not archived at observation time.

The `main` branch endpoint reported the following head:

| Field | Value |
|---|---|
| Commit | `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c` |
| Tree | `29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e` |
| Commit timestamp | `2026-12-13T07:34:44Z` |
| Commit message | `init` |
| Signature verification | `verified=false`, reason `unsigned` |

Immutable references:

- Commit: <https://github.com/Revival-Engineering/revival-methodology/commit/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c>
- Tree: <https://github.com/Revival-Engineering/revival-methodology/tree/29148d0258b3a188086952a4d83ca9fd7017b6d13891669863e5d4a2fce9551e>

## Version, tags, and releases — `CONFIRMED` at observation time

The pinned `README.md` and `VERSIONING.md` identify `0.1.0` as the initial repository baseline. The methodology `CHANGELOG.md` also labels its initial baseline `[0.1.0]`.

The exact tag-ref endpoint returned an empty list (`[]`). The exact GitHub releases endpoint also returned an empty list (`[]`). Therefore:

- methodology version: `0.1.0`, repository-declared initial baseline;
- published tag: `NONE OBSERVED`;
- GitHub Release: `NONE OBSERVED`;
- this evidence does not establish that a tag or release can never be published later.

The version is not silently treated as a tag. The commit SHA and tree SHA provide the immutable locator for the reviewed snapshot.

## Relevant methodology documents inspected

All listed URLs use the immutable commit SHA in the path:

| Document | Git blob SHA | Immutable URL |
|---|---|---|
| `README.md` | `6f3e815a53dbd9f4f479b0e661ffb2d755d86a35df4e1300d589fcea76c9d611` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/README.md> |
| `VERSIONING.md` | `217af7a317062c94a9ce664f3c5770aa8fc224bd70c09993db55c3838cf940fd` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/VERSIONING.md> |
| `GOVERNANCE.md` | `86b59cab360aff30dbc1e3be6f2898724d43a16ba8dd8b7db24b4baae19027e6` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/GOVERNANCE.md> |
| `AI_POLICY.md` | `12f726757aab45fe8a38e0fed712b4d850f0dfb66a15e2802cc9574bf97a1849` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/AI_POLICY.md> |
| `docs/lifecycle/README.md` | `8a1deaa5aaab72aee04368e3219dbe6d843dafaa1a1b0786d0d242576c401bc3` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/lifecycle/README.md> |
| `docs/standards/README.md` | `7c6dc7038d3403defb4a463a885caefff4ffec8ce2ec7c538514a45c7574e973` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/README.md> |
| `docs/standards/evidence-standard.md` | `272fa5b6d48183e07b6522509766c00f6636809b0844378e0bf04e004a3a225b` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/evidence-standard.md> |
| `docs/standards/aar-standard.md` | `a2820163d34c1b18f0db10df151651dc9bb86622aab08f2296d4a65eab9c3f37` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/aar-standard.md> |
| `docs/standards/adr-standard.md` | `a00ed425e34d6837ee1cc227b6f74c9fd3213104ccc891fd85feb1a6a47298ea` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/adr-standard.md> |
| `docs/standards/change-control.md` | `cd23160720ba6f6884b793f65e4d32c1ba24680cdd378af8cbabf9d67b0effbd` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/change-control.md> |
| `docs/standards/source-provenance.md` | `73812e6502f176d3e57986cb909e2fa0f5a54cb8a4cb356803b2be82703ca87c` | <https://github.com/Revival-Engineering/revival-methodology/blob/023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c/docs/standards/source-provenance.md> |

## Direct observations from the methodology revision — `CONFIRMED`

- The README describes the lifecycle from candidate/intake through preservation, archaeology, As-Is baseline, recovery, assessment, design, modernization/evolution, validation, and preservation or active maintenance.
- The README and `GOVERNANCE.md` define mandatory human approval gates G0–G4.
- The Evidence Register standard requires stable IDs, immutable source locators where available, direct observations, related records, capture date and responsible person/tool, integrity details where practical, limitations, and the fixed claim-status vocabulary.
- The AAR standard separates descriptive As-Is records from target-state proposals and requires source revision, evidence, uncertainty, and human approval metadata.
- The ADR standard requires context, alternatives, consequences, human approval, and separate G3 authorization after acceptance.
- The change-control standard defines `PRESERVATION`, `RECOVERY`, `MODERNIZATION`, `EVOLUTION`, and `DOCUMENTATION`, with scoped authorization, validation, and G4 review.
- The AI policy defines L0–L3, keeps L3 disabled by default, prohibits AI approval of ADRs/merges/releases, and requires explicit task-specific authorization.

## Methodology wording inconsistency — `CONTRADICTED`

The pinned revision contains two different adoption locators:

- `README.md` says a project records the exact tag **or commit** it adopts.
- `VERSIONING.md` section 3 says an adopted **release tag and commit hash** must be recorded.

No tag or GitHub Release was exposed at the observation time. The commit pin is exact and reproducible, but the project does not claim that it satisfies the stricter release-tag wording. Clarification by the methodology repository owner or publication of a tag remains necessary before formal adoption is recorded.

## Project comparison findings

The project comparison and its limitations are recorded in [the KRE-002 adoption record](../governance/methodology-adoption.md). In summary:

- lifecycle, G0–G4, AAR/ADR separation, change categories, and AI restrictions align at the project-record/process level;
- the project has additional source, rights, privacy, and execution safeguards that are stricter than the methodology, not waivers of it;
- the earlier project rule for identifying the Human Project Owner was less restrictive than the methodology requirement and is corrected in the proposed `AGENTS.md` change;
- earlier evidence records `EVIDENCE-0006` and `EVIDENCE-0007` do not identify a capture person/tool, so that attribution remains `UNKNOWN` and is not fabricated;
- no accepted AAR or proposed/accepted ADR exists for record-level review.

## Limitations and handling

- This is read-only GitHub repository metadata and document evidence; no clone, mirror, dependency installation, code execution, build, or test was performed.
- GitHub tag and release endpoints are point-in-time observations, not a guarantee about future repository state.
- The commit is reported by GitHub as unsigned/unverified; the SHA pins the observed Git object but does not establish a verified author signature.
- The Human Project Owner identity and formal adoption approval are not established by this evidence.
- The evidence does not authorize implementation, source modification, or any change to governance gate status.
