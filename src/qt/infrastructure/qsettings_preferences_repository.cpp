// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/qsettings_preferences_repository.h"
#include "infrastructure/application_paths.h"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QSettings>
#include <QStandardPaths>

namespace krecipes::infrastructure {
namespace {

QString defaultSettingsFilePath()
{
    const QString applicationDirectory = ApplicationPaths::configurationDirectory();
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

bool prepareSettingsFile(const QString &filePath, QString *error)
{
    const QFileInfo info(filePath);
    if (info.isSymLink() || (info.exists() && !info.isFile())) {
        if (error != nullptr) {
            *error = QStringLiteral("The preferences file is not a regular application file.");
        }
        return false;
    }

#ifdef Q_OS_UNIX
    const QFileDevice::Permissions ownerOnly = QFileDevice::ReadOwner | QFileDevice::WriteOwner;
    if (!info.exists()) {
        // Create the file before QSettings opens it so the initial file is not
        // briefly created with a broader process-umask-dependent mode.
        QFile file(filePath);
        if (!file.open(QIODevice::WriteOnly | QIODevice::NewOnly)) {
            if (error != nullptr) {
                *error = QStringLiteral("The preferences file could not be created privately.");
            }
            return false;
        }
        if (!file.setPermissions(ownerOnly)) {
            file.remove();
            if (error != nullptr) {
                *error = QStringLiteral("The preferences file could not be created privately.");
            }
            return false;
        }
        file.close();
    }

    const QFileInfo current(filePath);
    const QFileDevice::Permissions forbidden =
        QFileDevice::ReadGroup | QFileDevice::WriteGroup | QFileDevice::ExeGroup |
        QFileDevice::ReadOther | QFileDevice::WriteOther | QFileDevice::ExeOther;
    if (current.isSymLink() || !current.isFile() || !QFile::setPermissions(filePath, ownerOnly)) {
        if (error != nullptr) {
            *error = QStringLiteral("The preferences file permissions could not be restricted.");
        }
        return false;
    }
    const QFileDevice::Permissions actual = QFileInfo(filePath).permissions();
    if (!actual.testFlag(QFileDevice::ReadOwner) ||
        !actual.testFlag(QFileDevice::WriteOwner) || actual.testAnyFlags(forbidden)) {
        if (error != nullptr) {
            *error = QStringLiteral("The preferences file permissions could not be restricted.");
        }
        return false;
    }
#endif
    return true;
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
    return ApplicationPaths::ensurePrivateDirectory(directory, error);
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

    if (!prepareSettingsFile(m_filePath, error)) {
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

    if (!prepareSettingsFile(m_filePath, error)) {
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

    if (!prepareSettingsFile(m_filePath, error)) {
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
