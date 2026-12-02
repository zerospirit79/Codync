#include "http.h"

#include <arpa/inet.h>
#include <fcntl.h>
#include <netdb.h>
#include <netinet/tcp.h>
#include <poll.h>
#include <sys/socket.h>
#include <unistd.h>

#include <algorithm>
#include <cctype>
#include <cerrno>
#include <chrono>
#include <cstring>
#include <stdexcept>
#include <string>

namespace codync::http {
namespace {

constexpr std::size_t kReadLimit = 32 * 1024 * 1024;

std::string lower(std::string value) {
    std::transform(value.begin(), value.end(), value.begin(), [](unsigned char c) { return static_cast<char>(std::tolower(c)); });
    return value;
}

long long now_ms() {
    using namespace std::chrono;
    return duration_cast<milliseconds>(steady_clock::now().time_since_epoch()).count();
}

void wait_fd(int fd, short events, int timeout_ms, const char* what) {
    pollfd entry{fd, events, 0};
    int ready = 0;
    do {
        ready = ::poll(&entry, 1, timeout_ms);
    } while (ready < 0 && errno == EINTR);
    if (ready < 0) throw std::runtime_error(std::string(what) + ": poll failed");
    if (ready == 0) throw std::runtime_error(std::string(what) + ": timed out");
    if (entry.revents & (POLLERR | POLLHUP | POLLNVAL)) {
        // POLLIN may still hold the last bytes; the caller's read decides.
        if (!(entry.revents & POLLIN)) throw std::runtime_error(std::string(what) + ": connection closed");
    }
}

}  // namespace

Connection::Connection(const std::string& host, int port, int connect_timeout_ms) {
    addrinfo hints{};
    hints.ai_family = AF_UNSPEC;
    hints.ai_socktype = SOCK_STREAM;
    hints.ai_protocol = IPPROTO_TCP;
    addrinfo* found = nullptr;
    const std::string service = std::to_string(port);
    int lookup = ::getaddrinfo(host.c_str(), service.c_str(), &hints, &found);
    if (lookup != 0 || found == nullptr) {
        throw std::runtime_error("cannot resolve " + host + ": " + ::gai_strerror(lookup));
    }
    std::string last = "cannot connect to " + host;
    for (addrinfo* candidate = found; candidate != nullptr; candidate = candidate->ai_next) {
        int fd = ::socket(candidate->ai_family, candidate->ai_socktype, candidate->ai_protocol);
        if (fd < 0) continue;
        int flags = ::fcntl(fd, F_GETFL, 0);
        ::fcntl(fd, F_SETFL, flags | O_NONBLOCK);
        int connected = ::connect(fd, candidate->ai_addr, candidate->ai_addrlen);
        if (connected != 0 && errno != EINPROGRESS) {
            last = std::string("connect: ") + std::strerror(errno);
            ::close(fd);
            continue;
        }
        if (connected != 0) {
            pollfd entry{fd, POLLOUT, 0};
            int ready = 0;
            do {
                ready = ::poll(&entry, 1, connect_timeout_ms);
            } while (ready < 0 && errno == EINTR);
            if (ready <= 0) {
                last = ready == 0 ? "connect: timed out" : "connect: poll failed";
                ::close(fd);
                continue;
            }
            int error = 0;
            socklen_t length = sizeof(error);
            if (::getsockopt(fd, SOL_SOCKET, SO_ERROR, &error, &length) != 0 || error != 0) {
                last = std::string("connect: ") + std::strerror(error == 0 ? errno : error);
                ::close(fd);
                continue;
            }
        }
        int one = 1;
        ::setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof(one));
        ::setsockopt(fd, SOL_SOCKET, SO_KEEPALIVE, &one, sizeof(one));
        fd_ = fd;
        ::freeaddrinfo(found);
        return;
    }
    ::freeaddrinfo(found);
    throw std::runtime_error(last);
}

Connection::~Connection() {
    close();
}

void Connection::close() {
    if (fd_ >= 0) {
        ::close(fd_);
        fd_ = -1;
    }
}

void Connection::send(const std::string& data) {
    std::size_t sent = 0;
    while (sent < data.size()) {
        ssize_t written = ::send(fd_, data.data() + sent, data.size() - sent, MSG_NOSIGNAL);
        if (written < 0) {
            if (errno == EINTR) continue;
            if (errno == EAGAIN || errno == EWOULDBLOCK) {
                wait_fd(fd_, POLLOUT, 30000, "send");
                continue;
            }
            throw std::runtime_error(std::string("send: ") + std::strerror(errno));
        }
        if (written == 0) throw std::runtime_error("send: connection closed");
        sent += static_cast<std::size_t>(written);
    }
}

