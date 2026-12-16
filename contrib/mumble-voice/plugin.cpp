// SPDX-License-Identifier: GPL-3.0-or-later
// Mumble's public API owns the VAD/PTT decision. Never inspect or retain PCM.
#define MUMBLE_PLUGIN_API_MINOR_MACRO 0
#include "vendor/MumblePlugin.h"
#include <QDir>
#include <QFile>
#include <QSaveFile>
#include <QTimer>
#include <cstring>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

namespace {
MumbleAPI api{};
mumble_plugin_id_t pluginID;
QTimer *timer = nullptr;
QString destination;
mumble_connection_t activeConnection = -1;
mumble_userid_t localUser = 0;
bool talking = false;
QByteArray previous;
uint64_t writtenAt = 0;

uint64_t monotonicMs() {
    timespec ts{};
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return uint64_t(ts.tv_sec) * 1000 + uint64_t(ts.tv_nsec) / 1000000;
}

void publish() {
    mumble_connection_t connection = -1;
    mumble_userid_t user = 0;
    bool synchronized = false, muted = false, deafened = false;
    const bool connected = api.getActiveServerConnection(pluginID, &connection) == MUMBLE_EC_OK
        && api.isConnectionSynchronized(pluginID, connection, &synchronized) == MUMBLE_EC_OK
        && synchronized && api.getLocalUserID(pluginID, connection, &user) == MUMBLE_EC_OK;
    if (!connected || connection != activeConnection || user != localUser) talking = false;
    activeConnection = connected ? connection : -1;
    localUser = connected ? user : 0;
    const bool known = api.isLocalUserMuted(pluginID, &muted) == MUMBLE_EC_OK
        && api.isLocalUserDeafened(pluginID, &deafened) == MUMBLE_EC_OK;
    const char *state = !connected ? "disconnected" : !known ? "unavailable"
        : (muted || deafened) ? "muted" : talking ? "transmitting" : "unmuted";
    if (!known || muted || deafened) talking = false;
    const QByteArray next(state);
    const uint64_t now = monotonicMs();
    if (next == previous && now - writtenAt < 500) return;
    QSaveFile file(destination);
    if (!file.open(QIODevice::WriteOnly)) return;
    file.setPermissions(QFileDevice::ReadOwner | QFileDevice::WriteOwner);
    const QByteArray record = "mumble 1 " + QByteArray::number(static_cast<qulonglong>(now)) + " " + next + "\n";
    if (file.write(record) == record.size() && file.commit()) {
        previous = next;
        writtenAt = now;
    }
}

MumbleStringWrapper literal(const char *s) { return {s, std::strlen(s), false}; }
}

MumbleStringWrapper mumble_getName() { return literal("G13 voice activity"); }
MumbleStringWrapper mumble_getAuthor() { return literal("g13pad contributors"); }
MumbleStringWrapper mumble_getDescription() {
    return literal("Read-only local mute and actual transmission state for g13pad. No audio is recorded.");
}
mumble_version_t mumble_getAPIVersion() { return {1, 0, 0}; }
mumble_version_t mumble_getVersion() { return {0, 1, 0}; }
void mumble_registerAPIFunctions(void *functions) { api = *static_cast<MumbleAPI *>(functions); }
void mumble_releaseResource(const void *) {}

mumble_error_t mumble_init(mumble_plugin_id_t id) {
    if (timer) return MUMBLE_EC_GENERIC_ERROR;
    pluginID = id;
    QString directory = qEnvironmentVariable("G13MAP_VOICE_DIR");
    if (directory.isEmpty()) {
        const QString runtime = qEnvironmentVariable("XDG_RUNTIME_DIR");
        if (runtime.isEmpty()) return MUMBLE_EC_GENERIC_ERROR;
        directory = runtime + "/g13map/voice";
    }
    if (!QDir().mkpath(directory)) return MUMBLE_EC_GENERIC_ERROR;
    struct stat info{};
    const QByteArray path = QFile::encodeName(directory);
    if (lstat(path.constData(), &info) || !S_ISDIR(info.st_mode) || info.st_uid != getuid())
        return MUMBLE_EC_GENERIC_ERROR;
    if (chmod(path.constData(), 0700)) return MUMBLE_EC_GENERIC_ERROR;
    destination = directory + "/mumble-" + QString::number(getpid()) + ".state";
    activeConnection = -1;
    localUser = 0;
    talking = false;
    previous.clear();
    timer = new QTimer;
    QObject::connect(timer, &QTimer::timeout, [] { publish(); });
    timer->start(100);
    publish();
    return MUMBLE_EC_OK;
}
void mumble_shutdown() {
    delete timer;
    timer = nullptr;
    QFile::remove(destination);
    destination.clear();
}
void mumble_onServerDisconnected(mumble_connection_t connection) {
    if (connection == activeConnection) {
        talking = false;
        activeConnection = -1;
        localUser = 0;
        // The periodic getter confirms the new connection state after this callback.
    }
}
void mumble_onServerSynchronized(mumble_connection_t) { publish(); }
void mumble_onUserTalkingStateChanged(mumble_connection_t connection, mumble_userid_t user,
                                      mumble_talking_state_t state) {
    if (!timer) return;
    if (connection != activeConnection || user != localUser) return;
    talking = state == MUMBLE_TS_TALKING || state == MUMBLE_TS_WHISPERING || state == MUMBLE_TS_SHOUTING;
    publish();
}
