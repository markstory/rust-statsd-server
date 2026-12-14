import time

from tests.conftest import ClientSend, ServerProcess


def test_console_output(client: ClientSend, console_server: ServerProcess):
    time.sleep(1)
    client('some.metric:1.23|c')
    time.sleep(2)

    console_server.kill()
    assert console_server.stdout, "missing stdout"
    output = console_server.stdout.read()
    assert 'Flushing metrics' in output, f"output was {output}"
    assert 'some.metric: 1.23' in output, f"output was {output}"