bool Connection::fill(int timeout_ms) {
    if (eof_) return false;
    char chunk[16 * 1024];
    // Keep the buffer small once everything has been consumed.
    if (position_ > 0 && position_ == buffer_.size()) {
        buffer_.clear();
        position_ = 0;
    }
    if (buffer_.size() > 64 * 1024 && position_ > 32 * 1024) {
        buffer_.erase(0, position_);
        position_ = 0;
    }
    const long long deadline = now_ms() + timeout_ms;
    while (true) {
        ssize_t got = ::recv(fd_, chunk, sizeof(chunk), 0);
        if (got > 0) {
            buffer_.append(chunk, static_cast<std::size_t>(got));
            return true;
        }
        if (got == 0) {
            eof_ = true;
            return false;
        }
        if (errno == EINTR) continue;
        if (errno != EAGAIN && errno != EWOULDBLOCK) {
            throw std::runtime_error(std::string("recv: ") + std::strerror(errno));
        }
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0) throw std::runtime_error("recv: timed out");
        wait_fd(fd_, POLLIN, left, "recv");
    }
}

std::string Connection::read_line(int timeout_ms) {
    const long long deadline = now_ms() + timeout_ms;
    while (true) {
        auto newline = buffer_.find('\n', position_);
        if (newline != std::string::npos) {
            std::string line = buffer_.substr(position_, newline - position_);
            position_ = newline + 1;
            if (!line.empty() && line.back() == '\r') line.pop_back();
            return line;
        }
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0 || !fill(left)) {
            if (position_ < buffer_.size()) {
                std::string line = buffer_.substr(position_);
                position_ = buffer_.size();
                return line;
            }
            throw std::runtime_error("stream closed");
        }
    }
}

std::string Connection::read_exact(std::size_t count, int timeout_ms) {
    const long long deadline = now_ms() + timeout_ms;
    while (buffer_.size() - position_ < count) {
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0 || !fill(left)) throw std::runtime_error("stream closed");
    }
    std::string out = buffer_.substr(position_, count);
    position_ += count;
    return out;
}

std::string Connection::read_to_end(int timeout_ms, std::size_t limit) {
    const long long deadline = now_ms() + timeout_ms;
    while (true) {
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0) throw std::runtime_error("recv: timed out");
        if (!fill(left)) break;
        if (buffer_.size() > limit) throw std::runtime_error("response is too large");
    }
    std::string out = buffer_.substr(position_);
    position_ = buffer_.size();
    return out;
}

int read_head(Connection& connection, std::string& headers, int timeout_ms) {
    const std::string status_line = connection.read_line(timeout_ms);
    if (status_line.rfind("HTTP/", 0) != 0) throw std::runtime_error("not an HTTP response");
    auto space = status_line.find(' ');
    if (space == std::string::npos) throw std::runtime_error("bad HTTP status line");
    int status = 0;
    try {
        status = std::stoi(status_line.substr(space + 1, 3));
    } catch (...) {
        throw std::runtime_error("bad HTTP status line");
    }
    headers.clear();
    while (true) {
        std::string line = connection.read_line(timeout_ms);
        if (line.empty()) break;
        headers += line;
        headers += '\n';
    }
    return status;
}

std::string header_value(const std::string& headers, const std::string& name) {
    const std::string wanted = lower(name) + ":";
    std::size_t start = 0;
    while (start < headers.size()) {
        auto end = headers.find('\n', start);
        if (end == std::string::npos) end = headers.size();
        std::string line = headers.substr(start, end - start);
        if (lower(line).rfind(wanted, 0) == 0) {
            std::string value = line.substr(wanted.size());
            while (!value.empty() && (value.front() == ' ' || value.front() == '\t')) value.erase(value.begin());
            while (!value.empty() && (value.back() == ' ' || value.back() == '\r')) value.pop_back();
            return value;
        }
        start = end + 1;
    }
    return {};
}

Body::Body(Connection& connection, const std::string& headers) : connection_(connection) {
    const std::string encoding = lower(header_value(headers, "Transfer-Encoding"));
    chunked_ = encoding.find("chunked") != std::string::npos;
}

