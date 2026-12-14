# KRecipes Modern — Data Migration, Backup and Recovery Threat Analysis

- **Status:** `PROPOSED — OWNER-SELECTED SAFEGUARDS; G2 NOT GRANTED`
- **Issue:** KRE-031
- **Decision:** [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md)
- **Requirements:** [NFR baseline](../product/non-functional-requirements.md), [supported platforms](../product/supported-platforms.md)
- **Evidence:** AAR-0003, EVIDENCE-0018, EVIDENCE-0022, EVIDENCE-0026, RISK-0004, RISK-0005
- **Test-data rule:** synthetic data only; no real recipe data, credentials or user databases were accessed.

## 1. Purpose and trust boundaries

This document analyses failure and attack conditions for Modern 0.x local SQLite persistence, read-only legacy database migration, backup and restore. It is a design document; it does not claim that controls have been implemented or tested.

Trust boundaries:

1. **Active profile:** user-owned SQLite database, WAL/SHM sidecars, configuration and managed attachments under the per-user data directory.
2. **Migration source:** untrusted historical SQLite/MySQL/PostgreSQL data or dump. Source must be read-only; the application does not operate a live MySQL/PostgreSQL service in 0.x.
3. **Backup package:** user-selected file/directory, potentially corrupt, partial, replaced, malicious or produced by an older/newer application.
4. **Staging generation:** temporary database and attachment set, not visible as active user data until fully verified.
5. **Backup destination:** may be removable or network storage after the completed backup has been finalized locally; it is not a supported live database location.
6. **Operating system/user account:** filesystem permissions and optional OS-level volume encryption are outside the application's cryptographic guarantees.

Primary data-safety objective: **no failed migration, backup or restore operation may silently destroy, overwrite or partially activate the last known-good user collection.**

## 2. Threat inventory

| ID | Threat / failure | Asset and impact | Required control | Residual limitation |
|---|---|---|---|---|
| `DATA-TH-001` | Corrupt, unknown or newer-than-supported source schema | Incorrect mapping or data loss | Read-only schema/version preflight; reject unknown/newer schemas; report exact limitation | Historical server versions remain unknown until supported-source matrix is defined |
| `DATA-TH-002` | Legacy source changes during migration | Inconsistent snapshot or source damage | Read-only source connection/snapshot; record source identity and counts; do not issue writes | Snapshot acquisition differs by backend and requires its own migration design |
| `DATA-TH-003` | Orphan, duplicate, invalid or unsupported source rows | Silent loss or invalid target graph | Dry-run report, mapping counts, explicit conflict policy, quarantine/report unresolved records | Exact semantic mapping requires synthetic golden fixtures |
| `DATA-TH-004` | Interrupted migration or process crash | Partial target state | Import into a new staging generation; transaction boundaries; active-profile pointer changes only after full verification | Staging cleanup/recovery policy must be tested per platform |
| `DATA-TH-005` | Destination disk full or I/O error | Partial database/attachments | Preflight available space where possible; bounded writes; transaction rollback; no activation; preserve source/current profile | Free-space estimates cannot eliminate late I/O failures |
| `DATA-TH-006` | Backup source is active in WAL mode | Missing committed state in raw file copy | SQLite Online Backup API through `rusqlite` backup feature; never copy only the main DB file | Backup completion/progress and busy handling require testing |
| `DATA-TH-007` | Attachment changes during database snapshot | Database points to mismatched/missing attachment bytes | Acquire a profile backup barrier that serializes database writes and attachment mutation/deletion while the snapshot boundary and attachment inventory are captured; copy immutable/content-addressed payloads (or hold a generation lease) and verify hashes before publication | Cross-file snapshot consistency requires an application-level generation protocol and must be tested under concurrent writes |
| `DATA-TH-008` | Backup interrupted or destination fails | Incomplete backup mistaken for valid | Same-filesystem staging directory, checksum/integrity verification, unique final generation name, atomic rename on completion | Network/removable destination rename semantics need platform validation |
| `DATA-TH-009` | Backup corruption, tampering or malicious manifest | Unsafe restore or arbitrary file write | Treat package as untrusted; size/path/entry limits; reject absolute/parent paths, links and duplicates; verify SHA-256 and SQLite integrity | Checksums detect accidental/tampered content only when manifest trust is preserved; they are not signatures/authentication |
| `DATA-TH-010` | Restore overwrites active profile too early | Irrecoverable user-data loss | Restore to staging; verify DB and attachments; protective backup; atomic active-generation pointer replacement; retain prior generation | Atomic replacement must be proven for each supported OS/filesystem |
| `DATA-TH-011` | Crash during active-generation switch | Ambiguous active profile | Versioned pointer/manifest written atomically on same filesystem; startup validation; retain old generation until successful open | Exact boot recovery state machine is future G3 implementation work |
| `DATA-TH-012` | New schema migration fails | Corrupt/incomplete active schema | Immutable migration ledger/checksum; preflight; transactional migration or explicit recoverable step; rollback/forward recovery | Non-transactional SQLite operations require specific handling |
| `DATA-TH-013` | Network filesystem locking/WAL semantics fail | Database corruption or unavailable DB | Refuse support for live DB on NFS, SMB/CIFS, network drives and cloud-synced folders; warn/fail safely when detected or uncertain | Filesystem detection is platform-specific and not guaranteed for every mount type |
| `DATA-TH-014` | Local account or device is compromised/stolen | Exposure of plaintext database/backups | Per-user permissions/ACLs; no secrets/recipe content in logs; recommend OS/device protection without claiming application encryption | Application DB and backup encryption are explicitly deferred by owner decision |
| `DATA-TH-015` | Automatic cleanup deletes recovery point or orphan content incorrectly | Loss of last backup/attachment | No automatic backup retention, backup pruning, profile purge or attachment garbage collection; user-directed deletion only | User may intentionally delete their own recovery copies |
| `DATA-TH-016` | Database lock, concurrent writer or backup busy state | Failed or delayed operation | One-writer transaction model, busy timeout/retry policy, progress reporting, cancellation rules that leave no partial final artifact | Exact timeout/retry values require workload testing |
| `DATA-TH-017` | Malicious migration values or SQL syntax | Injection, invalid data or resource exhaustion | Bound parameters, typed parsing, length/size caps, staging, validation; never execute source-provided SQL as application migration logic | Backend-specific dump parser attack surface remains to be scoped |

