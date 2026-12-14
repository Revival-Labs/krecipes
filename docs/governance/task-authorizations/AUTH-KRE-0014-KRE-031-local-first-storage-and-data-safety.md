# AUTH-KRE-0014 — KRE-031 Local-First Storage and Data-Safety Architecture Documentation

- **Authorization ID:** `AUTH-KRE-0014`
- **State:** `COMPLETED — ONE-TIME DOCUMENTATION-ONLY AUTHORIZATION CONSUMED`
- **Issue / task:** `KRE-031` — Propose and decide local-first persistence and data-safety architecture (ADR-0002).
- **Authorizing human:** Human Project Owner.
- **Date granted:** `2026-12-14` (explicit decisions and instruction to proceed in the project conversation).
- **Approval reference:** Project conversation dated `2026-12-14`; no durable GitHub issue/comment reference was supplied.
- **Repository:** `https://github.com/Revival-Labs/krecipes`.
- **Archive:** `krecipes(1).zip`; SHA-256 `4e80bc65c658c669b508fe25a2e9c876412026ce6cb73da542e013166d8ec718`.
- **Archive HEAD:** `c568a0875fc8fc4ed9878484f85d0e447d2a9bdb8e5b16ad940468edead62024`.
- **Current GitHub main inspected:** `92846d25ff0d24c844a6bdf8bb5d0a15c619b85c98f78a518c861c62447e8543` (tree `cf4080ba3eff80c5d59ff8455070499b8031118ee36a63d05ac0bbf2f0957503`). The working patch is generated on the supplied archive after applying the previously delivered KRE-030 and KRE-072 diffs; touched-file baselines were checked against current `main` where available.
- **Change category:** `DOCUMENTATION` / `MODERNIZATION PLANNING`; no executable implementation.
- **Risk level:** `LOW` (documentation-only; no database or user data accessed).
- **Accepted ADRs:** `NONE`; ADR-0002 remains `PROPOSED` pending G2.

## 1. Owner decisions recorded

The Human Project Owner explicitly approved the following on `2026-12-14`:

1. `FR-018` — Option A: SQLite is the sole required Modern 0.x operational store; live MySQL/PostgreSQL operational adapters are excluded; historical SQL databases remain read-only migration inputs under FR-015.
2. `FR-019` — Option A: retire D-Bus from Modern 0.x and introduce no replacement local IPC/API; reconsider only if credible consumer evidence is established and separately reviewed.
3. Encryption — Option A: defer application-level database encryption and product-level backup encryption in Modern 0.x; make no encryption claim.
4. All other KRE-031 recommendations: Rust-owned `rusqlite` adapter, versioned transactional migrations, explicit foreign keys, WAL + `synchronous=FULL`, Online Backup API, staged verified restore, live database prohibited on network filesystems, and user-managed backup/data retention without automatic purge.

These are target-state owner selections. This authorization does not convert an ADR to `ACCEPTED` or change a gate.

## 2. Authorized objective and scope

Prepare the KRE-031 documentation proposal, conceptual data model, migration/backup threat/failure analysis, supporting evidence record, consistency updates and one-time authorization record. Preserve historical AAR/evidence records unchanged. Keep ADR-0002 visibly `PROPOSED` pending G2.

### Permitted files

- `docs/adr/ADR-0002-local-first-storage-and-data-migration.md`
- `docs/adr/README.md`
- `docs/architecture/modern-data-model.md` (new)
- `docs/architecture/data-migration-and-backup-threat-analysis.md` (new)
- `docs/architecture/target-architecture.md`
- `docs/product/functional-parity-spec.md`
- `docs/product/non-functional-requirements.md`
- `docs/validation/nfr-acceptance-matrix.md`
- `docs/governance/unresolved-question-register.md`
- `docs/evidence/EVIDENCE-0026-sqlite-storage-and-rusqlite-validation.md` (new)
- `docs/evidence/README.md`
- `docs/migration/README.md`
- `docs/governance/task-authorizations/README.md`
- this authorization record

### Explicit exclusions

This authorization does **not** permit:

- application/source/build/dependency/manifest/schema/test implementation;
- dependency installation, Cargo resolution, build, benchmark or runtime/test execution;
- opening, creating, modifying, migrating, backing up or restoring any real or synthetic database;
- accessing real user recipe data, credentials, backups or private configuration;
- starting, connecting to, hosting or operating any MySQL/PostgreSQL service;
- source import, upstream source/assets modification, legacy source changes or redistribution;
- changing G1/G2/G3/G4, accepting ADR-0002, or granting implementation authority;
- changing remote GitHub Issues, branches, rulesets, tags, Releases, pull requests, committing, merging or releasing software.

## 3. Permitted activities, tools and checks

- Read the supplied archive, current repository documentation, project plan, historical AAR/evidence, and public official SQLite/rusqlite documentation.
- Edit only the files listed above.
- Use local shell/container, Git, and Python 3 standard library to create/inspect documentation and generate an English unified diff.
- Run documentation-only checks: `git diff --check`, required-content assertions, local Markdown-link checks, `git apply --check` against the exact prepared baseline, apply/reverse-apply verification and changed-path comparison.
- Use read-only GitHub connector fetches only to verify public repository/document metadata and current `main` contents. No GitHub writes are permitted.
- Use synthetic examples only in documentation. No test databases are created or opened.

## 4. Acceptance criteria and outcome

- [x] Record all explicit owner decisions listed in Section 1 without changing G2/G3/G4.
- [x] Keep `ADR-0002` `PROPOSED` pending KRE-034 G2.
- [x] Define SQLite operational storage, rusqlite adapter direction, migrations, foreign keys, WAL/FULL, network-filesystem boundary, backup, restore, retention and encryption disposition.
- [x] Record FR-018/FR-019 dispositions in the functional requirements and unresolved-question register without asserting that historical server/caller usage is known.
- [x] Provide a conceptual data model and migration/backup threat/failure analysis.
- [x] Provide supporting primary-source evidence and its limitations.
- [x] Keep real user data out of all validation; no database/build/application tests run.
- [x] Produce an English unified diff and validate patch application/reversal.

## 5. Human approval and gate effects

The owner decisions are recorded from the explicit project-conversation response dated `2026-12-14`. They do not constitute G2 acceptance. KRE-027's owner dispositions for FR-018 and FR-019 are captured; this record does not claim that every broader functional-scope tracking item has been independently re-audited or that any remote issue was closed.

- **G1:** unchanged — `ACCEPTED WITH LIMITATIONS` for the bounded static As-Is baseline.
- **G2:** unchanged — `NOT GRANTED`; ADR-0002 remains `PROPOSED`.
- **G3:** unchanged — `NOT GRANTED`; no implementation, database access, dependency installation, build or test is authorized.
- **G4:** unchanged — `NOT GRANTED`; no merge or release is authorized.
- **Real user data:** excluded; synthetic data only for any future separately authorized tests.
- **Legacy source/assets:** no source import, modification or redistribution authority is granted.

This one-time documentation authorization is consumed by delivery of the KRE-031 diff and grants no standing authority for later tasks. Any implementation or database/migration test requires a separate G3 authorization naming exact files, tools, commands, tests and exclusions. The Human Project Owner may revoke or supersede this record through a durable governance decision.
