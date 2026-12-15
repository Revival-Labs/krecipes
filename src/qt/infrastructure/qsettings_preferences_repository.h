// SPDX-FileCopyrightText: 2026 Revival Labs
// SPDX-License-Identifier: GPL-3.0-or-later
#pragma once

#include "presentation/preferences_service.h"

#include <QString>

namespace krecipes::infrastructure {

class QSettingsPreferencesRepository final : public presentation::PreferencesRepository {
public:
    explicit QSettingsPreferencesRepository(const QString &filePath = QString());

    bool load(presentation::StoredDesktopPreferences *preferences, QString *error) override;
    bool save(const presentation::StoredDesktopPreferences &preferences, QString *error) override;

    QString filePath() const;

private:
    QString m_filePath;
};

} // namespace krecipes::infrastructure
