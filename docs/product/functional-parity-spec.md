# KRecipes Modern — Functional Reconstruction Baseline

- **Document status:** `PROPOSED PRODUCT REQUIREMENTS — OWNER DISPOSITIONS FOR FR-018/FR-019 RECORDED; BROADER KRE-027 REVIEW TRACKED SEPARATELY`
- **Project:** KRecipes Revival
- **Accepted As-Is baseline:** KDE Invent `master`, commit `d67998d70c2544d4d869b636558d9283215757ad`, tree `c5de62c74e6df4a8c4a3d4c15ce8ab9491d11a17`
- **Primary source records:** [AAR-0003](../aar/AAR-0003-data-model-and-persistence.md), [AAR-0004](../aar/AAR-0004-user-workflows-and-import-export-formats.md), [AAR-0006](../aar/AAR-0006-system-context-and-component-architecture.md)
- **Evidence:** EVIDENCE-0018, EVIDENCE-0019, EVIDENCE-0021, EVIDENCE-0022, EVIDENCE-0024, EVIDENCE-0026
- **Owner decision:** G1 accepted with limitations on 2026-12-13. This document proposes the target product boundary; it is not an accepted ADR or implementation authorization.
- **Related owner-approved NFR baseline:** [Non-Functional Requirements](non-functional-requirements.md) and [Supported Platforms](supported-platforms.md), approved on 2026-12-14. These records do not resolve KRE-027 or grant G2/G3.

## 1. Product intent and interpretation

The first modern product line is an independently authored, native desktop recipe manager that reconstructs the user-facing capabilities documented in the historical KRecipes source and handbook. The project uses `clean-room` to describe an engineering boundary (approved specification inputs, no copying/porting of legacy implementation or assets, and auditable contribution provenance), not as a legal safe-harbor conclusion; KRE-033 requires the separate rights/branding review. The source material supports the existence of the capabilities below; it does not contain a founder interview or an explicit founder-approved product specification. Therefore, “founder-intended functionality” is operationalized as **historically documented and source-visible KRecipes functionality**, not as a claim about undocumented personal intent.

The accepted As-Is baseline is static-source evidence. Every historical workflow remains `RUNTIME-UNVERIFIED` until characterized by independent tests. The new implementation must preserve the intended user tasks and data semantics, not reproduce defects, unsafe behavior, accidental data loss, obsolete KDE4/Qt4 internals, or undocumented implementation details.

