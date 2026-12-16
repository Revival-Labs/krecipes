// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/rating_editor_dialog.h"

#include <QComboBox>
#include <QLabel>
#include <QPushButton>
#include <QSignalSpy>
#include <QtTest>

using krecipes::pages::RatingCriterionOption;
using krecipes::pages::RatingEditorDialog;

class RatingEditorDialogTest final : public QObject {
    Q_OBJECT

private slots:
    void exposesOnlyTheDocumentedFiveStarScale();
    void requiresAtLeastOneScoreAndEmitsAStableDraft();
    void emitsRemovalOnlyWhenEnabled();
};

void RatingEditorDialogTest::exposesOnlyTheDocumentedFiveStarScale()
{
    RatingEditorDialog dialog;
    dialog.setCriteria({RatingCriterionOption{42, QStringLiteral("Taste")}});
    auto *score = dialog.findChild<QComboBox *>(QStringLiteral("ratingScore_42"));
    QVERIFY(score != nullptr);
    QCOMPARE(score->count(), 6);
    QCOMPARE(score->itemData(0).toInt(), 0);
    for (int value = 1; value <= 5; ++value) {
        QCOMPARE(score->itemData(value).toInt(), value);
    }
}

void RatingEditorDialogTest::requiresAtLeastOneScoreAndEmitsAStableDraft()
{
    RatingEditorDialog dialog;
    dialog.setCriteria({RatingCriterionOption{42, QStringLiteral("Taste")}});
    QSignalSpy spy(&dialog, &RatingEditorDialog::saveRequested);
    QVERIFY(spy.isValid());
    auto *save = dialog.findChild<QPushButton *>(QStringLiteral("saveRatingButton"));
    auto *score = dialog.findChild<QComboBox *>(QStringLiteral("ratingScore_42"));
    QVERIFY(save != nullptr && score != nullptr);

    save->click();
    QCOMPARE(spy.count(), 0);
    auto *validation = dialog.findChild<QLabel *>(QStringLiteral("ratingValidationMessage"));
    QVERIFY(validation != nullptr);
    QVERIFY(!validation->isHidden());
    score->setCurrentIndex(score->findData(4));
    dialog.setRating(QStringLiteral("Guest"), QStringLiteral("Synthetic comment"), {});
    score->setCurrentIndex(score->findData(4));
    save->click();
    QCOMPARE(spy.count(), 1);
    QVERIFY(validation->isHidden());
    const QList<QVariant> arguments = spy.takeFirst();
    QCOMPARE(arguments.at(0).toString(), QStringLiteral("Guest"));
    QCOMPARE(arguments.at(1).toString(), QStringLiteral("Synthetic comment"));
    const QVariantList rows = arguments.at(2).toList();
    QCOMPARE(rows.size(), 1);
    const QVariantMap item = rows.first().toMap();
    QCOMPARE(item.value(QStringLiteral("criterion_id")).toULongLong(), quint64(42));
    QVERIFY(!item.value(QStringLiteral("is_new_criterion")).toBool());
    QCOMPARE(item.value(QStringLiteral("score")).toInt(), 4);
}

void RatingEditorDialogTest::emitsRemovalOnlyWhenEnabled()
{
    RatingEditorDialog dialog;
    QSignalSpy spy(&dialog, &RatingEditorDialog::removeRequested);
    QVERIFY(spy.isValid());
    auto *remove = dialog.findChild<QPushButton *>(QStringLiteral("removeRatingButton"));
    QVERIFY(remove != nullptr);
    QVERIFY(remove->isHidden());
    dialog.setRemoveEnabled(true);
    remove->click();
    QCOMPARE(spy.count(), 1);
}

QTEST_MAIN(RatingEditorDialogTest)
#include "rating_editor_dialog_test.moc"
