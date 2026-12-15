// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/preferences_page.h"

#include <QComboBox>
#include <QFormLayout>
#include <QFont>
#include <QLabel>
#include <QPushButton>
#include <QVBoxLayout>

namespace krecipes::pages {

PreferencesPage::PreferencesPage(QWidget *parent)
    : QWidget(parent)
{
    auto *layout = new QVBoxLayout(this);
    layout->setContentsMargins(28, 28, 28, 28);
    layout->setSpacing(18);

    auto *title = new QLabel(tr("Preferences"), this);
    title->setObjectName(QStringLiteral("pageTitle"));
    title->setAccessibleName(title->text());
    QFont titleFont = title->font();
    titleFont.setPointSize(titleFont.pointSize() + 6);
    titleFont.setBold(true);
    title->setFont(titleFont);

    auto *description = new QLabel(
        tr("Personalize the desktop shell. These settings contain presentation preferences only."), this);
    description->setWordWrap(true);

    auto *form = new QFormLayout();
    m_themeCombo = new QComboBox(this);
    m_themeCombo->setObjectName(QStringLiteral("themePreferenceCombo"));
    m_themeCombo->setAccessibleName(tr("Application theme"));
    m_themeCombo->setAccessibleDescription(tr("Choose the system, light or dark appearance."));
    m_themeCombo->addItem(tr("System"), QStringLiteral("system"));
    m_themeCombo->addItem(tr("Light"), QStringLiteral("light"));
    m_themeCombo->addItem(tr("Dark"), QStringLiteral("dark"));
    form->addRow(tr("Theme:"), m_themeCombo);

    auto *saveButton = new QPushButton(tr("Save preferences"), this);
    saveButton->setObjectName(QStringLiteral("savePreferencesButton"));
    saveButton->setAccessibleName(saveButton->text());
    connect(saveButton, &QPushButton::clicked, this, [this]() {
        emit saveRequested(selectedThemeKey());
    });

    m_statusLabel = new QLabel(this);
    m_statusLabel->setObjectName(QStringLiteral("preferencesStatus"));
    m_statusLabel->setWordWrap(true);
    m_statusLabel->setAccessibleName(tr("Preferences save status"));

    layout->addWidget(title);
    layout->addWidget(description);
    layout->addLayout(form);
    layout->addWidget(saveButton, 0, Qt::AlignLeft);
    layout->addWidget(m_statusLabel);
    layout->addStretch(1);
}

void PreferencesPage::setThemeSelection(const QString &themeKey)
{
    const int index = m_themeCombo->findData(themeKey);
    m_themeCombo->setCurrentIndex(index >= 0 ? index : 0);
}

QString PreferencesPage::selectedThemeKey() const
{
    return m_themeCombo->currentData().toString();
}

void PreferencesPage::setStatusMessage(const QString &message, bool isError)
{
    m_statusLabel->setText(message);
    m_statusLabel->setProperty("error", isError);
    m_statusLabel->setAccessibleDescription(message);
}

} // namespace krecipes::pages
