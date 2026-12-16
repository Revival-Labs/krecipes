# Approved-Input Ledger — KRecipes Modern

**Purpose:** Record the exact requirements and technical references allowed for the initial Modern bootstrap. This ledger does not grant source-import, distribution, merge or release rights.

## Owner-approved project inputs

All document blob identifiers below were read from repository `main` at commit `694634c142996a0cf506c8803b5b958500acf4b483dc669374b71da78cc35fd0`.

| ID | Document | Git blob SHA | Permitted use in KRE-036 |
|---|---|---|---|
| ADR-0001 | `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md` | `015a1e3c2863b04cb88201f0cf0c8120a96ef7f3613b2a4fa363681690d80f1a` | Stack pins, Rust/Qt/CXX-Qt boundary and C++17 scope |
| ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | Negative boundary only: no database/storage implementation in this bootstrap |
| ADR-0003 | `docs/adr/ADR-0003-functional-parity-and-interchange-compatibility.md` | `062303982bae721f9b572671518ef70767ff53c0f3da02231bac2d87ca521bfc` | Product scope boundary; no historical source or fixtures |
| ADR-0004 | `docs/adr/ADR-0004-versioning-branches-and-release-channels.md` | `adc6d6e6f878cf8d5bfee3d261d0c509415daddfe0492f356eda8bba482f9d52` | Modern/legacy branch separation and release-gate constraints |
| KRE-034-G2 | `docs/governance/G2-DECISION-KRE-034.md` | `49857031439ce9dac602595d5b854211f4d4cd754043b1ae672f7a59b70930e1` | Aggregate G2 decisions and conditions |
| KRE-033-OWNER | `docs/governance/KRE-033-owner-decision-record.md` | `02c975dce816f7226633bf35fc4f42d98a8d0c6bd271d6d49ad59c7fce63e831` | GPL-3.0-or-later new-code direction and clean-room exclusions |
| CLEAN-ROOM | `docs/governance/clean-room-development-protocol.md` | `38d5cbe1268a69eb0791bbcbff19b7f736a56358bbd2aa84199550dd405994ac` | Approved-input, exposure, DCO and no-copy rules |
| NEW-CODE-LICENSE | `docs/provenance/new-code-licensing-policy.md` | `d3e3e4ace6eddf1f8a897762e687872f29c2abd1d513294fad612a21842e733d` | New-code licensing and pre-distribution review requirements |
| TARGET-ARCH | `docs/architecture/target-architecture.md` | `3057889e577c16a3dd1a7ed63ce6cf595f830189383acf96d021c04b9aecc597` | Accepted G2 modular monolith and dependency boundaries |
| FUNCTIONAL | `docs/product/functional-parity-spec.md` | `36b932a95e23438119e2bb56ff0f9c2b90d9fb3472b4fb690b7f9decca9b4f2c` | Requirements context only; no legacy implementation or data reuse |
| NFR | `docs/product/non-functional-requirements.md` | `f0514e553735b78158794fd4c1b2c3b970e6d4d420a0cb936ea4cdd6c598ad9c` | Quality/security/platform constraints |
| PLATFORMS | `docs/product/supported-platforms.md` | `64797f6de6869b8fc6e9625aa1a8138d80a386365608d3069142b5a3b4d363d1` | Ubuntu 24.04 x86_64 first build target; other rows unverified |

## Public build-tool references

These immutable, independently maintained build-tool references were consulted solely to use their documented integration interfaces. No KRecipes historical source, generated application code, artwork, fixtures or data was copied.

| Component | Immutable source | Permitted use |
|---|---|---|
| CXX-Qt | `KDAB/cxx-qt` tag `v0.10.0`, commit `61562797ba25558a7c7dba8017deca038f3ee9e4` | Public CMake integration and QObject bridge API shape |
| CXX-Qt CMake | `KDAB/cxx-qt-cmake` tag `0.10.0`, commit `64e63f560737b3b7f85ef8267c5918e4b8176d5a` | CMake import helper |
| Corrosion | `corrosion-rs/corrosion` tag `v0.5.2`, commit `a1a1aaa057a5da656c06c3d8505b767a4e941709` | Cargo-to-CMake build integration |

