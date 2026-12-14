import socket
import subprocess
from typing import Callable
import pytest
import os
import os.path

# Make typehints easier in tests.
type ServerProcess = subprocess.Popen
type ClientSend = Callable[[bytes|str], None]

@pytest.fixture
def console_server(request):
    """
    Run the statsd server in a subprocess.
    """
    return run_server(interval='1')


@pytest.fixture
def admin_server(request) -> ServerProcess:
    """
    Run the statsd server in a subprocess
    with a slow flush interval
    """
    return run_server(interval=10000)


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
def client() -> ClientSend:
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
    return send


@pytest.fixture
def admin_client() -> TcpClient:
    """
    Get a client that connects
    to the management port.
    """
    host = '127.0.0.1'
    port = 8126
    return TcpClient(host, port)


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

    def read(self, length: int = 1024) -> bytes:
        return self.sock.recv(length)

    def close(self) -> None:
        self.sock.close()
