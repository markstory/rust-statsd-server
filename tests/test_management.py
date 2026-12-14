import time

from tests.conftest import ClientSend, TcpClient, ServerProcess


def test_admin_help(admin_client: TcpClient, admin_server: ServerProcess):
    time.sleep(1)
    admin_client.connect()
    admin_client.write("help\n")
    output = admin_client.read()

    admin_client.write("quit\n")
    assert "Admin Console" in output
    assert "quit" in output
    assert "stats" in output


def test_admin_timers(
    admin_client: TcpClient, client: ClientSend, admin_server: ServerProcess
):
    time.sleep(1)
    client("some.metric:1.50|c")

    admin_client.connect()
    admin_client.write("counters\n")
    output = admin_client.read()

    assert "some.metric" in output
