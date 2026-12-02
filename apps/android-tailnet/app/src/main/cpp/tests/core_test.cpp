// Host-side harness for the transport core. It talks to a running codync-host
// read-only: hello, the event stream and history. The token comes from a file
// and is never printed.
//
//   cmake -S app/src/main/cpp -B build/native
//   cmake --build build/native
//   ./build/native/codync_core_test --host 100.x.y.z --port 19222 --token-file ~/.codync/token --events 5
#include <atomic>
#include <chrono>
#include <cstdlib>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
#include <thread>
#include <vector>

#include <nlohmann/json.hpp>

#include "codync/core.h"

namespace {

struct Options {
    std::string host;
    int port = 19222;
    std::string token_file;
    int seconds = 5;
    std::string history_bot;
    bool bad_token = false;
    bool reconnect = false;
};

void usage() {
    std::cerr << "usage: codync_core_test --host H [--port P] --token-file F "
                 "[--seconds N] [--history BOT] [--bad-token] [--reconnect]\n";
}

std::string read_token(const std::string& path) {
    std::ifstream file(path);
    if (!file) throw std::runtime_error("cannot read token file");
    std::string token;
    std::getline(file, token);
    while (!token.empty() && (token.back() == '\n' || token.back() == '\r' || token.back() == ' ')) token.pop_back();
    if (token.empty()) throw std::runtime_error("token file is empty");
    return token;
}

Options parse(int argc, char** argv) {
    Options options;
    for (int i = 1; i < argc; ++i) {
        std::string arg = argv[i];
        auto next = [&]() -> std::string {
            if (i + 1 >= argc) throw std::runtime_error("missing value for " + arg);
            return argv[++i];
        };
        if (arg == "--host") options.host = next();
        else if (arg == "--port") options.port = std::stoi(next());
        else if (arg == "--token-file") options.token_file = next();
        else if (arg == "--seconds") options.seconds = std::stoi(next());
        else if (arg == "--history") options.history_bot = next();
        else if (arg == "--bad-token") options.bad_token = true;
        else if (arg == "--reconnect") options.reconnect = true;
        else if (arg == "--help") {
            usage();
            std::exit(0);
        } else {
            throw std::runtime_error("unknown argument " + arg);
        }
    }
    if (options.host.empty() || options.token_file.empty()) {
        usage();
        throw std::runtime_error("host and token file are required");
    }
    return options;
}

}  // namespace

int main(int argc, char** argv) {
    try {
        Options options = parse(argc, argv);
        std::string token = read_token(options.token_file);
        if (options.bad_token) token = "not-the-token";

        std::atomic<int> events{0};
        std::atomic<int> bots{0};
        std::atomic<int> entries{0};
        std::atomic<bool> connected{false};
        std::string last_state;

        codync::Core core(
            [&](const std::string& json) {
                events.fetch_add(1);
                try {
                    auto parsed = nlohmann::json::parse(json);
                    std::string type = parsed.value("type", "");
                    if (type == "bot") {
                        bots.fetch_add(1);
                        std::cout << "bot: " << parsed["bot"].value("name", "?") << " ["
                                  << parsed["bot"].value("status", "?") << "]\n";
                    } else if (type == "entry") {
                        entries.fetch_add(1);
                    } else if (type == "hello") {
                        std::cout << "hello: rev=" << parsed.value("rev", 0)
                                  << " catchUp=" << parsed.value("catchUp", 0) << "\n";
                    }
                } catch (...) {
                    std::cout << "unparsed event\n";
                }
            },
            [&](codync::State state, const std::string& detail) {
                std::string name = codync::state_name(state);
                if (name != last_state) {
                    std::cout << "state: " << name << (detail.empty() ? "" : " (" + detail + ")") << "\n";
                    last_state = name;
                }
                connected.store(state == codync::State::Connected);
            });
        core.configure(options.host, options.port, token);

        bool failed = false;
        try {
            std::string hello = core.call("hello", "{}");
            auto parsed = nlohmann::json::parse(hello);
            std::cout << "host: " << parsed.value("name", "?") << " version " << parsed.value("version", "?")
                      << " os " << parsed.value("os", "?") << " rev " << parsed.value("rev", 0) << "\n";
        } catch (const std::exception& error) {
            std::cout << "hello failed: " << error.what() << "\n";
            failed = true;
        }

        if (!failed) {
            core.start_events(0);
            const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(options.seconds);
            while (std::chrono::steady_clock::now() < deadline) std::this_thread::sleep_for(std::chrono::milliseconds(100));

            if (options.reconnect) {
                std::cout << "forcing reconnect\n";
                core.reconnect();
                std::this_thread::sleep_for(std::chrono::seconds(2));
                if (!connected.load()) {
                    std::cout << "reconnect did not restore the stream\n";
                    failed = true;
                } else {
                    std::cout << "reconnect restored the stream\n";
                }
            }

            if (!options.history_bot.empty()) {
                auto answer = nlohmann::json::parse(
                    core.call("history", nlohmann::json{{"botId", options.history_bot}, {"limit", 20}}.dump()));
                std::cout << "history: " << answer["entries"].size() << " entries\n";
            }
            core.stop_events();
            std::cout << "events=" << events.load() << " bots=" << bots.load() << " entries=" << entries.load() << "\n";
            if (bots.load() == 0) {
                std::cout << "no bot events in the catch-up\n";
                failed = true;
            }
        }

        if (options.bad_token && !failed) {
            std::cout << "a wrong token was accepted\n";
            failed = true;
        }
        return failed ? 1 : 0;
    } catch (const std::exception& error) {
        std::cerr << "error: " << error.what() << "\n";
        return 2;
    }
}
