// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "presentation/preferences_service.h"

namespace krecipes::presentation {

QString themeModeKey(ThemeMode mode)
{
    switch (mode) {
    case ThemeMode::System:
        return QStringLiteral("system");
    case ThemeMode::Light:
        return QStringLiteral("light");
    case ThemeMode::Dark:
        return QStringLiteral("dark");
    }

    return QStringLiteral("system");
}

bool parseThemeMode(const QString &key, ThemeMode *mode)
{
    if (mode == nullptr) {
        return false;
    }

    if (key == QStringLiteral("system")) {
        *mode = ThemeMode::System;
        return true;
    }
    if (key == QStringLiteral("light")) {
        *mode = ThemeMode::Light;
        return true;
    }
    if (key == QStringLiteral("dark")) {
        *mode = ThemeMode::Dark;
        return true;
    }

    return false;
}

PreferencesService::PreferencesService(PreferencesRepository &repository)
    : m_repository(repository)
{
}

bool PreferencesService::load(DesktopPreferences *preferences, QString *error)
{
    if (preferences == nullptr) {
        if (error != nullptr) {
            *error = QStringLiteral("A preferences destination is required.");
        }
        return false;
    }

    StoredDesktopPreferences stored;
    if (!m_repository.load(&stored, error)) {
        *preferences = DesktopPreferences{};
        return false;
    }

    ThemeMode mode = ThemeMode::System;
    if (!parseThemeMode(stored.themeKey, &mode)) {
        *preferences = DesktopPreferences{};
        if (error != nullptr) {
            *error = QStringLiteral("The saved theme value is invalid. The system theme will be used.");
        }
        return false;
    }

    preferences->theme = mode;
    preferences->windowGeometry = stored.windowGeometry;
    if (error != nullptr) {
        error->clear();
    }
    return true;
}

bool PreferencesService::save(const DesktopPreferences &preferences, QString *error)
{
    StoredDesktopPreferences stored;
    stored.themeKey = themeModeKey(preferences.theme);
    stored.windowGeometry = preferences.windowGeometry;
    return m_repository.save(stored, error);
}

} // namespace krecipes::presentation
