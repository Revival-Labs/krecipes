// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/library_page.h"
#include "pages/recipe_list_model.h"
#include "pages/recipe_query_service.h"

#include <QFont>
#include <QComboBox>
#include <QHeaderView>
#include <QHBoxLayout>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLabel>
#include <QLineEdit>
#include <QMetaObject>
#include <QPointer>
#include <QPushButton>
#include <QScrollBar>
#include <QStandardItem>
#include <QStandardItemModel>
#include <QTableView>
#include <QThreadPool>
#include <QTimer>
#include <QVBoxLayout>
#include <QRunnable>
#include <QItemSelectionModel>
#include <utility>

namespace {

QComboBox *makeCheckableCombo(const QJsonArray &options, const QString &name, QWidget *parent)
{
    auto *combo = new QComboBox(parent);
    combo->setObjectName(name);
    combo->setMinimumWidth(170);
    combo->setEditable(true);
    combo->lineEdit()->setReadOnly(true);
    combo->setInsertPolicy(QComboBox::NoInsert);
    auto *model = new QStandardItemModel(combo);
    for (const QJsonValue &value : options) {
        const QJsonObject option = value.toObject();
        auto *item = new QStandardItem(option.value("label").toString());
        item->setData(option.value("id").toString(), Qt::UserRole);
        item->setFlags(item->flags() | Qt::ItemIsUserCheckable | Qt::ItemIsEnabled);
        item->setData(Qt::Unchecked, Qt::CheckStateRole);
        model->appendRow(item);
    }
    combo->setModel(model);
    combo->setCurrentText(QObject::tr("Any"));
    return combo;
}

QVector<krecipes::pages::RecipeListRow> parseRows(const QJsonArray &items)
{
    QVector<krecipes::pages::RecipeListRow> rows;
    rows.reserve(items.size());
    for (const QJsonValue &value : items) {
        const QJsonObject object = value.toObject();
        bool idOk = false;
        const quint64 id = object.value("id").toString().toULongLong(&idOk);
        if (!idOk || id == 0) continue;
        rows.push_back({id, object.value("title").toString(),
                        object.value("revision").toString().toULongLong()});
    }
    return rows;
}

} // namespace

