# EVIDENCE-0027 — Rust SHA-256 Dependency Metadata

- **Evidence ID:** `EVIDENCE-0027`
- **Status:** `OFFICIAL PACKAGE-DOCUMENTATION REVIEW — DEPENDENCY PIN ADDED; LOCKED GRAPH / BUILD NOT VERIFIED`
- **Access date:** `2026-12-15`
- **Related:** ADR-0002, KRE-040, EVIDENCE-0026
- **Purpose:** Record source-backed package metadata for the SHA-256 implementation dependency selected for the KRE-040 patch used by the KRE-040 content-addressed attachment and migration-checksum design.

## 1. Sources inspected

| Source | Direct observation | Limitations |
|---|---|---|
| [sha2 0.11.3 on docs.rs](https://docs.rs/crate/sha2/0.11.3) | The package page identifies version `0.11.3`, describes a Rust implementation of SHA-2, lists SHA-256 among the provided algorithms, and identifies the package license as `Apache-2.0 OR MIT`. | Package documentation does not establish that the dependency has been added to KRecipes or that it builds in the repository's toolchain. |
| [sha2 0.11.3 API documentation](https://docs.rs/sha2/0.11.3/sha2/) | The documented API provides `Sha256` and the `Digest` trait for one-shot and incremental hashing. | API documentation is not a KRecipes integration test or a security audit. |

## 2. Observations and claim status

- `CONFIRMED` — docs.rs identifies the reviewed package as `sha2 0.11.3` and lists SHA-256 support.
- `CONFIRMED` — the package page lists the dual license choice `Apache-2.0 OR MIT`.
- `CONFIRMED` — the package page lists its ordinary runtime dependencies (`cfg-if`, `digest` and `cpufeatures`); the exact resolved transitive versions remain a Cargo.lock-level question.
- `UNKNOWN` — complete compatibility and license status of the dependency closure after resolution against the KRecipes workspace; this requires review of the actual locked graph.
- `UNKNOWN` — KRecipes compilation, performance, portability and runtime behavior; no repository dependency was installed and no build or test was run for this evidence record.

## 3. Scope and limitations

The KRE-040 implementation patch declares `sha2 = "=0.11.3"` as a direct dependency for deterministic SHA-256 migration-source checksums, schema-catalog fingerprints and content-addressed attachment verification. The package metadata was reviewed, but Cargo was unavailable when the patch was prepared: no Cargo.lock entry was generated, the complete resolved transitive graph was not reviewed, no crate archive was downloaded, and no build/test was run. Complete license review remains a pre-download requirement under AUTH-KRE-0023. Existing EVIDENCE-0026 remains unchanged and records rusqlite 0.44.0 package metadata; KRecipes integration with that dependency and bundled SQLite 3.55.0 is not yet verified.
