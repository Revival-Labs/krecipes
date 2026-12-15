# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later

cmake_minimum_required(VERSION 3.31.6)
project(KRecipesModern VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 6.12.1 EXACT REQUIRED COMPONENTS Core Gui Widgets)

if(NOT DEFINED ENV{QMAKE})
    message(FATAL_ERROR "Set QMAKE to the qmake executable from the same Qt 6.12.1 SDK discovered by CMake")
endif()

include(FetchContent)

# Pin the CXX-Qt CMake integration and its Corrosion bootstrap to immutable commits.
# CXX-Qt's own CMake module declares Corrosion by tag; FetchContent keeps the first
# declaration, so the immutable revision below takes precedence.
FetchContent_Declare(
    Corrosion
    GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
    GIT_TAG a1a1aaa057a5da656c06c3d8505b767a4e941709
    GIT_SHALLOW FALSE
)
FetchContent_Declare(
    CxxQtCMake
    GIT_REPOSITORY https://github.com/KDAB/cxx-qt-cmake.git
    GIT_TAG 64e63f560737b3b7f85ef8267c5918e4b8176d5a
    GIT_SHALLOW FALSE
)

# Force the CXX-Qt integration to use the pinned FetchContent Corrosion source,
# rather than an ambient system package that could vary between machines.
set(CMAKE_DISABLE_FIND_PACKAGE_Corrosion TRUE)
FetchContent_MakeAvailable(CxxQtCMake)

# Keep the CXX-Qt export location explicit so the build script can place the
# cxx-qt-lib native archive there for the final C++ link.
set(CXX_QT_EXPORT_DIR "${CMAKE_CURRENT_BINARY_DIR}/cxxqt")

cxx_qt_import_crate(
    MANIFEST_PATH "${CMAKE_CURRENT_SOURCE_DIR}/crates/qt-bridge/Cargo.toml"
    CRATES krecipes_qt_bridge
    LOCKED
    QMAKE "$ENV{QMAKE}"
    QT_MODULES Qt::Core Qt::Gui Qt::Widgets
)

add_executable(krecipes-modern
    src/qt/main.cpp
    src/qt/presentation/preferences_service.cpp
    src/qt/infrastructure/qsettings_preferences_repository.cpp
    src/qt/main_window/main_window.cpp
    src/qt/navigation/navigation_model.cpp
    src/qt/pages/home_page.cpp
    src/qt/pages/library_page.cpp
    src/qt/pages/preferences_page.cpp
    src/qt/presentation/theme_manager.cpp
)

target_include_directories(krecipes-modern PRIVATE src/qt)

# cxx-qt-lib builds its C++ bridge into a separate native archive. Corrosion's
# static Rust target does not expose that transitive archive to the C++ linker.
# The qt-bridge build script copies it into the stable CXX-Qt export directory.
if(MSVC)
    set(CXX_QT_LIB_NATIVE_ARCHIVE
        "${CXX_QT_EXPORT_DIR}/crates/krecipes_qt_bridge/cxx_qt_lib_native.lib"
    )
else()
    set(CXX_QT_LIB_NATIVE_ARCHIVE
        "${CXX_QT_EXPORT_DIR}/crates/krecipes_qt_bridge/libcxx_qt_lib_native.a"
    )
endif()
add_library(cxx_qt_lib_native STATIC IMPORTED GLOBAL)
set_target_properties(cxx_qt_lib_native PROPERTIES
    IMPORTED_LOCATION "${CXX_QT_LIB_NATIVE_ARCHIVE}"
)

# Keep the CXX-Qt native archive before Qt itself in the final link order;
# its object files reference Qt symbols which must be resolved afterwards.
get_target_property(_CXX_QT_BRIDGE_LINK_LIBRARIES
    krecipes_qt_bridge-static INTERFACE_LINK_LIBRARIES
)
if(_CXX_QT_BRIDGE_LINK_LIBRARIES STREQUAL "_CXX_QT_BRIDGE_LINK_LIBRARIES-NOTFOUND")
    set(_CXX_QT_BRIDGE_LINK_LIBRARIES "")
endif()
set_property(TARGET krecipes_qt_bridge-static PROPERTY INTERFACE_LINK_LIBRARIES
    cxx_qt_lib_native
    ${_CXX_QT_BRIDGE_LINK_LIBRARIES}
)

# Ensure Cargo has built the archive copied by crates/qt-bridge/build.rs before
# the native executable's link step is run.
add_dependencies(krecipes-modern cargo-build_krecipes_qt_bridge)

target_link_libraries(krecipes-modern
    PRIVATE
        krecipes_qt_bridge
        Qt6::Widgets
)

target_compile_definitions(krecipes-modern
    PRIVATE KRECIPES_VERSION="${PROJECT_VERSION}"
)

# Apply strict warnings to the independently authored native application target.
# Fetched build-system sources and generated third-party code are not globally promoted
# to -Werror, so project policy cannot be weakened or broken by unrelated vendor code.
if(CMAKE_CXX_COMPILER_ID MATCHES "GNU|Clang")
    target_compile_options(krecipes-modern PRIVATE -Wall -Wextra -Wpedantic)
elseif(CMAKE_CXX_COMPILER_ID STREQUAL "MSVC")
    target_compile_options(krecipes-modern PRIVATE /W4)
endif()
set_property(TARGET krecipes-modern PROPERTY COMPILE_WARNING_AS_ERROR ON)

set_target_properties(krecipes-modern PROPERTIES
    OUTPUT_NAME "krecipes-modern"
)

include(CTest)
if(BUILD_TESTING)
    add_test(
        NAME modern-shell-smoke
        COMMAND krecipes-modern --smoke-test
    )
    set_tests_properties(modern-shell-smoke PROPERTIES
        ENVIRONMENT "QT_QPA_PLATFORM=offscreen"
    )
endif()
