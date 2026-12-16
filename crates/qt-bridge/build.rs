// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

fn export_dependency_archive(
    destination_dir: &Path,
    package_name: &str,
    manifest_env: &str,
    destination_stem: &str,
) {
    println!("cargo:rerun-if-env-changed={manifest_env}");
    let manifest_path = env::var_os(manifest_env)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            panic!("{package_name} did not export its CXX-Qt manifest to the build script")
        });
    let dependency_out_dir = manifest_path
        .parent()
        .and_then(Path::parent)
        .expect("unexpected CXX-Qt dependency manifest path")
        .to_path_buf();

    let archives: Vec<PathBuf> = fs::read_dir(&dependency_out_dir)
        .unwrap_or_else(|error| {
            panic!(
                "could not inspect {package_name} build output {}: {error}",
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
        "expected exactly one {package_name} generated native archive in {} (found: {:?})",
        dependency_out_dir.display(),
        archives
    );

    let destination_name = if archives[0].extension().and_then(OsStr::to_str) == Some("lib") {
        format!("{destination_stem}.lib")
    } else {
        format!("lib{destination_stem}.a")
    };
    let destination = destination_dir.join(destination_name);
    fs::copy(&archives[0], &destination).unwrap_or_else(|error| {
        panic!(
            "could not export {package_name} native archive {} to {}: {error}",
            archives[0].display(),
            destination.display()
        )
    });
}

fn main() {
    cxx_qt_build::CxxQtBuilder::new()
        .file("src/qt_object.rs")
        .file("src/recipe_query.rs")
        .build();

    // Corrosion links the Rust static library from CMake, but native static archives
    // produced by dependency build scripts are not exposed as CMake link dependencies.
    // Export both CXX-Qt dependency archives so the final C++ link can resolve the
    // bridge implementations from cxx-qt-lib and cxx-qt.
    println!("cargo:rerun-if-env-changed=CXX_QT_EXPORT_DIR");
    let Some(export_dir) = env::var_os("CXX_QT_EXPORT_DIR").map(PathBuf::from) else {
        // Normal Cargo tests/builds do not have a CMake export directory.
        return;
    };

    let crate_name = env::var("CARGO_PKG_NAME").expect("Cargo package name is unavailable");
    let destination_dir = export_dir.join("crates").join(crate_name);
    fs::create_dir_all(&destination_dir)
        .expect("could not create CXX-Qt export directory for native dependency archives");

    export_dependency_archive(
        &destination_dir,
        "cxx-qt-lib",
        "DEP_CXX_QT_LIB_CXX_QT_MANIFEST_PATH",
        "cxx_qt_lib_native",
    );
    export_dependency_archive(
        &destination_dir,
        "cxx-qt",
        "DEP_CXX_QT_CXX_QT_MANIFEST_PATH",
        "cxx_qt_native",
    );
}
