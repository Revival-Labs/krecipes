# Task Authorization Register

This directory stores task-specific human authorizations for activities that exceed the current G0 documentation-only intake. Authorization records do not replace accepted ADRs or the G0–G4 gates.

## Current state

No G3 implementation authorization has been granted. The only active authorization is the documentation-only scope recorded in [INTAKE-KRE-0001](../intake.md).

## Record rules

- Use unique IDs such as `AUTH-KRE-0001`.
- Record the human approver, date, exact repository and baseline, change category, files/components, permitted commands/tools/network, prohibited actions, acceptance criteria, expiry/review condition, and revocation path.
- Link any accepted ADR required by the task.
- An accepted ADR is not implementation permission.
- Never use an authorization for a different task or expand its scope silently.
- Keep revoked or expired records for audit history and mark their state.

Use the [task authorization template](../task-authorization-template.md).