## 3. Failure-state matrix

| Operation | Failure point | Required result | Forbidden result |
|---|---|---|---|
| Open database | Foreign keys cannot be enabled/verified | Connection initialization fails and reports a clear error | Connection operates silently without referential enforcement |
| Open database | WAL cannot be established on supported local profile | Fail or use only a separately reviewed safe fallback; do not claim WAL configuration succeeded | Silently run unsupported journal mode while retaining WAL guarantees |
| Schema migration | Preflight/version/checksum mismatch | Abort before writing | Guess schema version or rewrite old migration files |
| Schema migration | SQL step fails before commit | Transaction rolls back; active schema version unchanged | Mixed old/new schema is used by application |
| Legacy migration | Read error, invalid row or interrupted import | Source unchanged; active destination unchanged; staging not activated | Partial import appears successful |
| Backup | Online Backup API reports error/busy/cancel | Staging artifact remains incomplete/unpublished; active DB unchanged | Partial file is labelled a valid backup |
| Backup | Attachment copy/hash mismatch | Generation rejected; no final backup publication | DB snapshot published without required attachment payloads |
| Restore | Manifest/path/hash/DB integrity failure | Restore rejected before active profile change | Any active file is removed or overwritten |
| Restore | Disk full / process crash during staging | Prior active generation remains selected | Partial staging becomes active |
| Restore | Active pointer replacement fails | Prior pointer and generation remain usable; report error | Fallback to destructive in-place replacement |
| Restore | First open of new generation fails | Revert to prior generation or keep it selected; preserve both for diagnosis | Automatically delete the previous generation |
| Retention | Storage pressure | Report usage and let user manage backups | Automatic deletion/rotation of user backups |

## 4. Migration protocol

1. Identify source backend and schema/version without writes.
2. Acquire a read-only source snapshot or approved offline source artifact; record source identity, timestamp, backend/version and checksum where available.
3. Run a dry-run scan and calculate source counts, duplicate/orphan references, unsupported types, missing values, attachment inventory and data-loss warnings.
4. Show the user an explicit mapping/conflict report; do not import if required mappings are unresolved.
5. Create and verify a protective backup of the active Modern profile.
6. Create an isolated staging generation and import using prepared statements and explicit mapping functions. Do not run raw source SQL as application code.
7. Record source-to-target mapping counts and unresolved records. Quarantine or report errors; never silently drop records.
8. Validate row counts, relationships, foreign keys, integrity, attachments and domain invariants.
9. Activate only after all required checks pass; retain old generation and source unchanged.
10. Record a migration report without recipe contents or credentials in logs.

