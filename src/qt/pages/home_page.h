// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QWidget>

class QString;

namespace krecipes::pages {

class HomePage final : public QWidget {
    Q_OBJECT

public:
    explicit HomePage(const QString &startupMessage, QWidget *parent = nullptr);
};

} // namespace krecipes::pages
