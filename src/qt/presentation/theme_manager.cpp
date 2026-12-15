// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "presentation/theme_manager.h"

#include <QApplication>
#include <QColor>
#include <QGuiApplication>
#include <QPalette>
#include <QStyle>
#include <QStyleHints>

namespace krecipes::presentation {

ThemeManager::ThemeManager(QObject *parent)
    : QObject(parent)
{
    connect(QGuiApplication::styleHints(), &QStyleHints::colorSchemeChanged, this,
            [this](Qt::ColorScheme) {
                if (m_themeKey == QStringLiteral("system")) {
                    applySystemPalette();
                }
            });
}

void ThemeManager::apply(const QString &themeKey)
{
    if (themeKey != QStringLiteral("light") && themeKey != QStringLiteral("dark")) {
        m_themeKey = QStringLiteral("system");
        QGuiApplication::styleHints()->unsetColorScheme();
        applySystemPalette();
        return;
    }

    m_themeKey = themeKey;
    if (m_themeKey == QStringLiteral("light")) {
        QGuiApplication::styleHints()->setColorScheme(Qt::ColorScheme::Light);
        applyLightPalette();
    } else {
        QGuiApplication::styleHints()->setColorScheme(Qt::ColorScheme::Dark);
        applyDarkPalette();
    }
}

QString ThemeManager::currentThemeKey() const
{
    return m_themeKey;
}

void ThemeManager::applySystemPalette()
{
    QApplication::setPalette(QApplication::style()->standardPalette());
}

void ThemeManager::applyLightPalette()
{
    QPalette palette;
    palette.setColor(QPalette::Window, QColor(QStringLiteral("#f5f6f8")));
    palette.setColor(QPalette::WindowText, QColor(QStringLiteral("#202124")));
    palette.setColor(QPalette::Base, QColor(QStringLiteral("#ffffff")));
    palette.setColor(QPalette::AlternateBase, QColor(QStringLiteral("#edf0f4")));
    palette.setColor(QPalette::Text, QColor(QStringLiteral("#202124")));
    palette.setColor(QPalette::Button, QColor(QStringLiteral("#e8ebef")));
    palette.setColor(QPalette::ButtonText, QColor(QStringLiteral("#202124")));
    palette.setColor(QPalette::Highlight, QColor(QStringLiteral("#245ea8")));
    palette.setColor(QPalette::HighlightedText, QColor(QStringLiteral("#ffffff")));
    palette.setColor(QPalette::ToolTipBase, QColor(QStringLiteral("#ffffff")));
    palette.setColor(QPalette::ToolTipText, QColor(QStringLiteral("#202124")));
    QApplication::setPalette(palette);
}

void ThemeManager::applyDarkPalette()
{
    QPalette palette;
    palette.setColor(QPalette::Window, QColor(QStringLiteral("#20242a")));
    palette.setColor(QPalette::WindowText, QColor(QStringLiteral("#f1f3f4")));
    palette.setColor(QPalette::Base, QColor(QStringLiteral("#171a1f")));
    palette.setColor(QPalette::AlternateBase, QColor(QStringLiteral("#292f38")));
    palette.setColor(QPalette::Text, QColor(QStringLiteral("#f1f3f4")));
    palette.setColor(QPalette::Button, QColor(QStringLiteral("#303743")));
    palette.setColor(QPalette::ButtonText, QColor(QStringLiteral("#f1f3f4")));
    palette.setColor(QPalette::Highlight, QColor(QStringLiteral("#6aa8ee")));
    palette.setColor(QPalette::HighlightedText, QColor(QStringLiteral("#101820")));
    palette.setColor(QPalette::ToolTipBase, QColor(QStringLiteral("#303743")));
    palette.setColor(QPalette::ToolTipText, QColor(QStringLiteral("#f1f3f4")));
    QApplication::setPalette(palette);
}

} // namespace krecipes::presentation
