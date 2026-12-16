// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include "presentation/preferences_service.h"

#include <QMainWindow>
#include <QString>
#include <memory>

class QListView;
class QStackedWidget;
class QCloseEvent;

namespace krecipes::navigation {
class NavigationModel;
}
namespace krecipes::pages {
class PreferencesPage;
}
namespace krecipes::presentation {
class ThemeManager;
}

namespace krecipes::ui {

class MainWindow final : public QMainWindow {
    Q_OBJECT

public:
    MainWindow(const QString &startupMessage,
               presentation::PreferencesService &preferencesService,
               const presentation::DesktopPreferences &preferences,
               std::shared_ptr<pages::RecipeQueryService> recipeQueryService,
               const QString &startupWarning = QString(),
               QWidget *parent = nullptr);

    bool runSmokeTests();

protected:
    void closeEvent(QCloseEvent *event) override;

private:
    void selectPage(int row);
    void saveThemePreference(const QString &themeKey);
    void reportFailure(const QString &message);

    presentation::PreferencesService &m_preferencesService;
    std::shared_ptr<pages::RecipeQueryService> m_recipeQueryService;
    presentation::DesktopPreferences m_preferences;
    navigation::NavigationModel *m_navigationModel = nullptr;
    QListView *m_navigationView = nullptr;
    QStackedWidget *m_pages = nullptr;
    pages::PreferencesPage *m_preferencesPage = nullptr;
    presentation::ThemeManager *m_themeManager = nullptr;
    QString m_startupWarning;
};

} // namespace krecipes::ui
