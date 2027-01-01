import pathlib
import time

from tests.conftest import ClientSend, ServerProcess


def test_file_output(
    client: ClientSend, file_server: tuple[ServerProcess, pathlib.Path]
):
    server, output_path = file_server
    time.sleep(1)
    client("some.counter:1.23|c")
    client("some.timer:3.14|ms")
    client("some.gauge:67|g")
    client("some.histo:89|h")
    time.sleep(2)

    server.kill()
    assert server.stdout, "missing stdout"
    output = output_path.read_text()
    assert "some.counter,c,1.23" in output, f"output was {output}"
    assert "some.gauge,g,67" in output, f"output was {output}"
    assert "some.timer.mean,ms" in output, f"output was {output}"
    assert "some.timer.max,ms" in output, f"output was {output}"
    assert "some.histo.max,ms" in output, f"output was {output}"