## Explicitly disallowed inputs

- The KDE Invent preservation bundle, any legacy working tree or mirror, unreviewed upstream refs, generated legacy files, historical tests and fixture payloads.
- Legacy artwork, icons, fonts, screenshots, sample recipes, SQL databases, exports or binaries.
- Real user recipe collections, personal backups or private data.
- Any source or asset whose licence/provenance remains `UNKNOWN` or blocked under KRE-033.

The Modern source tree is independently authored from the approved requirements and public technical interfaces. If an implementation contribution is found to depend on a prohibited or unreviewed input, stop, quarantine the affected paths and record the disposition before proceeding.

## KRE-041 task-specific input extension — 2026-12-15

**Human approval reference:** The Human Project Owner's message in the project conversation dated `2026-12-15` explicitly selected A1 (transaction-scoped repositories), B1 (revision-based optimistic concurrency) and C1 (explicit conversion rules), approved the remaining KRE-041 recommendations, and directed issuance of the one-time KRE-041 G3 authorization.

**Repository baseline:** `main` at commit `590e4c4f8c77c7f1e6e74d90cf8fd3d876b447dc3fc3b219e5fbe33d87e83c95`, tree `1d6a49dad4443492e7ee5fa98a3115d3b466d3927cc393b4676fd52f506b44da`.

The following immutable Modern project inputs are approved for the exact KRE-041 implementation scope recorded in `AUTH-KRE-0024`. This extension supersedes the earlier KRE-036-only permitted-use wording only for the documents and source paths listed below and only for KRE-041. It does not authorize another issue, legacy source inspection, data reuse, import, redistribution, merge or release.

