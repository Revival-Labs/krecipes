# ADR-0002 — Local-First Storage and Legacy Data Migration

- **Status:** `ACCEPTED WITH CONDITIONS — G2 (2026-12-14)`
- **Owner decisions recorded:** `2026-12-14` — SQLite-only operational storage for 0.x; MySQL/PostgreSQL read-only migration inputs only; D-Bus retired from 0.x with no replacement IPC; application and backup encryption deferred.
- **Date:** `2026-12-14`
- **Decision owners:** Human Project Owner
- **Related:** AAR-0003, EVIDENCE-0018, EVIDENCE-0022, EVIDENCE-0026, KRE-027, KRE-028, KRE-031, KRE-034, KRE-040–043, KRE-058, KRE-068

## 1. Context and evidence boundary

The accepted As-Is record describes a relational recipe/catalogue model and three source-declared operational adapters: SQLite, MySQL and PostgreSQL. The inspected schema is version `0.97` and names 21 tables. Application relationships are primarily inferred from ID columns and SQL paths; the inspected DDL does not consistently declare SQL foreign keys. Historical migration and restore code contains source-confirmed data-loss hazards, including a `0.95` migration path that drops and recreates `ingredient_weights` without a visible data-copy step and a restore path that empties the selected target before loading a dump. See [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [EVIDENCE-0018](../evidence/EVIDENCE-0018-recipe-data-model-and-persistence.md), and [EVIDENCE-0022](../evidence/EVIDENCE-0022-data-ownership-and-persistence-lifecycle.md).

No historical user database was opened, and no real-world backend deployment, server version, migration result, restore incident, or actual loss of user data is asserted. The target is a native, local-first KRecipes Modern desktop application using the owner-selected Rust + Qt 6 Widgets + CXX-Qt stack from ADR-0001. Modern 0.x must work offline and must not require a hosted service, account, telemetry or database server.

## 2. Owner decisions recorded for this proposal

The Human Project Owner explicitly approved the following decisions on `2026-12-14`. KRE-034 accepts this ADR with conditions at aggregate G2; the decisions do not grant G3 implementation authority or G4 merge/release approval.

| Decision | Owner-selected outcome | Scope and limitation |
|---|---|---|
| `FR-018` — MySQL/PostgreSQL | **Option A — SQLite is the sole required operational store for Modern 0.x.** | Live MySQL/PostgreSQL operational adapters are excluded from 0.x. Historical SQLite/MySQL/PostgreSQL stores remain read-only migration inputs under FR-015; migration source formats, server versions and connector transport must be separately specified and validated. |
| `FR-019` — D-Bus | **Option A — retire D-Bus from Modern 0.x and do not introduce a replacement local IPC/API.** | The historical interface declaration remains source evidence. External callers and runtime reachability remain `UNKNOWN`; reconsider only if credible consumer evidence establishes a requirement, followed by a separate security and compatibility decision. |
| Encryption | **Option A — defer application-level database encryption and product-level backup encryption.** | Do not claim that Modern databases or backups are encrypted by the application. OS volume encryption or user-selected encrypted storage is outside the product guarantee and must not be represented as an application feature. |
| SQLite adapter | **Use `rusqlite` behind Rust-owned repositories and unit-of-work boundaries.** | The `backup` feature is required for the selected Online Backup API path. Exact crate/SQLite library resolution and `Cargo.lock` pins are finalized in the authorized implementation/toolchain review; no dependency has been installed or built here. |
| Migration, constraints and recovery | **Adopt the safeguards in Sections 4–8.** | These are proposed architecture requirements; integration and failure-injection tests remain future G3 work using synthetic data only. |

## 3. Decision proposal

### 3.1 Operational storage

Access SQLite only from the Rust Infrastructure layer through `rusqlite`. Keep `Connection`, `Statement`, transaction and SQLite-specific types behind repository/unit-of-work interfaces. Qt Widgets must not open databases directly through Qt SQL, and no database handle crosses CXX-Qt. The selected crate's `backup` feature is required. Do not enable SQLCipher or claim encryption under this ADR. The reviewed current `rusqlite` release and its MSRV/licensing evidence are recorded in [EVIDENCE-0026](../evidence/EVIDENCE-0026-sqlite-storage-and-rusqlite-validation.md); this ADR does not silently pin a crate version or SQLite engine version.

The `rusqlite` version, SQLite engine delivery mode (system library versus bundled SQLite), exact SQLite patch, build features and complete lockfile must be pinned before implementation. Select them only after the KRE-030 immutable Rust/Qt toolchain, Qt/CXX-Qt build plan, platform packages and KRE-033 licensing review are reconciled. A documentation approval is not proof of a successful KRecipes build.

### 3.2 Historical SQL backends and migration inputs

The owner has selected a scope reduction for `FR-018`: **live MySQL/PostgreSQL database operation is not part of Modern 0.x**. Historical SQLite, MySQL and PostgreSQL databases remain eligible migration inputs under `FR-015`, with read-only source access and explicit mapping/reporting. A migration adapter is an import boundary, not an operational storage backend.

The exact supported historical server/client versions, source transport, dump formats and required driver dependencies are not established by the As-Is evidence and remain `UNKNOWN` until a dedicated migration specification. This KRE-031 documentation task does not connect to, host or operate a database server. Any future live source access must be separately authorized, read-only, scoped to synthetic or explicitly sanitized data, and documented by its own implementation task.

### 3.3 D-Bus and local IPC

Modern 0.x does not implement the historical D-Bus interface and does not replace it with a new local IPC/API. This is an owner-approved 0.x scope decision, not a factual finding that no external consumers ever existed. The source declaration is `CONFIRMED`; external callers, service policy and runtime reachability remain `UNKNOWN` in AAR-0006/EVIDENCE-0021. A future requirement must identify a real consumer, define authentication/authorization and destructive-operation protections, and receive separate G2/G3 review.

## 4. Transactions, repositories and schema evolution

- Use a Rust repository layer and explicit unit-of-work/transaction boundary. Multi-entity recipe writes, imports, and data transformations commit as one logical operation or leave the active database unchanged.
- Use prepared statements and bound parameters exclusively. Do not construct SQL by concatenating user-controlled values.
- Maintain a monotonically increasing schema version and an immutable migration ledger. Each migration has a stable ID, checksum and source/target schema version. Applied migration files are never edited; corrections are new forward migrations.
- Preflight the existing schema/version before migration. Refuse an unknown, corrupt, newer-than-supported or checksum-mismatched schema without changing it.
- Run each transactional migration inside a database transaction. Any operation SQLite cannot safely execute inside a transaction must be explicitly isolated as a separately recoverable migration step with a verified pre-migration backup and forward-recovery procedure; it must not be silently mixed into a nominally atomic migration.
- Update the schema version/ledger only in the same commit as the successful schema/data change. On failure, roll back and retain the prior active database.
- After every migration, run `PRAGMA integrity_check` and `PRAGMA foreign_key_check`, then validate application-level invariants and key row counts. Tests use synthetic fixtures only.

## 5. Foreign-key and relational-integrity policy

Enable and verify `PRAGMA foreign_keys=ON` for **every connection**, before preparing application statements or beginning transactions. Query the pragma and fail connection initialization if enforcement is not active. SQLite's foreign-key enforcement is connection-scoped and must not be assumed from a table declaration or library default.

- Declare explicit `PRIMARY KEY`, `FOREIGN KEY`, `NOT NULL`, `CHECK`, and `UNIQUE` constraints wherever the domain contract requires them.
- Use composite primary/unique keys for association tables such as recipe/category, recipe/author, ingredient/unit and rating/criterion links to prevent duplicate associations.
- Use `ON DELETE CASCADE` only for rows that are wholly owned by the deleted aggregate (for example, recipe ingredient lines and recipe-owned association rows).
- Use `RESTRICT`/`NO ACTION` for shared catalogue entities referenced by recipes or other persistent records. Deleting a shared ingredient, unit, category, author, preparation method, rating criterion or yield type must not silently erase user-owned content.
- Use explicit, documented handling for nullable optional relationships and self-referencing category/substitution links. Prevent cycles where the domain requires a tree.
- Do not use a magic negative ID such as the legacy uncategorized marker `-1`; represent uncategorized state explicitly.
- Use domain-level deletion workflows when the user requests removal. Database cascades are a consistency mechanism, not a substitute for user confirmation or data-retention policy.

The conceptual modern model and the distinction between historical `CONFIRMED` columns and proposed `INFERRED`/new relationships are in [Modern Data Model](../architecture/modern-data-model.md). It is not a frozen physical schema.

## 6. Journal and durability policy

Use **WAL journal mode** for the supported local-disk database profile and set **`synchronous=FULL`** for every writable connection. At connection initialization:

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = FULL;
```

Verify the effective values after setting them; fail closed if the configured mode cannot be established. WAL permits readers to proceed while a writer is active, but SQLite still serializes writers. `synchronous=FULL` adds a WAL sync after each transaction commit in WAL mode to strengthen commit durability across power loss/system crashes. This deliberately favors data safety over maximum write throughput; performance targets must be measured, not assumed.

Treat the database, `-wal` and `-shm` sidecars as one live database state while connections are active. Never copy only the main database file while a WAL may contain committed state. Use SQLite-managed backup/checkpoint/shutdown behavior; do not delete sidecars manually.

**Live database files on network filesystems are unsupported.** WAL requires processes using the database to share memory on the same host and does not work across network filesystems. Do not advertise NFS, SMB/CIFS, network drives or cloud-synchronized folders as supported live database locations. A backup may be copied to a user-selected network destination only after it has been finalized and verified; the backup destination does not become an operational database location.

## 7. Backup format and retention

Use the **SQLite Online Backup API** through `rusqlite`'s `backup` feature to create a consistent database snapshot while the application is open. Do not use a raw copy of the active database file as the backup mechanism. The API produces a snapshot of the source database; it does not automatically include managed attachments, so those are captured and verified as part of the same application backup generation.

A proposed backup generation contains:

```text
krecipes-backup-<timestamp>-<generation-id>/
  manifest.json
  database.sqlite
  attachments/<content-id-or-safe-relative-path>
  checksums.sha256
```

The versioned manifest records application version, backup format version, schema version, generation ID, creation time, database checksum, attachment inventory/checksums and required compatibility metadata. It must not contain recipe text, personal notes or credentials. Establish an application-level backup barrier that serializes database writes and attachment create/replace/delete operations while the database snapshot boundary and attachment inventory are captured. Attachment payloads must be immutable/content-addressed, or protected by an equivalent generation lease, until their copies are verified. Build the backup in a staging directory on the same destination filesystem; complete the database snapshot, matching attachment generation and checksums; run database integrity and foreign-key checks; flush required file metadata; then publish the uniquely named completed generation with an atomic same-filesystem rename. A failed/interrupted staging directory is never presented as a completed backup.

**Retention is user-managed.** The application must not automatically expire, rotate, prune or delete user backups or recovery generations. The application must not automatically purge orphan attachments or user records. User-initiated deletion requires clear identification and confirmation; backup management must make no automatic deletion decision on the user's behalf. Any optional cleanup feature needs a separate owner decision and recoverability review.

## 8. Restore and recovery policy

Restore must never empty or overwrite the active user database before the replacement is verified. Use a staged, generation-based restore:

1. Read the selected backup as untrusted input. Validate the manifest and backup-format version; reject path traversal, absolute paths, unsafe links, duplicate paths, missing entries, size-limit violations and checksum mismatches.
2. Verify the SQLite snapshot with `PRAGMA integrity_check` and `PRAGMA foreign_key_check`. Verify all managed attachments against the manifest and reject incomplete generations.
3. Check application/schema compatibility. A backup from a newer unsupported schema is rejected without touching active data.
4. Create and verify a protective backup of the current active profile before switching.
5. Restore database and attachments into a new profile generation in a staging location. Do not merge the selected backup over the active directory.
6. Run database integrity, foreign-key and application-level consistency checks against the staged generation.
7. Switch the active-generation reference using an atomic same-filesystem replacement of a small versioned pointer/manifest only after all checks pass. The previous generation remains intact and recoverable until the new generation has opened successfully and the user has confirmed the restored state.
8. If staging, verification, disk-space checks or the switch fails, retain the previous active generation and report the failure. Do not report a partial restore as successful.

The exact active-generation pointer implementation and atomic-replacement semantics must be validated on each supported platform during a separately authorized G3 task. If a platform cannot guarantee the required switch/recovery behavior, restore must fail safely rather than fall back to destructive in-place replacement.

## 9. Legacy database migration policy

Migration and backup are distinct. Backup/restore protects a Modern database snapshot; migration transforms logical data from an older KRecipes store into a new Modern profile.

- Open the legacy source read-only. Never alter its schema, metadata, rows, timestamps or attachments.
- Detect backend and schema/version before reading domain data. Unknown schema/server versions are rejected or marked unsupported, not guessed.
- Produce a dry-run preview with source counts, target counts, mappings, duplicate/orphan counts, unknown values, unsupported fields, lossy conversions and unresolved records.
- Create and verify a backup of the destination/current Modern profile before import. Import into a new staging database/profile, never directly into the active destination.
- Use explicit mapping rules and a conflict policy. Do not silently drop records. Quarantine or report unresolved records and preserve source identifiers where useful for traceability.
- Verify row counts, relationships, required values, `integrity_check`, `foreign_key_check` and attachment checksums before activation.
- A failed or interrupted migration leaves the source unchanged and the current active destination unchanged. Discard or retain the staging generation according to a documented diagnostic policy; never activate it as a partial success.
- Historical MySQL/PostgreSQL support is migration-only, not a live operational backend. Exact source versions, read-only drivers/transport and dump-input formats require a scoped migration design and G3 authorization. No remote database connection, service operation or real-user-data access is authorized by KRE-031.

## 10. Encryption, privacy and access control

The owner selected **Option A**: application-level database encryption and product-level backup encryption are deferred from Modern 0.x. Do not enable SQLCipher or imply that SQLite files, attachments or backup packages are encrypted by KRecipes. If the user stores files on an OS-encrypted volume or encrypted external device, that is an operating-system/user-controlled protection outside the application's guarantee.

The absence of product encryption does not relax the mandatory controls:

- Store live data under the per-user application data directory defined by KRE-028.
- Apply user-only filesystem permissions or equivalent per-user ACLs where supported.
- Do not place recipe content, personal notes, attachment contents, credentials or full import payloads in logs.
- Use private, unpredictable staging names and restrictive permissions for temporary database/backup/restore files.
- Remove temporary plaintext/staging material after successful completion or safe failure, without deleting prior user data or backups.
- Do not log passwords or provide a live server credential path in Modern 0.x.

A future encryption request requires a separate threat model, key-management design, compatibility assessment and explicit owner decision; it must not be introduced implicitly by a dependency feature.

## 11. Alternatives considered

| Alternative | Disposition | Rationale |
|---|---|---|
| SQLite only for operational storage, MySQL/PostgreSQL as read-only migration inputs | **Owner-selected** | Matches local-first/offline desktop use and avoids shipping/maintaining multiple live backend adapters in 0.x while retaining the migration requirement. |
| Live SQLite + MySQL/PostgreSQL operational adapters | **Rejected for 0.x by owner decision** | Adds server operations, credential handling, server/version matrix and compatibility burden without a confirmed 0.x requirement. Reconsider only through a future explicit scope/ADR decision. |
| D-Bus or replacement local IPC/API | **Retired/deferred from 0.x by owner decision** | No verified external caller has been established; a new local IPC surface would add security and compatibility obligations. Reopen only on credible consumer evidence. |
| `rusqlite` Rust adapter | **Owner-selected library direction** | Provides Rust-owned connection/statement/transaction APIs and an optional Online Backup API feature; current release metadata and license are captured in EVIDENCE-0026. |
| Qt SQL for operational storage | **Not selected** | Keeps database access inside Rust Infrastructure and avoids crossing Qt/CXX-Qt with SQL connection objects. |
| WAL + `synchronous=FULL` | **Owner-selected** | Prioritizes local transaction durability; the performance cost must be measured under G3. |
| Rollback journal instead of WAL | **Not selected for the normal local profile** | Could be considered only if platform validation or recovery testing shows a concrete WAL blocker; any change requires ADR review. |
| Automatic backup rotation/retention | **Rejected** | User backups and recovery generations are not automatically deleted. |
| Application encryption in 0.x | **Deferred by owner decision** | No approved key lifecycle or encryption requirement; do not make unsupported protection claims. |

## 12. Consequences and implementation gates

- The Modern 0.x product has one operational storage engine and one local database per user/profile. There is no live server backend, D-Bus service or replacement local IPC.
- MySQL/PostgreSQL remain migration-source formats only under FR-015; migration adapters are separately scoped and must be read-only.
- Data model, physical schema, exact SQLite patch, `rusqlite` version, SQLite bundled/system strategy, attachment storage format and active-generation pointer implementation remain implementation-level decisions requiring explicit G3 design/validation; this G2 decision does not silently pin them.
- The selected journal, foreign-key and backup/restore policies are design requirements, not test results. No application, SQL, database, migration, backup/restore, filesystem or performance test has been executed for KRE-031.
- Use synthetic data for every future development and CI test. Real user recipe databases are excluded.
- KRE-028's approved limits, OS data directories, import bounds and privacy requirements remain mandatory.
- ADR-0002 is `ACCEPTED WITH CONDITIONS` at G2 under KRE-034. G1 is unchanged; G3 and G4 remain `NOT GRANTED`. Each implementation task still requires its own G3 authorization.

## 13. Acceptance

`ACCEPTED WITH CONDITIONS — G2 (2026-12-14)`, as recorded in [the aggregate G2 decision](../governance/G2-DECISION-KRE-034.md). Conditions: pin the exact `rusqlite` and SQLite engine versions, feature set and system/bundled delivery route after dependency/license review; complete schema and migration specifications before implementation; verify transaction, foreign-key, WAL/FULL, backup, staged-restore and failure-recovery behavior with synthetic data under separate G3 authorizations. Real user databases remain excluded.
