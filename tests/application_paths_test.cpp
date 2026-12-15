// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/application_paths.h"

#include <QFileDevice>
#include <QFileInfo>
#include <QTemporaryDir>

#include <filesystem>

int main()
{
    QTemporaryDir temporary;
    if (!temporary.isValid()) {
        return 1;
    }

    const QString privatePath = temporary.filePath(QStringLiteral("private-data"));
    QString error;
    if (!krecipes::infrastructure::ApplicationPaths::ensurePrivateDirectory(privatePath, &error)) {
        return 2;
    }

    const QFileInfo directory(privatePath);
    if (directory.isSymLink() || !directory.isDir()) {
        return 3;
    }

#ifdef Q_OS_UNIX
    const QFileDevice::Permissions forbidden =
        QFileDevice::ReadGroup | QFileDevice::WriteGroup | QFileDevice::ExeGroup |
        QFileDevice::ReadOther | QFileDevice::WriteOther | QFileDevice::ExeOther;
    const QFileDevice::Permissions permissions = directory.permissions();
    if (!permissions.testFlag(QFileDevice::ReadOwner) ||
        !permissions.testFlag(QFileDevice::WriteOwner) ||
        !permissions.testFlag(QFileDevice::ExeOwner) || permissions.testAnyFlags(forbidden)) {
        return 4;
    }

    const std::filesystem::path linkPath =
        std::filesystem::path(temporary.path().toStdString()) / "linked-data";
    std::error_code linkError;
    std::filesystem::create_directory_symlink(
        std::filesystem::path(privatePath.toStdString()), linkPath, linkError);
    if (linkError || krecipes::infrastructure::ApplicationPaths::ensurePrivateDirectory(
                         QString::fromStdString(linkPath.string()), &error)) {
        return 5;
    }
#endif

    return 0;
}
