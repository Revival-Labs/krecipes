// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

fn main() {
    cxx_qt_build::CxxQtBuilder::new()
        .file("src/qt_object.rs")
        .build();

    // Corrosion links the Rust static library from CMake, but native static archives
    // created by transitive Cargo build scripts are not part of that archive. Export
    // cxx-qt-lib's generated C++ archive next to the CXX-Qt crate outputs so CMake can
    // link it after krecipes_qt_bridge.
    println!("cargo:rerun-if-env-changed=CXX_QT_EXPORT_DIR");
    let Some(export_dir) = env::var_os("CXX_QT_EXPORT_DIR").map(PathBuf::from) else {
        // Normal Cargo tests/builds do not have a CMake export directory.
        return;
    };

    const DEP_MANIFEST: &str = "DEP_CXX_QT_LIB_CXX_QT_MANIFEST_PATH";
    println!("cargo:rerun-if-env-changed={DEP_MANIFEST}");
    let manifest_path = env::var_os(DEP_MANIFEST)
        .map(PathBuf::from)
        .expect("cxx-qt-lib did not export its CXX-Qt manifest to the build script");
    let dependency_out_dir = manifest_path
        .parent()
        .and_then(Path::parent)
        .expect("unexpected cxx-qt-lib manifest path")
        .to_path_buf();

    let archives: Vec<PathBuf> = fs::read_dir(&dependency_out_dir)
        .unwrap_or_else(|error| {
            panic!(
                "could not inspect cxx-qt-lib build output {}: {error}",
                dependency_out_dir.display()
            )
        })
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(OsStr::to_str)
                .is_some_and(|name| name.contains("cxxqt"))
                && matches!(path.extension().and_then(OsStr::to_str), Some("a" | "lib"))
        })
        .collect();

    assert_eq!(
        archives.len(),
        1,
        "expected exactly one cxx-qt-lib generated native archive in {} (found: {:?})",
        dependency_out_dir.display(),
        archives
    );

    let crate_name = env::var("CARGO_PKG_NAME").expect("Cargo package name is unavailable");
    let destination_dir = export_dir.join("crates").join(crate_name);
    fs::create_dir_all(&destination_dir)
        .expect("could not create CXX-Qt export directory for the native dependency archive");

    let destination_name = if archives[0].extension().and_then(OsStr::to_str) == Some("lib") {
        "cxx_qt_lib_native.lib"
    } else {
        "libcxx_qt_lib_native.a"
    };
    let destination = destination_dir.join(destination_name);
    fs::copy(&archives[0], &destination).unwrap_or_else(|error| {
        panic!(
            "could not export cxx-qt-lib native archive {} to {}: {error}",
            archives[0].display(),
            destination.display()
        )
    });
}
