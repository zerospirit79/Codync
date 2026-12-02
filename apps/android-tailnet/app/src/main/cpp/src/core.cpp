#include "codync/core.h"

#include "http.h"

#include <sys/socket.h>

#include <nlohmann/json.hpp>

#include <algorithm>
#include <chrono>
#include <stdexcept>

namespace codync {
namespace {

constexpr int kConnectTimeoutMs = 10000;
constexpr int kCallTimeoutMs = 30000;
constexpr int kStreamIdleMs = 75000;
constexpr int kMinBackoffMs = 700;
constexpr int kMaxBackoffMs = 15000;

struct Resync {};

std::string stream_path(int64_t since) {
    return "/events?since=" + std::to_string(since) + "&client=android";
}

std::string summary(const std::string& body) {
    if (body.size() <= 400) return body;
    return body.substr(0, 400) + "...";
}

}  // namespace

const char* state_name(State state) {
    switch (state) {
        case State::Idle: return "idle";
        case State::Connecting: return "connecting";
        case State::Connected: return "connected";
        case State::Reconnecting: return "reconnecting";
        case State::Error: return "error";
    }
    return "unknown";
}

Core::Core(EventFn on_event, StateFn on_state) : on_event_(std::move(on_event)), on_state_(std::move(on_state)) {}

Core::~Core() {
    stop_events();
}

void Core::configure(const std::string& host, int port, const std::string& token) {
    {
        std::lock_guard<std::mutex> lock(settings_mu_);
        settings_.host = host;
        settings_.port = port;
        settings_.token = token;
    }
    if (running_.load()) interrupt();
}

Core::Settings Core::settings() const {
    std::lock_guard<std::mutex> lock(settings_mu_);
    return settings_;
}

std::string Core::host() const {
    std::lock_guard<std::mutex> lock(settings_mu_);
    return settings_.host;
}

int Core::port() const {
    std::lock_guard<std::mutex> lock(settings_mu_);
    return settings_.port;
}

std::string Core::last_error() const {
    std::lock_guard<std::mutex> lock(error_mu_);
    return last_error_;
}

void Core::set_state(State state, const std::string& detail) {
    state_.store(state);
    if (state == State::Connected) {
        std::lock_guard<std::mutex> lock(error_mu_);
        last_error_.clear();
    } else if (!detail.empty()) {
        std::lock_guard<std::mutex> lock(error_mu_);
        last_error_ = detail;
    }
    if (on_state_) on_state_(state, detail);
}

void Core::interrupt() {
    {
        std::lock_guard<std::mutex> lock(wake_mu_);
        ++generation_;
    }
    {
        std::lock_guard<std::mutex> lock(socket_mu_);
        if (socket_fd_ >= 0) ::shutdown(socket_fd_, SHUT_RDWR);
    }
    wake_cv_.notify_all();
}

void Core::sleep_before_retry(int backoff_ms, uint64_t generation) {
    std::unique_lock<std::mutex> lock(wake_mu_);
    wake_cv_.wait_for(lock, std::chrono::milliseconds(backoff_ms), [&] {
        return !running_.load() || generation_ != generation;
    });
}

std::string Core::call(const std::string& method, const std::string& body) {
    Settings current = settings();
    if (current.host.empty() || current.port <= 0) throw std::runtime_error("host is not set");
    if (current.token.empty()) throw std::runtime_error("token is not set");
    if (method.empty() || method.find('/') != std::string::npos) throw std::runtime_error("bad method name");

    const std::string payload = body.empty() ? "{}" : body;
    http::Response response =
        http::request(current.host, current.port, "POST", "/api/" + method, current.token, payload, kCallTimeoutMs);
    if (response.status < 200 || response.status >= 300) {
        std::string message = "HTTP " + std::to_string(response.status);
        try {
            auto parsed = nlohmann::json::parse(response.body);
            if (parsed.contains("error") && parsed["error"].is_string()) message = parsed["error"].get<std::string>();
        } catch (...) {
            if (!response.body.empty()) message += ": " + summary(response.body);
        }
        throw std::runtime_error(message);
    }
    return response.body;
}

void Core::start_events(int64_t since) {
    stop_events();
    running_.store(true);
    thread_ = std::thread([this, since] { loop(since); });
}

void Core::stop_events() {
    if (!running_.exchange(false)) {
        if (thread_.joinable()) thread_.join();
        return;
    }
    interrupt();
    if (thread_.joinable()) thread_.join();
    set_state(State::Idle, "");
}

void Core::reconnect() {
    if (running_.load()) interrupt();
}

void Core::handle_event(const std::string& data, int64_t& last_rev) {
    try {
        auto parsed = nlohmann::json::parse(data);
        if (parsed.contains("rev") && parsed["rev"].is_number_integer()) {
            int64_t rev = parsed["rev"].get<int64_t>();
            if (rev > last_rev) last_rev = rev;
        }
        if (parsed.value("type", "") == "resync") {
            // The host's broadcast lagged: start over from the beginning.
            last_rev = 0;
            if (on_event_) on_event_(data);
            throw Resync{};
        }
    } catch (const Resync&) {
        throw;
    } catch (...) {
        // A line that isn't JSON is still handed to the app, which ignores it.
    }
    if (on_event_) on_event_(data);
}

void Core::loop(int64_t since) {
    int64_t last_rev = since;
    int backoff = kMinBackoffMs;
    bool first = true;
    while (running_.load()) {
        State state = first ? State::Connecting : State::Reconnecting;
        set_state(state, "");
        first = false;
        Settings current = settings();
        if (current.host.empty() || current.port <= 0 || current.token.empty()) {
            set_state(State::Error, "host or token is not set");
            break;
        }
        bool resynced = false;
        uint64_t before_connect = 0;
        {
            std::lock_guard<std::mutex> lock(wake_mu_);
            before_connect = generation_;
        }
        try {
            http::Connection connection(current.host, current.port, kConnectTimeoutMs);
            std::string head = "GET " + stream_path(last_rev) + " HTTP/1.1\r\n";
            head += "Host: " + current.host + ":" + std::to_string(current.port) + "\r\n";
            head += "Authorization: Bearer " + current.token + "\r\n";
            head += "Accept: text/event-stream\r\n";
            head += "Cache-Control: no-cache\r\n";
            head += "User-Agent: codync-tailnet\r\n";
            head += "\r\n";
            connection.send(head);

            std::string headers;
            int status = http::read_head(connection, headers, kConnectTimeoutMs);
            if (status != 200) {
                http::Body error_body(connection, headers);
                std::string text = error_body.read_all(kConnectTimeoutMs, 1024 * 1024);
                throw std::runtime_error("event stream: HTTP " + std::to_string(status) +
                                         (text.empty() ? "" : " " + summary(text)));
            }
            {
                std::lock_guard<std::mutex> lock(socket_mu_);
                socket_fd_ = connection.fd();
            }
            // A configure() or reconnect() while connecting wins over this socket.
            bool stale = false;
            {
                std::lock_guard<std::mutex> wake_lock(wake_mu_);
                stale = generation_ != before_connect;
            }
            if (stale) {
                {
                    std::lock_guard<std::mutex> lock(socket_mu_);
                    socket_fd_ = -1;
                }
                connection.close();
                continue;
            }
            set_state(State::Connected, "");
            backoff = kMinBackoffMs;

            http::Body body(connection, headers);
            std::string data;
            while (running_.load()) {
                std::string line = body.read_line(kStreamIdleMs);
                if (line.empty()) {
                    if (!data.empty()) {
                        handle_event(data, last_rev);
                        data.clear();
                    }
                    continue;
                }
                if (line[0] == ':') continue;
                if (line.rfind("data:", 0) == 0) {
                    std::string value = line.substr(5);
                    if (!value.empty() && value[0] == ' ') value.erase(value.begin());
                    if (!data.empty()) data += '\n';
                    data += value;
                }
            }
            {
                std::lock_guard<std::mutex> lock(socket_mu_);
                socket_fd_ = -1;
            }
        } catch (const Resync&) {
            resynced = true;
        } catch (const std::exception& error) {
            if (!running_.load()) break;
            set_state(State::Reconnecting, error.what());
        }
        {
            std::lock_guard<std::mutex> lock(socket_mu_);
            socket_fd_ = -1;
        }
        if (!running_.load()) break;
        if (resynced) {
            backoff = kMinBackoffMs;
            continue;
        }
        uint64_t generation = 0;
        {
            std::lock_guard<std::mutex> lock(wake_mu_);
            generation = generation_;
        }
        set_state(State::Reconnecting, last_error().empty() ? "connection lost" : last_error());
        sleep_before_retry(backoff, generation);
        backoff = std::min(backoff * 2, kMaxBackoffMs);
    }
    {
        std::lock_guard<std::mutex> lock(socket_mu_);
        socket_fd_ = -1;
    }
}

}  // namespace codync
