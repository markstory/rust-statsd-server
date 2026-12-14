import socket
import subprocess
from typing import Callable, Generator
import pytest
import os
import os.path

# Make typehints easier in tests.
type ServerProcess = subprocess.Popen
type ClientSend = Callable[[bytes|str], None]

@pytest.fixture
def console_server(request) -> Generator[ServerProcess, None, None]:
    """
    Run the statsd server in a subprocess.
    """
    server = run_server(interval=1)
    yield server
    server.kill()


@pytest.fixture
def admin_server(request) -> Generator[ServerProcess, None, None]:
    """
    Run the statsd server in a subprocess
    with a slow flush interval
    """
    server = run_server(interval=10000)
    yield server
    server.kill()


def run_server(interval: int = 1) -> ServerProcess:
    executable = os.path.join(
        os.path.dirname(__file__),
        '..',
        'target/debug/statsd')
    command = [executable, '--console', '--flush-interval', str(interval)]
    process = subprocess.Popen(
        command,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        shell=False,
        universal_newlines=True)
    return process


@pytest.fixture
def client() -> Generator[ClientSend, None, None]:
    """
    Get a client stub that can be used
    to push metrics to the server.
    """
    host = '127.0.0.1'
    port = 8125
    sock = socket.socket(
        socket.AF_INET,
        socket.SOCK_DGRAM)
    sock.connect((host, port))

    def send(msg: bytes | str) -> None:
        if isinstance(msg, str):
            msg = msg.encode()
        sock.sendall(msg)
    yield send
    sock.close()


@pytest.fixture
def admin_client() -> Generator[TcpClient, None, None]:
    """
    Get a client that connects
    to the management port.
    """
    host = '127.0.0.1'
    port = 8126
    client = TcpClient(host, port)
    yield client
    client.close()


class TcpClient(object):
    def __init__(self, host: str, port: int) -> None:
        sock = socket.socket(
            socket.AF_INET,
            socket.SOCK_STREAM)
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
        return self.sock.recv(length).decode('utf8')

    def close(self) -> None:
        self.sock.close()
