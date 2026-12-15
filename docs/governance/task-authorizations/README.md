# Task Authorization Register

This directory stores task-specific human authorizations for activities that exceed the current G0 documentation-only intake. Authorization records do not replace accepted ADRs or the G0–G4 gates.

## Current state

G1 is `ACCEPTED WITH LIMITATIONS`. Aggregate G2 is `ACCEPTED WITH CONDITIONS` under KRE-034: ADR-0001/0002/0004 accepted with conditions; ADR-0003 accepted. No standing G3 exists; AUTH-KRE-0017 and AUTH-KRE-0018 grant separate one-time scopes for KRE-036 and KRE-037 only. Both authorizations are consumed by their respective patch deliveries; build/CI acceptance remains pending. G4 merge/release approval remains `NOT GRANTED`.

The KRE-030 one-time authorization is recorded in [AUTH-KRE-0013](AUTH-KRE-0013-KRE-030-stack-and-toolchain-policy.md). ADR-0001 is now `ACCEPTED WITH CONDITIONS` at G2; the toolchain was not installed and no application build/test was executed.

[AUTH-KRE-0014](AUTH-KRE-0014-KRE-031-local-first-storage-and-data-safety.md) records the one-time KRE-031 documentation authorization and owner decisions. ADR-0002 is now `ACCEPTED WITH CONDITIONS` at G2; G3/G4 remain `NOT GRANTED`, and no database, dependency, build or application test was run.

[AUTH-KRE-0015](AUTH-KRE-0015-KRE-032-functional-parity-and-interchange-policy.md) records the one-time KRE-032 documentation authorization. ADR-0003 remains `ACCEPTED` and is reaffirmed in the aggregate KRE-034 G2 record. G3/G4 remain `NOT GRANTED`; no application code, importer/exporter, build, or test was executed.

- [AUTH-KRE-0001](AUTH-KRE-0001-KRE-004-source-lineage.md) remains limited to KRE-004 read-only source-lineage inspection and grants no capture authority.
- [AUTH-KRE-0002](AUTH-KRE-0002-KRE-005-source-preservation.md) is `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`. The Human Project Owner completed capture `20261213T123713Z` using Option A. The preflight records the owner's waiver of the original LUKS/dm-crypt requirement and acceptance of the unencrypted-at-rest risk; see [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). AI capture execution was not authorized or performed.

AUTH-KRE-0002 is a single-task preservation authorization only. It does not approve an AAR/ADR, alter G1–G4, authorize implementation, or permit import, redistribution, republication, public hosting, merge, or release. The general intake remains documentation-only outside this narrow authorization.

