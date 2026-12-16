// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/recipe_list_model.h"

#include <utility>

namespace krecipes::pages {

RecipeListModel::RecipeListModel(QObject *parent)
    : QAbstractTableModel(parent)
{
}

int RecipeListModel::rowCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : m_rows.size();
}

int RecipeListModel::columnCount(const QModelIndex &parent) const
{
    return parent.isValid() ? 0 : ColumnCount;
}

QVariant RecipeListModel::data(const QModelIndex &index, int role) const
{
    if (!index.isValid() || index.row() < 0 || index.row() >= m_rows.size()) {
        return {};
    }
    const RecipeListRow &row = m_rows.at(index.row());
    if (role == RecipeIdRole) {
        return QVariant::fromValue<qulonglong>(row.id);
    }
    if (role == RevisionRole) {
        return QVariant::fromValue<qulonglong>(row.revision);
    }
    if (role == Qt::DisplayRole) {
        if (index.column() == TitleColumn) return row.title;
        if (index.column() == IdColumn) return QString::number(row.id);
    }
    return {};
}

QVariant RecipeListModel::headerData(int section, Qt::Orientation orientation, int role) const
{
    if (orientation != Qt::Horizontal || role != Qt::DisplayRole) return {};
    if (section == TitleColumn) return tr("Recipe");
    if (section == IdColumn) return tr("ID");
    return {};
}

void RecipeListModel::replaceRows(QVector<RecipeListRow> rows)
{
    beginResetModel();
    m_rows = std::move(rows);
    endResetModel();
}

void RecipeListModel::appendRows(QVector<RecipeListRow> rows)
{
    if (rows.isEmpty()) return;
    const int first = m_rows.size();
    const int last = first + rows.size() - 1;
    beginInsertRows({}, first, last);
    m_rows += std::move(rows);
    endInsertRows();
}

quint64 RecipeListModel::recipeIdAt(int row) const
{
    return row >= 0 && row < m_rows.size() ? m_rows.at(row).id : 0;
}

int RecipeListModel::rowForRecipeId(quint64 id) const
{
    for (qsizetype row = 0; row < m_rows.size(); ++row) {
        if (m_rows.at(row).id == id) return static_cast<int>(row);
    }
    return -1;
}

} // namespace krecipes::pages
