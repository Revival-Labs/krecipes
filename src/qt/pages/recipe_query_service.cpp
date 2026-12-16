// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/recipe_query_service.h"

#include <QByteArray>

#include <string>
#include <stdexcept>

namespace krecipes::pages {
namespace {

rust::Str asRustStr(const std::string &value)
{
    return rust::Str(value.data(), value.size());
}

QString asQString(const rust::String &value)
{
    return QString::fromUtf8(value.data(), static_cast<qsizetype>(value.size()));
}

} // namespace

RecipeQueryService::RecipeQueryService(const QString &dataDirectory)
{
    const QByteArray pathUtf8 = dataDirectory.toUtf8();
    const std::string path(pathUtf8.constData(), static_cast<size_t>(pathUtf8.size()));
    m_handle = krecipes::qt_bridge::open_recipe_browser(asRustStr(path));
}

QString RecipeQueryService::filterOptionsJson() const
{
    return asQString(krecipes::qt_bridge::recipe_filter_options(*m_handle));
}

QString RecipeQueryService::searchJson(const QString &requestJson) const
{
    const QByteArray utf8 = requestJson.toUtf8();
    const std::string request(utf8.constData(), static_cast<size_t>(utf8.size()));
    return asQString(krecipes::qt_bridge::search_recipes_json(*m_handle, asRustStr(request)));
}

} // namespace krecipes::pages
