// SPDX-License-Identifier: GPL-3.0-or-later
// Preserve unrelated settings, including typed legacy values and JSON integers.
#include <QCoreApplication>
#include <QCryptographicHash>
#include <QDir>
#include <QFileInfo>
#include <QFile>
#include <QSaveFile>
#include <QSettings>
#include <nlohmann/json.hpp>
#include <iostream>
int main(int argc, char **argv) {
    QCoreApplication app(argc, argv);
    const auto args = app.arguments();
    if (args.size() == 2 && args[1] == "--version") {
        std::cout << "g13pad-mumble-configure 0.1.0\n"; return 0;
    }
    if (args.size() != 3) {
        std::cerr << "usage: g13pad-mumble-configure CONFIG_FILE PLUGIN_FILE\n"; return 1;
    }
    const auto plugin = QFileInfo(args[2]).canonicalFilePath();
    if (plugin.isEmpty()) { std::cerr << "Plugin file does not exist\n"; return 1; }
    if (!QDir().mkpath(QFileInfo(args[1]).absolutePath())) return 1;
    const QString hash = QString::fromLatin1(QCryptographicHash::hash(plugin.toUtf8(), QCryptographicHash::Sha1).toHex());
    if (args[1].endsWith(".json")) {
        try {
            nlohmann::json document = nlohmann::json::object();
            QFile input(args[1]);
            if (input.exists()) {
                if (!input.open(QIODevice::ReadOnly)) return 1;
                document = nlohmann::json::parse(input.readAll().toStdString());
            }
            if (!document.is_object()) throw std::runtime_error("Settings must be a JSON object");
            document["plugins"][hash.toStdString()] = {
                {"path", plugin.toStdString()}, {"enabled", true},
                {"keyboard_monitoring_allowed", false}, {"positional_data_enabled", false}
            };
            const auto encoded = document.dump(4) + "\n";
            QSaveFile output(args[1]);
            if (!output.open(QIODevice::WriteOnly)) return 1;
            output.setPermissions(QFileDevice::ReadOwner | QFileDevice::WriteOwner);
            if (output.write(encoded.data(), encoded.size()) != static_cast<qint64>(encoded.size()) || !output.commit()) return 1;
            std::cout << "Enabled G13 voice activity in " << args[1].toStdString() << '\n';
            return 0;
        } catch (const std::exception &e) { std::cerr << "Cannot configure Mumble: " << e.what() << '\n'; return 1; }
    }
    QSettings settings(args[1], QSettings::IniFormat);
    settings.beginGroup("plugins/" + hash);
    settings.setValue("path", plugin);
    settings.setValue("enabled", true);
    settings.setValue("allowKeyboardMonitoring", false);
    settings.setValue("positionalDataEnabled", false);
    settings.endGroup();
    settings.sync();
    if (settings.status() != QSettings::NoError) { std::cerr << "Cannot save Mumble configuration\n"; return 1; }
    std::cout << "Enabled G13 voice activity in " << args[1].toStdString() << '\n';
}
