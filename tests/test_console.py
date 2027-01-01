import time

from tests.conftest import ClientSend, ServerProcess


def test_console_output(client: ClientSend, console_server: ServerProcess):
    time.sleep(1)
    client("some.counter:1.23|c")
    client("some.timer:3.14|ms")
    client("some.gauge:67|g")
    client("some.histo:89|h")
    time.sleep(2)

    console_server.kill()
    assert console_server.stdout, "missing stdout"
    output = console_server.stdout.read()

    assert "Flushing metrics" in output, f"output was {output}"
    assert "some.counter: 1.23" in output, f"output was {output}"
    assert "some.timer.mean:" in output, f"output was {output}"
    assert "some.timer.max:" in output, f"output was {output}"
    assert "some.gauge: 67" in output, f"output was {output}"
    assert "some.histo.max:" in output, f"output was {output}"
