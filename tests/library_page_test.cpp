// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/library_page.h"
#include "pages/recipe_query_service.h"

#include <QLineEdit>
#include <QPushButton>
#include <QTemporaryDir>
#include <QtTest>

class LibraryPageTest final : public QObject {
    Q_OBJECT
private slots:
    void initialQueryIsAsynchronousAndClearResetsText()
    {
        QTemporaryDir directory;
        QVERIFY(directory.isValid());
        auto service = std::make_shared<krecipes::pages::RecipeQueryService>(directory.path());
        krecipes::pages::LibraryPage page(service);
        page.show();
        QTRY_VERIFY_WITH_TIMEOUT(page.property("initialQueryFinished").toBool(), 5000);

        auto *search = page.findChild<QLineEdit *>(QStringLiteral("recipeSearchText"));
        auto *clear = page.findChild<QPushButton *>(QStringLiteral("clearRecipeFilters"));
        QVERIFY(search != nullptr);
        QVERIFY(clear != nullptr);
        search->setText(QStringLiteral("synthetic search"));
        clear->click();
        QCOMPARE(search->text(), QString());
        QTRY_VERIFY_WITH_TIMEOUT(page.property("initialQueryFinished").toBool(), 5000);
    }
};

QTEST_MAIN(LibraryPageTest)
#include "library_page_test.moc"