The exact MySQL/PostgreSQL read-only connector protocol, supported server versions and dump formats are **not established** by this ADR. They require a separate migration-specific design and G3 authorization. No live backend operational mode is included in Modern 0.x.

## 5. Backup and restore protocol

### Backup

- Acquire an application-level backup-generation barrier that prevents transactions changing attachment references, and attachment payload create/replace/delete operations, from crossing the captured generation boundary. Unrelated recipe/catalogue writes may continue if they cannot change the captured attachment set.
- Use the SQLite Online Backup API, not filesystem copy of the active database file.
- Capture the attachment inventory from the database snapshot and copy the referenced immutable/content-addressed payloads, or hold an equivalent generation lease until each payload is copied and verified.
- Write database, attachments and checksums into a staging directory under the selected destination; verify database integrity, foreign keys and attachment hashes, then atomically publish a unique completed generation on the same filesystem.
- Release the barrier after the snapshot and required attachment payloads have been captured; the finalized staging generation remains unpublished until all verification succeeds.
- The manifest contains only operational metadata, not personal recipe text, notes or credentials.
- If the destination cannot provide the required finalize/rename semantics, retain the backup in staging or fail; do not report success.

### Restore

- Treat the backup as untrusted data and enforce KRE-028 import/archive limits plus safe path rules.
- Verify manifest, checksums, database version, `integrity_check`, `foreign_key_check` and every attachment before activation.
- Restore into a new generation directory. Create/verify a protective backup of the current active generation.
- Atomically update the active-generation pointer only after all preflight and staged checks succeed.
- Keep the former active generation until the restored profile opens and validates; never automatically remove it.

## 6. Data retention and deletion

- The application does not automatically delete, expire or rotate user backup generations.
- The application does not automatically purge user profiles, database rows, attachments or migration sources.
- User-directed deletion requires confirmation and clear scope. Deleting one entity must follow the relationship policy in the [data model](modern-data-model.md); shared attachments are not deleted while referenced.
- Temporary staging files may be removed only when they are known to be incomplete and are not the only recoverable copy. Preserve diagnostic metadata without retaining recipe content.
- Retention duration and storage quota are user-managed; no automatic purge schedule is selected by this ADR.

## 7. Encryption and residual risk

The Human Project Owner selected Option A: no application-level database encryption and no product-level backup encryption in Modern 0.x. The application must not claim encryption at rest. OS volume/device encryption, if used by the user, remains outside the KRecipes feature and guarantee.

Residual risk remains if an attacker obtains an unlocked user account, plaintext database/backup file or device. Controls are per-user filesystem permissions/ACLs, data minimization, restricted temporary files and user-directed storage. A future encryption design requires a separate key lifecycle, recovery, portability and dependency/license review.

## 8. Test strategy and execution boundary

Future tests must use synthetic datasets with generated recipes, attachments and deliberate orphan/duplicate/corruption cases. Required future checks include:

- schema creation and each migration from each supported synthetic source version;
- foreign-key enablement and rejection of invalid relationships on every connection;
- WAL and `synchronous=FULL` effective configuration;
- interrupted write/migration/backup/restore and disk-full simulation;
- Online Backup API consistency while concurrent writes occur;
- backup manifest/checksum/attachment verification;
- restore pointer-switch and crash recovery on each supported platform;
- source read-only enforcement and no mutation of migration inputs;
- retention behavior (no automatic deletion);
- network-filesystem unsupported boundary and clear user-facing failure/warning.

No such test was run for KRE-031. This document defines acceptance scenarios only. Each execution requires a separate G3 authorization with exact code paths, tools, commands, test datasets and exclusions. Real user data remains excluded.

## 9. Residual unknowns

- Supported historical MySQL/PostgreSQL server versions, SQL dump dialects and read-only migration connector transport.
- Exact rusqlite version and SQLite engine version/delivery mode for the pinned KRE-030 toolchain.
- Cross-platform atomic pointer replacement, fsync and rename behavior.
- Exact attachment storage/content-addressing and orphan-retention implementation.
- Busy timeout/retry values, WAL checkpoint policy, maximum profile size and backup progress cancellation semantics.
- Whether historical D-Bus ever had external consumers; the interface is out of 0.x by owner decision, but consumer inventory remains unknown.

These unknowns do not restore live server backend or D-Bus support to Modern 0.x. Changes require a new explicit decision and the applicable authorization.
