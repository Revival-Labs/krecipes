# ADR-0002 — Local-First Storage and Legacy Data Migration

- **Status:** `PROPOSED`
- **Date:** `2026-12-13`
- **Decision owners:** Human Project Owner
- **Related:** AAR-0003, EVIDENCE-0018, EVIDENCE-0022, EVIDENCE-0024, KRE-032, KRE-041–043, KRE-058

## Context

Legacy KRecipes supports SQLite, MySQL and PostgreSQL adapters and has a substantial relational recipe/catalogue model. The actual databases, server versions and historical data-loss outcomes are unknown. The modern product is intended to be a personal desktop application usable offline. Recreating three operational database backends would add server and compatibility cost without a confirmed multi-user requirement.

## Decision proposal

Use **SQLite as the proposed default operational store** for the local-first 0.x desktop application. Access it through a small RAII adapter around the SQLite C API, hidden behind repository/unit-of-work boundaries. This gives the application a single supported connection path for prepared statements, per-connection pragmas and SQLite's Online Backup API; do not mix Qt SQL connections with raw SQLite handles. If the G2 review prefers Qt SQL, require a prototype that proves a supported, testable backup and connection-configuration path before accepting that alternative. Pin the latest approved SQLite patch at implementation kickoff only after compatibility and data-safety tests. Keep schema migrations versioned and transactional; explicitly enable and verify `PRAGMA foreign_keys=ON` on every connection before opening transactions; use explicit unique constraints/indexes and prepared statements; and run `integrity_check`/foreign-key validation at appropriate maintenance points. KRE-027 must explicitly decide whether source-declared MySQL/PostgreSQL runtime adapters are required for modern 0.x functional parity, or whether SQLite plus read-only migration is an owner-approved scope reduction. Until that decision, SQLite-only is a proposal, not an accepted removal of historical capability.

Provide read-only migration support for historical SQLite/MySQL/PostgreSQL stores with a dry-run preview, record-count/mapping report, explicit conflict policy, a modern-database backup, import into a new destination, and post-migration verification. If KRE-027 explicitly decides that live MySQL/PostgreSQL backends are not required for modern parity, those historical stores are migration inputs only. If the owner retains live backend compatibility, create separately scoped adapters with explicit supported server/version matrices, credential handling, transactional semantics, security tests and migration compatibility; do not smuggle that scope into the SQLite adapter.

Use SQLite WAL only for local-disk databases after platform testing. Do not support WAL databases on network filesystems. Treat the `-wal` sidecar as part of persistent database state while connections are open. Backups must use SQLite's Online Backup API or another verified, journal-aware snapshot strategy; never copy only the main file while an open WAL may contain committed state.

## Alternatives considered

| Option | Result |
|---|---|
| SQLite only, local-first | Recommended default; owner must explicitly decide whether it satisfies the historical backend capability scope |
| SQLite plus optional MySQL/PostgreSQL operational adapters | Open product-scope alternative; source adapters are confirmed, but actual use and multi-user requirements are unknown |
| PostgreSQL-only client/server | Not recommended as the default 0.x architecture; remains a scope alternative only if KRE-027 identifies a concrete historical compatibility or user requirement |
| Keep legacy schema/backends | Rejected as the target architecture; schema semantics are studied, not copied blindly |

## Consequences and safeguards

- New schema is designed from accepted domain requirements, not as a table-for-table clone of legacy DDL.
- Every relationship uses declared integrity constraints where applicable.
- Legacy data import must detect orphans, duplicates, unknown values and lossy mappings; unresolved records are quarantined or reported, not silently discarded.
- Any migration failure must leave the source unchanged and the destination recoverable.
- No migration is run against real user data during development or CI; use synthetic and explicitly sanitized fixtures.
- Encryption at rest is not assumed. It requires a separate key-management/security ADR if added.
- The SQLite release available at planning capture was 3.55.0 (2026-12-07); do not blindly pin a just-released version. Select and pin the latest approved patch at implementation kickoff after the project test suite and platform package compatibility checks.

## Acceptance

`PROPOSED — G2 NOT GRANTED`. The Human Project Owner must explicitly accept or reject this ADR.