bool Body::ensure_chunk(int timeout_ms) {
    if (!chunked_ || done_ || remaining_ > 0) return !done_;
    std::string line = connection_.read_line(timeout_ms);
    auto semicolon = line.find(';');
    if (semicolon != std::string::npos) line = line.substr(0, semicolon);
    std::size_t size = 0;
    try {
        size = static_cast<std::size_t>(std::stoull(line, nullptr, 16));
    } catch (...) {
        throw std::runtime_error("bad chunk size");
    }
    if (size == 0) {
        // Trailers, then the end of the body.
        while (!connection_.read_line(timeout_ms).empty()) {
        }
        done_ = true;
        return false;
    }
    remaining_ = size;
    return true;
}

bool Body::pull(int timeout_ms, std::size_t max) {
    if (chunked_) {
        if (!ensure_chunk(timeout_ms)) return false;
        std::size_t take = std::min(max, remaining_);
        buffer_.append(connection_.read_exact(take, timeout_ms));
        remaining_ -= take;
        if (remaining_ == 0) {
            // Every chunk ends with CRLF.
            connection_.read_exact(2, timeout_ms);
        }
        return true;
    }
    if (connection_.eof_) return false;
    // Not chunked: let the connection's own buffering do the work.
    if (connection_.position_ < connection_.buffer_.size()) {
        std::size_t take = std::min(max, connection_.buffer_.size() - connection_.position_);
        buffer_.append(connection_.buffer_, connection_.position_, take);
        connection_.position_ += take;
        return true;
    }
    if (!connection_.fill(timeout_ms)) return false;
    std::size_t take = std::min(max, connection_.buffer_.size() - connection_.position_);
    buffer_.append(connection_.buffer_, connection_.position_, take);
    connection_.position_ += take;
    return true;
}

std::string Body::read_line(int timeout_ms) {
    if (!chunked_) return connection_.read_line(timeout_ms);
    const long long deadline = now_ms() + timeout_ms;
    while (true) {
        auto newline = buffer_.find('\n', position_);
        if (newline != std::string::npos) {
            std::string line = buffer_.substr(position_, newline - position_);
            position_ = newline + 1;
            if (!line.empty() && line.back() == '\r') line.pop_back();
            return line;
        }
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0) throw std::runtime_error("stream timed out");
        if (!pull(left, 16 * 1024)) {
            if (position_ < buffer_.size()) {
                std::string line = buffer_.substr(position_);
                position_ = buffer_.size();
                return line;
            }
            throw std::runtime_error("stream closed");
        }
    }
}

std::string Body::read_exact(std::size_t count, int timeout_ms) {
    if (!chunked_) return connection_.read_exact(count, timeout_ms);
    const long long deadline = now_ms() + timeout_ms;
    while (buffer_.size() - position_ < count) {
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0) throw std::runtime_error("stream timed out");
        if (!pull(left, 16 * 1024)) throw std::runtime_error("stream closed");
    }
    std::string out = buffer_.substr(position_, count);
    position_ += count;
    return out;
}

std::string Body::read_all(int timeout_ms, std::size_t limit) {
    const long long deadline = now_ms() + timeout_ms;
    while (true) {
        int left = static_cast<int>(std::max<long long>(0, deadline - now_ms()));
        if (left == 0) throw std::runtime_error("stream timed out");
        if (!pull(left, 16 * 1024)) break;
        if (buffer_.size() - position_ > limit) throw std::runtime_error("response is too large");
    }
    std::string out = buffer_.substr(position_);
    position_ = buffer_.size();
    return out;
}

Response request(const std::string& host,
                 int port,
                 const std::string& method,
                 const std::string& path,
                 const std::string& token,
                 const std::string& body,
                 int timeout_ms) {
    Connection connection(host, port, timeout_ms);
    std::string head = method + " " + path + " HTTP/1.1\r\n";
    head += "Host: " + host + ":" + std::to_string(port) + "\r\n";
    head += "Authorization: Bearer " + token + "\r\n";
    head += "Accept: application/json\r\n";
    head += "User-Agent: codync-tailnet\r\n";
    head += "Connection: close\r\n";
    if (!body.empty() || method == "POST") {
        head += "Content-Type: application/json\r\n";
        head += "Content-Length: " + std::to_string(body.size()) + "\r\n";
    }
    head += "\r\n";
    head += body;
    connection.send(head);

    std::string headers;
    Response response;
    response.status = read_head(connection, headers, timeout_ms);
    Body reader(connection, headers);
    response.body = reader.read_all(timeout_ms, kReadLimit);
    return response;
}

}  // namespace codync::http
