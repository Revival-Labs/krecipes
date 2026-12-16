// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "main_window/main_window.h"
#include "infrastructure/application_paths.h"

#include "navigation/navigation_model.h"
#include "pages/home_page.h"
#include "pages/library_page.h"
#include "pages/preferences_page.h"
#include "pages/recipe_query_service.h"
#include "presentation/theme_manager.h"

#include <QAction>
#include <QComboBox>
#include <QFont>
#include <QStringList>
#include <QApplication>
#include <QCloseEvent>
#include <QDir>
#include <QFileDevice>
#include <QFileInfo>
#include <QItemSelectionModel>
#include <QKeySequence>
#include <QLabel>
#include <QListView>
#include <QMenu>
#include <QMenuBar>
#include <QPushButton>
#include <QSplitter>
#include <QStackedWidget>
#include <QStatusBar>
#include <QVBoxLayout>
#include <utility>

namespace krecipes::ui {

MainWindow::MainWindow(const QString &startupMessage,
                       presentation::PreferencesService &preferencesService,
                       const presentation::DesktopPreferences &preferences,
                       std::shared_ptr<pages::RecipeQueryService> recipeQueryService,
                       const QString &startupWarning,
                       QWidget *parent)
    : QMainWindow(parent)
    , m_preferencesService(preferencesService)
    , m_recipeQueryService(std::move(recipeQueryService))
    , m_preferences(preferences)
    , m_startupWarning(startupWarning)
{
    setWindowTitle(tr("KRecipes Modern"));
    setMinimumSize(1024, 768);
    resize(1240, 820);
    if (!m_preferences.windowGeometry.isEmpty()) {
        restoreGeometry(m_preferences.windowGeometry);
    }

    m_themeManager = new presentation::ThemeManager(this);
    m_themeManager->apply(presentation::themeModeKey(m_preferences.theme));

    m_navigationModel = new navigation::NavigationModel(this);
    m_navigationView = new QListView(this);
    m_navigationView->setObjectName(QStringLiteral("primaryNavigation"));
    m_navigationView->setModel(m_navigationModel);
    m_navigationView->setAccessibleName(tr("Primary navigation"));
    m_navigationView->setAccessibleDescription(tr("Use the arrow keys to change application sections."));
    m_navigationView->setSelectionMode(QAbstractItemView::SingleSelection);
    m_navigationView->setSelectionBehavior(QAbstractItemView::SelectRows);
    m_navigationView->setEditTriggers(QAbstractItemView::NoEditTriggers);
    m_navigationView->setTabKeyNavigation(true);
    m_navigationView->setFocusPolicy(Qt::StrongFocus);
    m_navigationView->setUniformItemSizes(true);
    m_navigationView->setMinimumWidth(184);
    m_navigationView->setMaximumWidth(260);

    auto *navigationPanel = new QWidget(this);
    auto *navigationLayout = new QVBoxLayout(navigationPanel);
    navigationLayout->setContentsMargins(12, 18, 12, 12);
    navigationLayout->setSpacing(14);
    auto *brand = new QLabel(tr("KRecipes Modern"), navigationPanel);
    QFont brandFont = brand->font();
    brandFont.setBold(true);
    brandFont.setPointSize(brandFont.pointSize() + 1);
    brand->setFont(brandFont);
    navigationLayout->addWidget(brand);
    navigationLayout->addWidget(m_navigationView, 1);
    navigationPanel->setMinimumWidth(208);
    navigationPanel->setMaximumWidth(284);

    m_pages = new QStackedWidget(this);
    m_pages->setObjectName(QStringLiteral("mainPageStack"));
    m_pages->addWidget(new pages::HomePage(startupMessage, m_pages));
    m_pages->addWidget(new pages::LibraryPage(m_recipeQueryService, m_pages));
    m_preferencesPage = new pages::PreferencesPage(m_pages);
    m_preferencesPage->setThemeSelection(presentation::themeModeKey(m_preferences.theme));
    m_pages->addWidget(m_preferencesPage);

    auto *splitter = new QSplitter(Qt::Horizontal, this);
    splitter->setChildrenCollapsible(false);
    splitter->addWidget(navigationPanel);
    splitter->addWidget(m_pages);
    splitter->setStretchFactor(0, 0);
    splitter->setStretchFactor(1, 1);
    splitter->setSizes({224, 1016});
    setCentralWidget(splitter);

    connect(m_navigationView->selectionModel(), &QItemSelectionModel::currentChanged,
            this, [this](const QModelIndex &current, const QModelIndex &) {
                if (current.isValid()) {
                    m_pages->setCurrentIndex(current.row());
                }
            });
    connect(m_preferencesPage, &pages::PreferencesPage::saveRequested,
            this, &MainWindow::saveThemePreference);

    auto *fileMenu = menuBar()->addMenu(tr("&File"));
    auto *quitAction = fileMenu->addAction(tr("&Quit"));
    quitAction->setShortcut(QKeySequence::Quit);
    connect(quitAction, &QAction::triggered, qApp, &QApplication::quit);

    auto *viewMenu = menuBar()->addMenu(tr("&View"));
    const auto addNavigationAction = [this, viewMenu](const QString &title,
                                                       const QKeySequence &shortcut,
                                                       int row) {
        auto *action = viewMenu->addAction(title);
        action->setShortcut(shortcut);
        connect(action, &QAction::triggered, this, [this, row]() { selectPage(row); });
    };
    addNavigationAction(tr("Home"), QKeySequence(Qt::CTRL | Qt::Key_1), 0);
    addNavigationAction(tr("Library"), QKeySequence(Qt::CTRL | Qt::Key_2), 1);
    addNavigationAction(tr("Preferences"), QKeySequence(Qt::CTRL | Qt::Key_Comma), 2);

    statusBar()->showMessage(tr("Ready. Local recipe collection is available."));
    if (!m_startupWarning.isEmpty()) {
        reportFailure(m_startupWarning);
    }
    selectPage(0);
}

void MainWindow::selectPage(int row)
{
    if (row < 0 || row >= m_navigationModel->rowCount()) {
        return;
    }
    m_navigationView->setCurrentIndex(m_navigationModel->index(row, 0));
    m_pages->setCurrentIndex(row);
}

void MainWindow::saveThemePreference(const QString &themeKey)
{
    presentation::ThemeMode mode = presentation::ThemeMode::System;
    if (!presentation::parseThemeMode(themeKey, &mode)) {
        reportFailure(tr("The selected theme is not supported."));
        return;
    }

    presentation::DesktopPreferences updated = m_preferences;
    updated.theme = mode;
    QString error;
    if (!m_preferencesService.save(updated, &error)) {
        m_preferencesPage->setStatusMessage(tr("Could not save preferences: %1").arg(error), true);
        reportFailure(tr("Preferences could not be saved."));
        return;
    }

    m_preferences = updated;
    m_themeManager->apply(themeKey);
    m_preferencesPage->setStatusMessage(tr("Preferences saved."));
    statusBar()->showMessage(tr("Theme updated."), 5000);
}

void MainWindow::reportFailure(const QString &message)
{
    statusBar()->showMessage(message);
}

bool MainWindow::runSmokeTests()
{
    if (!infrastructure::ApplicationPaths::verifyPrivateDirectories()) {
        return false;
    }

    show();
    QApplication::processEvents();
    if (!isVisible() || m_navigationModel->rowCount() != 3 || m_pages->count() != 3) {
        return false;
    }

    for (int row = 0; row < m_navigationModel->rowCount(); ++row) {
        selectPage(row);
        if (m_pages->currentIndex() != row) {
            return false;
        }
    }

    auto *themeCombo = m_preferencesPage->findChild<QComboBox *>(QStringLiteral("themePreferenceCombo"));
    auto *saveButton = m_preferencesPage->findChild<QPushButton *>(QStringLiteral("savePreferencesButton"));
    if (themeCombo == nullptr || saveButton == nullptr) {
        return false;
    }

    const QStringList themeKeys = {
        QStringLiteral("light"),
        QStringLiteral("dark"),
        QStringLiteral("system"),
    };
    for (const QString &key : themeKeys) {
        const int index = themeCombo->findData(key);
        if (index < 0) {
            return false;
        }
        themeCombo->setCurrentIndex(index);
        saveButton->click();
        if (m_themeManager->currentThemeKey() != key) {
            return false;
        }

        presentation::DesktopPreferences reloaded;
        QString error;
        if (!m_preferencesService.load(&reloaded, &error)
            || presentation::themeModeKey(reloaded.theme) != key) {
            return false;
        }
    }

    resize(1100, 760);
    close();
    presentation::DesktopPreferences afterClose;
    QString error;
    if (!m_preferencesService.load(&afterClose, &error) || afterClose.windowGeometry.isEmpty()) {
        return false;
    }

#ifdef Q_OS_UNIX
    const QFileInfo preferencesFile(
        QDir(infrastructure::ApplicationPaths::configurationDirectory())
            .filePath(QStringLiteral("preferences.ini")));
    const QFileDevice::Permissions forbidden =
        QFileDevice::ReadGroup | QFileDevice::WriteGroup | QFileDevice::ExeGroup |
        QFileDevice::ReadOther | QFileDevice::WriteOther | QFileDevice::ExeOther;
    const QFileDevice::Permissions permissions = preferencesFile.permissions();
    if (!preferencesFile.isFile() || preferencesFile.isSymLink() ||
        !permissions.testFlag(QFileDevice::ReadOwner) ||
        !permissions.testFlag(QFileDevice::WriteOwner) || permissions.testAnyFlags(forbidden)) {
        return false;
    }
#endif

    return true;
}

void MainWindow::closeEvent(QCloseEvent *event)
{
    m_preferences.windowGeometry = saveGeometry();
    // The preference store contains only optional presentation state. Never log
    // storage errors here because OS diagnostics may contain local file paths.
    (void)m_preferencesService.save(m_preferences);
    QMainWindow::closeEvent(event);
}

} // namespace krecipes::ui
