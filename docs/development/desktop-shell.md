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

## Local data directories and permissions

`ApplicationPaths` resolves the application data, configuration and cache directories through `QStandardPaths` before the shell continues startup.

On Linux, the application uses:

| Purpose | Default path |
|---|---|
| Data/database/attachments | `${XDG_DATA_HOME:-$HOME/.local/share}/krecipes/` |
| Preferences | `${XDG_CONFIG_HOME:-$HOME/.config}/krecipes/` |
| Cache | `${XDG_CACHE_HOME:-$HOME/.cache}/krecipes/` |

Directories are created with owner-only mode `0700` and verified. Startup fails closed if a path is empty, the application directory is a symlink/non-directory, or private permissions cannot be established. The preferences file is restricted to `0600` on Unix-like systems and is rejected if it is a symlink or non-regular file. The file contains only theme and window geometry.

Windows and macOS use application-specific `QStandardPaths` locations. On Windows, access relies on the inherited per-user profile ACL; Qt's `QFile::setPermissions()` does not manipulate or verify NTFS ACLs. Windows and macOS remain build-tested rather than officially supported under the current support matrix.

The persistence attachment store creates private staging files and uses content-addressed immutable files. A single attachment is bounded to `100 MiB`; a failed stream removes only its own staging file, while an exclusive-create collision preserves any pre-existing path. The cache is never the only copy of user data. Backups and recovery generations are user-managed, and automatic backup/attachment deletion is not permitted.

Qt diagnostics are routed through a message handler that suppresses free-form message text. Rust panic diagnostics discard the panic payload without emitting text. No telemetry, runtime network client, crash uploader or remote diagnostics service is part of the local shell. See the [Core Local-Data Security Baseline](../security/core-local-data-threat-model.md) for the trust boundaries and validation details.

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

The failure details are recorded in [CI Quality, Security and Supply-Chain Baseline](ci-quality-security.md#incident-analysis-actions-run-49424487980). The Qt architecture input is corrected by the CI-repair follow-up. The provisional `Cargo.lock` still requires regeneration and validation with the pinned Cargo `1.100.1` before any native build or P2 platform result can be claimed.
