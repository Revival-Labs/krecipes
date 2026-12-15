// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include <krecipes_qt_bridge/src/qt_object.cxxqt.h>

#include "infrastructure/application_paths.h"
#include "infrastructure/privacy_log.h"

#include "infrastructure/qsettings_preferences_repository.h"
#include "main_window/main_window.h"

#include <QApplication>
#include <QCoreApplication>
#include <QMessageBox>
#include <QStandardPaths>

int main(int argc, char *argv[])
{
    krecipes::infrastructure::installPrivacySafeQtMessageHandler();
    QApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("Revival Labs"));
    QCoreApplication::setApplicationName(QStringLiteral("KRecipes Modern"));
    QCoreApplication::setApplicationVersion(QStringLiteral(KRECIPES_VERSION));

    const bool smokeTest = app.arguments().contains(QStringLiteral("--smoke-test"));
    if (smokeTest) {
        QStandardPaths::setTestModeEnabled(true);
    }

    QString startupWarning;
    if (!krecipes::infrastructure::ApplicationPaths::initialize(&startupWarning)) {
        QMessageBox::critical(nullptr, QStringLiteral("KRecipes Modern"), startupWarning);
        return 1;
    }

    krecipes::qt_bridge::StartupContext startup_context;

    krecipes::infrastructure::QSettingsPreferencesRepository preferencesRepository;
    krecipes::presentation::PreferencesService preferencesService(preferencesRepository);
    krecipes::presentation::DesktopPreferences preferences;
    QString preferencesWarning;
    if (!preferencesService.load(&preferences, &preferencesWarning)) {
        // Invalid or unavailable preferences are non-fatal; the service supplies safe defaults.
        if (startupWarning.isEmpty()) {
            startupWarning = preferencesWarning;
        }
    }

    krecipes::ui::MainWindow window(startup_context.getWelcomeMessage(),
                                    preferencesService,
                                    preferences,
                                    startupWarning);

    if (smokeTest) {
        return window.runSmokeTests() ? 0 : 1;
    }

    window.show();
    return app.exec();
}
