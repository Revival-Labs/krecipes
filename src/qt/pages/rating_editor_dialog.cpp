// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "pages/rating_editor_dialog.h"

#include <QComboBox>
#include <QDialogButtonBox>
#include <QFormLayout>
#include <QHBoxLayout>
#include <QInputDialog>
#include <QLabel>
#include <QLineEdit>
#include <QMessageBox>
#include <QPushButton>
#include <QTextEdit>
#include <QVBoxLayout>
#include <QWidget>

namespace krecipes::pages {

RatingEditorDialog::RatingEditorDialog(QWidget *parent)
    : QDialog(parent)
{
    setWindowTitle(tr("Recipe rating"));
    setModal(true);
    resize(520, 520);
    setObjectName(QStringLiteral("ratingEditorDialog"));

    auto *layout = new QVBoxLayout(this);
    auto *form = new QFormLayout;
    m_raterLabel = new QLineEdit(this);
    m_raterLabel->setObjectName(QStringLiteral("ratingRaterLabel"));
    m_raterLabel->setPlaceholderText(tr("Optional name or attribution"));
    form->addRow(tr("Rated by:"), m_raterLabel);

    m_comment = new QTextEdit(this);
    m_comment->setObjectName(QStringLiteral("ratingComment"));
    m_comment->setPlaceholderText(tr("Optional comment"));
    m_comment->setMinimumHeight(96);
    form->addRow(tr("Comment:"), m_comment);
    layout->addLayout(form);

    auto *criteriaHeading = new QHBoxLayout;
    auto *criteriaLabel = new QLabel(tr("Criteria"), this);
    criteriaLabel->setObjectName(QStringLiteral("ratingCriteriaHeading"));
    auto *addButton = new QPushButton(tr("Add criterion…"), this);
    addButton->setObjectName(QStringLiteral("addRatingCriterionButton"));
    criteriaHeading->addWidget(criteriaLabel);
    criteriaHeading->addStretch(1);
    criteriaHeading->addWidget(addButton);
    layout->addLayout(criteriaHeading);

    auto *criteriaPanel = new QWidget(this);
    m_criteriaLayout = new QVBoxLayout(criteriaPanel);
    m_criteriaLayout->setContentsMargins(0, 0, 0, 0);
    m_criteriaLayout->setSpacing(8);
    layout->addWidget(criteriaPanel, 1);
    m_validationMessage = new QLabel(this);
    m_validationMessage->setObjectName(QStringLiteral("ratingValidationMessage"));
    m_validationMessage->setAccessibleName(tr("Rating validation message"));
    m_validationMessage->setWordWrap(true);
    m_validationMessage->setVisible(false);
    m_validationMessage->setFocusPolicy(Qt::StrongFocus);
    layout->addWidget(m_validationMessage);
    connect(addButton, &QPushButton::clicked, this, &RatingEditorDialog::addCriterion);

    auto *buttons = new QDialogButtonBox(QDialogButtonBox::Save | QDialogButtonBox::Cancel, this);
    buttons->setObjectName(QStringLiteral("ratingEditorButtons"));
    auto *saveButton = buttons->button(QDialogButtonBox::Save);
    saveButton->setObjectName(QStringLiteral("saveRatingButton"));
    saveButton->setText(tr("Save rating"));
    auto *cancelButton = buttons->button(QDialogButtonBox::Cancel);
    cancelButton->setObjectName(QStringLiteral("cancelRatingButton"));
    auto *removeButton = new QPushButton(tr("Remove rating"), this);
    removeButton->setObjectName(QStringLiteral("removeRatingButton"));
    removeButton->setVisible(false);
    buttons->addButton(removeButton, QDialogButtonBox::DestructiveRole);
    connect(saveButton, &QPushButton::clicked, this, &RatingEditorDialog::submit);
    connect(cancelButton, &QPushButton::clicked, this, &QDialog::reject);
    connect(removeButton, &QPushButton::clicked, this, [this]() {
        emit removeRequested();
        accept();
    });
    layout->addWidget(buttons);
}

void RatingEditorDialog::setCriteria(const QList<RatingCriterionOption> &criteria)
{
    while (QLayoutItem *item = m_criteriaLayout->takeAt(0)) {
        if (item->widget() != nullptr) {
            item->widget()->deleteLater();
        }
        delete item;
    }
    m_rows.clear();
    for (const RatingCriterionOption &criterion : criteria) {
        appendCriterion(criterion.id, criterion.name);
    }
}

void RatingEditorDialog::setRating(const QString &raterLabel,
                                   const QString &comment,
                                   const QVariantMap &scoresByCriterionId)
{
    m_raterLabel->setText(raterLabel);
    m_comment->setPlainText(comment);
    for (const CriterionRow &row : m_rows) {
        if (!row.id.has_value()) {
            continue;
        }
        const auto value = scoresByCriterionId.value(QString::number(*row.id));
        if (value.isValid()) {
            const int index = row.score->findData(value.toInt());
            if (index >= 0) {
                row.score->setCurrentIndex(index);
            }
        }
    }
}

void RatingEditorDialog::setRemoveEnabled(bool enabled)
{
    auto *button = findChild<QPushButton *>(QStringLiteral("removeRatingButton"));
    if (button != nullptr) {
        button->setVisible(enabled);
        button->setEnabled(enabled);
    }
    auto *saveButton = findChild<QPushButton *>(QStringLiteral("saveRatingButton"));
    if (saveButton != nullptr) {
        saveButton->setText(enabled ? tr("Update rating") : tr("Save rating"));
    }
}

void RatingEditorDialog::appendCriterion(std::optional<quint64> id, const QString &name, int selectedScore)
{
    auto *rowWidget = new QWidget(this);
    auto *rowLayout = new QHBoxLayout(rowWidget);
    rowLayout->setContentsMargins(0, 0, 0, 0);
    auto *label = new QLabel(name, rowWidget);
    label->setWordWrap(true);
    auto *score = new QComboBox(rowWidget);
    const QString rowKey = id.has_value()
        ? QString::number(*id)
        : QStringLiteral("new_%1").arg(m_rows.size());
    score->setObjectName(QStringLiteral("ratingScore_%1").arg(rowKey));
    score->setAccessibleName(tr("Score for %1").arg(name));
    score->addItem(tr("Not scored"), QVariant());
    for (int value = 1; value <= 5; ++value) {
        score->addItem(QString::number(value), value);
    }
    const int selectedIndex = score->findData(selectedScore);
    score->setCurrentIndex(selectedIndex >= 0 ? selectedIndex : 0);
    rowLayout->addWidget(label, 1);
    rowLayout->addWidget(score);
    m_criteriaLayout->addWidget(rowWidget);
    m_rows.push_back(CriterionRow{id, name, score});
}

bool RatingEditorDialog::hasCriterionName(const QString &name) const
{
    for (const CriterionRow &row : m_rows) {
        if (row.name.compare(name.trimmed(), Qt::CaseInsensitive) == 0) {
            return true;
        }
    }
    return false;
}

void RatingEditorDialog::addCriterion()
{
    bool accepted = false;
    const QString name = QInputDialog::getText(
        this, tr("Add rating criterion"), tr("Criterion name:"), QLineEdit::Normal, QString(), &accepted).trimmed();
    if (!accepted) {
        return;
    }
    if (name.isEmpty() || hasCriterionName(name)) {
        QMessageBox::warning(this, tr("Invalid criterion"),
                             name.isEmpty() ? tr("Enter a criterion name.")
                                            : tr("A criterion with that name is already present."));
        return;
    }
    appendCriterion(std::nullopt, name);
}

void RatingEditorDialog::submit()
{
    QVariantList scores;
    for (const CriterionRow &row : m_rows) {
        const int value = row.score->currentData().toInt();
        if (value == 0) {
            continue;
        }
        QVariantMap item;
        if (row.id.has_value()) {
            item.insert(QStringLiteral("criterion_id"), QVariant::fromValue<qulonglong>(*row.id));
            item.insert(QStringLiteral("is_new_criterion"), false);
        } else {
            item.insert(QStringLiteral("criterion_id"), QVariant());
            item.insert(QStringLiteral("is_new_criterion"), true);
        }
        item.insert(QStringLiteral("criterion_name"), row.name);
        item.insert(QStringLiteral("score"), value);
        scores.push_back(item);
    }
    if (scores.isEmpty()) {
        m_validationMessage->setText(tr("Select a score for at least one criterion."));
        m_validationMessage->setVisible(true);
        m_validationMessage->setFocus(Qt::OtherFocusReason);
        return;
    }
    m_validationMessage->clear();
    m_validationMessage->setVisible(false);
    emit saveRequested(m_raterLabel->text(), m_comment->toPlainText(), scores);
    accept();
}

} // namespace krecipes::pages
