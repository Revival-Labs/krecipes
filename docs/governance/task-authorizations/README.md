# Task Authorization Register

This directory stores task-specific human authorizations for activities that exceed the current G0 documentation-only intake. Authorization records do not replace accepted ADRs or the G0–G4 gates.

## Current state

No G1 baseline approval, G2 ADR acceptance, G3 implementation authorization, or G4 merge/release approval has been granted.

- [AUTH-KRE-0001](AUTH-KRE-0001-KRE-004-source-lineage.md) remains limited to KRE-004 read-only source-lineage inspection and grants no capture authority.
- [AUTH-KRE-0002](AUTH-KRE-0002-KRE-005-source-preservation.md) is `EXECUTED — ONE-TIME AUTHORIZATION CONSUMED`. The Human Project Owner completed capture `20261213T123713Z` using Option A. The preflight records the owner's waiver of the original LUKS/dm-crypt requirement and acceptance of the unencrypted-at-rest risk; see [EVIDENCE-0013](../../evidence/EVIDENCE-0013-kde-invent-preservation-capture.md). AI capture execution was not authorized or performed.

AUTH-KRE-0002 is a single-task preservation authorization only. It does not approve an AAR/ADR, alter G1–G4, authorize implementation, or permit import, redistribution, republication, public hosting, merge, or release. The general intake remains documentation-only outside this narrow authorization.

- [AUTH-KRE-0003](AUTH-KRE-0003-KRE-013-test-inventory.md) records the Human Project Owner's one-time KRE-013 authorization for documentation-only static inspection of the supplied source capture and repository archive. It is `EXECUTED — DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`; it grants no permission to inspect fixture/config payloads, access databases, run tests/tools, modify source/build files, or change G0–G4.

## Record rules

- Use unique IDs such as `AUTH-KRE-0001`.
- Record the human approver, date, exact repository and baseline, change category, files/components, permitted commands/tools/network, prohibited actions, acceptance criteria, expiry/review condition, and revocation path.
- Link any accepted ADR required by the task.
- An accepted ADR is not implementation permission.
- Never use an authorization for a different task or expand its scope silently.
- Keep revoked or expired records for audit history and mark their state.

Use the [task authorization template](../task-authorization-template.md).
