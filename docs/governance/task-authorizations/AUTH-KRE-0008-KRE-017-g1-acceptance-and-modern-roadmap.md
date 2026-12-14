# AUTH-KRE-0008 — G1 Acceptance Record and Modern Reconstruction Roadmap

- **Authorization ID:** `AUTH-KRE-0008`
- **State:** `EXECUTED — DOCUMENTATION / PLANNING AUTHORIZATION CONSUMED`
- **Task:** Record the Human Project Owner's G1 decision and prepare the modern reconstruction product baseline, proposed ADRs, dual-branch/release strategy, and revised milestones/issues.
- **Authorizing human:** Nikolay Iankovich, recorded as the self-identified Human Project Owner in the existing intake and evidence records; the GitHub account-to-person link is not independently verified.
- **Date granted:** `2026-12-13` (explicit written request in the project conversation)
- **Owner decision recorded:** G1 Option B — `ACCEPT WITH LIMITATIONS` for the six AARs and the exact static KDE Invent commit/tree, dated `2026-12-13`.
- **Repository:** `Revival-Engineering/krecipes`, owner-supplied archive.
- **Supplied archive:** `krecipes(20261213-190025).zip`
- **Archive SHA-256:** `2e134e8dcc7018d23acb19a4a22062fb518faee0e1b35259eb5041907bb30c89`
- **Archive size:** `710,950` bytes.
- **Branch / HEAD:** `main` / `2be70fe8eb8f28484952412c31f41d15dc722fbb501a1671990649764b2ab3bc` (repository object format `sha256`).
- **Canonical As-Is baseline:** KDE Invent `master` commit `d67998d70c2544d4d869b636558d9283215757ad`, root tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`.
- **Methodology review pin:** `0.1.0`, commit `023afcf42f703b59d979bbfa15323222bfa91759642daea467a60135634db42c`; formal adoption remains pending under KRE-026.
- **Change category:** `DOCUMENTATION` and `MODERNIZATION PLANNING`; no product implementation.

## 1. Authorized objective

1. Record the owner's explicit G1 acceptance with limitations for the exact six-AAR static baseline.
2. Close planning gaps by preparing an evidence-traceable clean-room product requirements baseline, target-architecture proposals, modern/legacy separation strategy, semantic-versioning and dual GitHub Release policy.
3. Redesign `.github/project-plan/plan.json`, `docs/roadmap.md`, and project-management documentation into a milestone/issue sequence that can deliver the historical user-facing KRecipes capability set in a modern implementation.
4. Improve the plan synchronization utility so a later, separately authorized owner-operated synchronization can reconcile milestones/issues by stable IDs and requires explicit flags before changing or closing remote issues.
5. Preserve unknowns, contradictions, rights limitations, and gate boundaries. Proposals remain proposed until G2/G3/G4 approvals.

## 2. Permitted files

- `docs/aar/AAR-0001-build-system-and-dependencies.md` through `AAR-0006-system-context-and-component-architecture.md`
- `docs/aar/README.md`, `docs/aar/baseline-index.md`
- `docs/evidence/README.md`, `docs/evidence/coverage-matrix.md`, and new `EVIDENCE-0024-modern-stack-and-release-tooling-research.md`
- `docs/governance/g1-baseline-review-KRE-017.md`, `gate-status.md`, `unresolved-question-register.md`, `risk-register.md`
- `docs/governance/task-authorizations/README.md` and this authorization record
- `docs/provenance/unresolved-rights.md`
- `docs/adr/README.md`, new `ADR-0001` through `ADR-0004`
- new `docs/architecture/target-architecture.md`
- new `docs/product/functional-parity-spec.md`
- `docs/releases/README.md`, new `docs/releases/versioning-branch-release-strategy.md`
- `docs/charter.md`, `docs/roadmap.md`, `docs/project-management/github-plan.md`
- `.github/project-plan/plan.json`
- `scripts/sync-github-plan.py`
- `README.md`, `UPSTREAM.md`, `CHANGELOG.md`
- `docs/validation/README.md`
- `docs/governance/risk-register.md`

`AGENTS.md`, upstream/legacy source files, application code, build files, dependency manifests, database schemas and public interfaces are excluded and protected.

## 3. Permitted activities

- Read the exact supplied ZIP, project governance, AAR/evidence/provenance/product-planning records, and static source-derived findings already captured in the accepted baseline.
- Read official public technology documentation for decision support; record source URLs, access date, claims and limitations in EVIDENCE-0024.
- Edit only the permitted documentation, roadmap manifest, and plan importer.
- Run static document/manifest validation, Python syntax parsing (without executing the importer), link/whitespace checks, Git diff checks, and patch apply/reverse checks on disposable copies.
- Generate an incremental `.diff` against the exact supplied archive without committing or modifying the owner's repository or GitHub.
- Use only an isolated local working copy. No external service writes or GitHub API calls are authorized.

## 4. Explicit exclusions

This authorization does **not** permit:
- application source-code, UI, database schema, build-system or dependency changes;
- executing the modern or legacy application, scripts, installers, generators, builds, tests, benchmarks, or database utilities;
- installing or resolving dependencies;
- importing, copying, porting, mirroring, publishing, or redistributing legacy source, assets, sample data or binaries;
- accessing real user recipe databases or personal data;
- creating or populating branches, modifying branch protections, creating tags, publishing GitHub Releases, opening/closing/updating remote issues, or other remote GitHub writes;
- treating the proposed technology stack or ADRs as accepted;
- treating G1 as G2, G3 or G4 approval;
- claiming founder-specific undocumented intent. Historical requirements are derived only from source/handbook evidence unless direct founder evidence is later supplied.

## 5. Acceptance criteria

- [x] Record G1 Option B explicitly, with approval date and exact baseline identity; retain all claim statuses and open gaps.
- [x] Mark all six AARs `ACCEPTED` only for the bounded static As-Is baseline.
- [x] Create a functional reconstruction specification traceable to AAR/evidence IDs and label runtime-unverified behavior.
- [x] Prepare proposed target architecture ADRs and an architecture overview; keep all ADRs `PROPOSED`.
- [x] Define distinct `main`/`legacy` purposes and two independently named GitHub Release channels with rights and G4 gates.
- [x] Redesign milestones/issues and retain supersession mappings for KRE-018 through KRE-025.
- [x] Make remote issue synchronization opt-in, stable-ID-based, and conservative; do not perform remote synchronization.
- [x] Preserve unresolved licensing, migration, runtime, provenance and methodology-adoption questions.
- [x] Validate the incremental diff statically and against a disposable copy of the exact supplied archive.

## 6. Human decision and authority effects

The owner explicitly approved the researched As-Is findings and requested the planning redesign. This is recorded as G1 Option B acceptance with limitations, not as confirmation of unknown claims or blanket acceptance of future architecture.

- **G1:** `ACCEPTED WITH LIMITATIONS` for the exact static source baseline.
- **G2:** `NOT GRANTED`; ADR-0001..0004 remain `PROPOSED`.
- **G3:** `NOT GRANTED`; no application implementation is authorized.
- **G4:** `NOT GRANTED`; no merge, branch publication, tag, or release is authorized.
- **Legacy source/assets/data:** no redistribution rights are granted. A public legacy branch/release remains blocked pending file-level rights clearance and separate import/distribution approval.
- **Methodology adoption:** remains pending until KRE-026 resolves the tag-versus-commit issue and records explicit adoption.

## 7. Expiry and revocation

This one-time authorization is consumed by delivery of the roadmap/planning diff. It grants no standing authority for later tasks. The Human Project Owner may revoke or replace it through a recorded governance decision. Any implementation, runtime, data, remote GitHub, branch, merge or release action requires its own applicable approval and authorization.
