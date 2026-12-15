// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later

#include <krecipes_qt_bridge/src/qt_object.cxxqt.h>

#include <QApplication>
#include <QCoreApplication>
#include <QLabel>
#include <QMainWindow>
#include <QVBoxLayout>
#include <QWidget>

int main(int argc, char *argv[])
{
    QApplication app(argc, argv);
    QCoreApplication::setOrganizationName(QStringLiteral("Revival Labs"));
    QCoreApplication::setApplicationName(QStringLiteral("KRecipes Modern"));
    QCoreApplication::setApplicationVersion(QStringLiteral(KRECIPES_VERSION));

    krecipes::qt_bridge::StartupContext startup_context;

    QMainWindow window;
    window.setWindowTitle(QStringLiteral("KRecipes Modern"));
    window.setMinimumSize(720, 480);

    auto *central_widget = new QWidget(&window);
    auto *layout = new QVBoxLayout(central_widget);
    auto *welcome_label = new QLabel(startup_context.getWelcomeMessage(), central_widget);
    welcome_label->setWordWrap(true);
    layout->addWidget(welcome_label);
    window.setCentralWidget(central_widget);

    if (app.arguments().contains(QStringLiteral("--smoke-test"))) {
        return (!startup_context.getWelcomeMessage().isEmpty()
                && window.centralWidget() == central_widget)
            ? 0
            : 1;
    }

    window.show();
    return app.exec();
}
