// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QObject>
#include <QString>

namespace krecipes::presentation {

class ThemeManager final : public QObject {
    Q_OBJECT

public:
    explicit ThemeManager(QObject *parent = nullptr);

    void apply(const QString &themeKey);
    QString currentThemeKey() const;

private:
    void applySystemPalette();
    void applyLightPalette();
    void applyDarkPalette();

    QString m_themeKey = QStringLiteral("system");
};

} // namespace krecipes::presentation
