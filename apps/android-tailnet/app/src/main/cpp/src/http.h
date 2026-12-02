// A small blocking HTTP/1.1 client over plain TCP, enough for the host's local
// API and its server-sent event stream. Tailscale carries the traffic, so the
// client speaks http:// and no TLS library is linked in.
#pragma once

#include <cstddef>
#include <string>

namespace codync::http {

struct Response {
    int status = 0;
    std::string body;
};

class Connection {
public:
    Connection(const std::string& host, int port, int connect_timeout_ms);
    ~Connection();

    Connection(const Connection&) = delete;
    Connection& operator=(const Connection&) = delete;

    void send(const std::string& data);
    // One line without its CR/LF. Throws on timeout or a closed socket.
    std::string read_line(int timeout_ms);
    std::string read_exact(std::size_t count, int timeout_ms);
    // Reads to EOF, at most `limit` bytes.
    std::string read_to_end(int timeout_ms, std::size_t limit);

    int fd() const { return fd_; }
    void close();
    bool closed() const { return fd_ < 0; }

private:
    friend class Body;

    bool fill(int timeout_ms);
    int fd_ = -1;
    std::string buffer_;
    std::size_t position_ = 0;
    bool eof_ = false;
};

// Reads the status line and headers; `headers` keeps the raw header lines.
int read_head(Connection& connection, std::string& headers, int timeout_ms);
std::string header_value(const std::string& headers, const std::string& name);

// A response body: chunked when the headers say so, otherwise delimited by
// Content-Length or by the server closing the connection. SSE needs line
// reads, so de-chunking happens here rather than after reading everything.
class Body {
public:
    Body(Connection& connection, const std::string& headers);

    std::string read_line(int timeout_ms);
    std::string read_exact(std::size_t count, int timeout_ms);
    std::string read_all(int timeout_ms, std::size_t limit);

private:
    bool pull(int timeout_ms, std::size_t max);
    bool ensure_chunk(int timeout_ms);

    Connection& connection_;
    bool chunked_ = false;
    std::size_t remaining_ = 0;
    bool done_ = false;
    std::string buffer_;
    std::size_t position_ = 0;
};

// One request with `Connection: close`; throws when the socket fails.
Response request(const std::string& host,
                 int port,
                 const std::string& method,
                 const std::string& path,
                 const std::string& token,
                 const std::string& body,
                 int timeout_ms);

}  // namespace codync::http
