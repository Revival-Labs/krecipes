# Task Authorization — <Task Title>

- **Authorization ID:** `AUTH-KRE-0001`
- **State:** `PROPOSED` / `AUTHORIZED` / `REVOKED` / `EXPIRED` / `COMPLETED`
- **Issue / task:** <URL or identifier>
- **Authorizing human:** <recorded Human Project Owner or delegate>
- **Date granted:** <YYYY-MM-DD>
- **Expiry / review condition:** <date or event>
- **AI capability:** `L3 — Implementer` only when explicitly granted

## Authorized target

- Repository: <URL>
- Branch / working copy: <name and baseline commit>
- Accepted ADRs: <IDs or NONE>
- Change category: `PRESERVATION` / `RECOVERY` / `MODERNIZATION` / `EVOLUTION` / `DOCUMENTATION`
- Risk level: `LOW` / `MEDIUM` / `HIGH` / `CRITICAL`

## Objective and scope

<Exact observable outcome.>

### In scope

- <Files, components, behavior, and actions>

### Out of scope

- <Explicit exclusions>

### Protected areas

- <Files, directories, interfaces, data, and history that must not change>

## Preconditions

- [ ] Required G0 / G1 / G2 decisions are recorded.
- [ ] Baseline revision is fixed.
- [ ] Rights and data constraints are reviewed.
- [ ] Required backups and isolation are defined.
- [ ] Acceptance criteria and validation checks are defined.

## Permitted actions

- File edits: <yes/no and exact scope>
- Commands: <allowlist or restrictions>
- Dependency installation: <yes/no and conditions>
- Network access: <none / restricted / details>
- Test execution: <yes/no and environment>
- Commit creation: <yes/no>
- Pull request creation: <yes/no>
- Merge and release: **never delegated to AI**

## Acceptance criteria

- [ ] <Observable criterion>

## Required reporting

<Required records, checks, artifacts, known limitations, and compatibility notes.>

## Human approval and revocation

- **Approver:** <name / account>
- **Approval reference:** <link or identifier>
- **Revocation method:** <how the owner withdraws this authorization>
