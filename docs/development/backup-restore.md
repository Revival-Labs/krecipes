# KRecipes Modern — Backup, Restore and Recovery

- **Issue:** `KRE-042`
- **Status:** `IMPLEMENTATION PATCH PREPARED — RUST VALIDATION PENDING`
- **Baseline:** `main` at `cc33a252e2d8dace047e076501a7fcb72095e732bd48a2407138fae1bf88fccc`
- **Design:** ADR-0002 (`ACCEPTED WITH CONDITIONS — G2`), owner-selected `A1` + `B1`
- **Data rule:** synthetic SQLite databases, recipe rows and attachment bytes only.

## 1. Backup format A1 — Generation Directory

A completed backup is a uniquely named directory on the destination filesystem:

```text
krecipes-backup-<unix-seconds>-<generation-id>/
  manifest.json
  database.sqlite
  attachments/<sha256>
  checksums.sha256
```

The manifest is JSON format version `1`. It records the application and schema versions, an opaque 128-bit generation identifier, creation time, the SQLite snapshot byte length/SHA-256, and the sorted inventory of database-referenced content-addressed attachments (digest, byte length and media type). It contains no recipe bodies, notes, original filenames, credentials or absolute paths. The checksum list covers `manifest.json`, `database.sqlite` and every attachment payload; it does not checksum itself.

A backup uses SQLite's Online Backup API (`rusqlite::backup`) against the open WAL database. The source database file is never copied directly. The snapshot is finalized into DELETE journal mode, then checked using `PRAGMA integrity_check`, `PRAGMA foreign_key_check` and the supported schema version. Only attachment digests referenced by the snapshot are copied from the private content-addressed store; each is streamed and verified against its database length and SHA-256 metadata.

The database snapshot and attachment copy occur while the shared `BackupBarrier` is held exclusively. Unit-of-work transactions and attachment publication/registration take a shared guard. This establishes one in-process consistency boundary: a writer either completes before the snapshot starts or waits until publication completes. Application backup calls use `SqliteBackupPort`, which also resolves the active profile and locks the corresponding Unit of Work under that same exclusive guard.

The destination parent must already exist. The operation creates a random, exclusive staging directory on that filesystem, applies private directory/file permissions, writes and flushes the snapshot and attachment payloads, writes the manifest and sorted checksums, validates the completed staging generation again, and publishes it using a same-filesystem directory rename to a previously unused name. A staging directory is never interpreted as a completed backup. Ordinary operation failures clean only the staging directory created by that operation; an abrupt process or power loss may leave a hidden staging directory, which is not listed as a completed backup and is not automatically removed.

## 2. Restore preview

Preview is read-only. It rejects:

- unsupported backup-format or database-schema versions;
- empty, malformed, oversized or unknown-field manifests;
- invalid or duplicate generation/digest identifiers, unsorted attachment inventories or invalid media types;
- missing/unexpected root entries or attachment entries;
- absolute paths, traversal names, symlinks, non-regular files and non-directory attachment roots;
- attachment counts above the implementation ceiling (`100,000`), attachment payloads above the KRE-076 `100 MiB` per-file limit, length mismatches and SHA-256 mismatches;
- attachment inventories that differ from the database-referenced attachment rows;
- SQLite integrity or foreign-key violations.

All names inside the package are fixed or generated from validated lowercase SHA-256 digests. No manifest-supplied path is joined to a filesystem root. Preview does not modify the source backup or active profile.

## 3. Restore-to-copy

Restore-to-copy revalidates the source package, creates a new private staging directory at the caller-selected destination, copies the database and verified attachments, regenerates metadata for the copy, verifies the completed generation again and atomically renames it to a new `krecipes-restore-<id>` directory. It does not publish an active-generation pointer, change the live Unit of Work connection or remove/overwrite an existing destination.

## 4. Active profile and B1 — Versioned Active-Generation Pointer

A managed profile has this private layout:

```text
<profile>/
  generations/
    generation-<id>/
      generation.json
      database.sqlite
      attachments/<2-hex>/<62-hex>
  active-generation/
    pointer-00000000000000000001.json
    pointer-00000000000000000002.json
  recovery-backups/
    krecipes-backup-.../
```

