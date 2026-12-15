# Modern Desktop Shell

**Status:** Implemented as a source patch; native build and platform execution remain unverified in the current environment.

## Shell structure

The native shell uses `QMainWindow` with a keyboard-operable sidebar backed by a `QAbstractListModel` and a `QStackedWidget` for page navigation. The initial routes are Home, Library and Preferences. The Library page is deliberately a disconnected placeholder: the shell does not open a database, inspect legacy files or load recipe data.

The sidebar supports arrow-key selection and participates in the normal Tab/Shift+Tab focus order. The View menu also provides `Ctrl+1` (Home), `Ctrl+2` (Library) and `Ctrl+,` (Preferences). The main window starts at a workspace size suitable for the 1024 × 768 logical baseline and resizes its content through a splitter and page layouts.

## Preferences and themes

Only shell presentation preferences are persisted by this issue. The UI calls `PreferencesService`; it does not access `QSettings` directly. `PreferencesService` validates the supported theme keys and delegates persistence through `PreferencesRepository`. `QSettingsPreferencesRepository` is the Qt adapter. This is a narrow shell/presentation service for UI-only configuration; Rust remains the owner of domain and product use-case behavior, and no recipe-data service is moved into C++.

The persisted keys are:

| Key | Meaning | Default |
|---|---|---|
| `appearance/theme` | `system`, `light` or `dark` | `system` |
| `window/geometry` | Qt-serialized main-window geometry | Empty (Qt default size) |

On Linux the settings file is placed below `${XDG_CONFIG_HOME:-$HOME/.config}/krecipes/`. On Windows and macOS the application-specific directory is obtained from `QStandardPaths::AppConfigLocation`. The settings file is `preferences.ini`; it contains no recipe content, credentials, database data or telemetry state.

`System` is the default and uses the active Qt style palette. The shell follows Qt's color-scheme change notification while System is selected. `Light` and `Dark` apply application palettes without changing operating-system settings. An unknown stored theme is rejected and falls back to System; a read/write failure is presented through the preferences status label and the main status bar.

## Lifecycle and status

The shell creates `QApplication`, applies the organization/application identity, loads preferences through the service/repository boundary, constructs the main window and enters the Qt event loop. Closing the window persists the last window geometry and current theme. A preference persistence failure is reported without silently claiming the save succeeded.

The status bar reports shell readiness and preference errors. The shell does not imply that a recipe store is connected. No SQL statements, SQLite schema, migration, import, export or real-user-data handling are introduced.

## Smoke tests

The CTest test `modern-shell-smoke` launches the actual executable with `--smoke-test` and the Qt offscreen platform. The smoke path enables `QStandardPaths` test mode before loading preferences, so it does not write into the user's normal configuration directory. It verifies:

- the three navigation routes are present and switch the `QStackedWidget` page;
- System, Light and Dark selections can be saved, reloaded and applied;
- window geometry is persisted on close and can be loaded again.

Run the Linux preset with the pinned Qt/CMake/Rust toolchain:

```sh
cmake --preset linux-ci
cmake --build --preset linux-ci --parallel
ctest --preset linux-ci --output-on-failure
```

For a non-preset platform build, point `CMAKE_PREFIX_PATH` at the selected Qt 6.12.1 installation and `QMAKE` at the `qmake` executable from the same installation, then run:

```sh
cmake -S . -B build/platform -G Ninja \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_PREFIX_PATH="$CMAKE_PREFIX_PATH" \
  -DBUILD_TESTING=ON
cmake --build build/platform --parallel
ctest --test-dir build/platform --output-on-failure
```

On a native desktop, the equivalent launch check is `krecipes-modern --smoke-test`. The CI/CTest invocation uses `QT_QPA_PLATFORM=offscreen` so it does not require an interactive display. For the platform execution record, capture the OS version, architecture (`uname -m` on Unix-like systems or the native system architecture on Windows), Qt version, compiler, Rust version, CMake/Ninja versions, revision and complete test output.

## P2 platform verification record

The owner-selected P2 scope calls for a launch smoke test on every declared development target, without changing the product support classes:

| Target | Existing policy class | P2 launch result in this patch environment |
|---|---|---|
| Ubuntu 24.04 LTS x86_64 | Officially supported | `NOT RUN` — required Qt/Rust toolchain is unavailable locally; the current main CI baseline is blocked before build/test. |
| Debian 12 x86_64 | Build-tested, best effort | `NOT RUN` — no Debian 12 execution environment is available. |
| Windows 11 | Build-tested only | `NOT RUN` — no Windows execution environment is available. |
| macOS 14.4+ | Build-tested only | `NOT RUN` — no macOS execution environment is available. |

The P2 procedure and portable smoke-test executable are implemented, but the four-platform acceptance criterion is **not yet evidenced**. Do not mark any platform as passing until the native command has actually completed on that platform and its runner architecture/toolchain has been recorded. This extra verification does not make Debian, Windows or macOS officially supported.

The currently observed `main` CI failures are outside this shell patch: locked Cargo metadata requests a lockfile update, and Qt SDK provisioning fails before CMake configuration. `Cargo.lock`, the dependency pins and the existing CI workflow are intentionally unchanged by KRE-038. A separate, narrowly scoped prerequisite task is required to repair those baseline blockers before the CI matrix can provide repeatable evidence.
