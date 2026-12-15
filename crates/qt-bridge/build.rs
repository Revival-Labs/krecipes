// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    cxx_qt_build::CxxQtBuilder::new()
        .file("src/qt_object.rs")
        .build();
}
