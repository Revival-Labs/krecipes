# Migration Plans

No executable migration plan is authorized at intake. The target-state migration and data-safety proposal is documented in [ADR-0002](../adr/ADR-0002-local-first-storage-and-data-migration.md), the [Modern Data Model](../architecture/modern-data-model.md), and the [Migration/Backup Threat Analysis](../architecture/data-migration-and-backup-threat-analysis.md). These documents remain `PROPOSED` until G2 and do not authorize database access, migration execution or use of real user data.

Modern 0.x uses SQLite as its sole operational store. Historical SQLite, MySQL and PostgreSQL databases remain read-only migration inputs under FR-015; live MySQL/PostgreSQL operational adapters are excluded. The exact source versions, read-only connector transport and dump formats remain to be specified in a separate migration design.

Every future migration plan must cover source identity/access, schema and data mapping, compatibility, dry-run preview, record-count reconciliation, backups, validation, interruption handling, rollback/forward recovery, attachment integrity and user impact. Never test a destructive migration against real recipe data without separate explicit authorization and a verified backup. Use synthetic data by default.
