// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include <QWidget>
#include <QJsonObject>
#include <QPointer>
#include <QStringList>

class QComboBox;
class QLineEdit;
class QPushButton;
class QLabel;
class QTableView;
class QTimer;

namespace krecipes::pages {
class RecipeListModel;
class RecipeQueryService;

class LibraryPage final : public QWidget {
    Q_OBJECT

public:
    explicit LibraryPage(std::shared_ptr<RecipeQueryService> queryService, QWidget *parent = nullptr);

private:
    QJsonObject makeRequest(bool append) const;
    void scheduleSearch();
    void startSearch(bool append);
    void acceptFilterOptions(const QString &json);
    void acceptResponse(quint64 generation, bool append, const QString &json);
    void refreshFilterCaption(QComboBox *combo);
    QStringList checkedIds(const QComboBox *combo) const;
    void clearFilters();

    std::shared_ptr<RecipeQueryService> m_queryService;
    RecipeListModel *m_model = nullptr;
    QTableView *m_table = nullptr;
    QLineEdit *m_search = nullptr;
    QComboBox *m_categories = nullptr;
    QComboBox *m_authors = nullptr;
    QComboBox *m_ingredients = nullptr;
    QComboBox *m_sort = nullptr;
    QPushButton *m_clear = nullptr;
    QPushButton *m_more = nullptr;
    QLabel *m_status = nullptr;
    QTimer *m_debounce = nullptr;
    QJsonObject m_nextCursor;
    quint64 m_generation = 0;
};

} // namespace krecipes::pages
