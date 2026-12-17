import time
import pathlib

from tests.conftest import ClientSend, ServerProcess


def test_file_output(
    client: ClientSend, file_server: tuple[ServerProcess, pathlib.Path]
):
    server, output_path = file_server
    time.sleep(1)
    client("some.metric:1.23|c")
    time.sleep(2)

    server.kill()
    assert server.stdout, "missing stdout"
    output = output_path.read_text()
    assert "some.metric,c,1.23" in output, f"output was {output}"