| ID | Document or source path at the exact baseline | Git blob SHA | Permitted use in KRE-041 |
|---|---|---|---|
| KRE-041-ADR-0001 | `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md` | `015a1e3c2863b04cb88201f0cf0c8120a96ef7f3613b2a4fa363681690d80f1a` | Accepted Rust/application/persistence dependency boundaries and approved stack constraints |
| KRE-041-ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | Local SQLite, transaction, connection, migration and storage-safety requirements |
| KRE-041-G2 | `docs/governance/G2-DECISION-KRE-034.md` | `49857031439ce9dac602595d5b854211f4d4cd754043b1ae672f7a59b70930e1` | Aggregate G2 decisions and implementation conditions |
| KRE-041-ADR-0005 | `docs/adr/ADR-0005-recipe-and-catalogue-domain-model.md` | `33657202c3a71bd4d3d8bc8ad8759e69aab590ed8fe73f2a2b8ff6b667e20696` | Accepted recipe/catalogue aggregate ownership, identity, ordering, associations and substitutions |
| KRE-041-ADR-0006 | `docs/adr/ADR-0006-quantity-and-measurement-semantics.md` | `4e1b820ee84159c50521dcc3328c4dcfdd03bedee0f658bbc8ff0f58dad588e5` | Exact decimal, rational, dimensional and no-implicit-rounding conversion semantics |
| KRE-041-CLEAN-ROOM | `docs/governance/clean-room-development-protocol.md` | `f1b6cd479632379745fe3f407c5b4148b39bb4837e7851a4321e8ca2d4979817` | Current clean-room, approved-input, provenance and no-copy controls |
| KRE-041-MODERN-DATA-MODEL | `docs/architecture/modern-data-model.md` | `be9ac53371fad7c73c6a286bd2d7c8cfd025f9fe06008223d05d969f7562110c` | Modern entity/association context only; not a legacy schema mapping |
| KRE-041-SQLITE-SCHEMA | `docs/architecture/sqlite-schema.md` | `c38ef97387bff31e90067ccdf0a53c2b496e40fc24bae2d465e97dae7986251a` | Existing KRE-040 physical schema and persistence invariants |
| KRE-041-SQLITE-MIGRATIONS | `docs/development/sqlite-migrations.md` | `8ec13c1f107b0a0d437da780c478cc5057ad454ec1e738c4c43f8ccf226acace` | Existing migration runner and migration immutability rules |
| KRE-041-DOMAIN-CATALOGUE | `crates/domain/src/catalogue.rs` | `7f60596869e7e3c74ffbdbb46fa9b2a1cdd33da2543146cf43b5228f2cdf298b` | Existing independently authored catalogue domain types and invariants |
| KRE-041-DOMAIN-IDENTITY | `crates/domain/src/identity.rs` | `8577956df90419f1b524359d3e6477ba086a0453e2e1665ae24483a3c4dfe6cd` | Existing strongly typed IDs and positions |
| KRE-041-DOMAIN-MEASUREMENT | `crates/domain/src/measurement.rs` | `365f5259fbd11b2362c1e67ea880334f99256b290e9d5687b07abcd661a27b35` | Existing exact rational and unit conversion primitives |
| KRE-041-DOMAIN-QUANTITY | `crates/domain/src/quantity.rs` | `8c4ee954c0b5d54dafb0dd40aaa2d1ff6b49ca9741afe10ec26a8fb6d0916c89` | Existing decimal, quantity, range and yield value objects |
| KRE-041-DOMAIN-RECIPE | `crates/domain/src/recipe.rs` | `2f65b94d6358bf7ec3d4740311120b9f0379718301e0aab87651bb1b1bd74d00` | Existing independently authored recipe aggregate and validation boundaries |
| KRE-041-PERSISTENCE-CONNECTION | `crates/persistence/src/connection.rs` | `cc8c46c6fd30219280649b8f4662987452de34bdcd353b13ec3d56c35c7a1ba1` | Existing connection configuration and verification |
| KRE-041-PERSISTENCE-MIGRATION | `crates/persistence/src/migration.rs` | `334f551a7f65c1a1e4f6c4c8c6c6de8948084323015af7acf1e8dfbdd48a207f` | Existing immutable migration execution and verification contract |
| KRE-041-PERSISTENCE-SCHEMA | `crates/persistence/migrations/0001_initial_schema.sql` | `a3cb5b5038d8bf1b4fa1c23fd19098a840d66d12401052e527b22d6358fa3637` | Existing schema version 1 only; migration 0001 must remain byte-for-byte unchanged |
| KRE-041-PERSISTENCE-API | `crates/persistence/src/lib.rs` | `e10db5bc8f57ab57e4d09d5dc231f7b92c38f355f8300f8ce680acd9a7f62f67` | Existing persistence crate API boundary |
| KRE-041-APPLICATION-API | `crates/application/src/lib.rs` | `ef7a75b4ef525306e893301be110a5d0dffcb6e1c4f7bba60da930892d4a6182` | Existing application crate API boundary |
| KRE-041-APPLICATION-MANIFEST | `crates/application/Cargo.toml` | `1e953192769f7364c86a88690995358df727345cff13c340d518f64886c59fef` | Existing application package metadata and dependency direction |
| KRE-041-PERSISTENCE-MANIFEST | `crates/persistence/Cargo.toml` | `9847226e4cad522a63c2a1c9005d1cd0bf4b0d4a752e3f7ce80c060ccc9e3dd5` | Existing SQLite persistence dependency pins; no external dependency changes |
| KRE-041-WORKSPACE | `Cargo.toml` | `d2da28bda50c2b8501b15c24ad9a18e44d3707c1ac288f7c1b070344e52e8ecd` | Existing workspace membership and package pins; no toolchain or version changes |
| KRE-041-LOCKFILE | `Cargo.lock` | `730c8e5673a926273367201ae4657e97dabadc6203d2490bbf6c55a86d2d6bbc` | Existing lockfile; only the internal workspace dependency edges may change |

