// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Once;

use cxx_qt_lib::QString;

fn install_privacy_safe_panic_hook() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        std::panic::set_hook(Box::new(|_| {}));
    });
}

pub struct StartupContextRust {
    welcome_message: QString,
}

impl Default for StartupContextRust {
    fn default() -> Self {
        install_privacy_safe_panic_hook();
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
