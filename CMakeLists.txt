# SPDX-FileCopyrightText: 2026 Revival Labs
# SPDX-License-Identifier: GPL-3.0-or-later

cmake_minimum_required(VERSION 3.31.12)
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
