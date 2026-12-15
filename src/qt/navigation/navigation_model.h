// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QAbstractListModel>

namespace krecipes::navigation {

class NavigationModel final : public QAbstractListModel {
    Q_OBJECT

public:
    enum class Route {
        Home = 0,
        Library = 1,
        Preferences = 2,
    };
    Q_ENUM(Route)

    explicit NavigationModel(QObject *parent = nullptr);

    int rowCount(const QModelIndex &parent = QModelIndex()) const override;
    QVariant data(const QModelIndex &index, int role = Qt::DisplayRole) const override;
    Route routeAt(int row) const;
};

} // namespace krecipes::navigation
