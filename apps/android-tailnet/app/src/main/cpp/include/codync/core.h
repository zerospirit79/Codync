// The transport core of the Codync tailnet client: HTTP calls, the live event
// stream and the reconnect loop, with no Android dependency. The JNI bridge and
// the host-side test harness both drive this class.
#pragma once

#include <atomic>
#include <condition_variable>
#include <cstdint>
#include <functional>
#include <mutex>
#include <string>
#include <thread>

namespace codync {

enum class State : int {
    Idle = 0,
    Connecting = 1,
    Connected = 2,
    Reconnecting = 3,
    Error = 4,
};

const char* state_name(State state);

class Core {
public:
    using EventFn = std::function<void(const std::string&)>;
    using StateFn = std::function<void(State, const std::string&)>;

    Core(EventFn on_event, StateFn on_state);
    ~Core();

    Core(const Core&) = delete;
    Core& operator=(const Core&) = delete;

    // Points the core at one host. Safe to call while the stream runs: it drops
    // the current connection and reconnects with the new settings.
    void configure(const std::string& host, int port, const std::string& token);

    // One `POST /api/<method>` call; returns the host's JSON answer. Throws
    // std::runtime_error when the host refuses or the socket fails.
    std::string call(const std::string& method, const std::string& body);

    // Starts `GET /events?since=...` on a background thread. Catch-up events are
    // delivered first, then live ones; a dropped connection reconnects by itself.
    void start_events(int64_t since);

    // Stops the stream and waits for the background thread to end.
    void stop_events();

    // Drops the current stream so the loop reconnects now (Tailscale came back).
    void reconnect();

    State state() const { return state_.load(); }
    std::string last_error() const;
    std::string host() const;
    int port() const;

private:
    struct Settings {
        std::string host;
        int port = 0;
        std::string token;
    };

    Settings settings() const;
    void loop(int64_t since);
    void handle_event(const std::string& data, int64_t& last_rev);
    void set_state(State state, const std::string& detail);
    void interrupt();
    void sleep_before_retry(int backoff_ms, uint64_t generation);

    EventFn on_event_;
    StateFn on_state_;

    mutable std::mutex settings_mu_;
    Settings settings_;

    mutable std::mutex error_mu_;
    std::string last_error_;

    mutable std::mutex socket_mu_;
    int socket_fd_ = -1;

    std::atomic<State> state_{State::Idle};
    std::atomic<bool> running_{false};
    std::thread thread_;

    std::mutex wake_mu_;
    std::condition_variable wake_cv_;
    uint64_t generation_ = 0;
};

}  // namespace codync
