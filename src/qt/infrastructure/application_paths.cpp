// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/application_paths.h"

#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QFileInfo>
#include <QStandardPaths>
#include <QStringList>

namespace krecipes::infrastructure {
namespace {

QString linuxApplicationDirectory(QStandardPaths::StandardLocation location)
{
    const QString root = QStandardPaths::writableLocation(location);
    if (root.isEmpty()) {
        return {};
    }
    return QDir(root).filePath(QStringLiteral("krecipes"));
}

QString directoryError()
{
    return QStringLiteral("A private application data directory could not be prepared.");
}

bool directoryHasPrivatePermissions(const QString &path)
{
    const QFileInfo info(path);
    if (info.isSymLink() || !info.isDir()) {
        return false;
    }

#ifdef Q_OS_UNIX
    const QFileDevice::Permissions permissions = info.permissions();
    const QFileDevice::Permissions forbidden =
        QFileDevice::ReadGroup | QFileDevice::WriteGroup | QFileDevice::ExeGroup |
        QFileDevice::ReadOther | QFileDevice::WriteOther | QFileDevice::ExeOther;
    return permissions.testFlag(QFileDevice::ReadOwner) &&
           permissions.testFlag(QFileDevice::WriteOwner) &&
           permissions.testFlag(QFileDevice::ExeOwner) &&
           !permissions.testAnyFlags(forbidden);
#else
    // Windows locations are application-specific, per-user QStandardPaths locations.
    // Qt's QFile permission API does not verify or edit Windows NTFS ACLs.
    return true;
#endif
}

} // namespace

QString ApplicationPaths::dataDirectory()
{
#ifdef Q_OS_LINUX
    return linuxApplicationDirectory(QStandardPaths::GenericDataLocation);
#else
    return QStandardPaths::writableLocation(QStandardPaths::AppDataLocation);
#endif
}

QString ApplicationPaths::configurationDirectory()
{
#ifdef Q_OS_LINUX
    return linuxApplicationDirectory(QStandardPaths::GenericConfigLocation);
#else
    return QStandardPaths::writableLocation(QStandardPaths::AppConfigLocation);
#endif
}

QString ApplicationPaths::cacheDirectory()
{
#ifdef Q_OS_LINUX
    return linuxApplicationDirectory(QStandardPaths::GenericCacheLocation);
#else
    return QStandardPaths::writableLocation(QStandardPaths::CacheLocation);
#endif
}

bool ApplicationPaths::ensurePrivateDirectory(const QString &path, QString *error)
{
    if (path.isEmpty() || !QDir().mkpath(path)) {
        if (error != nullptr) {
            *error = directoryError();
        }
        return false;
    }

    const QFileInfo info(path);
    if (info.isSymLink() || !info.isDir()) {
        if (error != nullptr) {
            *error = directoryError();
        }
        return false;
    }

#ifdef Q_OS_UNIX
    const QFileDevice::Permissions ownerOnly =
        QFileDevice::ReadOwner | QFileDevice::WriteOwner | QFileDevice::ExeOwner;
    if (!QFile::setPermissions(path, ownerOnly) || !directoryHasPrivatePermissions(path)) {
        if (error != nullptr) {
            *error = directoryError();
        }
        return false;
    }
#endif

    if (error != nullptr) {
        error->clear();
    }
    return true;
}

bool ApplicationPaths::initialize(QString *error)
{
    const QStringList directories = {dataDirectory(), configurationDirectory(), cacheDirectory()};
    for (const QString &directory : directories) {
        if (!ensurePrivateDirectory(directory, error)) {
            return false;
        }
    }
    return verifyPrivateDirectories(error);
}

bool ApplicationPaths::verifyPrivateDirectories(QString *error)
{
    const QStringList directories = {dataDirectory(), configurationDirectory(), cacheDirectory()};
    for (const QString &directory : directories) {
        if (!directoryHasPrivatePermissions(directory)) {
            if (error != nullptr) {
                *error = directoryError();
            }
            return false;
        }
    }
    if (error != nullptr) {
        error->clear();
    }
    return true;
}

} // namespace krecipes::infrastructure
