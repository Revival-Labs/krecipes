// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include <krecipes_qt_bridge/src/qt_object.cxxqt.h>

#include "infrastructure/application_paths.h"
#include "infrastructure/privacy_log.h"
#include "pages/recipe_query_service.h"

#include "infrastructure/qsettings_preferences_repository.h"
#include "main_window/main_window.h"

#include <QApplication>
#include <QCoreApplication>
#include <QMessageBox>
#include <QStandardPaths>
#include <exception>
#include <memory>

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

    std::shared_ptr<krecipes::pages::RecipeQueryService> recipeQueryService;
    try {
        recipeQueryService = std::make_shared<krecipes::pages::RecipeQueryService>(
            krecipes::infrastructure::ApplicationPaths::dataDirectory());
    } catch (const std::exception &) {
        QMessageBox::critical(nullptr, QStringLiteral("KRecipes Modern"),
            QObject::tr("The local recipe collection could not be opened or migrated."));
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
                                    recipeQueryService,
                                    startupWarning);

    if (smokeTest) {
        return window.runSmokeTests() ? 0 : 1;
    }

    window.show();
    return app.exec();
}