## KRE-041 exclusions

- KDE Invent, legacy source trees or mirrors, historical fixtures, artwork, generated code, historical databases and upstream sample recipes remain disallowed inputs.
- Real user recipe collections, personal backups, credentials and private data remain disallowed.
- No upstream source import, asset reuse, data migration, merge, release or GitHub write operation is authorized.
- The ledger extension authorizes only the Modern inputs listed above and only within the separate one-time `AUTH-KRE-0024` G3 scope. It does not amend any gate or authorize another issue.

## KRE-076 task-specific input extension — 2026-12-15

**Human approval reference:** The Human Project Owner's direct instruction in the project conversation dated `2026-12-15` to execute KRE-076 as the current implementation stage and authorize its one-time, task-scoped G3 work. This extension is separate from the owner-approved KRE-042 A1/B1 design direction and does not authorize KRE-042.

**Repository baseline:** `main` at commit `d8011cb21e2c3602c5f786b17b9fc3fb22fba2541034eacd827caf0a03d620d6`.

| ID | Exact input path at the baseline | Git blob SHA | Permitted use in KRE-076 |
|---|---|---|---|
| KRE-076-ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | Approved local-data, privacy, filesystem, backup-retention and encryption boundary |
| KRE-076-NFR | `docs/product/non-functional-requirements.md` | `f0514e553735b78158794fd4c1b2c3b970e6d4d420a0cb936ea4cdd6c598ad9c` | Approved per-user paths, privacy/log redaction, local-file size ceiling and retention behavior |
| KRE-076-PLATFORMS | `docs/product/supported-platforms.md` | `64797f6de6869b8fc6e9625aa1a8138d80a386365608d3069142b5a3b4d363d1` | Official Ubuntu 24.04 x86_64 runtime baseline; Windows/macOS build-tested only |
| KRE-076-CI | `docs/development/ci-quality-security.md` | `e5af6ace6ecbec4ad07959f4056769baebaa3c4ce9ce04d1fe6cf0f4706b6e77` | Existing CI jobs, tool pins, artifact dependency chain and security gates |
| KRE-076-DESKTOP | `docs/development/desktop-shell.md` | `906cbfe0568624eafb6a9848e8d8888e6f639a04f0263fff7a1dfb25a98b0693` | Existing Qt preferences and shell startup boundary |
| KRE-076-CMAKE | `CMakeLists.txt` | `7c644248b465f587a48610f69492cf26916f9b3bb9d78e034db61a94dc1f1991` | Existing Qt/CXX-Qt build and CTest integration |
| KRE-076-WORKFLOW | `.github/workflows/build.yml` | `38dc7bdb61713e953bdee1504649694dc8694528a646b91b828e93df7616bd7f` | Existing CI workflow and immutable action identities |
| KRE-076-QT-MAIN | `src/qt/main.cpp` | `4e02d7ff728c9f53913425cf5d8bd8766ac8b5d11fb760c69f618a07714bec46` | Existing application identity, QStandardPaths test mode and shell startup |
| KRE-076-QT-PREFERENCES | `src/qt/infrastructure/qsettings_preferences_repository.cpp` | `776117adb5f12e5d2594a46e44f95c99b073b06a854a9bd0e80cb863c2250b55` | Existing preferences path, keys and atomic QSettings writes |
| KRE-076-QT-WINDOW | `src/qt/main_window/main_window.cpp` | `806fb9576483502ac2bb773c264b7bcff26907008f2f12093383248986e37489` | Existing shell smoke tests and the prior Qt warning path |
| KRE-076-ATTACHMENTS | `crates/persistence/src/attachments.rs` | `235a9d1ef2ae463263c3c05473f786c2822f9c9e20f9cbda332110dd764e4155` | Existing streamed content-addressed attachment storage and staging implementation |
| KRE-076-ATTACHMENT-TESTS | `crates/persistence/tests/attachment_store.rs` | `5bd09a81ad5570fe0e4d0309986221a309d32298892eaf1d557c1875774e27f5` | Existing synthetic attachment integration tests |
| KRE-076-QT-BRIDGE | `crates/qt-bridge/src/qt_object.rs` | `7331c9de08697e4f791c26ef22c9a2189552a9849ee4962bfa7113d40e6625d6` | Existing Rust startup QObject and initialization point |

