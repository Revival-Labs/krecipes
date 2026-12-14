# EVIDENCE-0026 — SQLite Storage, Journal, Backup API and rusqlite Validation

- **Evidence ID:** `EVIDENCE-0026`
- **Status:** `OFFICIAL DOCUMENTATION REVIEW — NO KRECIPES IMPLEMENTATION OR TEST`
- **Access date:** `2026-12-14`
- **Related:** ADR-0002, KRE-031, KRE-034, KRE-040–043, EVIDENCE-0018, EVIDENCE-0022
- **Purpose:** Validate the selected SQLite safety design and the proposed Rust adapter direction against primary project documentation.

## 1. Sources inspected

| Source | Observation used | Limits |
|---|---|---|
| [SQLite Write-Ahead Logging](https://www.sqlite.org/wal.html) | WAL allows readers and a writer to proceed concurrently; all processes using the DB must be on the same host; WAL does not work across network filesystems. WAL still permits only one writer at a time. | Does not establish that KRecipes' specific filesystem/locking behavior has been tested. |
| [SQLite PRAGMA documentation](https://www.sqlite.org/pragma.html) | `foreign_keys` is connection-scoped and must be enabled outside a transaction; documentation states the default is OFF. `synchronous=FULL` in WAL mode performs an additional WAL sync after each commit and gives ACID durability semantics in WAL mode. | Does not prove every filesystem/device honors sync semantics; no KRecipes durability test was run. |
| [SQLite Online Backup API](https://www.sqlite.org/backup.html) | API can copy a live DB incrementally; completion produces a snapshot of the source at the start of the operation; other DB activity can continue between steps. | Covers the SQLite database only, not KRecipes-managed attachment files, manifests or atomic profile activation. |
| [rusqlite 0.44.0 crate documentation](https://docs.rs/rusqlite/0.44.0/rusqlite/) and [README](https://docs.rs/crate/rusqlite/0.44.0/source/README.md) | The exact `0.44.0` documentation describes the Rust wrapper API and states that the base crate supports SQLite `3.45.3` or newer. | This is a minimum library requirement, not a selected SQLite engine version; system-library availability on every target platform remains to be checked. |
| [rusqlite 0.44.0 backup module](https://docs.rs/rusqlite/0.44.0/rusqlite/backup/index.html) | Online backup module is exposed by the optional `backup` crate feature and wraps the SQLite Online Backup API. | Actual compilation and behavior under the KRE-030 immutable toolchain have not been tested. |
| [rusqlite Cargo.toml at commit `2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4`](https://github.com/rusqlite/rusqlite/blob/2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4/Cargo.toml) and [0.44.0 release notes](https://github.com/rusqlite/rusqlite/releases/tag/v0.44.0) | Package metadata for release `0.44.0`: edition 2024, `rust-version = 1.89.0`, license MIT; `backup` is an optional feature. The release notes identify bundled SQLite `3.55.0` when the `bundled` feature is used. | This records release metadata only; KRecipes has not selected `bundled` versus system SQLite and has not pinned this crate or SQLite engine. |
| [rusqlite LICENSE at commit `2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4`](https://github.com/rusqlite/rusqlite/blob/2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4/LICENSE) | MIT license for rusqlite itself. Its bundled SQLite feature brings a separately identified SQLite public-domain payload. | License review remains subject to dependency/module inventory and KRE-033. |
| [rusqlite 0.44.0 release](https://github.com/rusqlite/rusqlite/releases/tag/v0.44.0) | Release published `2026-12-10`; release metadata identifies commit `2bf39cdd95c32d5eb83dd98acda531ac9acbd1b4`. | The release tag is a human-readable locator; the commit SHA is the immutable source locator used above. |

## 2. Validated technical statements

- `CONFIRMED` — SQLite WAL is not supported on network filesystems because participating processes must share memory on the same host.
- `CONFIRMED` — SQLite foreign-key enforcement must be enabled and verified for each connection; it must be configured before opening a transaction.
- `CONFIRMED` — `synchronous=FULL` in WAL mode performs an additional WAL synchronization after each transaction commit and is the stronger durability choice versus `NORMAL` for commit durability.
- `CONFIRMED` — SQLite Online Backup API can produce a consistent snapshot of a running database and can operate incrementally.
- `CONFIRMED` — rusqlite exposes the Online Backup API through the optional `backup` feature.
- `CONFIRMED` — the reviewed rusqlite 0.44.0 documentation states a minimum supported SQLite version of 3.45.3; the release notes identify bundled SQLite 3.55.0 for the `bundled` feature.
- `CONFIRMED` — the rusqlite `0.44.0` release commit describes an MIT-licensed Rust wrapper with edition 2024, Rust 1.89.0 MSRV and an optional `backup` feature; this is a reviewed candidate release, not an approved KRecipes dependency pin.
- `INFERRED` — Rust 1.100.1, owner-selected under ADR-0001, exceeds the rusqlite 0.44.0 documented MSRV. This compiler-version comparison does not establish full dependency or native build compatibility and does not replace a locked dependency build under G3.
- `UNKNOWN` — selected SQLite engine version and bundled/system resolution; whether each approved platform's system SQLite meets the 3.45.3 minimum; KRecipes connection lifecycle, backup/restore behavior and filesystem crash semantics.

## 3. Design decisions informed by this evidence

The Human Project Owner approved the ADR-0002 proposal to:

- use SQLite as the sole required Modern 0.x operational store;
- keep live MySQL/PostgreSQL operational adapters out of 0.x and retain those backends only as read-only migration inputs;
- retire D-Bus from 0.x without introducing a replacement local IPC/API;
- use `rusqlite` behind Rust-owned repositories, with the `backup` feature for Online Backup API access;
- enable and verify `foreign_keys=ON` on each connection;
- use WAL and `synchronous=FULL` for local-disk operation;
- prohibit live databases on network filesystems;
- use staged, checksummed backup/restore generations, with no automatic backup/data purge;
- defer application-level database and backup encryption.

These are owner-selected proposed target-state decisions. G2 is not granted by this evidence record.

## 4. Validation boundary

No dependency was installed. No application code, SQL, database, backup file, migration input, filesystem mount, benchmark or test was executed. No real user data was accessed. The evidence supports documented SQLite/rusqlite capabilities only; it is not proof of KRecipes implementation correctness, successful platform integration, backup atomicity for attachment sets or power-loss recovery. Those require synthetic-data validation under a separate G3 authorization.
