// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include <krecipes_qt_bridge/src/qt_object.cxxqt.h>

#include "infrastructure/qsettings_preferences_repository.h"
#include "main_window/main_window.h"

#include <QApplication>
#include <QCoreApplication>
#include <QStandardPaths>

int main(int argc, char *argv[])
{
    QApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("Revival Labs"));
    QCoreApplication::setApplicationName(QStringLiteral("KRecipes Modern"));
    QCoreApplication::setApplicationVersion(QStringLiteral(KRECIPES_VERSION));

    const bool smokeTest = app.arguments().contains(QStringLiteral("--smoke-test"));
    if (smokeTest) {
        QStandardPaths::setTestModeEnabled(true);
    }

    krecipes::qt_bridge::StartupContext startup_context;

    krecipes::infrastructure::QSettingsPreferencesRepository preferencesRepository;
    krecipes::presentation::PreferencesService preferencesService(preferencesRepository);
    krecipes::presentation::DesktopPreferences preferences;
    QString startupWarning;
    if (!preferencesService.load(&preferences, &startupWarning)) {
        // Invalid or unavailable preferences are non-fatal; the service supplies safe defaults.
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
