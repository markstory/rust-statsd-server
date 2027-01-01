import pathlib
import sqlite3
import time

from tests.conftest import ClientSend, ServerProcess


def test_sqlite_output(
    client: ClientSend, sqlite_server: tuple[ServerProcess, pathlib.Path]
):
    server, sqlite_path = sqlite_server
    time.sleep(1)
    client("some.counter:1.23|c")
    client("some.timer:3.14|ms")
    client("some.gauge:67|g")
    client("some.histo:89|h")
    time.sleep(2)

    server.kill()
    conn = sqlite3.connect(sqlite_path)
    cur = conn.cursor()
    stmt = cur.execute("SELECT DISTINCT metric_name FROM statsd_metrics")
    expected_names = {
        "some.counter",
        "some.gauge",
        "statsd.processing_time",
        "some.timer.mean",
        "some.timer.min",
        "some.timer.max",
        "some.timer.p99",
        "some.timer.count",
        "some.timer.median",
        "some.timer.stddev",
        "some.timer.upper_95",
        "some.histo.mean",
        "some.histo.min",
        "some.histo.max",
        "some.histo.p99",
        "some.histo.count",
        "some.histo.median",
        "some.histo.stddev",
        "some.histo.upper_95",
    }
    for row in stmt.fetchall():
        assert row[0] in expected_names, f"Unexpected metric name {row}"
