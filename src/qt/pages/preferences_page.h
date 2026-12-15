// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QString>
#include <QWidget>

class QComboBox;
class QLabel;

namespace krecipes::pages {

class PreferencesPage final : public QWidget {
    Q_OBJECT

public:
    explicit PreferencesPage(QWidget *parent = nullptr);

    void setThemeSelection(const QString &themeKey);
    QString selectedThemeKey() const;
    void setStatusMessage(const QString &message, bool isError = false);

signals:
    void saveRequested(const QString &themeKey);

private:
    QComboBox *m_themeCombo = nullptr;
    QLabel *m_statusLabel = nullptr;
};

} // namespace krecipes::pages