This extension permits the exact KRE-076 implementation paths named in `AUTH-KRE-0025` only. It does not authorize dependency changes, legacy source, real user data, KRE-042 backup/restore, KRE-060 parser work, branch protection, merge or release.

## KRE-042 task-specific input extension — 2026-12-15

**Human approval reference:** The Human Project Owner directed creation of a separate KRE-042 G3 authorization on `2026-12-15` and had previously selected A1 (Generation Directory) and B1 (Versioned Active-Generation Pointer). The authorization is recorded in `docs/governance/task-authorizations/AUTH-KRE-0026-KRE-042-backup-restore-recovery.md`.

**Repository baseline:** exact KRE-076 implementation commit `cc33a252e2d8dace047e076501a7fcb72095e732bd48a2407138fae1bf88fccc`.

| ID | Exact input path at the baseline | Git blob SHA | Permitted use in KRE-042 |
|---|---|---|---|
| KRE-042-ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | Approved local SQLite, Online Backup API, A1 generation layout, B1 active-pointer, restore-preview, recovery and retention requirements |
| KRE-042-G2 | `docs/governance/G2-DECISION-KRE-034.md` | `49857031439ce9dac602595d5b854211f4d4cd754043b1ae672f7a59b70930e1` | Aggregate G2 acceptance conditions; no amendment to G2 or G4 |
| KRE-042-PRIVACY | `docs/security/core-local-data-threat-model.md` | `c22f342ff25940bb82c169cd94d0c69fe1c2d81020c79e336d2b877758b97daa` | Completed KRE-076 local-data, staging, permissions, retention and logging baseline |
| KRE-042-APP-PATHS-H | `src/qt/infrastructure/application_paths.h` | `c37d34b1ead1f4de2ddb0adff7a0309ea7f3a04a40ce989d58c6258582a8e4b7` | Existing application-private data/config/cache path boundary; read-only input |
| KRE-042-APP-PATHS-CPP | `src/qt/infrastructure/application_paths.cpp` | `8892b866706e5ccd8043f088f6d68c3870456580caa2bac3bb8b7d4106bdc896` | Existing private-directory and platform-permission behavior; read-only input |
| KRE-042-ATTACHMENTS | `crates/persistence/src/attachments.rs` | `a4c977ed9efb9078ac4013b1e16fd653d4537d3ded398cea0f2f9760ac259f60` | KRE-076 private content-addressed attachment storage, size bounds, verification and owned staging cleanup |
| KRE-042-ATTACHMENT-TESTS | `crates/persistence/tests/attachment_store.rs` | `27fcc768a2c98a676d05e07fd4f68454564c545abe24bf42d5f4105ff4d87003` | Existing synthetic attachment integrity, permission and failure-cleanup tests |
| KRE-042-CONNECTION | `crates/persistence/src/connection.rs` | `cc8c46c6fd30219280649b8f4662987452de34bdcd353b13ec3d56c35c7a1ba1` | Existing WAL/FULL/foreign-key SQLite connection policy |
| KRE-042-MIGRATION | `crates/persistence/src/migration.rs` | `06f0d7a15b36cd5b9d6b93de03478c57523f5729749a3222ea36854289d82535` | Existing schema version and integrity-check conventions; migrations remain unchanged |
| KRE-042-UOW | `crates/persistence/src/unit_of_work.rs` | `66984c54a69becd71ccd4a2ab6c9ad074d01e329d281994b528ee70a62af05a9` | Existing SQLite transaction boundary to coordinate with the backup barrier |
| KRE-042-PERSISTENCE-API | `crates/persistence/src/lib.rs` | `4cd7b5df101e7abfc28b66a565ed3748b0ed4d295f938e19b1a61879c167dbb0` | Existing Rust persistence public API boundary |
| KRE-042-PERSISTENCE-MANIFEST | `crates/persistence/Cargo.toml` | `954937a6b98630d347dd915b4894dcae2f17d05fd85673709d4aae9522a67d94` | Existing rusqlite Online Backup feature and crate dependency boundary |
| KRE-042-LOCKFILE | `Cargo.lock` | `54f8132d351c1215ba91ca1aef948be1080d81fd6d0b2ab64376d604c675f3b9` | Existing exact graph; serde 1.0.230, serde_json 1.0.157 and getrandom 0.4.4 are already locked; only direct dependency edges may be added |
| KRE-042-APPLICATION-API | `crates/application/src/lib.rs` | `3b123e5a89e75ef0264dc29cd0d5ae23f61211c717433cb1431dec901b4ced53` | Existing application use-case boundary; no Qt/SQL types cross it |
| KRE-042-APPLICATION-MANIFEST | `crates/application/Cargo.toml` | `1e953192769f7364c86a88690995358df727345cff13c340d518f64886c59fef` | Existing application package/dependency direction |
| KRE-042-TEST-COMMON | `crates/persistence/tests/common/mod.rs` | `5b8e96b210f1bf7902a36cc7611d33a17b333c8580de3094ca1b8f23bfb55900` | Existing disposable synthetic SQLite test helpers |