- [AUTH-KRE-0003](AUTH-KRE-0003-KRE-013-test-inventory.md) records the Human Project Owner's one-time KRE-013 authorization for documentation-only static inspection of the supplied source capture and repository archive. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no permission to inspect fixture/config payloads, access databases, run tests/tools, modify source/build files, or change G0–G4.
- [AUTH-KRE-0004](AUTH-KRE-0004-KRE-014-system-context-aar.md) records the Human Project Owner's one-time KRE-014 authorization for read-only inspection of public source at the pinned canonical snapshot and documentation-only creation of AAR-0006/EVIDENCE-0021. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no runtime, D-Bus, database, build, test, source-change, merge, or release authority.
- [AUTH-KRE-0005](AUTH-KRE-0005-KRE-015-data-persistence-aar.md) records the Human Project Owner's one-time KRE-015 authorization for read-only static data/persistence inspection and documentation-only expansion of AAR-0003 plus EVIDENCE-0022. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no database, personal-data, credential, backup/restore, converter, build, test, source-change, merge, or release authority.
- [AUTH-KRE-0006](AUTH-KRE-0006-KRE-016-build-verification-aar.md) records the Human Project Owner's one-time KRE-016 authorization for read-only inspection of the pinned CMake/build, dependency/integration, install, test-registration, and historical release sources, plus documentation-only expansion of AAR-0001 and EVIDENCE-0023. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no configure/build/test/package/release execution, dependency installation, source/build modification, publication, merge, or gate change authority.
- [AUTH-KRE-0007](AUTH-KRE-0007-KRE-017-g1-review.md) records the one-time KRE-017 authorization for documentation-only consolidation of the six AARs, evidence coverage, unresolved questions, and a proposed G1 decision record. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it does not record a G1 decision or grant source, runtime, build/test, data-access, implementation, merge, or release authority.
- [AUTH-KRE-0008](AUTH-KRE-0008-KRE-017-g1-acceptance-and-modern-roadmap.md) records the owner's explicit G1 Option B decision and a one-time documentation/planning authorization for the modern clean-room product baseline, proposed ADRs, branch/release strategy, redesigned plan and conservative importer. It grants no application-code, build/test/runtime, legacy import, database, remote GitHub, branch-creation, merge or release permission; it is consumed by this task.
- [AUTH-KRE-0009](AUTH-KRE-0009-KRE-026-methodology-adoption-and-architecture-docs.md) records the Human Project Owner's `2026-12-14` Option B methodology-adoption decision and selected Rust + Qt 6 Widgets + CXX-Qt architecture direction. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no G2 acceptance, G3 implementation permission, or G4 merge/release approval.
- [AUTH-KRE-0010](AUTH-KRE-0010-KRE-028-nfr-platform-policy.md) records the Human Project Owner's `2026-12-14` Linux-first Option A platform decision and approved NFR baseline. Documentation deliverables are recorded, but KRE-027 remains an open dependency; this authorization grants no G2/G3/G4 permission and no authority to run application or platform tests.
- [AUTH-KRE-0011](AUTH-KRE-0011-KRE-029-branch-release-policy.md) records the Human Project Owner's `2026-12-14` selection of branch-protection Option A (Balanced) and the one-time KRE-029 documentation-only authorization. ADR-0004 is now `ACCEPTED WITH CONDITIONS` under KRE-034; no GitHub settings, branches, tags or Releases were changed by KRE-029.
- [AUTH-KRE-0012](AUTH-KRE-0012-KRE-072-agents-reconciliation.md) records the Human Project Owner's `2026-12-14` explicit approval of the exact KRE-072 replacement text and one-time authorization to reconcile only the seven current-state bullets in `AGENTS.md` section 3 and the first two bullets in section 8. It is `COMPLETED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; no gate, source-import, execution, privacy, remote GitHub, merge, or release authority was changed or granted.
- [AUTH-KRE-0016](AUTH-KRE-0016-KRE-034-aggregate-g2-decision.md) records the Human Project Owner's aggregate G2 outcomes for KRE-034 and the one-time documentation-only authorization used to prepare the durable decision record. It granted no implementation authority. `AGENTS.md` was not modified; its G2/methodology snapshot remains a separately authorized governance-file follow-up.
- [AUTH-KRE-0017](AUTH-KRE-0017-KRE-036-modern-rust-qt-bootstrap.md) records the one-time G3 authorization for KRE-036. It is consumed by the bootstrap patch; Rust/Cargo lock validation, native build/tests and a successful Ubuntu CI run remain pending. It grants no standing G3, GitHub writes, branch changes, merge or release.
- [AUTH-KRE-0018](AUTH-KRE-0018-KRE-037-ci-baseline.md) records the Human Project Owner's one-time G3 authorization for KRE-037, confirmed on `2026-12-15`. It is consumed by the CI baseline patch; a successful Ubuntu CI rerun and separately authorized branch-protection configuration remain pending. It grants no standing G3, GitHub settings writes, branch changes, commit, push, PR, merge or release.

## Record rules

- Use unique IDs such as `AUTH-KRE-0001`.
- Record the human approver, date, exact repository and baseline, change category, files/components, permitted commands/tools/network, prohibited actions, acceptance criteria, expiry/review condition, and revocation path.
- Link any accepted ADR required by the task.
- An accepted ADR is not implementation permission.
- Never use an authorization for a different task or expand its scope silently.
- Keep revoked or expired records for audit history and mark their state.

Use the [task authorization template](../task-authorization-template.md).
