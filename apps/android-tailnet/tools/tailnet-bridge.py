#!/usr/bin/env python3
"""Let a phone on the tailnet use codync-host's local API.

codync-host accepts its bearer token only from loopback (`api::http::authorized`),
so a phone that dials the host's 100.x address gets 401 even with the right token.
This bridge listens on this computer's Tailscale address and forwards to 127.0.0.1,
where the host sees a loopback peer. It binds only the tailnet address, never the
LAN or a public interface.

The bridge is also a method filter: it forwards only what this client needs, never
the local-only methods (`computerCall`, the console, updates, credentials). A token
leaked from the phone therefore cannot drive the computer, only read and write the
chats listed below. The host's token is still required on every request.

    ./tailnet-bridge.py --listen 0.0.0.0:19223 --target 127.0.0.1:19222

Run it as the same user as codync-host. It streams both directions, so the SSE
event stream stays live. Nothing is logged but connection errors.
"""

from __future__ import annotations

import argparse
import asyncio
import contextlib
import subprocess
import sys

# What Codync Tailnet calls. Everything else gets 403 without reaching the host.
ALLOWED = {
    ("GET", "/health"),
    ("GET", "/events"),
    ("POST", "/api/hello"),
    ("POST", "/api/history"),
    ("POST", "/api/send"),
    ("POST", "/api/stop"),
    ("POST", "/api/markRead"),
}


async def relay(reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
    try:
        while True:
            chunk = await reader.read(65536)
            if not chunk:
                break
            writer.write(chunk)
            await writer.drain()
    except (ConnectionError, asyncio.CancelledError):
        pass
    finally:
        with contextlib.suppress(Exception):
            writer.write_eof()
        with contextlib.suppress(Exception):
            writer.close()
            await writer.wait_closed()


def permitted(request_line: str) -> bool:
    parts = request_line.split(" ")
    if len(parts) < 2:
        return False
    method, target = parts[0].upper(), parts[1].split("?", 1)[0]
    return (method, target) in ALLOWED


async def handle(client_reader: asyncio.StreamReader, client_writer: asyncio.StreamWriter,
                 target_host: str, target_port: int) -> None:
    try:
        request_line = await asyncio.wait_for(client_reader.readline(), 10)
    except (asyncio.TimeoutError, ConnectionError):
        client_writer.close()
        return
    if not permitted(request_line.decode("latin-1").strip()):
        body = b'{"error":"not allowed through the tailnet bridge"}'
        client_writer.write(
            b"HTTP/1.1 403 Forbidden\r\nContent-Type: application/json\r\n"
            + f"Content-Length: {len(body)}\r\nConnection: close\r\n\r\n".encode()
            + body
        )
        with contextlib.suppress(Exception):
            await client_writer.drain()
            client_writer.close()
        return
    try:
        server_reader, server_writer = await asyncio.open_connection(target_host, target_port)
    except OSError as error:
        print(f"bridge: cannot reach {target_host}:{target_port}: {error}", file=sys.stderr)
        client_writer.close()
        return
    server_writer.write(request_line)
    await asyncio.gather(
        relay(client_reader, server_writer),
        relay(server_reader, client_writer),
    )


def tailnet_ip() -> str | None:
    """This computer's IPv4 in the tailnet, from the Tailscale CLI or the interface."""
    for command in (["tailscale", "ip", "-4"],
                    ["ip", "-4", "-o", "addr", "show", "dev", "tailscale0"]):
        try:
            out = subprocess.run(command, capture_output=True, text=True, timeout=5)
        except (OSError, subprocess.SubprocessError):
            continue
        if out.returncode != 0:
            continue
        for word in out.stdout.split():
            if word.count(".") == 3 and word.startswith("100."):
                return word
    return None


def address(value: str) -> tuple[str, int]:
    host, _, port = value.rpartition(":")
    if not host or not port.isdigit():
        raise argparse.ArgumentTypeError("expected HOST:PORT")
    return host, int(port)


async def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--listen", type=address, default=None,
                        help="address to listen on (default: this computer's tailnet address, port 19223)")
    parser.add_argument("--target", type=address, default=("127.0.0.1", 19222),
                        help="codync-host local API (default 127.0.0.1:19222)")
    args = parser.parse_args()

    listen = args.listen
    if listen is None:
        host = tailnet_ip()
        if host is None:
            print("bridge: no tailnet address found; start Tailscale or pass --listen HOST:PORT",
                  file=sys.stderr)
            raise SystemExit(2)
        listen = (host, 19223)
    server = await asyncio.start_server(
        lambda r, w: handle(r, w, *args.target), listen[0], listen[1])
    print(f"bridge: {listen[0]}:{listen[1]} -> {args.target[0]}:{args.target[1]}")
    async with server:
        await server.serve_forever()


if __name__ == "__main__":
    try:
        asyncio.run(main())
    except KeyboardInterrupt:
        pass
