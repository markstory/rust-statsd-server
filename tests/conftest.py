import os
import os.path
import pathlib
import socket
import subprocess
from collections.abc import Callable, Generator

import pytest

# Make typehints easier in tests.
type ServerProcess = subprocess.Popen
type ClientSend = Callable[[bytes | str], None]


@pytest.fixture
def console_server(request) -> Generator[ServerProcess]:
    """
    Run the statsd server in a subprocess.
    """
    server = run_server(interval=1)
    yield server
    server.kill()


@pytest.fixture
def file_server(
    request, tmp_path: pathlib.Path
) -> Generator[tuple[ServerProcess, pathlib.Path]]:
    """
    Run the statsd server in a subprocess using the file engine
    """
    output = tmp_path / "output.log"
    server = run_server(interval=1, file_path=str(output))
    yield (server, output)
    server.kill()


@pytest.fixture
def sqlite_server(
    request, tmp_path: pathlib.Path
) -> Generator[tuple[ServerProcess, pathlib.Path]]:
    """
    Run the statsd server in a subprocess using the statsd engine
    """
    metrics_db = tmp_path / "metrics.sqlite"
    server = run_server(interval=1, sqlite_path=str(metrics_db))
    yield (server, metrics_db)
    server.kill()


@pytest.fixture
def admin_server(request) -> Generator[ServerProcess]:
    """
    Run the statsd server in a subprocess
    with a slow flush interval
    """
    server = run_server(interval=10000)
    yield server
    server.kill()


def run_server(
    interval: int = 1, file_path: str | None = None, sqlite_path: str | None = None
) -> ServerProcess:
    executable = os.path.join(os.path.dirname(__file__), "..", "target/debug/statsd")
    command = [executable, "--console", "--flush-interval", str(interval)]
    if file_path:
        command.extend(["--file", "--file-path", file_path])
    if sqlite_path:
        command.extend(["--sqlite", "--sqlite-path", sqlite_path])
    process = subprocess.Popen(
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        shell=False,
        universal_newlines=True,
    )
    return process


@pytest.fixture
def client() -> Generator[ClientSend]:
    """
    Get a client stub that can be used
    to push metrics to the server.
    """
    host = "127.0.0.1"
    port = 8125
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    sock.connect((host, port))

    def send(msg: bytes | str) -> None:
        if isinstance(msg, str):
            msg = msg.encode()
        sock.sendall(msg)

    yield send
    sock.close()


@pytest.fixture
def admin_client() -> Generator[TcpClient]:
    """
    Get a client that connects
    to the management port.
    """
    host = "127.0.0.1"
    port = 8126
    client = TcpClient(host, port)
    yield client
    client.close()


class TcpClient:
    def __init__(self, host: str, port: int) -> None:
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        self.sock = sock
        self.host = host
        self.port = port

    def connect(self) -> None:
        self.sock.connect((self.host, self.port))

    def write(self, message: str | bytes) -> None:
        if isinstance(message, str):
            message = message.encode()
        self.sock.send(message)

    def read(self, length: int = 1024) -> str:
        return self.sock.recv(length).decode("utf8")

    def close(self) -> None:
        self.sock.close()