Each profile generation has a checksummed, versioned `generation.json`. The active pointer is an immutable JSON record containing the pointer-format version, monotonically increasing sequence, target generation ID and SHA-256 checksum over those fields. It is first written and flushed to an exclusive random temporary file. A hard-link operation publishes the complete file under the previously unused sequence filename without replacing an existing pointer; the pointer directory is flushed after publication. The highest valid sequence whose target generation passes metadata, SQLite and content-addressed attachment verification selects the active generation. Corrupt or dangling records are ignored; their sequence numbers are not reused.

Profile generations are separate from backup packages. The profile's live SQLite database may accumulate WAL/SHM sidecars as the application runs, so it is not treated as an immutable A1 backup. Its attachment files remain immutable/content-addressed. A backup of the active generation always creates a fresh A1 Online Backup API snapshot.

## 5. Activation and rollback

Activation performs these steps while holding the exclusive profile barrier:

1. Preview and validate the selected A1 backup.
2. Copy the database and attachments into a new private generation staging directory.
3. Verify the staged generation and all referenced attachments.
4. Create and verify a protective A1 backup of the current active generation.
5. Rename the fully verified staging directory into the immutable `generations/` collection and flush the parent directory.
6. Publish the next B1 pointer sequence only after the new generation and protective backup are complete.
7. For the live application path, reopen the Unit of Work connection on the selected database before releasing the barrier.

The prior generation and pointer records are retained. The next valid pointer is the sole activation operation; no active database is emptied or overwritten. If verification or staging fails, the old pointer remains selected. If reopening the new database fails after pointer publication, the live adapter publishes a compensating higher-sequence pointer to the previous generation and reopens it before returning the failure. If a fully verified generation has already been renamed into `generations/` but pointer publication fails, that generation remains unreferenced and inactive; it is retained rather than automatically removed.

Rollback finds the latest retained, verified generation other than the current one, makes a protective backup of the current generation, then publishes a new, higher-sequence pointer to the previous generation. It does not rewrite or delete an earlier pointer or generation. The live adapter reopens the Unit of Work against the rollback target before releasing the barrier. On process start, `SqliteBackupPort::open` reads the persisted pointer first and opens the selected generation's database and attachment directory; it uses the caller-supplied initial database/attachment locations only when no active pointer exists.

The low-level `activate_restore` and `rollback` methods are intended for an offline profile (no live Unit of Work handle). A running application must use `activate_restore_with_unit_of_work` / `rollback_with_unit_of_work`, exposed through `SqliteBackupPort`, to switch the pointer and database connection as one barrier-protected operation.

## 6. Retention and security

Completed backups, profile generations, prior pointer records and protective recovery backups are user-managed. No automatic expiry, rotation, pruning, orphan deletion or garbage collection is implemented. No encryption-at-rest or backup-encryption guarantee is made. Backup destinations are local filesystem paths; this implementation does not upload to a service, contact a network endpoint or use real user collections.

Backup staging and profile-generation directories use owner-only `0700` permissions on Unix-like systems. Staging and metadata files are created exclusively with `0600`; completed metadata and database snapshots are read-only (`0400`) where the filesystem supports POSIX modes. The active database is writable under the normal KRE-076 profile permissions. Windows ACL quality remains subject to the KRE-076 platform limitation; no new Windows ACL guarantee is claimed.

The shared barrier is in-process only. It coordinates the application Unit of Work and AttachmentStore instances created with the same barrier; it is not a cross-process file lock. The current desktop data path must remain private to the user. Concurrent independent application processes operating on the same profile are not claimed as supported by this implementation.

## 7. Validation coverage

Synthetic tests cover an open WAL database with an outstanding uncommitted write, inclusion of committed rows only, attachment-reference inventory, A1 checksum and unexpected-entry rejection, restore-to-copy non-activation, B1 activation and rollback, pointer no-overwrite behavior, failure before pointer publication, and cleanup of owned backup staging directories. The `SqliteBackupPort` test exercises profile adoption, Unit of Work retargeting and application-level backup/preview calls.

The patch is structurally checked with Git. Rust formatting, type checking, native Rust tests and Clippy remain `NOT RUN` because the patch-generation environment has no `cargo` or `rustc`; they must pass under the repository-pinned offline toolchain before merge or release review.
