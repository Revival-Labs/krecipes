// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include "infrastructure/privacy_log.h"

#include <QLoggingCategory>
#include <QString>

#include <cstdio>

namespace krecipes::infrastructure {
namespace {

void privacySafeMessageHandler(QtMsgType type, const QMessageLogContext &, const QString &)
{
    const char *safeMessage = nullptr;
    switch (type) {
    case QtWarningMsg:
        safeMessage = "KRecipes: warning diagnostic suppressed\n";
        break;
    case QtCriticalMsg:
        safeMessage = "KRecipes: critical diagnostic suppressed\n";
        break;
    case QtFatalMsg:
        safeMessage = "KRecipes: fatal diagnostic suppressed\n";
        break;
    case QtDebugMsg:
    case QtInfoMsg:
        break;
    }

    if (safeMessage != nullptr) {
        std::fputs(safeMessage, stderr);
        std::fflush(stderr);
    }
}

} // namespace

void installPrivacySafeQtMessageHandler()
{
    qInstallMessageHandler(privacySafeMessageHandler);
}

} // namespace krecipes::infrastructure