The product is local-first and useful without an account, network connection, hosted service, or subscription in its local SQLite operating mode. The owner-approved offline acceptance boundary is defined in [NFR-OFFLINE-001–004](non-functional-requirements.md#11-offline-operation-requirements). Cloud synchronization, social publishing, mobile applications, AI-generated recipes and hosted web services are outside the 0.x parity line. The Human Project Owner recorded explicit dispositions for FR-018 and FR-019 on `2026-12-14`: SQLite is the sole required operational store for 0.x, with MySQL/PostgreSQL retained only as read-only migration inputs under FR-015; the historical D-Bus interface is retired from 0.x, with no replacement local IPC/API. These are product-scope decisions, not runtime findings or G2 acceptance. The broader KRE-027 baseline review remains tracked separately.

## 2. Functional requirements

| ID | Capability | 1.0 target requirement | Historical traceability / status |
|---|---|---|---|
| `FR-001` | Recipe library | Create, view, edit, duplicate, delete and organize recipes. Preserve title, instructions, image/photo, preparation time, yield/range/type, created/modified/accessed metadata, categories, authors, ingredients and ratings. | AAR-0003 §§3–4; AAR-0004 §§3–4; EVIDENCE-0018/0019. Source-visible; runtime unverified. |
| `FR-002` | Ingredient entries | Support ordered ingredient lines, amount/range, unit, ingredient groups, preparation methods and substitute ingredients. Keep a recipe line distinct from the ingredient catalogue entity. | AAR-0003 §§3.1–3.3; EVIDENCE-0018. |
| `FR-003` | Catalogues | Manage ingredients, ingredient properties/nutrients, units, unit aliases/abbreviations, preparation methods, ingredient groups, authors, yield types and hierarchical categories. Support safe rename/merge/delete validation. | AAR-0003 §§3–5; AAR-0004 §3. |
| `FR-004` | Measurement and conversion | Provide deterministic mass/volume/other unit conversion and ingredient-specific amount-to-weight conversion where data is available. Report missing or ambiguous conversion rather than silently guessing. | AAR-0003 §§3–5; EVIDENCE-0018. |
| `FR-005` | Recipe browsing and search | Browse, sort and filter recipes; search title and instructions; filter by ingredients, categories, authors, preparation time, yield, date metadata and rating. Support all/any/without semantics where exposed by the historical advanced search. | AAR-0004 §§3–4.1; EVIDENCE-0019. |
| `FR-006` | Ratings | Add, edit and remove ratings, rater names, comments and named criteria; calculate average and criterion-based search filters with documented rules. | AAR-0003 §3.3; AAR-0004 §4. |
| `FR-007` | Nutrition / properties | Calculate recipe property totals and per-yield values from ingredient-property and conversion data. Show completeness/approximation/unknown states and source data limitations. Do not present results as medical advice or guaranteed nutrition facts. | AAR-0003 §§3–5; AAR-0004 §4.3. |
| `FR-008` | Shopping lists | Build a list from selected recipes, combine compatible ingredient quantities, retain separate lines when units cannot safely be combined, and allow manual add/remove/edit and print. | AAR-0004 §4.2. The historical persistence behavior is `UNKNOWN`; saved shopping lists are a proposed quality improvement, not a confirmed legacy behavior. |
| `FR-009` | Diet / menu helper | Build multi-day, multi-meal suggestions using category and nutrient/property filters; allow review and regenerate; create a shopping list from an accepted plan. Explain that suggestions are heuristic, not optimized or medically suitable plans. | AAR-0004 §4 and §4.3; EVIDENCE-0019. |
| `FR-010` | Ingredient matcher | Match available ingredients against recipe ingredient sets and show complete/partial matches and missing ingredient counts. Treat quantity conversion as a separately validated enhancement. | AAR-0004 §4; EVIDENCE-0019. |
| `FR-011` | Native KRecipes interchange | Import and export native `.kreml` XML and compressed `.kre` archives with version-aware parsing, semantic field-preservation tests, explicit unknown-field/version reporting and safe archive handling. Every supported Modern model field must survive a semantic native import/export cycle; native fidelity is a release blocker. | AAR-0004 §5; EVIDENCE-0019; [Format Compatibility Matrix](../formats/compatibility-matrix.md). Historical `.kreml` test-source evidence does not establish `.kre` archive round-trip behavior or runtime success. |
| `FR-012` | External recipe interchange | Implement MasterCook MX2, Meal-Master, RecipeML and Rezkonv import/export; ordinary supported MasterCook MXP and Now You're Cooking Generic import only. Detect and reject MXP Generic and Mac variants with actionable errors. CookML is deferred and unsupported in Modern 0.x. Every format must declare mapped, omitted and unknown fields and provide a pre-export loss report. | AAR-0004 §5; EVIDENCE-0019; [Format Compatibility Matrix](../formats/compatibility-matrix.md). This is a target policy, not a statement that any Modern adapter has been implemented or that historical behavior was verified. |
| `FR-013` | Output, clipboard and print | Provide plain-text, standalone HTML, HTML web-book, clipboard and print/layout output. Treat these as human-readable output paths, not importable interchange formats. Guard photo sidecars and output paths; document encoding and field coverage; report content that cannot be represented. | AAR-0004 §§3, 5 and 5.1; EVIDENCE-0019; [Format Compatibility Matrix](../formats/compatibility-matrix.md). No import or round-trip capability is implied. |
| `FR-014` | Backup and restore | Provide a dedicated, verifiable full-database backup/restore workflow distinct from recipe interchange. Backups must be atomic, versioned, integrity-checked and recoverable after interruption. | AAR-0003 §5; AAR-0004 §4; EVIDENCE-0022. |
| `FR-015` | Legacy collection migration | Provide a documented migration path from supported historical KRecipes SQLite/MySQL/PostgreSQL databases using read-only source access, a preview, a mapping report, a destination backup and a verifiable post-import report. | AAR-0003 §§5–6; EVIDENCE-0018/0022. Exact historical databases and server versions remain unknown. |
| `FR-016` | Preferences | Provide user preferences for display/formatting, import/export behavior, search/performance, spell checking where supported, and print/layout behavior. | AAR-0004 §3.2; EVIDENCE-0019. |
| `FR-017` | User-facing data safety | Provide undo or explicit confirmation for destructive actions, transactional writes, duplicate detection, recoverable import batches and clear validation/error messages. This improves upon source-visible partial-import and migration/restore hazards. | Derived from AAR-0003/0004 and RISK-0004, RISK-0009, RISK-0010, RISK-0012, RISK-0017. This is a target quality requirement, not a claim about legacy behavior. |
| `FR-018` | Operational database backend compatibility | **Owner-approved scope reduction (`2026-12-14`):** SQLite is the sole required operational database for Modern 0.x. Live MySQL/PostgreSQL operational adapters are excluded; historical MySQL/PostgreSQL stores remain read-only migration inputs under FR-015. | AAR-0001, AAR-0003, AAR-0006; EVIDENCE-0015/0018/0021/0022. Historical adapter declarations are `CONFIRMED`; actual historical deployment/use and user need remain `UNKNOWN`. Owner decision is recorded in AUTH-KRE-0014; G2 remains pending. |
| `FR-019` | Local automation / D-Bus compatibility | **Owner-approved retirement from Modern 0.x (`2026-12-14`):** do not implement D-Bus compatibility and do not introduce a replacement local IPC/API in 0.x. Reconsider only if credible external-consumer evidence is produced and separately reviewed. | AAR-0006; EVIDENCE-0021. Interface declaration is `CONFIRMED`; callers, use and runtime reachability remain `UNKNOWN`. This is a scope decision, not proof that no historical callers existed. Owner decision is recorded in AUTH-KRE-0014; G2 remains pending. |

## 3. Compatibility rules

1. **Preserve semantics, not bugs.** Historical data meaning and user tasks are the compatibility target. Unsafe SQL construction, missing constraints, partial import surprises, destructive restore behavior and silent field loss are not compatibility requirements.
2. **Native format is the highest fidelity boundary.** Native import/export must preserve all fields the modern model supports. Unknown elements/attributes should be retained when feasible or explicitly reported; never silently discard them.
3. **External formats are directional and capability-limited.** The [format matrix](../formats/compatibility-matrix.md) is normative for direction, known mappings, known loss and unknowns. Import support does not imply export support. Unsupported fields must be preserved when explicitly supported or reported; they must never be silently described as preserved.
4. **Loss is reported before export.** Show affected fields and media/sidecar consequences using `LOSS_NONE`, `LOSS_PARTIAL`, `LOSS_METADATA`, `LOSS_MEDIA`, `LOSS_STRUCTURE` or `LOSS_UNKNOWN`. `LOSS_NONE` requires passing field-level tests for the exact format version and selected content.
5. **No unverified round-trip claims.** Use synthetic golden fixtures, field-level semantic comparison, malformed-input tests and a versioned compatibility statement. Historical source tests are not evidence of successful historical runtime behavior.
6. **Output paths are not interchange formats.** Plain text, HTML/web book, clipboard and print are output-only unless a separately approved and tested importer is documented. Clipboard inherits the selected output representation's limitations.
7. **Migration is not backup.** SQL-database migration imports logical records from an old schema; backup/restore protects a modern database snapshot. Keep these separate workflows.
8. **No original runtime requirement.** The new application must not depend on KDE4, Qt4, the legacy executable, historical database servers, original build scripts or source-tree code.

## 4. 0.x versus 1.x scope

### 0.x — reconstruction and parity

The 0.x line delivers the complete agreed capability set above in increments. Early 0.x releases may have incomplete format coverage and evolving internal data structures, but must protect user data: every schema change needs a migration, backup and recovery test. Each release must publish known gaps and data-format changes.

Suggested progression, subject to release review:

- `0.1.0`: first usable vertical slice — application shell, local SQLite store, recipe create/view/edit/delete, core ingredient/category catalogues, basic browsing, verifiable backup/restore and a reproducible Linux-first package. This release must be independently installable and useful without importing legacy assets or data.
- `0.2.0`: browsing refinements, advanced search, categories, ratings and recipe metadata.
- `0.3.0`: shopping lists, ingredient matcher, diet/menu helper and nutrition completeness states.
- `0.4.0`: native `.kreml` / `.kre` interchange with field-level round-trip coverage.
- `0.5.0`: high-priority external formats and safe read-only legacy database migration.
- `0.6.0`–`0.8.0`: remaining import/export paths, HTML/print output, UX, accessibility, additional approved platform packages and hardening.
- `0.9.0`: feature-complete release candidate, complete parity audit and data-migration/backup recovery evidence.

This is an indicative release train, not a promise of dates or a reason to ship a capability before it passes acceptance criteria.

### 1.0.0 — stable reconstruction

`1.0.0` is the first stable release after the Human Project Owner accepts the functional-parity matrix, migration and backup/restore safety, supported-platform matrix, security/licensing review, documentation and release evidence. It does not need to reproduce known defects or claim compatibility with every undocumented historical behavior.

### 1.x — new functionality

After `1.0.0`, genuinely new user-facing capabilities belong in the 1.x line. Backward-compatible functionality is a minor release (`1.y.0`); backward-compatible fixes are patch releases (`1.y.z`). Incompatible public/data-contract changes require explicit compatibility planning and a versioning decision.

## 5. Explicit exclusions from the 0.x parity scope

- Cloud accounts, cloud sync, social collaboration and hosted web-service mode. Live MySQL/PostgreSQL operational adapters are excluded from 0.x by the owner-approved FR-018 scope reduction; read-only legacy migration remains specified under FR-015.
- Mobile applications or web-client replacement.
- AI recipe generation or recommendations.
- Social recipe publishing and third-party integrations not present in the historical capability set.
- Re-hosting or copying legacy source, assets, sample recipes, datasets, or binaries before rights review and explicit authorization.
- Claiming medical, dietetic or guaranteed nutritional accuracy.

These may be considered later, but none is silently added to the 0.x acceptance criteria.

## 6. Evidence and open questions

The source and handbook provide a credible capability inventory, not an experimentally verified specification. Relevant unknowns remain open in [the unresolved-question register](../governance/unresolved-question-register.md), especially runtime behavior, field persistence, exact external format dialects, historical database versions, read-only migration source versions/transport and the historical use of the D-Bus interface. The owner has disposed of FR-018/FR-019 for Modern 0.x, but those decisions do not resolve historical deployment/caller unknowns or grant G2/G3.
