// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/home_page.h"

#include <QFont>
#include <QLabel>
#include <QVBoxLayout>

namespace krecipes::pages {

HomePage::HomePage(const QString &startupMessage, QWidget *parent)
    : QWidget(parent)
{
    auto *layout = new QVBoxLayout(this);
    layout->setContentsMargins(28, 28, 28, 28);
    layout->setSpacing(14);

    auto *title = new QLabel(tr("Welcome to KRecipes Modern"), this);
    title->setObjectName(QStringLiteral("pageTitle"));
    title->setAccessibleName(title->text());
    QFont titleFont = title->font();
    titleFont.setPointSize(titleFont.pointSize() + 6);
    titleFont.setBold(true);
    title->setFont(titleFont);

    auto *summary = new QLabel(startupMessage, this);
    summary->setWordWrap(true);

    auto *status = new QLabel(
        tr("The desktop shell is ready. No recipe database or personal data is loaded."), this);
    status->setWordWrap(true);
    status->setAccessibleDescription(tr("Current local data status"));

    layout->addWidget(title);
    layout->addWidget(summary);
    layout->addSpacing(8);
    layout->addWidget(status);
    layout->addStretch(1);
}

} // namespace krecipes::pages
