// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QString>

namespace krecipes::infrastructure {

class ApplicationPaths final {
public:
    static QString dataDirectory();
    static QString configurationDirectory();
    static QString cacheDirectory();

    static bool ensurePrivateDirectory(const QString &path, QString *error = nullptr);
    static bool initialize(QString *error = nullptr);
    static bool verifyPrivateDirectories(QString *error = nullptr);
};

} // namespace krecipes::infrastructure
