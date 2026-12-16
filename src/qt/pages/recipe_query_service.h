// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QString>
#include <memory>

#include <krecipes_qt_bridge/src/recipe_query.cxx.h>

namespace krecipes::pages {

class RecipeQueryService final {
public:
    explicit RecipeQueryService(const QString &dataDirectory);
    RecipeQueryService(const RecipeQueryService &) = delete;
    RecipeQueryService &operator=(const RecipeQueryService &) = delete;

    QString filterOptionsJson() const;
    QString searchJson(const QString &requestJson) const;

private:
    rust::Box<krecipes::qt_bridge::RecipeBrowserHandle> m_handle;
};

} // namespace krecipes::pages
