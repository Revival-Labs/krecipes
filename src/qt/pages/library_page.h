// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QWidget>

namespace krecipes::pages {

class LibraryPage final : public QWidget {
    Q_OBJECT

public:
    explicit LibraryPage(QWidget *parent = nullptr);
};

} // namespace krecipes::pages
