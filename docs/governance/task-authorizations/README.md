# Task Authorization Register

This directory stores task-specific human authorizations for activities that exceed the current G0 documentation-only intake. Authorization records do not replace accepted ADRs or the G0–G4 gates.

## Current state

G1 is `ACCEPTED WITH LIMITATIONS` by the Human Project Owner. No G2 ADR is accepted, no G3 implementation authorization exists, and no G4 merge/release approval has been granted.

- [AUTH-KRE-0001](AUTH-KRE-0001-KRE-004-source-lineage.md) remains limited to KRE-004 read-only source-lineage inspection and grants no capture authority.
- [AUTH-KRE-0002](AUTH-KRE-0002-KRE-005-source-preservation.md) is `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`. The Human Project Owner completed capture `20261213T123713Z` using Option A. The preflight records the owner's waiver of the original LUKS/dm-crypt requirement and acceptance of the unencrypted-at-rest risk; see [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). AI capture execution was not authorized or performed.

AUTH-KRE-0002 is a single-task preservation authorization only. It does not approve an AAR/ADR, alter G1–G4, authorize implementation, or permit import, redistribution, republication, public hosting, merge, or release. The general intake remains documentation-only outside this narrow authorization.

- [AUTH-KRE-0003](AUTH-KRE-0003-KRE-013-test-inventory.md) records the Human Project Owner's one-time KRE-013 authorization for documentation-only static inspection of the supplied source capture and repository archive. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no permission to inspect fixture/config payloads, access databases, run tests/tools, modify source/build files, or change G0–G4.
- [AUTH-KRE-0004](AUTH-KRE-0004-KRE-014-system-context-aar.md) records the Human Project Owner's one-time KRE-014 authorization for read-only inspection of public source at the pinned canonical snapshot and documentation-only creation of AAR-0006/EVIDENCE-0021. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no runtime, D-Bus, database, build, test, source-change, merge, or release authority.
- [AUTH-KRE-0005](AUTH-KRE-0005-KRE-015-data-persistence-aar.md) records the Human Project Owner's one-time KRE-015 authorization for read-only static data/persistence inspection and documentation-only expansion of AAR-0003 plus EVIDENCE-0022. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no database, personal-data, credential, backup/restore, converter, build, test, source-change, merge, or release authority.
- [AUTH-KRE-0006](AUTH-KRE-0006-KRE-016-build-verification-aar.md) records the Human Project Owner's one-time KRE-016 authorization for read-only inspection of the pinned CMake/build, dependency/integration, install, test-registration, and historical release sources, plus documentation-only expansion of AAR-0001 and EVIDENCE-0023. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no configure/build/test/package/release execution, dependency installation, source/build modification, publication, merge, or gate change authority.
- [AUTH-KRE-0007](AUTH-KRE-0007-KRE-017-g1-review.md) records the one-time KRE-017 authorization for documentation-only consolidation of the six AARs, evidence coverage, unresolved questions, and a proposed G1 decision record. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it does not record a G1 decision or grant source, runtime, build/test, data-access, implementation, merge, or release authority.
- [AUTH-KRE-0008](AUTH-KRE-0008-KRE-017-g1-acceptance-and-modern-roadmap.md) records the owner's explicit G1 Option B decision and a one-time documentation/planning authorization for the modern clean-room product baseline, proposed ADRs, branch/release strategy, redesigned plan and conservative importer. It grants no application-code, build/test/runtime, legacy import, database, remote GitHub, branch-creation, merge or release permission; it is consumed by this task.

## Record rules

- Use unique IDs such as `AUTH-KRE-0001`.
- Record the human approver, date, exact repository and baseline, change category, files/components, permitted commands/tools/network, prohibited actions, acceptance criteria, expiry/review condition, and revocation path.
- Link any accepted ADR required by the task.
- An accepted ADR is not implementation permission.
- Never use an authorization for a different task or expand its scope silently.
- Keep revoked or expired records for audit history and mark their state.

Use the [task authorization template](../task-authorization-template.md).
