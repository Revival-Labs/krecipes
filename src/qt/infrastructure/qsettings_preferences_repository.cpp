// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/qsettings_preferences_repository.h"

#include <QDir>
#include <QFileInfo>
#include <QSettings>
#include <QStandardPaths>

namespace krecipes::infrastructure {
namespace {

QString defaultSettingsFilePath()
{
#ifdef Q_OS_LINUX
    const QString configRoot = QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation);
    const QString applicationDirectory = QDir(configRoot).filePath(QStringLiteral("krecipes"));
#else
    const QString applicationDirectory = QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation);
#endif
    if (applicationDirectory.isEmpty()) {
        return {};
    }
    return QDir(applicationDirectory).filePath(QStringLiteral("preferences.ini"));
}

QString settingsError(QSettings::Status status)
{
    switch (status) {
    case QSettings::NoError:
        return {};
    case QSettings::AccessError:
        return QStringLiteral("The preferences file could not be accessed.");
    case QSettings::FormatError:
        return QStringLiteral("The preferences file has an invalid format.");
    }
    return QStringLiteral("The preferences file could not be read or written.");
}

bool ensureSettingsDirectory(const QString &filePath, QString *error)
{
    if (filePath.isEmpty()) {
        if (error != nullptr) {
            *error = QStringLiteral("The operating system did not provide an application configuration directory.");
        }
        return false;
    }
    const QString directory = QFileInfo(filePath).absolutePath();
    if (QDir().mkpath(directory)) {
        return true;
    }
    if (error != nullptr) {
        *error = QStringLiteral("The application configuration directory could not be created.");
    }
    return false;
}

} // namespace

QSettingsPreferencesRepository::QSettingsPreferencesRepository(const QString &filePath)
    : m_filePath(filePath.isEmpty() ? defaultSettingsFilePath() : filePath)
{
}

bool QSettingsPreferencesRepository::load(presentation::StoredDesktopPreferences *preferences, QString *error)
{
    if (preferences == nullptr) {
        if (error != nullptr) {
            *error = QStringLiteral("A preferences destination is required.");
        }
        return false;
    }

    if (!ensureSettingsDirectory(m_filePath, error)) {
        return false;
    }

    QSettings settings(m_filePath, QSettings::IniFormat);
    preferences->themeKey = settings.value(QStringLiteral("appearance/theme"), QStringLiteral("system")).toString();
    preferences->windowGeometry = settings.value(QStringLiteral("window/geometry")).toByteArray();
    if (settings.status() != QSettings::NoError) {
        if (error != nullptr) {
            *error = settingsError(settings.status());
        }
        return false;
    }

    if (error != nullptr) {
        error->clear();
    }
    return true;
}

bool QSettingsPreferencesRepository::save(const presentation::StoredDesktopPreferences &preferences, QString *error)
{
    if (!ensureSettingsDirectory(m_filePath, error)) {
        return false;
    }

    QSettings settings(m_filePath, QSettings::IniFormat);
    settings.setAtomicSyncRequired(true);
    settings.setValue(QStringLiteral("appearance/theme"), preferences.themeKey);
    settings.setValue(QStringLiteral("window/geometry"), preferences.windowGeometry);
    settings.sync();

    if (settings.status() != QSettings::NoError) {
        if (error != nullptr) {
            *error = settingsError(settings.status());
        }
        return false;
    }

    if (error != nullptr) {
        error->clear();
    }
    return true;
}

QString QSettingsPreferencesRepository::filePath() const
{
    return m_filePath;
}

} // namespace krecipes::infrastructure
