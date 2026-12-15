// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/privacy_log.h"

#include <QCoreApplication>
#include <QDebug>

int main(int argc, char *argv[])
{
    krecipes::infrastructure::installPrivacySafeQtMessageHandler();
    QCoreApplication app(argc, argv);

    qDebug().noquote() << QStringLiteral("SYNTHETIC_DEBUG_CANARY_NOT_FOR_LOGS");
    qInfo().noquote() << QStringLiteral("SYNTHETIC_INFO_CANARY_NOT_FOR_LOGS");
    qWarning().noquote() << QStringLiteral("SYNTHETIC_RECIPE_BODY_CANARY_NOT_FOR_LOGS");
    qCritical().noquote() << QStringLiteral("/home/synthetic/private/recipes.sqlite");
    return 0;
}