This extension authorizes only the approved Modern inputs above and only within the one-time `AUTH-KRE-0026` scope. It does not authorize legacy source or data, real user data, schema migrations, new dependency versions, external services, automatic retention/deletion, GitHub writes, merge or release.

## KRE-044 task-specific input extension — 2026-12-15

**Human approval reference:** The Human Project Owner explicitly approved `AUTH-KRE-0027` in the project conversation on `2026-12-15`. This records a one-time G3 grant for KRE-044 only. It does not authorize KRE-043 or G4 activity.

**Repository baseline:** `main` at commit `b31b2de4d1e1a4cb4918bd887f359a1111ef3a1c6d031b47b5f5132a09d5e66a`.

| ID | Exact input path at the baseline | Git blob SHA | Permitted use in KRE-044 |
|---|---|---|---|
| KRE-044-AGENTS | `AGENTS.md` | `3b7d6bb1c94c339308cbcc4299160ecc7ff41100160dcec106eb0c9ff8381a70` | Mandatory agent constraints; read-only, file remains protected |
| KRE-044-ADR-0001 | `docs/adr/ADR-0001-modern-desktop-stack-and-application-architecture.md` | `015a1e3c2863b04cb88201f0cf0c8120a96ef7f3613b2a4fa363681690d80f1a` | Rust application ownership, Qt Widgets presentation and narrow CXX-Qt boundary |
| KRE-044-ADR-0002 | `docs/adr/ADR-0002-local-first-storage-and-data-migration.md` | `1efec17e6c36cd4de3f98f948b146268583732183faab9db209d55850ac13db5` | SQLite-only local persistence and transaction/data-safety constraints |
| KRE-044-ADR-0005 | `docs/adr/ADR-0005-recipe-and-catalogue-domain-model.md` | `33657202c3a71bd4d3d8bc8ad8759e69aab590ed8fe73f2a2b8ff6b667e20696` | Catalogue identity, association ownership, ordering and category semantics |
| KRE-044-ADR-0006 | `docs/adr/ADR-0006-quantity-and-measurement-semantics.md` | `4e1b820ee84159c50521dcc3328c4dcfdd03bedee0f658bbc8ff0f58dad588e5` | Exact quantities, physical dimensions and yield/property measurement semantics |
| KRE-044-G2 | `docs/governance/G2-DECISION-KRE-034.md` | `49857031439ce9dac602595d5b854211f4d4cd754043b1ae672f7a59b70930e1` | Aggregate G2 conditions; no gate is modified |
| KRE-044-MODEL | `docs/architecture/modern-data-model.md` | `be9ac53371fad7c73c6a286bd2d7c8cfd025f9fe06008223d05d969f7562110c` | Approved Modern aggregate and shared-catalogue boundaries |
| KRE-044-SCHEMA | `docs/architecture/sqlite-schema.md` | `8c2c58d2065d2bb73a83d098910c8111da75820200b2be2708ab29734dadd058` | Current physical schema and immutable migration-history context |
| KRE-044-DOMAIN-CATALOGUE | `crates/domain/src/catalogue.rs` | `7f60596869e7e3c74ffbdbb46fa9b2a1cdd33da2543146cf43b5228f2cdf298b` | Existing independently authored category, preparation and ingredient catalogue types |
| KRE-044-DOMAIN-MEASUREMENT | `crates/domain/src/measurement.rs` | `365f5259fbd11b2362c1e67ea880334f99256b290e9d5687b07abcd661a27b35` | Existing unit dimensions and exact conversion definitions |
| KRE-044-DOMAIN-PROPERTIES | `crates/domain/src/properties.rs` | `55c5186aff9dfc26fbea8699455953e009f8a4234d3830473a05d036191310a1` | Existing property definition/value invariants |
| KRE-044-DOMAIN-QUANTITY | `crates/domain/src/quantity.rs` | `303d57bb5a3b48844986567fe78c5a7183e4d7fa711b8917b0999a3ee7dcc034` | Existing yield type and exact quantity semantics |
| KRE-044-APPLICATION-REPOSITORIES | `crates/application/src/repositories.rs` | `dd82c933f4c791dd70a279e11293add9fe612dbdc5d2448fc2535552b5d81b82` | Existing typed repository contract and optimistic revision boundary |
| KRE-044-APPLICATION-UOW | `crates/application/src/unit_of_work.rs` | `de4ea1d0c1142c10dbc97b999ef0ee4278d2c0431bd6521787b15c5e536d9453` | Existing transaction-scoped repository/session contract |
| KRE-044-SCHEMA-0001 | `crates/persistence/migrations/0001_initial_schema.sql` | `a3cb5b5038d8bf1b4fa1c23fd19098a840d66d12401052e527b22d6358fa3637` | Read-only schema reference; immutable |
| KRE-044-SCHEMA-0002 | `crates/persistence/migrations/0002_repository_revisions_and_substitutions.sql` | `f64a32678e93594ec3cce4373cecffb24fd3471181092572adf28f8f77066ed1` | Read-only schema reference; immutable |
| KRE-044-MIGRATION-RUNNER | `crates/persistence/src/migration.rs` | `06f0d7a15b36cd5b9d6b93de03478c57523f5729749a3222ea36854289d82535` | Append-only migration-chain and integrity-check conventions |
| KRE-044-PERSISTENCE-REPOSITORIES | `crates/persistence/src/repositories.rs` | `c95425d5d3964c234285aac867ce5a4f215d93ce936ced998bec4fac85079b64` | Existing SQLite repository mapping and transaction-boundary conventions |
| KRE-044-KRE-041-AUTH | `docs/governance/task-authorizations/AUTH-KRE-0024-KRE-041-repositories-uow-and-conversions.md` | `6aa0a2c4875faad0840cfb17246e880ddd3714b90ab8262022066ffdc6bdfdaf` | Reference to the completed predecessor repository contract and restrictions |

This extension authorizes only the Modern inputs above and only within `AUTH-KRE-0027`. It does not authorize real recipe data, legacy code/assets, external services, new third-party dependencies, lockfile changes, GitHub writes, KRE-043, merge or release.
