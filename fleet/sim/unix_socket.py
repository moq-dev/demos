#!/usr/bin/env python3
"""AF_UNIX SOCK_STREAM adapter for Godot's bidirectional pipe.

Godot's stock runtime has no portable Unix stream listener. This helper owns only
that listener and forwards bounded newline-delimited UTF-8 frames over its stdin
and stdout pipes. It uses os.read and an explicit output queue, so buffered stdin
cannot hide a final parked snapshot and a non-blocking client never turns EAGAIN
into an unintended disconnect.
"""
from __future__ import annotations
import json
import fcntl
import os
import selectors
import socket
import stat
import sys
from pathlib import Path

MAX_LINE = 256 * 1024

def emit(message: dict) -> None:
    sys.stdout.write(json.dumps(message, separators=(",", ":")) + "\n")
    sys.stdout.flush()

def main(path: str) -> int:
    socket_path = Path(path)
    socket_path.parent.mkdir(mode=0o700, parents=True, exist_ok=True)
    try:
        os.chmod(socket_path.parent, 0o700)
    except PermissionError:
        pass
    # Keep a stable lock inode beside the endpoint. A second simulator must fail
    # without unlinking the first one's live socket.
    lock_path = socket_path.with_name(socket_path.name + ".lock")
    lock_file = lock_path.open("a+")
    try:
        fcntl.flock(lock_file.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        print(f"fleet socket already owned: {socket_path}", file=sys.stderr)
        lock_file.close()
        return 2
    try:
        socket_path.unlink()
    except FileNotFoundError:
        pass

    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(str(socket_path))
    os.chmod(socket_path, stat.S_IRUSR | stat.S_IWUSR)
    listener.listen(1)
    listener.setblocking(False)
    selector = selectors.DefaultSelector()
    selector.register(listener, selectors.EVENT_READ, "listen")
    selector.register(sys.stdin.fileno(), selectors.EVENT_READ, "stdin")
    client: socket.socket | None = None
    client_buffer = bytearray()
    outgoing = bytearray()

    def unregister_client() -> None:
        nonlocal client
        if client is None:
            return
        try:
            selector.unregister(client)
        except Exception:
            pass
        try:
            client.close()
        except OSError:
            pass
        client = None
        client_buffer.clear()
        outgoing.clear()

    def disconnect() -> None:
        had_client = client is not None
        unregister_client()
        if had_client:
            emit({"type": "disconnected"})

    def queue_to_client(data: bytes) -> None:
        nonlocal outgoing
        if client is None:
            return
        if len(outgoing) + len(data) > MAX_LINE * 4:
            disconnect()
            return
        outgoing.extend(data)
        try:
            selector.modify(client, selectors.EVENT_READ | selectors.EVENT_WRITE, "client")
        except Exception:
            disconnect()

    try:
        while True:
            for key, mask in selector.select(timeout=0.1):
                if key.data == "listen":
                    incoming, _ = listener.accept()
                    incoming.setblocking(False)
                    if client is not None:
                        # The newest worker wins. Release the old simulator lease first.
                        disconnect()
                    client = incoming
                    selector.register(client, selectors.EVENT_READ, "client")
                    client_buffer.clear()
                    outgoing.clear()
                    emit({"type": "connected"})
                elif key.data == "stdin":
                    try:
                        chunk = os.read(sys.stdin.fileno(), 65536)
                    except OSError:
                        chunk = b""
                    if not chunk:
                        return 0
                    if client is not None:
                        queue_to_client(chunk)
                elif key.data == "client" and client is not None:
                    if mask & selectors.EVENT_WRITE and outgoing:
                        try:
                            written = client.send(outgoing)
                            del outgoing[:written]
                        except BlockingIOError:
                            pass
                        except OSError:
                            disconnect()
                        if client is not None and not outgoing:
                            selector.modify(client, selectors.EVENT_READ, "client")
                    if client is None or not (mask & selectors.EVENT_READ):
                        continue
                    try:
                        chunk = client.recv(65536)
                    except BlockingIOError:
                        continue
                    except OSError:
                        chunk = b""
                    if not chunk:
                        disconnect()
                        continue
                    client_buffer.extend(chunk)
                    if len(client_buffer) > MAX_LINE * 2:
                        emit({"type": "error", "error": "incoming NDJSON buffer exceeds 512 KiB"})
                        client_buffer.clear()
                        continue
                    while b"\n" in client_buffer:
                        line, _, rest = client_buffer.partition(b"\n")
                        client_buffer[:] = rest
                        if not line:
                            continue
                        if len(line) > MAX_LINE:
                            emit({"type": "error", "error": "incoming NDJSON line exceeds 256 KiB"})
                            continue
                        try:
                            message = json.loads(line)
                        except json.JSONDecodeError:
                            emit({"type": "error", "error": "invalid JSON"})
                            continue
                        if isinstance(message, dict):
                            emit(message)
                        else:
                            emit({"type": "error", "error": "NDJSON frame must be an object"})
    finally:
        selector.close()
        unregister_client()
        listener.close()
        try:
            socket_path.unlink()
        except FileNotFoundError:
            pass
        fcntl.flock(lock_file.fileno(), fcntl.LOCK_UN)
        lock_file.close()
    return 0

if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1]))
