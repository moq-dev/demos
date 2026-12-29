#!/usr/bin/env python3
"""Small AF_UNIX SOCK_STREAM adapter for the Godot process.

Godot's stock runtime has no portable Unix stream listener. This helper owns only the
socket and forwards newline-delimited UTF-8 frames over its stdin/stdout pipes. The
sim remains the protocol owner and never shells out for a command or parses a second
wire format.
"""
from __future__ import annotations
import json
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
        # An explicitly supplied socket may live in a shared system directory.
        # The default ${XDG_RUNTIME_DIR:-/tmp}/fleet-sim parent is always created above.
        pass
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
    selector.register(sys.stdin.buffer, selectors.EVENT_READ, "stdin")
    client: socket.socket | None = None
    client_buffer = bytearray()
    try:
        while True:
            for key, _ in selector.select(timeout=0.1):
                if key.data == "listen":
                    incoming, _ = listener.accept()
                    incoming.setblocking(False)
                    if client is not None:
                        try: selector.unregister(client)
                        except Exception: pass
                        try: client.close()
                        except OSError: pass
                    client = incoming
                    selector.register(client, selectors.EVENT_READ, client)
                    client_buffer.clear()
                    emit({"type": "connected"})
                elif key.data == "stdin":
                    line = sys.stdin.buffer.readline(MAX_LINE + 1)
                    if not line:
                        return 0
                    if len(line) > MAX_LINE:
                        emit({"type": "error", "error": "outgoing NDJSON line exceeds 256 KiB"})
                        continue
                    if client is not None:
                        try:
                            client.sendall(line)
                        except OSError:
                            try: selector.unregister(client)
                            except Exception: pass
                            try: client.close()
                            except OSError: pass
                            client = None
                            emit({"type": "disconnected"})
                elif client is not None and key.fileobj is client:
                    try: chunk = client.recv(65536)
                    except BlockingIOError: continue
                    except OSError: chunk = b""
                    if not chunk:
                        try: selector.unregister(client)
                        except Exception: pass
                        try: client.close()
                        except OSError: pass
                        client = None
                        client_buffer.clear()
                        emit({"type": "disconnected"})
                        continue
                    client_buffer.extend(chunk)
                    if len(client_buffer) > MAX_LINE:
                        emit({"type": "error", "error": "incoming NDJSON line exceeds 256 KiB"})
                        client_buffer.clear()
                        continue
                    while b"\n" in client_buffer:
                        line, _, rest = client_buffer.partition(b"\n")
                        client_buffer[:] = rest
                        if not line: continue
                        try: message = json.loads(line)
                        except json.JSONDecodeError:
                            emit({"type": "error", "error": "invalid JSON"})
                            continue
                        if isinstance(message, dict): emit(message)
                        else: emit({"type": "error", "error": "NDJSON frame must be an object"})
    finally:
        selector.close()
        if client is not None:
            try: client.close()
            except OSError: pass
        listener.close()
        try: socket_path.unlink()
        except FileNotFoundError: pass
    return 0

if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1]))
