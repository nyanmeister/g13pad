// SPDX-License-Identifier: GPL-3.0-or-later
// A real shared-library host with the public API table, deliberately distinct
// local/remote users and connections. No desktop, audio server or microphone.
#define MUMBLE_PLUGIN_API_MINOR_MACRO 0
#define MUMBLE_PLUGIN_NO_DEFAULT_FUNCTION_DEFINITIONS
#include "vendor/MumblePlugin.h"
#include <QCoreApplication>
#include <QFile>
#include <QTemporaryDir>
#include <QThread>
#include <cassert>
#include <dlfcn.h>
#include <iostream>
#include <unistd.h>

static bool connected = true, muted = false, deafened = false;
static mumble_connection_t connection = 7;
static mumble_userid_t local = 42;
static mumble_error_t active(mumble_plugin_id_t, mumble_connection_t *out) {
    *out = connection; return connected ? MUMBLE_EC_OK : MUMBLE_EC_GENERIC_ERROR;
}
static mumble_error_t sync(mumble_plugin_id_t, mumble_connection_t, bool *out) { *out = true; return MUMBLE_EC_OK; }
static mumble_error_t user(mumble_plugin_id_t, mumble_connection_t, mumble_userid_t *out) { *out = local; return MUMBLE_EC_OK; }
static mumble_error_t mute(mumble_plugin_id_t, bool *out) { *out = muted; return MUMBLE_EC_OK; }
static mumble_error_t deaf(mumble_plugin_id_t, bool *out) { *out = deafened; return MUMBLE_EC_OK; }
template<typename T> T symbol(void *lib, const char *name) {
    auto fn = reinterpret_cast<T>(dlsym(lib, name)); assert(fn); return fn;
}
int main(int argc, char **argv) {
    QCoreApplication app(argc, argv);
    if (argc == 2 && app.arguments()[1] == "--version") {
        std::cout << "g13pad-mumble-check 0.1.0\n"; return 0;
    }
    assert(argc == 2);
    QTemporaryDir temp;
    assert(temp.isValid());
    qputenv("G13MAP_VOICE_DIR", QFile::encodeName(temp.path()));
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { std::cerr << dlerror() << '\n'; return 1; }
    MumbleAPI api{};
    api.getActiveServerConnection = active;
    api.isConnectionSynchronized = sync;
    api.getLocalUserID = user;
    api.isLocalUserMuted = mute;
    api.isLocalUserDeafened = deaf;
    symbol<void (*)(void *)>(lib, "mumble_registerAPIFunctions")(&api);
    assert(symbol<mumble_error_t (*)(mumble_plugin_id_t)>(lib, "mumble_init")(17) == MUMBLE_EC_OK);
    auto talk = symbol<void (*)(mumble_connection_t, mumble_userid_t, mumble_talking_state_t)>(lib, "mumble_onUserTalkingStateChanged");
    const QString path = temp.path() + "/mumble-" + QString::number(getpid()) + ".state";
    auto expect = [&](const char *word) {
        // Drive the real timer so mute changes and heartbeats don't depend on a talk event.
        for (int i = 0; i < 16; ++i) { QCoreApplication::processEvents(); QThread::msleep(10); }
        QFile file(path); assert(file.open(QIODevice::ReadOnly));
        const auto record = file.readAll();
        assert(record.startsWith("mumble 1 "));
        if (!record.endsWith(QByteArray(" ") + word + "\n")) {
            std::cerr << "Expected " << word << ", got " << record.constData(); std::abort();
        }
    };
    expect("unmuted");
    talk(7, 99, MUMBLE_TS_TALKING); expect("unmuted"); // someone else speaking
    talk(8, 42, MUMBLE_TS_TALKING); expect("unmuted"); // wrong connection
    talk(7, 42, MUMBLE_TS_TALKING); expect("transmitting");
    talk(7, 42, MUMBLE_TS_PASSIVE); expect("unmuted"); // VAD closed
    talk(7, 42, MUMBLE_TS_WHISPERING); expect("transmitting");
    talk(7, 42, MUMBLE_TS_SHOUTING); expect("transmitting");
    talk(7, 42, MUMBLE_TS_TALKING_MUTED); expect("unmuted"); // never a TX event
    muted = true; expect("muted");
    talk(7, 42, MUMBLE_TS_TALKING); expect("muted"); // mute takes priority
    muted = false; expect("unmuted");
    deafened = true; expect("muted");
    deafened = false; expect("unmuted");
    talk(7, 42, MUMBLE_TS_TALKING); expect("transmitting");
    connected = false; expect("disconnected");
    connected = true; connection = 9; local = 53; expect("unmuted");
    talk(7, 42, MUMBLE_TS_TALKING); expect("unmuted"); // stale session
    talk(9, 53, MUMBLE_TS_TALKING); expect("transmitting");
    symbol<void (*)()>(lib, "mumble_shutdown")();
    assert(!QFile::exists(path));
    dlclose(lib);
    std::cout << "Mumble plugin: local VAD, mute, deaf, remote filtering, reconnect and shutdown passed\n";
}
