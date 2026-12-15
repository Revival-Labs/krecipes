# AUTH-KRE-0019 — KRE-038 Modern Desktop Shell, Navigation and Preferences

- **Authorization ID:** `AUTH-KRE-0019`
- **State:** `AUTHORIZED — ONE-TIME G3 CONSUMED AT PATCH DELIVERY; PLATFORM EXECUTION PENDING`
- **Issue:** `KRE-038` — Implement the modern desktop shell, navigation and preferences
- **Authorizing human:** Human Project Owner, as identified in `docs/governance/intake.md`
- **Date granted:** `2026-12-15`
- **Approval reference:** The Human Project Owner explicitly approved the four selected implementation decisions and the remaining proposed KRE-038 scope in the project conversation on `2026-12-15`. No durable GitHub issue/comment approval reference was supplied.
- **Repository:** `https://github.com/Revival-Labs/krecipes`
- **Branch / baseline:** `main` at `e3db1439ac4767d1fff18f2867545963d8bcdaee8f67ff7c2ae7f92157d1ab20` (64-character SHA-256 Git object ID)
- **Change category:** `MODERNIZATION`
- **Risk level:** `MEDIUM`
- **AI capability:** `L3 — Implementer`, limited to this authorization
- **Accepted ADRs:** ADR-0001/0002/0004 `ACCEPTED WITH CONDITIONS`; ADR-0003 `ACCEPTED`, under KRE-034

## 1. Owner-selected implementation decisions

1. Navigation: sidebar + `QStackedWidget`, with a model-backed route list.
2. Preferences: Qt `QSettings` behind a preferences service/repository boundary; widgets do not read/write `QSettings` directly.
3. Theme: `System`, `Light` and `Dark`; System is the default and follows the Qt platform color-scheme notification.
4. Platform verification: P2 extended launch smoke procedure for Ubuntu 24.04, Debian 12, Windows 11 and macOS 14.4+, without changing the approved support classifications.

## 2. Authorized objective and scope

Implement the native Modern desktop shell, navigation, presentation-only preferences, theme integration, error/status presentation, window lifecycle and an executable Qt smoke test. Use no recipe data: the Library page remains disconnected and the shell does not open a database.

### Permitted paths

New files:

- `src/qt/presentation/preferences_service.h`
- `src/qt/presentation/preferences_service.cpp`
- `src/qt/infrastructure/qsettings_preferences_repository.h`
- `src/qt/infrastructure/qsettings_preferences_repository.cpp`
- `src/qt/main_window/main_window.h`
- `src/qt/main_window/main_window.cpp`
- `src/qt/navigation/navigation_model.h`
- `src/qt/navigation/navigation_model.cpp`
- `src/qt/pages/home_page.h`
- `src/qt/pages/home_page.cpp`
- `src/qt/pages/library_page.h`
- `src/qt/pages/library_page.cpp`
- `src/qt/pages/preferences_page.h`
- `src/qt/pages/preferences_page.cpp`
- `src/qt/presentation/theme_manager.h`
- `src/qt/presentation/theme_manager.cpp`
- `docs/development/desktop-shell.md`
- `docs/governance/task-authorizations/AUTH-KRE-0019-KRE-038-desktop-shell.md`

Existing files permitted for scoped updates:

- `CMakeLists.txt`
- `src/qt/main.cpp`
- `docs/development/building.md`
- `docs/governance/task-authorizations/README.md`

No other path is authorized by this record.

### Protected areas

`AGENTS.md`; all Rust manifests, sources, `Cargo.lock` and `rust-toolchain.toml`; `CMakePresets.json`; `.github/workflows/build.yml`; dependency pins and FetchContent revisions; SQLite/SQL schemas and adapters; legacy directories, files and assets; data import/export formats; issue state, repository settings and branch rules.

## 3. Permitted tools, commands and tests

Permitted tools: local shell/container; Git for local inspection, diff generation and patch validation only; Python 3 standard library; CMake/Ninja/CTest when the pinned toolchain is available; read-only GitHub repository inspection. No GitHub write API, networked dependency installation or external service operation is authorized.

Permitted source/patch checks:

```sh
git status --short
git diff --check
git diff --no-ext-diff
python3 -m py_compile <local Python validation helper, if one is created>
```

Permitted native validation when the exact dependencies are available:

