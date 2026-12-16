// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#pragma once

#include <QDialog>
#include <QList>
#include <QString>
#include <QtGlobal>
#include <optional>
#include <QVariantList>
#include <QVariantMap>

class QComboBox;
class QLabel;
class QLineEdit;
class QTextEdit;
class QVBoxLayout;

namespace krecipes::pages {

struct RatingCriterionOption {
    std::optional<quint64> id;
    QString name;
};

/// Reusable account-free rating editor. Persistence is supplied by the embedding recipe workflow.
class RatingEditorDialog final : public QDialog {
    Q_OBJECT

public:
    explicit RatingEditorDialog(QWidget *parent = nullptr);
    void setCriteria(const QList<RatingCriterionOption> &criteria);
    void setRating(const QString &raterLabel,
                   const QString &comment,
                   const QVariantMap &scoresByCriterionId);
    void setRemoveEnabled(bool enabled);

signals:
    /// Existing criteria carry criterion_id; new criteria carry a null ID and is_new_criterion=true.
    void saveRequested(const QString &raterLabel,
                       const QString &comment,
                       const QVariantList &scores);
    void removeRequested();

private slots:
    void addCriterion();
    void submit();

private:
    struct CriterionRow {
        std::optional<quint64> id;
        QString name;
        QComboBox *score = nullptr;
    };

    void appendCriterion(std::optional<quint64> id, const QString &name, int selectedScore = 0);
    bool hasCriterionName(const QString &name) const;

    QLineEdit *m_raterLabel = nullptr;
    QTextEdit *m_comment = nullptr;
    QVBoxLayout *m_criteriaLayout = nullptr;
    QLabel *m_validationMessage = nullptr;
    QList<CriterionRow> m_rows;
};

} // namespace krecipes::pages
