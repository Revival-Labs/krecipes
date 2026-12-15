// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "navigation/navigation_model.h"

#include <iterator>
#include <QString>

namespace krecipes::navigation {
namespace {

struct NavigationEntry {
    const char *title;
    const char *description;
};

constexpr NavigationEntry kEntries[] = {
    {"Home", "Application overview"},
    {"Library", "Recipe library workspace"},
    {"Preferences", "Application preferences"},
};

} // namespace

NavigationModel::NavigationModel(QObject *parent)
    : QAbstractListModel(parent)
{
}

int NavigationModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : static_cast<int>(std::size(kEntries));
}

QVariant NavigationModel::data(const QModelIndex &index, int role) const
{
    if (!index.isValid() || index.row() < 0 || index.row() >= rowCount()) {
        return {};
    }

    const NavigationEntry &entry = kEntries[index.row()];
    switch (role) {
    case Qt::DisplayRole:
    case Qt::AccessibleTextRole:
        return QString::fromUtf8(entry.title);
    case Qt::ToolTipRole:
    case Qt::AccessibleDescriptionRole:
        return QString::fromUtf8(entry.description);
    default:
        return {};
    }
}

NavigationModel::Route NavigationModel::routeAt(int row) const
{
    if (row < 0 || row >= rowCount()) {
        return Route::Home;
    }
    return static_cast<Route>(row);
}

} // namespace krecipes::navigation