namespace krecipes::pages {

LibraryPage::LibraryPage(std::shared_ptr<RecipeQueryService> queryService, QWidget *parent)
    : QWidget(parent)
    , m_queryService(std::move(queryService))
{
    auto *layout = new QVBoxLayout(this);
    layout->setContentsMargins(24, 24, 24, 24);
    layout->setSpacing(12);

    auto *title = new QLabel(tr("Recipe library"), this);
    title->setObjectName(QStringLiteral("pageTitle"));
    QFont titleFont = title->font();
    titleFont.setPointSize(titleFont.pointSize() + 5);
    titleFont.setBold(true);
    title->setFont(titleFont);
    layout->addWidget(title);

    m_search = new QLineEdit(this);
    m_search->setObjectName(QStringLiteral("recipeSearchText"));
    m_search->setClearButtonEnabled(true);
    m_search->setPlaceholderText(tr("Search recipe titles and instructions…"));
    layout->addWidget(m_search);

    auto *filters = new QHBoxLayout;
    m_categories = makeCheckableCombo({},
                                       QStringLiteral("recipeCategoryFilter"), this);
    m_authors = makeCheckableCombo({},
                                   QStringLiteral("recipeAuthorFilter"), this);
    m_ingredients = makeCheckableCombo({},
                                       QStringLiteral("recipeIngredientFilter"), this);
    filters->addWidget(m_categories);
    filters->addWidget(m_authors);
    filters->addWidget(m_ingredients);

    m_sort = new QComboBox(this);
    m_sort->setObjectName(QStringLiteral("recipeSortOrder"));
    const auto addSort = [this](const QString &label, const QString &key, const QString &direction) {
        m_sort->addItem(label);
        m_sort->setItemData(m_sort->count() - 1, key, Qt::UserRole);
        m_sort->setItemData(m_sort->count() - 1, direction, Qt::UserRole + 1);
    };
    addSort(tr("Title ↑"), "title", "asc");
    addSort(tr("Title ↓"), "title", "desc");
    addSort(tr("Recently updated"), "updated", "desc");
    addSort(tr("Least recently updated"), "updated", "asc");
    addSort(tr("Recently created"), "created", "desc");
    addSort(tr("Oldest first"), "created", "asc");
    addSort(tr("Shortest preparation"), "prep", "asc");
    addSort(tr("Longest preparation"), "prep", "desc");
    filters->addWidget(m_sort, 1);

    m_clear = new QPushButton(tr("Clear filters"), this);
    m_clear->setObjectName(QStringLiteral("clearRecipeFilters"));
    filters->addWidget(m_clear);
    layout->addLayout(filters);

    m_model = new RecipeListModel(this);
    m_table = new QTableView(this);
    m_table->setObjectName(QStringLiteral("recipeList"));
    m_table->setModel(m_model);
    m_table->setSelectionBehavior(QAbstractItemView::SelectRows);
    m_table->setSelectionMode(QAbstractItemView::SingleSelection);
    m_table->setEditTriggers(QAbstractItemView::NoEditTriggers);
    m_table->setSortingEnabled(false);
    m_table->verticalHeader()->hide();
    m_table->horizontalHeader()->setStretchLastSection(false);
    m_table->horizontalHeader()->setSectionResizeMode(RecipeListModel::TitleColumn, QHeaderView::Stretch);
    m_table->horizontalHeader()->setSectionResizeMode(RecipeListModel::IdColumn, QHeaderView::ResizeToContents);
    layout->addWidget(m_table, 1);

    auto *footer = new QHBoxLayout;
    m_status = new QLabel(tr("Loading recipe collection…"), this);
    m_more = new QPushButton(tr("Load more"), this);
    m_more->setObjectName(QStringLiteral("loadMoreRecipes"));
    m_more->setEnabled(false);
    footer->addWidget(m_status, 1);
    footer->addWidget(m_more);
    layout->addLayout(footer);

    m_debounce = new QTimer(this);
    m_debounce->setSingleShot(true);
    m_debounce->setInterval(250);
    connect(m_debounce, &QTimer::timeout, this, [this]() { startSearch(false); });
    connect(m_search, &QLineEdit::textChanged, this, [this]() { scheduleSearch(); });
    connect(m_sort, qOverload<int>(&QComboBox::currentIndexChanged), this,
            [this]() { scheduleSearch(); });
    const auto connectFilter = [this](QComboBox *combo) {
        auto *model = qobject_cast<QStandardItemModel *>(combo->model());
        connect(model, &QStandardItemModel::itemChanged, this, [this, combo]() {
            refreshFilterCaption(combo);
            scheduleSearch();
        });
    };
    connectFilter(m_categories);
    connectFilter(m_authors);
    connectFilter(m_ingredients);
    connect(m_clear, &QPushButton::clicked, this, &LibraryPage::clearFilters);
    connect(m_more, &QPushButton::clicked, this, [this]() { startSearch(true); });
    // Catalogue option loading is also asynchronous: the first library paint
    // and recipe query never wait for a potentially large shared catalogue.
    const QPointer<LibraryPage> filterGuard(this);
    const auto filterService = m_queryService;
    QThreadPool::globalInstance()->start(QRunnable::create([filterGuard, filterService]() {
        const QString json = filterService->filterOptionsJson();
        if (filterGuard.isNull()) return;
        QMetaObject::invokeMethod(filterGuard.data(), [filterGuard, json]() {
            if (filterGuard) filterGuard->acceptFilterOptions(json);
        }, Qt::QueuedConnection);
    }));
    startSearch(false);
}

void LibraryPage::acceptFilterOptions(const QString &json)
{
    const QJsonObject options = QJsonDocument::fromJson(json.toUtf8()).object();
    const auto populate = [](QComboBox *combo, const QJsonArray &values) {
        auto *model = qobject_cast<QStandardItemModel *>(combo->model());
        if (model == nullptr) return;
        model->clear();
        for (const QJsonValue &value : values) {
            const QJsonObject option = value.toObject();
            auto *item = new QStandardItem(option.value("label").toString());
            item->setData(option.value("id").toString(), Qt::UserRole);
            item->setFlags(item->flags() | Qt::ItemIsUserCheckable | Qt::ItemIsEnabled);
            item->setData(Qt::Unchecked, Qt::CheckStateRole);
            model->appendRow(item);
        }
        combo->setCurrentText(QObject::tr("Any"));
    };
    populate(m_categories, options.value("categories").toArray());
    populate(m_authors, options.value("authors").toArray());
    populate(m_ingredients, options.value("ingredients").toArray());
    m_categories->setEnabled(true);
    m_authors->setEnabled(true);
    m_ingredients->setEnabled(true);
}

QStringList LibraryPage::checkedIds(const QComboBox *combo) const
{
    QStringList values;
    const auto *model = qobject_cast<const QStandardItemModel *>(combo->model());
    if (model == nullptr) return values;
    for (int row = 0; row < model->rowCount(); ++row) {
        const QStandardItem *item = model->item(row);
        if (item != nullptr && item->checkState() == Qt::Checked) {
            values.push_back(item->data(Qt::UserRole).toString());
        }
    }
    return values;
}

void LibraryPage::refreshFilterCaption(QComboBox *combo)
{
    const auto *model = qobject_cast<const QStandardItemModel *>(combo->model());
    QStringList labels;
    if (model != nullptr) {
        for (int row = 0; row < model->rowCount(); ++row) {
            const QStandardItem *item = model->item(row);
            if (item != nullptr && item->checkState() == Qt::Checked) labels.push_back(item->text());
        }
    }
    combo->setCurrentText(labels.isEmpty() ? tr("Any") : tr("%1 selected").arg(labels.size()));
}

void LibraryPage::scheduleSearch()
{
    ++m_generation;
    setProperty("initialQueryFinished", false);
    m_debounce->start();
    m_status->setText(tr("Search pending…"));
}

QJsonObject LibraryPage::makeRequest(bool append) const
{
    QJsonArray categories;
    QJsonArray authors;
    QJsonArray ingredients;
    for (const QString &id : checkedIds(m_categories)) categories.push_back(id);
    for (const QString &id : checkedIds(m_authors)) authors.push_back(id);
    for (const QString &id : checkedIds(m_ingredients)) ingredients.push_back(id);
    QJsonObject request{
        {"text", m_search->text()},
        {"category_ids", categories},
        {"author_ids", authors},
        {"ingredient_ids", ingredients},
        {"sort", m_sort->currentData(Qt::UserRole).toString()},
        {"direction", m_sort->currentData(Qt::UserRole + 1).toString()},
        {"page_size", 50},
    };
    request.insert("cursor", append ? QJsonValue(m_nextCursor) : QJsonValue(QJsonValue::Null));
    return request;
}

void LibraryPage::startSearch(bool append)
{
    if (append && m_nextCursor.isEmpty()) return;
    m_debounce->stop();
    if (!append) m_nextCursor = {};
    const quint64 generation = ++m_generation;
    const QString request = QString::fromUtf8(QJsonDocument(makeRequest(append)).toJson(QJsonDocument::Compact));
    const QPointer<LibraryPage> guard(this);
    const auto service = m_queryService;
    m_more->setEnabled(false);
    m_status->setText(tr("Searching…"));
    QThreadPool::globalInstance()->start(QRunnable::create([guard, service, generation, append, request]() {
        const QString result = service->searchJson(request);
        if (guard.isNull()) return;
        QMetaObject::invokeMethod(guard.data(), [guard, generation, append, result]() {
            if (guard) guard->acceptResponse(generation, append, result);
        }, Qt::QueuedConnection);
    }));
}

void LibraryPage::acceptResponse(quint64 generation, bool append, const QString &json)
{
    if (generation != m_generation) return; // discard an out-of-date asynchronous response
    const QJsonDocument document = QJsonDocument::fromJson(json.toUtf8());
    const QJsonObject object = document.object();
    if (object.contains("error") && !object.value("error").toString().isEmpty()) {
        m_status->setText(tr("Search failed: %1").arg(object.value("error").toString()));
        m_more->setEnabled(false);
        return;
    }

    quint64 selectedId = 0;
    const QModelIndex current = m_table->currentIndex();
    if (current.isValid()) selectedId = m_model->recipeIdAt(current.row());
    QVector<RecipeListRow> rows = parseRows(object.value("items").toArray());
    if (append) {
        QVector<RecipeListRow> unique;
        for (auto &row : rows) {
            if (m_model->rowForRecipeId(row.id) < 0) unique.push_back(std::move(row));
        }
        m_model->appendRows(std::move(unique));
    } else {
        m_model->replaceRows(std::move(rows));
    }
    m_nextCursor = object.value("next_cursor").toObject();
    m_more->setEnabled(!m_nextCursor.isEmpty());
    m_status->setText(tr("%1 recipes shown").arg(m_model->rowCount()));
    setProperty("initialQueryFinished", true);
    
    const int restoredRow = selectedId == 0 ? -1 : m_model->rowForRecipeId(selectedId);
    if (restoredRow >= 0) {
        const QModelIndex restored = m_model->index(restoredRow, 0);
        m_table->selectionModel()->setCurrentIndex(
            restored, QItemSelectionModel::ClearAndSelect | QItemSelectionModel::Rows);
    } else if (!append) {
        m_table->selectionModel()->clearSelection();
        m_table->selectionModel()->clearCurrentIndex();
    }
}

void LibraryPage::clearFilters()
{
    m_search->clear();
    m_sort->setCurrentIndex(0);
    for (QComboBox *combo : {m_categories, m_authors, m_ingredients}) {
        auto *model = qobject_cast<QStandardItemModel *>(combo->model());
        if (model == nullptr) continue;
        for (int row = 0; row < model->rowCount(); ++row) {
            if (QStandardItem *item = model->item(row)) item->setCheckState(Qt::Unchecked);
        }
        refreshFilterCaption(combo);
    }
    scheduleSearch();
}

} // namespace krecipes::pages