```sh
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure

cmake -S . -B build/platform -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$CMAKE_PREFIX_PATH" \
  -DBUILD_TESTING=ON
cmake --build build/platform --parallel
ctest --test-dir build/platform --output-on-failure
krecipes-modern --smoke-test
```

For P2, run the native smoke test on each of Ubuntu 24.04 x86_64, Debian 12 x86_64, Windows 11 and macOS 14.4+, and record actual OS version, architecture, toolchain identity, revision and test result. The test is permitted but only counts as `CONFIRMED` after it has actually run on that target. Offscreen Linux/CTest validation is not a substitute for native Windows/macOS runtime execution.

## 4. Explicit exclusions

This authorization does **not** permit:

- changes to `AGENTS.md`, gate definitions, approval policy or project permissions;
- changes to Rust application/domain/bridge code or any Cargo manifest/lock/toolchain file;
- adding dependencies, changing versions, regenerating `Cargo.lock` or changing pinned Qt/CXX-Qt/CMake/Ninja versions;
- changes to `CMakePresets.json` or `.github/workflows/build.yml`;
- fixing prior CI, lockfile or Qt installer failures under KRE-037; those require a separate authorization;
- SQL, SQLite, schema, migration, recipe CRUD, import/export, backup/restore or data-format implementation;
- real user data, legacy files, upstream source/assets, production databases or external services;
- adding official support for Debian, Windows or macOS, changing platform minimums, or claiming unexecuted platform checks pass;
- dependency installation, package creation, repository secrets/settings, branch protection, branch/tag operations, issue closure, commit, push, PR creation, merge, package publication, tag, release or any G4 action.

All test data is synthetic or absent. Settings are shell-only preferences and must not contain recipe content, credentials or telemetry data. No SQL persistence may be embedded in widgets.

## 5. Acceptance criteria

- [x] Add a model-backed sidebar and `QStackedWidget` routes for Home, Library and Preferences.
- [x] Add a Preferences page using a service/repository boundary and Qt `QSettings` adapter.
- [x] Add System/Light/Dark theme selection, with System as the default.
- [x] Persist presentation preferences and window geometry to the OS-appropriate user configuration path.
- [x] Provide keyboard navigation, visible standard focus behavior, status/error feedback and normal window lifecycle handling.
- [x] Add an offscreen-capable executable smoke test covering route switching, theme save/reload and geometry persistence.
- [x] Document the shell and the P2 platform validation procedure.
- [ ] Successfully build and run the smoke test on Ubuntu 24.04 x86_64.
- [ ] Successfully run the smoke test on Debian 12 x86_64.
- [ ] Successfully run the smoke test on Windows 11 and record runner architecture.
- [ ] Successfully run the smoke test on macOS 14.4+ and record runner architecture.

## 6. Execution record and limitations

The patch is prepared against the read-only GitHub `main` file contents at the baseline above. The local execution environment has CMake 3.31.6 and Ninja 1.12.1, but does not have Rust/Cargo, Qt 6.12.1 or qmake; outbound GitHub access from the shell is unavailable. Therefore no CMake configure, native build, CTest, or OS runtime smoke test was executed.

Checks actually executed for this patch:

- `git diff --check` — `PASS`.
- Static CMake source inventory — `PASS`; all nine Qt/C++ translation units are listed in the native target.
- Static QSettings boundary check — `PASS`; direct QSettings access appears only in `QSettingsPreferencesRepository`.
- Static persistence exclusion check — `PASS`; no SQL/SQLite API or SQL statement was introduced in the Qt shell.
- `git apply --check` and application of the generated diff to a disposable local baseline fixture — `PASS`.

These patch-integrity checks do not substitute for C++ compilation, CTest or native OS execution. The four P2 platform smoke results remain `NOT RUN`.

The current CI baseline also has pre-existing blockers recorded during KRE-037: `cargo metadata --locked` requests a Cargo lockfile update and Qt SDK provisioning fails before native configuration. KRE-038 leaves the lockfile, toolchain, CI workflow and dependency pins untouched. The P2 platform procedure is delivered, but four-platform runtime acceptance remains pending until those blockers and the corresponding native test environments are separately available.

## 7. Gate effects and expiry

This is one one-time G3 authorization for the paths and actions above. G1 and aggregate G2 outcomes remain unchanged. No standing G3 is created; this authorization is consumed by delivery of the scoped patch. G4 remains `NOT GRANTED`. The authorization expires on delivery, revocation by the Human Project Owner, or any discovered scope conflict, whichever occurs first.
