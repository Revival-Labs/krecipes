// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/recipe_list_model.h"

#include <QtTest>

using krecipes::pages::RecipeListModel;
using krecipes::pages::RecipeListRow;

class RecipeListModelTest final : public QObject {
    Q_OBJECT
private slots:
    void resetAndAppendKeepStableRecipeIds()
    {
        RecipeListModel model;
        model.replaceRows({RecipeListRow{101, QStringLiteral("Oat bread"), 1},
                           RecipeListRow{102, QStringLiteral("Tomato soup"), 3}});
        QCOMPARE(model.rowCount(), 2);
        QCOMPARE(model.recipeIdAt(1), quint64(102));
        QCOMPARE(model.rowForRecipeId(101), 0);
        model.appendRows({RecipeListRow{103, QStringLiteral("Apple tart"), 2}});
        QCOMPARE(model.rowCount(), 3);
        QCOMPARE(model.recipeIdAt(2), quint64(103));
        model.replaceRows({RecipeListRow{102, QStringLiteral("Tomato soup"), 4}});
        QCOMPARE(model.rowCount(), 1);
        QCOMPARE(model.rowForRecipeId(102), 0);
        QCOMPARE(model.rowForRecipeId(101), -1);
    }
};

QTEST_MAIN(RecipeListModelTest)
#include "recipe_list_model_test.moc"
