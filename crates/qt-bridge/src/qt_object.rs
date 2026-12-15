// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use cxx_qt_lib::QString;

pub struct StartupContextRust {
    welcome_message: QString,
}

impl Default for StartupContextRust {
    fn default() -> Self {
        let message = krecipes_application::startup_message();
        Self {
            welcome_message: message.as_str().into(),
        }
    }
}

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qproperty(QString, welcome_message, cxx_name = "welcomeMessage")]
        #[namespace = "krecipes::qt_bridge"]
        type StartupContext = super::StartupContextRust;
    }
}
