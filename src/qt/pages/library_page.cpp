// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/library_page.h"

#include <QFont>
#include <QLabel>
#include <QVBoxLayout>

namespace krecipes::pages {

LibraryPage::LibraryPage(QWidget *parent)
    : QWidget(parent)
{
    auto *layout = new QVBoxLayout(this);
    layout->setContentsMargins(28, 28, 28, 28);
    layout->setSpacing(14);

    auto *title = new QLabel(tr("Recipe library"), this);
    title->setObjectName(QStringLiteral("pageTitle"));
    title->setAccessibleName(title->text());
    QFont titleFont = title->font();
    titleFont.setPointSize(titleFont.pointSize() + 6);
    titleFont.setBold(true);
    title->setFont(titleFont);

    auto *placeholder = new QLabel(
        tr("No recipe database is connected. This workspace does not read legacy files or user data."), this);
    placeholder->setWordWrap(true);

    layout->addWidget(title);
    layout->addWidget(placeholder);
    layout->addStretch(1);
}

} // namespace krecipes::pages
