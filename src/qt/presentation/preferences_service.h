// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QByteArray>
#include <QString>

namespace krecipes::presentation {

enum class ThemeMode {
    System,
    Light,
    Dark,
};

struct DesktopPreferences {
    ThemeMode theme = ThemeMode::System;
    QByteArray windowGeometry;
};

struct StoredDesktopPreferences {
    QString themeKey = QStringLiteral("system");
    QByteArray windowGeometry;
};

QString themeModeKey(ThemeMode mode);
bool parseThemeMode(const QString &key, ThemeMode *mode);

// The desktop shell owns presentation preferences only. Recipe/domain data never
// enters this service or its repository contract.
class PreferencesRepository {
public:
    virtual ~PreferencesRepository() = default;
    virtual bool load(StoredDesktopPreferences *preferences, QString *error) = 0;
    virtual bool save(const StoredDesktopPreferences &preferences, QString *error) = 0;
};

class PreferencesService final {
public:
    explicit PreferencesService(PreferencesRepository &repository);

    bool load(DesktopPreferences *preferences, QString *error = nullptr);
    bool save(const DesktopPreferences &preferences, QString *error = nullptr);

private:
    PreferencesRepository &m_repository;
};

} // namespace krecipes::presentation
