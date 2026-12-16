// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QAbstractTableModel>
#include <QString>
#include <QVector>

namespace krecipes::pages {

struct RecipeListRow {
    quint64 id = 0;
    QString title;
    quint64 revision = 0;
};

class RecipeListModel final : public QAbstractTableModel {
    Q_OBJECT
public:
    enum Column { TitleColumn = 0, IdColumn, ColumnCount };
    enum Role { RecipeIdRole = Qt::UserRole + 1, RevisionRole };

    explicit RecipeListModel(QObject *parent = nullptr);
    int rowCount(const QModelIndex &parent = {}) const override;
    int columnCount(const QModelIndex &parent = {}) const override;
    QVariant data(const QModelIndex &index, int role) const override;
    QVariant headerData(int section, Qt::Orientation orientation, int role) const override;
    void replaceRows(QVector<RecipeListRow> rows);
    void appendRows(QVector<RecipeListRow> rows);
    quint64 recipeIdAt(int row) const;
    int rowForRecipeId(quint64 id) const;

private:
    QVector<RecipeListRow> m_rows;
};

} // namespace krecipes::pages
